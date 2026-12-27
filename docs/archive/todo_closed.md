# native-theme: closed backlog items

The items of [`docs/todo.md`](../todo.md) that were done. They move here as they close,
so that the backlog lists open work only: the first batch on 2026-10-11 (M1-T10-01 of the
code review), later ones at the M3 and M4 closes and in M8 T21 (2026-10-17). Each is
copied verbatim with its decision text; from M4's close on, a moved item ends with a
dated line naming the commit that closed it. A `###` section whose every item was done
moves whole, under its `##` heading (an item of *Deferred (pre-1.0)* or *Post-1.0* goes
under *Post-1.0 / Deferred*); a done item from a section that still has open items is
under "Closed items from" and the name of the heading it sat under, and a later one
from the same heading joins the end of that group. Within a group the order is the
order they had in `docs/todo.md`. Their `file:line` citations were correct when written
and many have since drifted, as the archive's [README](README.md) warns.

---

## Core API

### `SystemTheme` — expose layout metrics

- [x] Add `pub layout: LayoutTheme` to `SystemTheme` (done in v0.5.8). Approved 2026-08-10; see
      Q-2 in `docs/archive/todo_v0.6.0_egui-connector-rationale.md` §8. Before it, `from_preset` could supply `Spacing::item_spacing` (from
      `layout.widget_gap`) but `from_system` could not, because `SystemTheme`
      had no `layout` field — so on the system path that spacing fell back to
      the toolkit's default. `Spacing::window_margin` never depended on it: the
      egui connector writes it from `window.border.padding`, which every path
      carries, and gives `layout.window_margin` to the central panel's frame
      (`Surface::CentralPanel`, spec §5.1).
      One additive field on a struct that already carries `preset` and
      `icon_theme`; no resolver work, since `Theme::layout` is a plain
      `LayoutTheme` shared across the light and dark variants and all four of
      its fields are `Option<f32>`, so an absent layout costs nothing.
      Benefits the egui, iced and gpui connectors equally.

### Checkbox: KDE's checked checkbox is not a solid accent box

- [x] Re-research KDE's checked checkbox in `docs/platform-facts.md` §2.5.
      Breeze (its source at tree `be6e137e`) paints the checked box as the unchecked one — a rounded rectangle
      filled with the button colour, `palette.button()` — then fills it again
      with the highlight colour made translucent at `highlightBackgroundAlpha`
      (`Metrics::Blend_Value`), outlines it in the highlight colour, and draws
      the check mark in the text colour, `palette.text()`
      ([breezehelper.cpp:847-848](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L847-848),
      [:853-854](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L853-854),
      [:862](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L862),
      [:869-873](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L869-873),
      [:938](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L938); the constant at
      [:40](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L40)).
      §2.5 instead gives KDE `checked_background` ← `defaults.accent_color` and
      `indicator_color` = `[Colors:Selection] ForegroundNormal`
      (`docs/platform-facts.md:1211`, `:1218`), and `kde-breeze` states
      neither, so it shows a solid accent box with an accent-text mark
      (`docs/inheritance-rules.toml:174-175`). Still to research: the value of
      `Metrics::Blend_Value` (`breezemetrics.h`, not read), which Breeze release
      shipped this code, and whether the model states Breeze's box as one
      composited `checked_background` or needs a layer of its own.

      Done 2026-09-28, from breeze v6.7.5 (the release Plasma 6.7 ships):
      `Metrics::Blend_Value` is 0.3
      ([breezemetrics.h:176](https://invent.kde.org/plasma/breeze/-/blob/v6.7.5/kstyle/breezemetrics.h#L176)),
      which `highlightBackgroundAlpha` reads
      ([breezehelper.cpp:40](https://invent.kde.org/plasma/breeze/-/blob/v6.7.5/kstyle/breezehelper.cpp#L40));
      breeze v6.4.0 had a literal 0.33 there
      ([breezehelper.cpp:39](https://invent.kde.org/plasma/breeze/-/blob/v6.4.0/kstyle/breezehelper.cpp#L39)).
      The radio button is drawn the same way (`breezehelper.cpp:995-1024`, its
      dot in `palette.text()` at `:1059`). The model states the box as one
      composited `checked_background` — the button colour under the selection
      colour at alpha 0.3, Breeze #c2e4f6, Breeze Dark #2f5368 — with
      `indicator_color` the View foreground, the checked outline
      (`checkbox.border.color`) the selection colour and
      `unchecked_border_color` Breeze's `separatorColor()`
      (`docs/platform-facts.md:1209`, `:1211`, `:1218`). The kde-breeze preset
      states them, and the KDE reader computes them from `kdeglobals`
      (`native-theme/src/kde/colors.rs`). Not settled: `hover_background`
      (`#93cee9` in the preset, with no source): Breeze draws a hovered
      indicator's outline in the focus colour (`breezehelper.cpp:897-910`,
      `:1043-1057`) and leaves its fill alone, and the model has no hover
      outline colour for the checkbox.

### Closed items from Theme watcher: OS changes it does not report

- [x] **GNOME: dropping the watcher blocks until the next portal signal.**
      The GNOME thread waits inside the blocking `SettingChanged` signal
      iterator and checks the shutdown channel only after a signal arrives
      (`native-theme/src/watch/gnome.rs:52-62`); the subscription is created
      with no platform shutdown to wake it (`:65`), unlike the macOS and
      Windows backends, and `ThemeSubscription`'s `Drop` joins the thread
      (`native-theme/src/watch/mod.rs:183-185`). So dropping a GNOME or Budgie
      watcher — at the latest when the application exits — returns only when
      the next `org.freedesktop.appearance` change arrives. Register a
      platform shutdown that wakes the thread (e.g. closes the D-Bus
      connection's signal stream) so `Drop` returns at once; the egui
      connector's plan, `docs/archive/todo_v0.6.0_egui-connector-plan.md`, does this,
      with a test that a started watcher drops within a bound.

- [x] [v0.7.0] `watch::on_theme_change()` fires on fewer changes than the readers
      read, so an application that rebuilds its theme on it — the egui
      connector's `ThemeWatcher` (`docs/archive/todo_v0.6.0_egui-connector-spec.md`)
      — misses these:

      - **GNOME and Budgie**: the watcher subscribes to the portal's
        `SettingChanged` for the `org.freedesktop.appearance` namespace only
        (`native-theme/src/watch/gnome.rs:46`), while the reader takes the
        font, monospace font, text-scaling factor, animations, overlay
        scrolling and icon theme from `org.gnome.desktop.interface`, the title
        bar font from `org.gnome.desktop.wm.preferences` and high contrast from
        `org.gnome.desktop.a11y.interface` (`native-theme/src/gnome/mod.rs:337-371`).
        Changing any of them fires nothing.
      - **macOS**: the watcher observes `AppleInterfaceThemeChangedNotification`
        alone (`native-theme/src/watch/macos.rs:88-89`), while the reader also
        reads the accent colour, `NSColor::controlAccentColor`
        (`native-theme/src/macos.rs:57`), and the reduce-motion, contrast and
        transparency flags (`:151-155`). Whether macOS posts that notification
        on an accent change is unverified; AppKit declares
        `NSSystemColorsDidChangeNotification` and
        `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification` for these
        (objc2-app-kit 0.3.2, `NSColor.rs:1068`, `NSAccessibility.rs:190`).
      - **Windows**: the watcher subscribes to `UISettings::ColorValuesChanged`
        alone (`native-theme/src/watch/windows.rs:77`), while the reader's
        text-scaling factor (`native-theme/src/windows.rs:359`) has its own
        event, `UISettings::TextScaleFactorChanged` (windows 0.62.2). Whether a
        change of the non-client fonts, high contrast or client-area animation
        (`:154`, `:369`, `:387`) raises `ColorValuesChanged` is unverified.
      - **KDE**: the watcher sees `kdeglobals` and `kcmfontsrc` in the config
        directory, non-recursively (`native-theme/src/watch/kde.rs:29-32`,
        `:51`), while the reader falls back to `kdedefaults/kdeglobals` for the
        icon theme (`native-theme/src/kde/mod.rs:395`), a file in a
        subdirectory the watcher does not see.

      Decide per platform which further notification to observe, keeping one
      user action to one event.
      Fixed by c951c587 (M4 T21, 2026-10-13): GNOME fires on the
      `SettingChanged` of every key the reader reads (the portal's GNOME and
      GTK backends forward the gsettings namespaces), KDE watches
      `kdedefaults/kdeglobals`, macOS observes the system-colour,
      scroller-style and accessibility-display notifications (and the
      appearance one with `DeliverImmediately`), Windows subscribes to
      `TextScaleFactorChanged`; one change fires once (300 ms debounce) on
      every platform. Each reader module lists its sources under
      `# Sources`, and the table test in `native-theme/src/watch/mod.rs`
      checks each against its watcher. Still not watched on Windows: the
      non-client fonts, high contrast and client-area animation, which
      `WM_SETTINGCHANGE` reports only to a top-level window
      (`native-theme/src/windows.rs`, "Sources not watched").
      T21 fix round 1 (2026-10-13): high contrast
      (`AccessibilitySettings::HighContrastChanged`) and client-area
      animation (`UISettings::AnimationsEnabledChanged`, Windows 10 2004 and
      later) are watched too, with no window; the window-only Windows
      sources are the next entry.
      Closed 2026-10-13 (M4 Step 8): the watchers observe every source the
      readers read except the Windows window-only ones, the open entry
      *Windows watcher: the window-only sources* in `docs/todo.md`. The "Still
      not watched on Windows" sentence above describes c951c587; since 71db4793
      high contrast and client-area animation are watched. The KDE file named
      above as `kcmfontsrc` is `kcmfonts`, the file Plasma opens and the
      watcher watches since 49e0067a.

- [x] [v0.7.0] **KDE: the 300 ms throttle keeps the first event of a burst and drops
      the rest.** `last_fire` starts as `None` and the watcher fires on the
      first relevant event, then ignores every relevant event until 300 ms
      have passed (`native-theme/src/watch/kde.rs:59-60`, `:86`); nothing fires
      after the burst. KDE writes its settings in several steps (the watcher's
      own comment names `QSaveFile`'s multi-write pattern, `:14-15`), so a
      consumer that re-reads on the first event can read the files before the
      last write lands — or before `kcmfontsrc` changes, if `kdeglobals` changed
      first — and nothing tells it to read again. Make it a trailing debounce
      (fire once, 300 ms after the last relevant event), or fire again at the
      end of the window when events were dropped in it.
      Fixed by 7988c1ec (M4 T20, 2026-10-13): a trailing debounce, the
      callback fires once, 300 ms after the last relevant event of a burst;
      the loop checks shutdown on every iteration
      (`native-theme/src/watch/kde.rs` `watch_kde_dir`).
      Closed 2026-10-13 (M4 Step 8): fixed by 7988c1ec. The file named above as
      `kcmfontsrc` is `kcmfonts`, watched since 49e0067a. A maximum wait for the
      debounce is the open entry *Theme watcher: the trailing debounce has no
      maximum wait* in `docs/todo.md`.
- [x] [v0.7.0] **For M5–M7: a preset pinned with `from_system_with_preset` is
      lost on the next system re-read** (M2 final review, Minor 5,
      2026-10-11). The connectors' re-reads call `from_system()`, which picks
      the running version's generation: egui's watcher rebuilds through
      `ThemeWatcher::system_rebuild`
      (`connectors/native-theme-egui/src/watch.rs:100`, then
      `SystemTheme::from_system()` at `ext.rs:242`), and gpui's
      `from_system` (`connectors/native-theme-gpui/src/lib.rs:389`) calls it
      too. An application that pinned `macos-monterey` on macOS 26 gets
      `macos-tahoe` after the first theme change. A feature gap, not a bug:
      decide whether a connector's re-read keeps the pinned preset (the
      watcher or the connector remembering the name, or a re-read entry
      point that takes it).
      For iced, settled (M5-03, 2026-10-14): the connector has no re-read of
      its own; `theme_changes()` (feature `watch`) only signals, and the
      README's and crate docs' *Runtime theme change* recipe re-reads with the
      entry point the application used: `from_system()`, or
      `SystemTheme::from_system_with_preset(name)` then `to_iced_theme()` for
      a pinned preset. gpui and egui stay open (M6, M7).
      M5 close (2026-10-14): gpui and egui weigh iced's answer first. Both
      re-read through `from_system()`: gpui's `from_system`
      (`connectors/native-theme-gpui/src/lib.rs:389`) and egui's
      `ThemeWatcher::system_rebuild`
      (`connectors/native-theme-egui/src/watch.rs:98-101`), so a pinned
      preset needs the application's own re-read with
      `from_system_with_preset`, or a name the watcher keeps.
      For gpui, settled as for iced (M6 T3, 2026-10-15):
      `on_theme_change(window, cx, f)` (feature `watch`) only signals, running
      `f` on gpui's foreground, and the README's and crate docs' *Runtime
      theme change* recipe re-reads in `f` with the entry point the
      application used:
      `SystemTheme::from_system()`, or
      `SystemTheme::from_system_with_preset(name)` for a pinned preset, then
      `apply_system_theme`. egui stays open (M7).
      For egui, settled as for iced and gpui (M7 T3, 2026-10-16):
      `ThemeWatcher::start(ctx, rebuild)` (feature `watch`) takes the rebuild,
      and `system_rebuild` stays the OS theme's; the README's *Runtime theme
      change* recipe and `system_rebuild`'s documentation say that an
      application that pinned a preset passes a closure that reads with
      `SystemTheme::from_system_with_preset(name)` again, after
      `invalidate_caches()`, then `to_egui_atlas()`.
  Archived 2026-10-17 (M8 T21): ticked in a829f6ff.

### Closed items from Fonts: find a system face by family, weight and style

- [x] Add the feature `system-fonts` to `native-theme`: an optional `fontdb`
      0.23 dependency (0.23.0 is already in `Cargo.lock`, through cosmic-text)
      with `default-features = false` and the features `fs`, `fontconfig` and
      `memmap`, fontdb's own default set (fontdb 0.23.0 `Cargo.toml`, lines
      63–68) —
      `memmap` because without it loading the system fonts reads every font
      file in full — loaded once per process into a crate-private
      `std::sync::OnceLock` that every call shares, and one public
      function, `native_theme::fonts::system_face(family: &str, weight: u16,
      style: native_theme::theme::FontStyle) -> Option<native_theme::fonts::SystemFace>`,
      where a `SystemFace` carries the face's bytes (`std::sync::Arc<[u8]>`),
      its index in a collection file, and the family (the first of
      `FaceInfo::families`), weight and style fontdb records for the face.
      It compares the family name case-insensitively, by Unicode default
      caseless matching as CSS Fonts Level 4 §5.1 requires (`unicase` 2.9,
      already in `Cargo.lock`), and never returns a face of another family;
      among that family's faces it picks the width, then the style, then the
      weight by the CSS Fonts Level 4 font-matching algorithm (§5.2). That selection is a
      pure function over the candidate faces, exported without the feature
      because it needs no fontdb, so `system_face` and the egui connector's
      `FontPlan` match fonts through the one implementation. egui has no font
      database and needs a font's bytes, so the egui connector's
      `FontPlan::from_system` builds on it for `defaults.font` and
      `defaults.mono_font` (`docs/archive/todo_v0.6.0_egui-connector-spec.md` §4.9,
      §8), and its own `system-fonts` feature, on by default, turns this one
      on. On macOS the system UI font is found by its file instead of its
      name, because fontdb holds it as `.SF NS` (see *macOS: the stated font
      family "SF Pro" is not a family iced's font database holds*, below): a
      `family` equal to "SF Pro" or to Core Text's family name for the system
      font is resolved by asking Core Text for that font
      (`CTFontCreateUIFontForLanguage`) and its file (`kCTFontURLAttribute`),
      through `objc2-core-text` 0.3.2 in the `macos` module, which already
      permits FFI `unsafe` (connector spec §8.2). Unverified until
      run: that the other names the macOS and Windows readers report are names
      fontdb records, and that the Core Text route finds the system font; the
      connector's `system_faces_resolve` runs on the macOS and Windows CI
      runners over the reader's theme and the platform's preset, in the runner
      task of `docs/archive/todo_v0.6.0_egui-connector-plan.md`.
      The iced and gpui connectors build on it in that plan's Tasks 4 and 5.

### `SystemTheme` — the icon theme of both variants

- [x] `SystemTheme::icon_theme` is the active variant's icon-theme name only
      (`native-theme/src/lib.rs:470-483`), yet the variants can name different
      ones (`kde-breeze`: `breeze` and `breeze-dark`,
      `native-theme/src/presets/kde-breeze.toml:9`, `:317`), and a toolkit that
      keeps a style per scheme, as egui does, needs both. Add
      `SystemTheme::icon_theme_for(mode: ColorMode) -> Option<&str>`, the other
      variant's name resolved by the same three tiers
      (`native-theme/src/pipeline.rs:82-93`) and carried through `with_overlay`
      — which the *with_overlay* fix below covers. The egui connector's
      `ThemeAtlas::icon_theme` needs it for the scheme that is not active.

### platform-facts: whether a progress bar draws a border

- [x] `docs/platform-facts.md` §2.10 states no `border.color` or
      `border.line_width` for the progress bar, so both are `defaults.border`'s
      by inheritance (`docs/inheritance-rules.toml:86-93`), and a connector
      stroking them would outline the bar on every preset. The platforms
      differ. KDE's Breeze strokes the groove with a 1.001 px pen of the
      window text colour at its frame intensity, which over the window is its
      frame outline colour (breeze master, `kstyle/breezehelper.cpp` lines
      134–139, 144 and 1204–1219, `kstyle/breezestyle.cpp` lines 6302–6303,
      `kstyle/breezemetrics.h` line 25). WinUI 3's
      `ProgressBarBorderThemeThickness` is 0, and 1 in high contrast
      (microsoft-ui-xaml `258a2e9b`,
      `controls/dev/ProgressBar/ProgressBar_themeresources.xaml` lines 5, 13
      and 21). libadwaita draws none, and an inset 1 px `box-shadow` under
      `prefers-contrast: more` (libadwaita 1.10.0 `_scale.scss:1-10`, which
      `_progress-bar.scss`'s `> trough` extends). macOS's
      `NSProgressIndicator` is unread: a screenshot on `macos-latest` settles
      it. Add the two rows to §2.10 with those sources, and state
      `line_width_px = 0` in the presets of the platforms that draw none.
      Then the egui connector's `Frame::stroke` route is exact on every
      preset, and the decline in its spec's §5.8 item 8 can go
      (`docs/archive/todo_v0.6.0_egui-connector-spec.md` §5.8).
      Done 2026-09-28: §2.10 has the `border.color` and `border.line_width`
      rows (KDE: `WindowText` at alpha 0.2, `#23262933` / `#fcfcfc33`, 1px,
      from Breeze f0b1d75; GNOME and Windows 0; macOS still unread). kde-breeze
      states the colour and the width, adwaita and windows-11 a width of 0,
      and the KDE reader derives the colour from `kdeglobals`. gpui's
      `widgets::ProgressBar` and iced's `styles::progress_bar` stroke what is
      stated; egui draws it through the companion crate's
      `progress_bar::ProgressBar` (egui's `ProgressBar::ui` strokes nothing,
      `progress_bar.rs:130-204`), and the egui ledger grades the two leaves
      `widgets-crate`.

### Border opacity: which lines `defaults.border.opacity` fades

- [x] Decision for the maintainer (found 2026-09-28, while comparing the
      three showcases' Basic pages). The connectors disagree on where
      `defaults.border.opacity` applies. egui folds it into the strokes of
      `defaults.border.color` (the base style's non-interactive and window
      strokes, and `native_theme_egui::border_color`) and into no widget's own
      border colour (`connectors/native-theme-egui/mapping.toml`,
      `["defaults.border.opacity"]`); gpui and iced fold it into nothing, and
      paint every border colour, `defaults.border.color` included, as stated
      (the `border` token, `native_theme_iced::border_color`). So lines drawn
      in `defaults.border.color` are faded in egui and not in gpui or iced:
      kde-breeze states 0.2 (`kde-breeze.toml:44`), which leaves `#bcc0bf`
      faint on `#eff0f1`. The data does not settle it:
      `native-theme/src/model/border.rs:36` says "Border alpha multiplier
      0.0-1.0 (defaults only)", which is where the field is stored, not what
      it applies to (the same note sits on `corner_radius_lg`, `:30`, which
      `docs/platform-facts.md:944` gives to popover, window and dialog
      containers); `docs/platform-facts.md:946` and `:997` say only "applied
      to the border color"; `:1116` gives every platform's value as
      **(preset)** (0.2, 0.14, 0.2, 0.15), with no platform source. The
      archived egui spec folded it into every widget border stroke
      (`docs/archive/todo_v0.6.0_egui-connector-spec.md:2682`, §6.13), and
      the older iced design note into text input, checkbox and pick list
      borders (`docs/todo_iced-full-theme-geometry.md:107`); at 0.2 that makes
      kde-breeze's button border `#d1d1d2` nearly invisible where Breeze draws
      it clearly. Decide: does the multiplier apply to lines drawn in
      `defaults.border.color` (then gpui and iced apply it, and every
      gpui-component frame drawn with the `border` token — dialog, tab,
      accordion, sheet, menu separator — fades with it), to every border
      colour, or to none (then egui stops folding it, and the presets'
      unsourced values could go)? Record the rule where the model documents
      the field, and make the three connectors and their tests follow it.
      Resolved 2026-09-28, from the sources: none. The opacity is the share
      of the text colour that makes a line, already folded into every
      stated border colour, which is the final line colour. KDE's 0.2 is
      `frameIntensityBias()` = `KColorScheme::frameContrast()`, in
      `mix(Window, WindowText, 0.2)` for frames and separators
      ([breezehelper.cpp:142-144](https://github.com/KDE/breeze/blob/f0b1d7534aa2356d7336241d0c7051522e8a6b68/kstyle/breezehelper.cpp#L142-L144),
      [kcolorscheme.cpp:529-538](https://invent.kde.org/frameworks/kcolorscheme/-/blob/27066d471c93629efee8459d9f69490caa92b7c4/src/kcolorscheme.cpp#L529-L538));
      libadwaita's 0.15 is `--border-opacity` in
      `$border_color: color-mix(in srgb, currentColor var(--border-opacity), transparent)`
      ([_colors.scss:257-264](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/5789add99c79cee0fae624b56706c7c0bea7fb2b/src/stylesheet/_colors.scss#L257-L264));
      WinUI has no multiplier, each stroke role being a colour with its own
      alpha ([Common_themeresources_any.xaml:243-257](https://github.com/microsoft/microsoft-ui-xaml/blob/8463f45162149de0ec3ad7df752596893fe3e13e/controls/dev/CommonStyles/Common_themeresources_any.xaml#L243-L257)).
      The rule is in `DefaultsBorderSpec::opacity`
      (`native-theme/src/model/border.rs`) and `docs/platform-facts.md`
      §2.1.6: no connector multiplies any colour by it. egui stopped folding
      it (its `mapping.toml` row is UNMAPPABLE `source-void`); gpui and iced
      folded it into nothing already. The windows-11 (0.14) and macos-sonoma
      (0.2) values have no source; nothing reads them.

### KDE: the single-line input's padding

- [x] `docs/platform-facts.md:1196-1197` gives KDE's single-line input
      padding as `LineEdit_FrameWidth` = 6 horizontal and 3 vertical
      **(measured)**. The sources give 8 and 7: Breeze's line edit frame is
      6 on every side when the field is tall enough (`lineEditContentsRect`,
      [breezestyle.cpp:2228-2251](https://github.com/KDE/breeze/blob/f0b1d7534aa2356d7336241d0c7051522e8a6b68/kstyle/breezestyle.cpp#L2228-L2251)),
      and QLineEdit adds its own `horizontalMargin = 2`, `verticalMargin = 1`
      ([qlineedit_p.cpp:35-36](https://github.com/qt/qtbase/blob/ef55f427f2c8b410d34f8a7681020a3000cf6866/src/widgets/widgets/qlineedit_p.cpp#L35-L36)).
      Not changed: measure a Breeze `QLineEdit` in a screenshot (text to the
      frame's outer edge, at 1× scale) to settle which PF measured, then
      correct PF and kde-breeze's `input.border`.
      Done 2026-09-28: a real Breeze QLineEdit (`kdialog --inputbox`, nested
      KWin, scale 1.0, Noto Sans 10pt) is 32px tall with a 1px frame line;
      its text starts 8px from the frame's outer left edge and its 18px line
      box 7px below the outer top edge, as the sources give. The model's
      padding lies inside the border line (platform-facts.md:948-949), so
      KDE's is 7 horizontal and 6 vertical: platform-facts §2.4, kde-breeze
      (and -live), the KDE reader and the documented-sizes gate state it.

### material: the slider thumb is the page's colour

- [x] Data question for the maintainer (found 2026-09-28 on the Basic
      pages). `material-3.toml` states no `slider.thumb_color` (`[light.slider]`
      `:133-140`, `[dark.slider]` `:381-388`), so it resolves through
      `docs/inheritance-rules.toml:197` to `defaults.surface_color`, which
      material states as `#fffbfe` (`:13`), the same as its
      `defaults.background_color` (`:11`); dark `#1c1b1e` (`:261`) on
      `#1c1b1f` (`:259`). A toolkit that paints the thumb in that colour
      without an outline draws it invisible: the iced Basic slider under
      material light shows a gap in the track where the thumb is.
      `docs/platform-facts.md` §2.9 (`:1291`) gives `thumb_color ←
      defaults.surface_color` for macOS, Windows, KDE and GNOME, and has no
      Material column; the preset's source line (`material-3.toml:2`,
      "m3.material.io baseline color scheme") gives no slider handle colour,
      and what a Material 3 slider handle takes was not researched. Decide
      whether material states `slider.thumb_color` from a cited Material 3
      source, or the inherited colour stands.
      Resolved 2026-09-28: the Material 3 enabled slider handle is
      `md.sys.color.primary` — `'handle-color': map.get($deps, 'md-sys-color',
      'primary')` ([material-web tokens/versions/v0_192/_md-comp-slider.scss:52](https://github.com/material-components/material-web/blob/cbd34a8921915af94d5ef65c2a69eece41d5b4f3/tokens/versions/v0_192/_md-comp-slider.scss#L52);
      the M3 token build's `md.comp.slider.handle.color`,
      [tokens/versions/latest/sass/_md-comp-slider.scss:164-165](https://github.com/material-components/material-web/blob/cbd34a8921915af94d5ef65c2a69eece41d5b4f3/tokens/versions/latest/sass/_md-comp-slider.scss#L164-L165)),
      baseline primary40 `#6750a4` light and primary80 `#d0bcff` dark
      (`_md-sys-color.scss:110`, `:51`; `_md-ref-palette.scss:73`, `:77`).
      `material-3.toml` states `slider.thumb_color` so in both variants.

### `SystemTheme::from_system_with_preset`: an older generation over the live OS data

- [x] [v0.7.0] Add `SystemTheme::from_system_with_preset(name)` and its async twin
      (M1-T1-04 in `docs/todo_code-review-findings.md`): the platform reader
      runs as in `from_system()`, and its values merge over the named preset
      instead of the running generation's, so an application, or its user,
      can keep `macos-monterey`'s look on macOS 26 with the OS's colours,
      fonts, DPI and accessibility. Today the only way to an older
      generation is `Theme::preset(name)`, which reads nothing from the OS.
      The name is checked against the generation table's rows for the
      running platform (M1-T1-01), not only `PresetInfo.platforms`, and
      `Error::UnknownPreset` answers any other. The rustdoc says what a pin
      gives: the older generation's geometry over the running OS's colours,
      fonts and accessibility (on macOS 26, `NSColor` gives Tahoe's
      colours), a hybrid rather than the old OS's look, reported as
      `PresetOlder` by the version match. The accessibility path needs no
      counterpart: it reads no preset. Implement after M1-T1-01 and
      `macos-tahoe` (M2a Step 9) land; until a platform has a second
      generation there is nothing to choose.
      Done in M2a Step 10a (2026-10-11): `SystemTheme::from_system_with_preset` and
      `from_system_with_preset_async`.

### `SystemTheme::with_overlay` — the overlay's icon theme is never read

- [x] [v0.7.0] `SystemTheme::with_overlay` (`native-theme/src/lib.rs:538`) merges the
      overlay's light and dark variants (`:581-586`) and re-resolves them, but
      builds its result with `icon_theme: self.icon_theme.clone()` (`:603`):
      the base theme's name, whatever the overlay states. Neither the
      overlay's `Theme::icon_theme` (`native-theme/src/model/mod.rs:304`) nor
      its active variant's `ThemeDefaults::icon_theme`
      (`native-theme/src/model/defaults.rs:137`) is read, although
      `from_system` ranks exactly those two above runtime detection
      (`native-theme/src/pipeline.rs:82-92`) and `Theme::merge` lets an
      overlay's `icon_theme` win (`native-theme/src/model/mod.rs:348-350`).
      Expected: an icon theme the overlay states wins, like its other fields —
      the same three tiers applied to the base merged with the overlay — and
      an overlay that states none keeps the base's. The same function keeps
      `icon_set` (`:602`) and `layout` (`:558`, read before the overlay is
      applied) and ignores the overlay's `Theme::icon_set` and `Theme::layout`
      in the same way, so the fix covers all three — and with them the other
      variant's icon theme that `icon_theme_for` (above) returns, resolved by
      the same tiers over the merged theme. Add regression tests
      beside the tier tests in `native-theme/src/pipeline.rs` (`:1265`,
      `:1281`).
      Closed 2026-10-12: `with_overlay` replays the whole theme since bdad0edf
      (M3-41); the overlay's `icon_theme`, `icon_set` and `[layout]` apply;
      regression test in `pipeline.rs`.

### macOS: the scroll bar width for the user's scroller style

- [x] [v0.7.0] For M4 (M2 final review, Minor 4, 2026-10-11): the macOS reader
      reads the scroll bar style live, `NSScroller.preferredScrollerStyle`
      (`native-theme/src/macos.rs:142`, stored as `scrollbar.overlay_mode` at
      `:495-501`), but the groove width is always the preset's constant:
      `macos-monterey` states the overlay style's 16
      (`macos-monterey.toml:189`, `:643`), as ruled in M2a. With "always
      show scroll bars" set, AppKit draws the legacy style, whose width is 15
      on macOS 14.8.9 and 15.7.9 (`docs/platform-facts.md:1280`, the probe's
      `scrollerWidth(for: .regular, scrollerStyle: .legacy)`); on macOS 26
      both styles are 17, which `macos-tahoe` states. The reader could read
      `scrollerWidth(for: .regular, scrollerStyle:)` for the style it reads,
      a live OS value rather than a constant.
      Fixed in M4 T24 (e6c5c737, `fix(macos): the scroll bar's groove width is
      the one AppKit gives the user's scroller style`): the reader writes
      `scrollerWidth(for: .regular, scrollerStyle:)` for the style it reads;
      `scrollbar_for_style_takes_the_styles_width`
      (`native-theme/src/macos.rs`) checks that the overlay style gets the
      overlay width and the legacy style the legacy width.
      Closed 2026-10-13 (M4 Step 8): fixed by e6c5c737, with b41bab4b (the
      reader merges its scroll bar fields). The `macos.rs:142` and `:495-501`
      above predate M4's reader changes (23f8f381). The legacy style's thumb and
      track, for which no source exists, are recorded in `docs/todo.md`'s
      `scrollbar.groove_width` and `scrollbar.thumb_width` rows.

### KDE: the plain-read link test cannot tell the reader from the preset

- [x] [v0.7.0] For M4, the KDE reader (M3 final review, 2026-10-12): the test
      `link_text_resolves_to_foreground_link` (`native-theme/src/kde/mod.rs:935`)
      reads the dark fixture, whose `ForegroundLink` is `#1d99f3`, the same
      value `kde-breeze` states as its dark `defaults.link_color`
      (`native-theme/src/presets/kde-breeze.toml:451`), so it passes whether
      link text comes from the reader or from the preset. Give it a fixture
      whose `ForegroundLink` differs from the preset's (the light fixture has
      no `ForegroundLink`).
      Fixed in M4 T10 (`fix(kde): kdeglobals read as KConfig cascades it`):
      the test reads a fixture whose `ForegroundLink` is `246,116,0`, which
      `kde-breeze` does not state as `link_color`; it fails when the reader
      drops `ForegroundLink`.
      Closed 2026-10-13 (M4 Step 8): fixed by 598959b9.

### kde-breeze: link hover and active colours stated without a source

- [x] [v0.7.0] For M4, the `kde-breeze` preset through the `preset-validator`
      agent (M3 final review, 2026-10-12): `[light.link]` and `[dark.link]`
      state `hover_text_color` and `active_text_color` (`#2980b9` light,
      `native-theme/src/presets/kde-breeze.toml:363-364`; `#1d99f3` dark,
      `:765-766`), Breeze's default blue with no citation, so they never
      follow a KDE colour scheme or an overlay's `defaults.link_color`.
      Find a source for each, or state none so they inherit `link.font.color`
      (`docs/inheritance-rules.toml:290-291`).
      Fixed by fd4abc64: both keys removed, they inherit `link.font.color`;
      a Qt link keeps `palette(link)` hovered and pressed. Kirigami's
      `LinkButton` alone darkens a pressed link, `Qt.darker(linkColor)`
      (kirigami v6.31.0 `templates/LinkButton.qml:66`, `:87-93`), which the
      model does not derive.
      Closed 2026-10-13 (M4 Step 8): fixed by fd4abc64. Kirigami's pressed-link
      darkening is the open entry *Links: Kirigami darkens a pressed link* in
      `docs/todo.md`.

### Validation: an out-of-range `size_pt` is reported with its px value

- [x] [v0.7.0] In the resolve validation code, carried to M4 (M3 final review,
      2026-10-12): `check_font` (`native-theme/src/resolve/validate_helpers.rs:475`)
      names the key the theme stated, `size_pt`, but reports the resolved
      size, converted to px: `size_pt = -3` prints `got -4`. Report the
      value in the stated key's unit, or name the px key.
      Fixed by 443f8141: `check_font` reports the stated points.
      Closed 2026-10-13 (M4 Step 8): fixed by 443f8141; the text-scale range
      check reports a stated size in its unit too since 79a9f2ae.

### Icons: one monochrome-SVG colouriser, in native-theme

- [x] [v0.7.0] The iced and gpui connectors each recolour a monochrome SVG icon with a
      private copy of the same idea — iced's `colorize_monochrome_svg`
      (`connectors/native-theme-iced/src/icons.rs:277`) and gpui's
      `colorize_svg` (`connectors/native-theme-gpui/src/icons.rs:1299`) — and
      the copies differ: iced returns as soon as it has replaced
      `currentColor` (`connectors/native-theme-iced/src/icons.rs:292-293`),
      while gpui goes on to replace the explicit black fills and strokes as
      well (`connectors/native-theme-gpui/src/icons.rs:1312-1333`). The egui
      connector's plan adds the one implementation to native-theme,
      `native_theme::icons::colorize_monochrome_svg`, with gpui's algorithm
      and gpui's unit tests. Switch both siblings to it, so an icon that mixes
      `currentColor` with an explicit black is coloured alike in all three
      connectors, and delete the two copies, moving into native-theme any
      test case of theirs the core's tests lack.
      iced: switched in M5 T8 (d809a666); gpui in M6 T4: each of its eleven
      `colorize_svg` cases is a case of native-theme's `colorize_tests` of
      the same name and input, so none moved.
      egui (M7 T4, 2026-10-16, closed by inspection): `to_image_source`
      colours a bundled set's SVG through core's `colorize_monochrome_svg`,
      as it has since the connector was written, and holds no copy; its
      `custom_icon_to_image_source` now loads through
      `load_custom_icon_in`, which colours with the same function.
  Archived 2026-10-17 (M8 T21): ticked in 0cf938bc.

### Icons: one `currentColor` fill for a freedesktop indicator, in native-theme

- [x] [v0.7.0] For M6/M7 (ruling M5-04, 2026-10-14): core's
      `native_theme::icons::fill_current_color`
      (`native-theme/src/icons.rs:891`; M5 T7, 89ec7f61) replaces a symbolic
      freedesktop icon's `currentColor` with a colour's `#rrggbb` where the
      document sets no `color` of its own, and iced's `Spinner` calls it with
      `defaults.text_color` (`connectors/native-theme-iced/src/spinner.rs:131`).
      gpui and egui keep their own copies of the same substitution: gpui's
      `sets_color` and `paint_svg`
      (`connectors/native-theme-gpui/src/widgets/spinner.rs:132`, `:153`),
      whose colour `indicator_colour` picks (`:173`), and egui's `sets_color`
      and the freedesktop arm of `final_svg_bytes`
      (`connectors/native-theme-egui/src/icons.rs:168`, `:238-247`). Switch
      both to the core function and delete the copies, moving into
      native-theme any test case of theirs its tests lack. The doc of egui's
      `final_svg_bytes` still cites iced's step at
      `connectors/native-theme-iced/src/icons.rs:313-314`
      (`connectors/native-theme-egui/src/icons.rs:234`), a copy M5 T8
      removed.
      gpui done (M6 T8, e7e3f809): the `Spinner` loads through
      `animated_frames_to_image_sources_for`, which fills a freedesktop
      frame through `fill_current_color`; `sets_color` and `paint_svg` are
      gone from `widgets/spinner.rs`.
      egui done (M7 T4, 2026-10-16): `final_svg_bytes`'s freedesktop arm
      calls `fill_current_color` with `load_color`'s colour, its doc no
      longer cites iced's removed step, and `sets_color` is gone; each of
      its test's cases is a case of native-theme's
      `sets_color_reads_only_the_color_property` or
      `fill_current_color_borrows_what_it_leaves_alone` (the Breeze
      `.ColorScheme-Text { color:#232629; }` shape), so none moved.
      `custom_icon_to_image_source` loads through `load_custom_icon_in`,
      which fills a freedesktop icon the same way, and colours nothing
      again.
  Archived 2026-10-17 (M8 T21): ticked in 0cf938bc.

### Icons: recolour a Breeze `current-color-scheme` stylesheet from the theme, as KIconLoader does

- [x] [error 0.8.3] (backlog 493) A Breeze SVG icon carries a `<style id="current-color-scheme">` whose
      `.ColorScheme-*` classes set the `color` its `currentColor` paints take
      (`/usr/share/icons/breeze-dark/actions/16/document-open.svg`:
      `.ColorScheme-Text { color: #fcfcfc; }`). KDE's own loader replaces that
      stylesheet from the palette: KIconLoader colours SVG icons from
      `QGuiApplication::palette()` and follows it
      (`/usr/include/KF6/KIconThemes/kiconloader.h:748-754`, KIconThemes
      6.30.0), and `KIconColors::stylesheet` specifies the `.ColorScheme-Text`,
      `-Background`, `-Highlight`, `-HighlightedText`, `-PositiveText`,
      `-NeutralText`, `-NegativeText` and `-Accent` classes
      (`/usr/include/KF6/KIconThemes/kiconcolors.h:153-161`). native-theme's
      `FreedesktopLoader` hands such an icon on unchanged
      (`native-theme/src/freedesktop.rs:521-524`), so under a KDE colour
      scheme other than Breeze's own every Breeze icon whose stylesheet sets
      its `color` keeps Breeze's stock colours, in all three connectors.
      KIconLoader does this only for an icon theme whose `index.theme` sets
      `FollowsColorScheme=true`, as `breeze` and `breeze-dark` do
      (`/usr/share/icons/breeze/index.theme:120`,
      `/usr/share/icons/breeze-dark/index.theme:120`; `kiconloader.cpp:719-720`,
      `kicontheme.cpp:440`; kiconthemes 6.30.0 source). It replaces the
      `<style id="current-color-scheme">` element's text (`processSvg`,
      `kiconloader.cpp:668-711`) with, in the normal state: Text ←
      `palette.windowText`, Background ← `window`, Highlight ← `highlight`,
      HighlightedText ← `highlightedText`, Accent ← `accent`, and
      Positive/Neutral/NegativeText ←
      `KColorScheme(QPalette::Active, KColorScheme::Window)`'s foregrounds
      (`kiconcolors.cpp:82-100`, `:122-130`). In the selected state Text and
      the three status classes take `highlightedText`, Background and
      HighlightedText take `highlight`, Highlight takes `highlightedText`, and
      Accent is mixed 85 % `accent`, 15 % `highlightedText` (`:114-130`). Map each class to its
      `ResolvedTheme` leaf. The KDE reader takes `text_color` from
      `[Colors:Window] ForegroundNormal` but the status colours from
      `[Colors:View]` (`native-theme/src/kde/colors.rs:477`, `:483`, `:499-503`),
      so check which group Qt's palette fills from. Then `FreedesktopLoader`
      takes those colours, not the one colour `color` takes, which would turn
      all eight classes into one colour
      (`/usr/include/KF6/KIconThemes/kiconcolors.h:40-42`), and rewrites the
      stylesheet for a theme that follows the colour scheme.
  *Closed 2026-12-24, fixed (008152ed3, 8476e23af; tests `follows_color_scheme_is_a_kconfig_boolean`,
      `the_loader_writes_the_scheme_colours`, `only_the_first_scheme_sheet_is_written`):* `IconColors::from_theme`
      maps the eight `.ColorScheme-*` classes to the theme's leaves, `FreedesktopLoader::scheme_colors` writes them
      into an SVG's `current-color-scheme` style sheet, for a theme whose `index.theme` sets `FollowsColorScheme`
      (a KConfig boolean) alone, and `IconColors::selected` gives the set KDE swaps in for a selected icon.
      *gpui round 26 (2026-12-24):* gpui loads a name with the scheme's colours in its `.ColorScheme-Text` style
      sheet (test `a_name_loaded_with_the_scheme_takes_its_colours`, `src/icons.rs`); core reads
      `follows_color_scheme` (`follows_color_scheme_is_a_kconfig_boolean`). Left: the other classes than Text,
      not checked in this round, and the other connectors.

### windows-11: a border opacity with no source

- [x] [v0.7.0] `windows-11.toml` states `defaults.border.opacity = 0.14` in both
      variants (light `:70`, dark `:567`), and `docs/platform-facts.md:1120`
      gives Windows no multiplier: WinUI 3 states each stroke role as a colour
      with its own alpha. M2b-P07 (`docs/todo_code-review-findings.md`) was
      deferred to the *Border opacity* entry, which closed on 2026-09-28
      (`docs/archive/todo_closed.md:181-231`) saying "the windows-11 (0.14) …
      values have no source; nothing reads them", so no open item owned the
      value. For M3: remove the key from both variants if the resolved theme
      can do without it (`ResolvedDefaultsBorder::opacity` is an `f32`,
      `native-theme/src/model/border.rs:232`), or mark it **(preset)** ❓ in the
      preset as the facts row does.
      *Closed by M2b fix round 2 (2026-10-11):* the opacity is
      `CardStrokeColorDefault`'s alpha, already in the stated
      `defaults.border.color` (`model/border.rs`: no connector multiplies by
      it), as macos-monterey's 0.098 is: 15/255 = 0.059 light (`#0000000f`)
      and 25/255 = 0.098 dark (`#00000019`); `docs/platform-facts.md:1120`
      says so. It moves to the archive at the next prune.
  Archived 2026-10-17 (M8 T21): ticked in 9ac11178.

### windows-11: the switch's off-track outline

- [x] [v0.7.0] For M3: WinUI 3 draws the off switch's track with a stroke,
      `ToggleSwitchStrokeOff` = `ControlStrongStrokeColorDefault`, `#72000000`
      light and `#8BFFFFFF` dark (ToggleSwitch_themeresources.xaml:139, :19;
      Common_themeresources_any.xaml:252, :48, microsoft-ui-xaml 8463f45),
      over a nearly clear fill, `ToggleSwitchFillOff` =
      `ControlAltFillColorSecondary`, `#06000000` / `#19000000`
      (`docs/platform-facts.md:1522`). The model has no switch border colour,
      so windows-11's off switch draws as a faint pill with no outline
      (`#00000006` over `#f3f3f3`). Its hover and disabled strokes
      (`ToggleSwitchStrokeOffPointerOver`, `ToggleSwitchStrokeOffDisabled`,
      :140, :142) have no field either. Decide whether the model gains an
      off-track border colour; M2b fix round 2 gave the off track's hover and
      disabled fills their WinUI resources.
      *Closed by M8 T16c (2026-10-17):* `SwitchTheme` carries the track's
      outline (`unchecked_track_border_color`, `checked_track_border_color`,
      their `disabled_*` forms, `track_border_line_width`) and the thumb's
      (`thumb_border_color`, `thumb_border_line_width`), soft options
      (`docs/platform-facts.md` §2.21); windows-11 states the off stroke,
      `#00000072` / `#ffffff8b`, its disabled form `#00000037` / `#ffffff28`,
      and the width 1, and no on-track outline (`ToggleSwitchOnStrokeThickness`
      0). The hover and pressed strokes are the rest colour, which the
      connectors draw in those states. It moves to the archive at the next
      prune.
  Archived 2026-10-17 (M8 T21): ticked in 4cc70dbc.

### For M5: iced's primary hover from `primary_background`, then windows-11 states `AccentFillColorDefault`

- [x] [v0.7.0] For M5 (M4 T35 ruling, 2026-10-13): the iced connector puts
      `defaults.accent_color` in the palette's primary slot
      (`connectors/native-theme-iced/src/palette.rs:43`) and derives the
      primary button's hover and pressed fills from it, so its contract test
      `the_primary_pair_is_the_accent_pair`
      (`connectors/native-theme-iced/src/contract.rs:2739`) requires the idle
      `button.primary_background` to equal the accent. windows-11's static
      `primary_background` therefore inherits the accent, `#0078d4`
      (ee75ad7e; the comment at `native-theme/src/presets/windows-11.toml:139-141`),
      where `docs/platform-facts.md:1188` gives WinUI 3's
      `AccentFillColorDefault`, `#0067c0` / `#4cc2ff` for the default accent.
      The live reader already writes the `AccentFillColorDefault` shades there
      (8ccdbed0), so a live Windows theme already breaks the iced assumption.
      In M5 iced derives the primary hover and pressed fills from
      `primary_background`; then windows-11 states `AccentFillColorDefault`,
      as its `checked_background` does (9284f52b).
      Done in M5 T9: iced's primary hover and pressed fills from
      `primary_background` (07362c9b); windows-11 states
      `AccentFillColorDefault` (cc9e933e).
  Archived 2026-10-17 (M8 T21): ticked in 94bdf0cb.

### Presets: the toolbar's and the popover's edge width is the defaults'

- [x] [v0.7.0] From M6 T16b (2026-10-16): the toolbar and the popover inherit
      `defaults.border` (`docs/inheritance-rules.toml:92-96`,
      `widgets_with_border`), so their resolved `border.line_width` is 1 or
      0.5 in most presets (the toolbar's is 0 only in kde-breeze and
      material-3; the popover's is stated only by adwaita, 1 from libadwaita's
      outline, `adwaita.toml:296`, and by material-3, 0), while
      `docs/platform-facts.md` §2.13 states no toolbar frame and gpui-component
      draws a popover's edge as its own ring inside the shadow (gpui-component
      0.7.3 `styled.rs:186-194`). The card's fill is the same kind of value:
      `card.background_color` inherits `defaults.surface_color`
      (`docs/inheritance-rules.toml:274`), and only material-3 (both modes)
      and adwaita (dark, `#ffffff14`, `adwaita.toml:771`, libadwaita
      `_misc.scss:203`) state one, while §2.26 (`docs/platform-facts.md:1657`) states no card for macOS and
      KDE. Should the inheritance give the toolbar and the popover a 0 width
      and the card no fill, or should their presets state them from a source?
      Until then the gpui connector carries neither `toolbar.border.color`,
      `popover.border.color` nor `card.background_color`; M6 T16c names all
      three in the coverage test.
      M6 T16c fix round 1 (2026-10-16): adwaita also states the popover's
      edge colour, `#0000000d` in both modes from libadwaita's outline
      (`adwaita.toml:296`, `:678`, `docs/platform-facts.md:1457`). A resolved
      theme cannot tell a stated value from an inherited one, so until this
      is settled gpui draws neither adwaita's stated popover edge nor its dark
      card fill, nor material-3's card fill: sourced values not drawn, so the
      item is retagged [v0.7.0], for M8.
      M8 T5 (2026-10-16, da8144f2, 92cd1665, 3e31d86e): the connector half is
      done. gpui carries the three as the theme states them:
      `geometry::group_box_content` fills the card with
      `card.background_color`, `geometry::popover` edges the popover in
      `popover.border.color` at its `line_width`, and `geometry::toolbar`
      draws the bar's bottom edge in `toolbar.border.color` at its
      `line_width`; the coverage test's three entries and its `NoEdgeByData`
      / `NoFillByData` classes are gone. The preset half (T15, T16) and the
      `[wrong_safety_nets]` entries (T17) stay open here.
      M8 T15 (2026-10-17): the facts half. §2.13 has `border.color`,
      `border.corner_radius`, `border.line_width` and `border.shadow_enabled`
      rows: no toolbar frame on KDE (Breeze's `CE_ToolBar` paints nothing),
      GNOME (`.toolbar` sets none) and Material, none at rest on Windows (a
      closed `CommandBar`'s `OpenBorder` is collapsed), ❓ on macOS (the
      title-bar separator, `NSWindow.titlebarSeparatorStyle`, `.automatic`).
      §2.16's macOS, Windows and KDE edge cells no longer read
      `← defaults.border.*`: Windows `SurfaceStrokeColorFlyout`, 1; KDE
      qqc2-desktop-style's Popup, #c2c5c9 / #474c51, 1; macOS ❓. §2.26's and
      §2.13's macOS 26 cells stay ❓: no source gives them.
      M8 T16 (2026-10-17, ac70ed0d..b1423ef6): the presets' half. They follow T15's
      rows: the connectors draw `toolbar.border` as the bar's bottom rule, so
      adwaita, windows-11 (0 at rest, with its rest radius 0) and material-3
      state none, kde-breeze states Breeze's 1px tools-area line in the
      Header set's separator colour (#b9bbbd / #535659), and the macOS
      presets keep the inherited edge (§2.13 macOS ❓). kde-breeze and
      windows-11 state the popover edge §2.16 gives (#c2c5c9 / #474c51;
      `SurfaceStrokeColorFlyout`, #0000000f / #00000033); adwaita states
      its own already. No preset has a transparent card: §2.26 gives KDE
      Kirigami's `Card`, whose fill is kde-breeze's inherited surface colour
      and whose edge, radius, shadow and padding kde-breeze now states, and
      macOS `NSBox`, whose look Apple does not publish (❓), so the macOS
      presets keep the inherited fill and state only the box's 5 of padding.
      The `[wrong_safety_nets]` entries are T17's.
      M8 T17 (2026-10-17): the `[wrong_safety_nets]` entries.
      `docs/inheritance-rules.toml` records `toolbar.border.line_width` (no edge
      on Windows at rest, GNOME and Material, §2.13) and `toolbar.border.color`
      (KDE's Header-set separator); no popover entry, since no §2.16 edge row
      states "no edge" with a source (Windows, KDE and GNOME give a 1px edge,
      macOS is ❓, Material's `(none)` and `0` cite nothing), and no card entry
      (§2.26: macOS `NSBox`, KDE Kirigami's `Card`). The item closes.
  Archived 2026-10-17 (M8 T21): ticked in 7c9fb875.

### Closed items from Presets: values the M8 T15 platform-facts rows disagree with

- [x] [v0.7.0] From the M9a T6 review (2026-10-18,
      `.superpowers/sdd/todo_code-review-plan/m9a-T6-review.md`, *Controller's
      questions*): windows-11's menu rows are 23 px (`windows-11.toml`
      `[light.menu] row_height_px`, `[dark.menu] row_height_px`), from the Windows
      cell of §2.6's `row_height` row (`docs/platform-facts.md:1260`: "mouse/narrow
      mode=23 (14 text + 4+5 pad); no explicit MinHeight resource — derived from
      padding"). That cell counts the 14 px font size as the text's height, where
      the same document gives Windows's line box as Fluent Body 20 px over 14 px
      (`docs/platform-facts.md:1034`, `line_height` 1.43), so WinUI's narrow
      MenuFlyoutItem is about 4 + 20 + 5 = 29 px, and touch mode's 31 (14 + 8 + 9)
      repeats the error. Since M9a T6 the gpui showcase's chrome menu draws a row
      at the stated height by `geometry::menu_item`'s control-height rule, as the
      Overlays page's rows already did, so under windows-11 the 20 px line fills
      the 23 px row and the stated 4 / 5 px padding is lost. The fix: verify the
      §2.6 Windows cell independently and correct it, then the preset (the review
      suggests stating no `row_height`, as a row with no MinHeight sizes to its
      font, which the model encodes as none); the CHANGELOG line for M9-012 names
      windows-11 as its example and follows the change.
      M9a T6 fix round 2 (2026-10-18, 8fbcf9ae): verified independently
      against microsoft-ui-xaml at 8463f451, neither 23 nor 29 has a source:
      `MenuFlyoutItem` has no MinHeight and is its padding, 4+5 by mouse, pen
      or keyboard and 8+9 otherwise, round a TextBlock with no Style and no
      LineHeight, whose line box is Segoe UI Variable's line spacing at 14 px,
      which no source states. §2.6's Windows `row_height` cell is ❓ with those
      sources, windows-11 states no `menu.row_height` (`windows-11.toml`
      `[light.menu]`, `[dark.menu]`), and the M9-012 CHANGELOG line names no
      windows-11 example. The item closes.

### Tab: an active-tab indicator

- [x] [1.0] Research in `docs/platform-facts.md` **first**, cited to authoritative
      sources, which platforms mark the active tab with an indicator line
      (underline or similar) and at what thickness and colour, then add a `tab`
      field for it. `TabTheme` (`native-theme/src/model/widgets/mod.rs:373-405`)
      has no such field, so no connector paints an indicator until the model
      states one — the egui connector marks the active tab only by the
      `selection.*` colours of its `Tab` scope's `Normal` cell
      (`tab.active_background`, `tab.active_text_color`; connector spec §6.2); no thickness is to be invented in the meantime.
      Found 2026-09-28 for KDE: Breeze fills a 3px `QPalette::Highlight`
      strip along the selected North tab's top edge (the bottom edge for
      South tabs), with no pen, rounded `Frame_FrameRadius` = 5 on the
      selected tab's corners — `TabBar_ActiveEffectSize` = 3
      ([breezemetrics.h:137](https://github.com/KDE/breeze/blob/f0b1d7534aa2356d7336241d0c7051522e8a6b68/kstyle/breezemetrics.h#L137)),
      painted after the tab's frame in `Helper::renderTabBarTab`
      ([breezehelper.cpp:1471-1487](https://github.com/KDE/breeze/blob/f0b1d7534aa2356d7336241d0c7051522e8a6b68/kstyle/breezehelper.cpp#L1471-L1487));
      recorded in `docs/platform-facts.md:1354` (§2.11). The other three
      platforms are still to be researched before the field is added.
      Closed 2026-10-22 (G3 T11): met by e610750b (2026-09-30), which added
      the three `tab.active_indicator_*` fields, their §2.11 facts rows for
      all five platforms and their receivers.

### windows-11: what WinUI 3 draws, or what Win32 reports

- [x] [v0.7.0] M2b Step 7b (`docs/todo_code-review-findings.md`, M2b) has
      windows-11 state what WinUI 3 draws. Where a Windows cell of
      `docs/platform-facts.md` names a Win32 or `UISettings` API whose value
      differs (the base font size, the window background, text, the button's
      fill and text, the input's text, the tooltip), the cell now gives the
      WinUI brush beside the API, and the preset states the brush. On a live
      system the Windows reader reads the Win32 and `UISettings` values and
      merges them over the preset (`native-theme/src/pipeline.rs:42-43`),
      so a live Windows theme mixes the two. For M3 (the model) and M4 (the
      reader): decide which one the Windows platform theme means, and make
      the reader and the preset agree. Two preset values still follow Win32
      or the window rather than WinUI: `input.background_color` `#ffffff`
      (`COLOR_WINDOW`; WinUI's `TextControlBackground` is
      `ControlFillColorDefault`, `#B3FFFFFF`, TextBox_themeresources.xaml:130)
      and `tab.active_background` `#f3f3f3` / `#202020` (WinUI's
      `TabViewItemHeaderBackgroundSelected` is
      `SolidBackgroundFillColorTertiary`, `#F9F9F9` / `#282828`,
      TabView_themeresources.xaml:7, :85; Common_themeresources_any.xaml:274,
      :70). `button.checked_background` states the accent, `#0078d4`, for
      `AccentFillColorDefault` (`docs/platform-facts.md:1194`), but that brush
      is `SystemAccentColorDark1` light and `SystemAccentColorLight2` dark
      (Common_themeresources_any.xaml:329, :125), `#0067c0` / `#4cc2ff` for
      the default accent on Windows 11 25H2
      (`docs/evidence/os-probe/2026-10-11-run-38129819806/os-probe-windows-11-arm/probe.toml:755`, `:758`).
      *M2b fix round 2 (2026-10-11):* `input.background_color` now states
      `TextControlBackground` = `ControlFillColorDefault` as the resource
      gives it, `#ffffffb3` / `#ffffff0f` (TextBox_themeresources.xaml:130,
      :23), and `docs/platform-facts.md:1203` gives the brush beside
      `COLOR_WINDOW`; the old dark `#2d2d2d` had no source.
      `tab.active_background` and `button.checked_background` are still open.
      *M2 final review (2026-10-11, I1), for M4:* the mix shows in dark mode.
      `apply_sys_colors` (`native-theme/src/windows.rs:268-281`) writes the
      `GetSysColor` values over whichever variant `build_theme` fills
      (`:449-452`), the dark one included: the button's rest fill and text
      become `COLOR_BTNFACE` and `COLOR_BTNTEXT`, `#f0f0f0` and `#000000` on
      the probe's runner
      (`docs/evidence/os-probe/2026-10-11-run-38129819806/os-probe-windows-11-arm/probe.toml:398`,
      `:413`). That runner was in light mode (`AppsUseLightTheme = 1`,
      `:768`); the review reads these colours as not following dark mode,
      which no dark-mode probe has checked yet. Since M2b the dark preset's
      `button.hover_background` is WinUI's opaque, flattened `#323232`
      (`windows-11.toml` `[dark.button] hover_background`), where it was a near-invisible translucent
      layer, so hovering such a light button turns it dark grey. The code
      predates M2; M4 decides with the rest of this entry whether the reader
      writes Win32 colours into the dark variant at all.
      I1 fixed by 8c133614 (M4 T22, 2026-10-13): the reader writes no
      `GetSysColor` colour outside high contrast, in either variant, nor the
      DWM colorization, `UISettings`' foreground and background, the accent
      focus ring and selection or `SM_CXFOCUSBORDER`; outside high contrast
      it writes light or dark, the accent colours, the text scale, the
      non-client fonts and the accessibility flags, and the preset states
      the rest. Under high contrast it maps WinUI 3's HighContrast
      dictionaries (8463f45) to the system colours, cited per field in
      `apply_sys_colors` (`native-theme/src/windows.rs`). Still open here:
      the preset's `tab.active_background` and `button.checked_background`;
      the reader's `button.primary_background` and `checked_background`
      from AccentDark1 / AccentLight1 outside high contrast, against
      `AccentFillColorDefault` = `SystemAccentColorDark1` /
      `SystemAccentColorLight2` (M4-38's related note).
      M4 Step 8 (2026-10-13): the reader's accent fills are
      `AccentFillColorDefault` since 8ccdbed0 (`SystemAccentColorDark1` /
      `Light2` of the user's accent; under high contrast `COLOR_HIGHLIGHT`), so
      the "AccentDark1 / AccentLight1" half above is fixed. The preset states
      `button.checked_background` as `AccentFillColorDefault`, `#0067c0` /
      `#4cc2ff` (9284f52b); its `primary_background` stays on the accent until
      M5 (ee75ad7e; the entry *For M5: iced's primary hover from
      `primary_background`*, now in `docs/archive/todo_closed.md`). Still open: `tab.active_background`, `#f3f3f3` /
      `#202020` (`native-theme/src/presets/windows-11.toml` `[light.tab] active_background`,
      `[dark.tab] active_background`).
      M5 T9: the preset's `primary_background` is `AccentFillColorDefault`
      since cc9e933e.
      Closed 2026-10-22 (G3 T15): the last open item is met by the commit
      `feat(windows-11): the selected tab curves out by 4 at its feet and is
      filled SolidBackgroundFillColorTertiary, …` (G3 T15): the preset's
      `tab.active_background` is `TabViewItemHeaderBackgroundSelected` =
      `SolidBackgroundFillColorTertiary`, `#f9f9f9` / `#282828`
      (TabView_themeresources.xaml:7, :85; Common_themeresources_any.xaml:274,
      :70 at microsoft-ui-xaml 8463f45), and `docs/platform-facts.md:1347`'s
      Windows cell gives the brush in place of "← `defaults.background_color`".

### material-3: the screenshot names and the display name

- [x] [v0.7.0] At the next `scripts/generate_assets_release.sh` run, the six README
      links to `linux-material-{light,dark}.png` (the gpui, iced and egui
      READMEs) become `linux-material-3-*`, since the screenshot scripts name
      their output after the preset key, and the old PNGs are removed with
      `git rm`. The display name "Material 3" is set in
      the preset's line of the `bundled_presets!` table
      (`native-theme/src/presets.rs`) when M2d rewrites the preset, with
      "Material 3 Expressive" for the second Material preset; the menus say
      "Material" until then. Nothing is renamed before
      (`docs/archive/todo_v0.7.0_code-review-plan.md`, M2d Step 15).
      *Closed 2026-10-27 by `b933efe0` (the v0.7.0 release asset run):* the six
      README links name `linux-material-3-{light,dark}.png` and the old PNGs are
      removed. The display-name half waits for M2d, as written; it is the open
      `[v0.7.x]` entry *material-3: the display names "Material 3" and "Material 3
      Expressive"* in `docs/todo.md`, *Core API*.

### macos-monterey and macos-tahoe: the screenshot names and the display name

- [x] [v0.7.0] At the next `scripts/generate_assets_release.sh` run (M2a
      Step 12): the captures are named after the preset key, so the six
      README links to `macos-macos-sonoma-{light,dark}.png`
      (`connectors/native-theme-egui/README.md`, `native-theme-iced/README.md`,
      `native-theme-gpui/README.md`) become `macos-macos-monterey-*`, and the
      old PNGs are removed with `git rm`; `macos-monterey`'s display name and
      TOML `name` become "macOS Monterey" (its line of
      the `bundled_presets!` table in `native-theme/src/presets.rs`,
      `macos-monterey.toml`'s `name`; "macOS Sonoma" until that run, ruled 2026-10-11). The run also
      captures `macos-tahoe` (`.github/workflows/screenshots.yml`), and the
      three connector READMEs show `macos-macos-tahoe-{light,dark}.png` beside
      the Monterey pair (ruled 2026-10-11, Q5); no README links them before
      the files exist. The header comment of
      `scripts/generate_screenshots_gpui.sh` ("macOS Sonoma and Windows 11 are
      captured by CI") then names both macOS presets (`_egui.sh` has no such
      line).
  *The header-comment half done by M8 T12 (2026-10-17, 7e450822):* the
      sentence went (Step 6 ruling, M8-40), so the run leaves that header as
      it is.
      *Closed 2026-10-27:* `macos-monterey`'s display name and TOML `name` are
      "macOS Monterey" (`bd903293`); the release asset run (`b933efe0`) captured
      `macos-macos-monterey-*` and `macos-macos-tahoe-*` on the `macos-26` runner
      (macOS 26.6.2), the three galleries link both pairs and say so, and the
      `macos-macos-sonoma-*` PNGs are removed.

### kde-breeze: the Qt Widgets menu fill

- [x] [v0.7.x] From M4 T36 and the kde-breeze validator after it (2026-10-13):
      Breeze's Qt Widgets menu is filled with `frameBackgroundColor()`,
      mix(Window, Base, 0.3) (breezestyle.cpp `drawPanelMenuPrimitive`;
      breezehelper.cpp:200-203, as the T36 implementer read them), while
      `docs/platform-facts.md:1253` gives KDE's `menu.background_color` as
      `[Colors:Window] BackgroundNormal`, which qqc2-desktop-style's `Menu.qml`
      uses (`Kirigami.Theme.backgroundColor`). The row depends on which toolkit
      it describes. Cite both at v6.7.5 / v6.31.0 in the facts cell, decide
      which one kde-breeze states, and correct the preset or the cell.
  *Closed 2026-11-14 in 0d8fe8d5:* the facts cell gives Breeze's Qt Widgets panel,
  `mix(Window, Base, 0.3)`, #f4f5f5 / #1c1f22, measured
  (`docs/evidence/breeze-offscreen/2026-11-13/`); kde-breeze keeps the window colour,
  because the field's other readers (egui's `window_fill`, iced_aw's menu bar) would
  move away from Breeze (issue #4, `docs/issues/0004_kde-hand-overrides-rationale.md`
  §5.5). The rest, with qqc2-desktop-style's `Menu` fill, which 0.7.1 did not re-read,
  continues in *KDE: what a Qt application under Breeze shows that native-theme does not
  (issue #4)*, "KDE values that wait for a connector design", (3).

### Linux font DPI: the `xrandr` fallback has no facts row

- [x] [v0.7.x] From the kde-breeze validator after M4 T34 (D3, deferred to Step
      8): the font-DPI chain ends with the physical DPI `xrandr` reports
      (`detect_physical_dpi`, `native-theme/src/detect.rs:473-485`, the last
      step of `detect_system_font_dpi`, `:636`), and no
      `docs/platform-facts.md` row says that any desktop uses it for fonts.
      Find a source (Plasma, gnome-settings-daemon) and add the row, or drop
      the step so the chain ends at 96.
  *Closed 2026-11-14 in 06c1716a:* the step is gone with the whole chain. On Plasma the
  toolkits already scale by the display (the compositor's scale on Wayland, `Xft.dpi` ÷
  96 on X11), so a font DPI that carried it counted it twice, and `xrandr`'s physical
  DPI added the monitor's density on X11 and logical pixels under Xwayland; since 0.7.1
  the font DPI is 96 on every Linux desktop (issue #4,
  `docs/issues/0004_kde-hand-overrides-rationale.md` §4.1).

### Closed items from Values the v0.7.1 gap map found against their sources

- [x] [error 0.8.3] (backlog 2254) **KDE.** (1) `menu.hover_background` and `.hover_text_color`: the facts
      give `[Colors:Selection]`, Breeze draws `focusColor` at `Blend_Value` with an outline
      and keeps the text `WindowText` (`kstyle/breezestyle.cpp:6024-6047`, `:6159-6160`);
      the solid selection colour is the pressed item. (2) `window.title_bar_background`
      and the inactive colours: the reader reads `[WM]`, KWin uses `[Colors:Header]` and
      `[Colors:Header][Inactive]` when the scheme has them (KWin 625e3132
      `src/decorations/decorationpalette.cpp:126-160`). (3)
      `defaults.selection_inactive_background`: the facts say unchanged on focus loss,
      KColorScheme tints the window colour with the selection colour for the Inactive
      group (`src/kcolorscheme.cpp:303-321`, `:386-389`). (4) `list.header_background`:
      the reader reads `[Colors:Header]`, Breeze fills the header section with
      `QPalette::Button` (`breezestyle.cpp:6832-6845`). (5)
      `combo_box.border.shadow_enabled`: a non-editable combo box is a button frame with
      the button's shadow (`breezestyle.cpp:7856-7871`, `breezehelper.cpp:729-732`). (6)
      `list.hover_background`: Breeze draws `Highlight` at `Blend_Value`
      (`breezestyle.cpp:4875-4880`), not a `DecorationHover` blend. (7)
      `defaults.disabled_text_color`: the reader reads `[Colors:View] ForegroundInactive`
      (`native-theme/src/kde/colors.rs:493` at caeddd6b), KDE derives it through
      `[ColorEffects:Disabled]` (`kcolorscheme.cpp:21-56`). (8) `input.caret_color`: Qt
      may draw the line edit's caret in the text colour, not `DecorationFocus`; to measure.
      kde-breeze states no `input.caret_color`, so the preset's caret is
      `defaults.text_color`, the text colour, while the reader writes `DecorationFocus`
      (`native-theme/src/kde/colors.rs`, the Input block); the rule in
      `docs/inheritance-rules.toml` names `DecorationFocus` since 0.7.2. Measure, then
      state one of the two in the preset.
      (9) `defaults.focus_ring_*`: Breeze's focus frame is a filled ring between two
      rounded rectangles, `Highlight` at `Blend_Value` 0.3 (`breezestyle.cpp:6770-6786`,
      `kstyle/breezemetrics.h:176`), not a 1.001 px stroke; its width is to read there.
      *Issue #4 (0.7.1, 2026-11-14, abb3b761):* (1), (4) and (6) are fixed in the facts,
      kde-breeze and the reader: the menu's hover is `focusColor` at alpha 0.3,
      #3daee94d, under `[Colors:Window] ForegroundNormal`
      (`docs/platform-facts.md:1269-1270`), the list header the Button set
      (`:1428-1429`), the list's hover `Highlight` at alpha 0.3, #3daee94d (`:1435`),
      each measured (`docs/evidence/breeze-offscreen/2026-11-13/`). (3) and (9) have
      their facts corrected (`:1061`, `:1108-1110`) and continue in *KDE: what a Qt
      application under Breeze shows that native-theme does not (issue #4)*, "The
      selection of a view without the focus" and "KDE values that wait for a connector
      design". (2), (5), (7) and (8) stay open here.
      *Issue #4 (0.7.2, 2026-11-18, b1fc42ba):* (9) is fixed: kde-breeze and the reader
      state Breeze's band, and the iced and egui connectors and the gpui connector's
      own controls draw it only after a key press.
  *Closed 2026-12-24, all of it fixed for KDE:* (1), (4), (6) and (9) as above. (3) went on in "The
      selection of a view without the focus", closed in this file under its own heading. (2) the reader takes the
      title bars from `[Colors:Header]` and `[Colors:Header][Inactive]` where the scheme has a Header group,
      `[WM]` only where it has none, and kde-breeze states Breeze's Header colours (kde.md R1, D33 to D35;
      180baafd2, a764459b1; test `the_title_bars_are_the_header_set_s_where_there_is_one`). (5) a non-editable
      combo box's field takes the push button's 1 px shadow ring (kde.md D31, kde-more.md K7; 180baafd2; test
      `k215_paths_are_the_recorded_ones`). (7) the disabled text is the Disabled group's `[Colors:Window]
      ForegroundNormal`, through `[ColorEffects:Disabled]`, #a0a1a3 / #686a6c (kde.md D36, R3; 8b4b4ef52; test
      `the_disabled_text_is_the_disabled_window_text`). (8) measured: a line edit draws its caret in the View
      set's text, not in `DecorationFocus`; kde-breeze states the View set's text and the reader writes no caret
      colour (kde.md D32, R4; 8b4b4ef52; test `the_caret_is_the_view_text`). `docs/platform-facts.md` §2.2's
      title-bar cells, §2.4's `caret_color` cell and `docs/inheritance-rules.toml`'s caret rule say so (core
      round 49).

- [x] [v0.7.x] **KDE's dialog icon.** `kde-breeze.toml` `[light.dialog] icon_size_px` and
      `[dark.dialog] icon_size_px` are 32 and `platform-facts.md` §2.22 says "(none) —
      per-dialog", but on Plasma Breeze's base class is KStyle, whose
      `PM_MessageBoxIconSize` is `KIconLoader::SizeHuge`, 64 (KDE/frameworkintegration
      v6.31.0 `src/kstyle/kstyle.cpp:449-451`; gap map K1.224†).
  *Closed 2026-11-14 in abb3b761:* `docs/platform-facts.md:1568` gives 64,
  `PM_MessageBoxIconSize` from KStyle, measured 64 under Breeze 6.8.2
  (`docs/evidence/breeze-offscreen/2026-11-13/`), and kde-breeze states 64 in both modes
  (issue #4, `docs/issues/0004_kde-hand-overrides-rationale.md` §4.5). No connector
  reads the field yet; a helper for it is in *KDE: what a Qt application under Breeze
  shows that native-theme does not (issue #4)*, "Font sizes and the KDE button and
  dialog sizes".

### Selection: the text colour macOS pairs with the unemphasised selection

- [x] [1.0] `defaults.selection_inactive_background` is the selection fill of a
      window that has lost focus. Only macOS's preset and reader state it
      (since 0.7.1 the KDE cell gives a value too, which kde-breeze does not state)
      (`docs/platform-facts.md:1061`, `unemphasizedSelectedContentBackgroundColor`;
      the reader, `native-theme/src/macos.rs:107`), and `ResolvedTheme` has no
      text colour to pair with it: a toolkit that swapped the fill in on focus
      loss would paint the active `selection_text_color` on it. The egui
      connector grades the leaf UNMAPPABLE `source-side gap` for that reason
      (`docs/archive/todo_v0.6.0_egui-connector-spec.md` §14). Research which text
      colour AppKit draws on the unemphasised selection — `docs/platform-facts.md`
      first, then Apple's documentation, with citations; it is unresearched,
      and no `NSColor` name is assumed here — and add it as a leaf beside
      `selection_inactive_background` (property registry, inheritance rules,
      platform-facts, presets, the macOS reader). Then the egui connector's
      install plugin swaps both, fill and text, while the window is unfocused
      (`ctx.input(|i| i.focused)`).
      A question, not a claim: the macOS reader also writes the unemphasised
      colour into `input.selection_background` (`native-theme/src/macos.rs:490`,
      `:502`), where platform-facts gives an input's selection as
      `← defaults.text_selection_background` (`docs/platform-facts.md:1210`),
      `selectedTextBackgroundColor` on macOS (`:1062`). Neither the reader's
      comments nor the commit that added the assignment (`d87483c8`) say why a text
      field's selection takes the unfocused colour. Is it intended? Fix the
      reader or record the reason.
      Answered (M4 Step 6, 2026-10-12): c1704d2f stopped the reader writing
      `input.selection_background`, and
      `read_macos_leaves_the_text_field_selection_to_inheritance`
      (`native-theme/src/macos.rs:1017`) pins it, so the field inherits
      `defaults.text_selection_background`, as `docs/platform-facts.md:1210`
      gives it. The research task above (the text colour on the unemphasised
      selection) stays open.
      *Issue #4 (2026-11-13):* KDE has the same gap: its unfocused selection is #c2e0f5
      / #1b4155 under the window text (`docs/platform-facts.md:1061`). Adding the text
      colour for both platforms is *KDE: what a Qt application under Breeze shows that
      native-theme does not (issue #4)*, "The selection of a view without the focus";
      this entry keeps the macOS research.
      *Issue #4, open items step 7 (0.7.2, 2026-11-19, a8598668):* the label of an unemphasized
      selected row does not adapt and draws in `labelColor`, #000000d8 / #ffffffd8,
      measured on macOS 15 and 26 (os-probe runs 42215651196 and 41195846264, carried
      into `docs/evidence/os-probe/` by 0.7.2); the macOS presets and reader state it as
      `defaults.selection_inactive_text_color`. The suggestion above that egui's plugin
      swap the pair on focus loss is not done: no toolkit's widget tells the state, and
      D9 of `docs/issues/0004_kde-open-items-rationale.md` offers the pair through
      accessors.

### Closed items from KDE: what a Qt application under Breeze shows that native-theme does not (issue #4)

- [x] [v0.7.x] **The selection of a view without the focus, KDE and macOS, and its
      missing text colour.** Breeze's schemes set
      `[ColorEffects:Inactive] ChangeSelectionColor`, so a selected row in an unfocused
      view is `KColorUtils::tint(Window, Selection, 0.4)`, #c2e0f5 / #1b4155, lettered
      in the window text, #232629 / #fcfcfc (measured; `docs/platform-facts.md:1061`;
      `kcolorscheme.cpp:304-321`, `:374-377`). The model has
      `defaults.selection_inactive_background` and no text colour for it, and no
      connector draws it (gpui and egui have an accessor only, iced records no
      receiver), so stating it alone would change nothing on screen and would give an
      application that pairs it with `selection_text_color` white text on a pale fill,
      as macos-monterey already does (`macos-monterey.toml`
      `[light.defaults] selection_inactive_background, selection_text_color`: #dcdcdc
      with #ffffff). Add the text colour (registry, inheritance rules, facts, presets,
      the KDE and macOS readers), then state the pair for KDE and draw it in the
      connectors. macOS's text colour is researched in *Selection: the text colour macOS
      pairs with the unemphasised selection*. The KDE derivation exists on `v0.8.0-rc1`,
      written in a clean room and checked against KDE's code
      (`native-theme/src/platform/kde_selection_inactive.rs`, `kcu_tint.rs`, with tables
      from `tools/kde-vectors`), to be carried over. Continues item (3) of *Values the
      v0.7.1 gap map found against their sources*, "**KDE.**".
      Done in 0.7.2 (`a8598668`): `defaults.selection_inactive_text_color`; kde-breeze
      (`kde-breeze.toml` `[light.defaults] selection_inactive_background`,
      `[light.defaults] selection_inactive_text_color`, and dark), the KDE reader through
      the carried `kcu_tint`, the macOS presets (`labelColor`) and reader; the connectors'
      accessors and the showcases' lists, which swap where the theme gives an inactive fill
      of its own.
- [x] [v0.7.x] **KDE values that wait for a connector design.** Each facts row below is
      corrected in 0.7.1; kde-breeze and the reader keep their present values, which
      disagree with it, until the readers named can take the platform's value without
      another surface losing. (1) **The focus ring**: done in 0.7.2 (below).
      (2) **The default button**: done in 0.7.2 (below).
      (3) **The menu panel's colour** and (4) **the table's grid**: done in 0.7.1
      (below).
      (5) **The menu item's radius, padding and icon gap**: done in 0.7.2 (below).
      *Issue #4, open items step 1 (0.7.1, 2026-11-17, cdd2f191):* (3) and (4) done
      (`docs/issues/0004_kde-open-items-rationale.md` D2, D3). kde-breeze
      (`kde-breeze.toml` `[light.menu] background_color`, `[dark.menu] background_color`,
      `[light.list] grid_color`, `[dark.list] grid_color`) and the KDE reader state
      Breeze's menu panel, `mix(Window, Base, 0.3)`, and Qt's grid, `MidShade` of the
      window at `[KDE] contrast`, through the carried `kde_shade`
      (`native-theme/src/kde/shade.rs`, with its table). gpui's `chart_grid` takes
      `separator.line_color`; the iced connector's menu bar lies on the window and
      its menus and drop-downs take the popover's frame on the menu's fill; egui
      fills every popup with the menu's colour.
      *Issue #4, open items step 2 (0.7.2, 2026-11-18, b1fc42ba):*
      (1) done (`docs/issues/0004_kde-open-items-rationale.md` D4). kde-breeze and the
      KDE reader state Breeze's band, the selection colour at alpha 0.3, 2 px from 1 px
      inside the control to 1 px outside (`kde-breeze.toml`
      `[light.defaults] focus_ring_color`, `[dark.defaults] focus_ring_color`), and
      `defaults.focus_ring_keyboard_only` says KDE shows it for keyboard focus only:
      the iced and egui connectors and the gpui connector's own controls draw it after
      a key, and the gpui connector draws gpui-component's band only for a focus
      that followed a key.
      *Issue #4, open items step 6 (0.7.2, 2026-11-19, 836619cd):* (2) done
      (`docs/issues/0004_kde-open-items-rationale.md` D8):
      `button.default_button_background`, `_text_color`, `_border_color`, stated by
      kde-breeze (`kde-breeze.toml` `[light.button] default_button_background`,
      `[dark.button] default_button_background`) and the KDE reader; iced
      `styles::button_default`, egui `default_button`, gpui `variants::default_button`.
      *Issue #4's leftovers (0.7.2, 2026-11-20, 38ba86af):* (5) done
      (`docs/issues/0004_kde-leftovers-rationale.md` E4), and with it the entry. kde-breeze
      and the KDE reader state Breeze's item in a menu with icons and no checkable items,
      KDE's default: `menu.border.padding_left` 14 and `padding_right` 27, the arrow
      column kept on the right, and `menu.icon_text_gap` 4 (`kde-breeze.toml`
      `[light.menu.border] padding_left_px, padding_right_px`,
      `[light.menu] icon_text_gap_px`, and dark); the panel's inset,
      `menu.panel_padding_horizontal` and `panel_padding_vertical`, 3; the least row
      height, `menu.min_row_height`, 29. kde-breeze states the highlight's radius 4.5
      since 96ef2531 (`[light.menu.border] corner_radius_px`), and the field keeps its
      two readers, the item's radius (egui, the showcases, iced's `path_border`) and the
      iced drop-down's panel, 4.5 on KDE. The deviations, not carried: a menu without
      icons is drawn 2 px left of Breeze's; in a menu with check items the icon is at 14
      where Breeze draws it at 33, after the check column; in a menu with icons an item
      without one starts its text at the left padding, where Breeze starts it with the
      others' text; a menu whose widest row has no shortcut is 9 or 11 px wider than
      Breeze's (the model's row is the label + 61 and + 41, Breeze's + 52 and + 30); and
      egui pads both sides by the left padding, so its row's right inset is 14.

- [x] [error 0.8.3] (backlog 2095) **Qt Quick's menu fill, for the facts.** `docs/platform-facts.md`
      §2.6's KDE `background_color` cell states a Qt Widgets menu's panel, `mix(Window, Base, 0.3)`, which kde-breeze and
      the KDE reader follow since 0.7.1, and marks Qt Quick's as not read. Read and
      cite qqc2-desktop-style's `Menu` fill, which M4 T36 read as
      `Kirigami.Theme.backgroundColor` (from *kde-breeze: the Qt Widgets menu fill*,
      closed into item (3) of "KDE values that wait for a connector design"), and
      state it in the row.
  *Closed 2026-12-23, fixed (dd974bbc2):* `docs/platform-facts.md` §2.6's KDE `background_color` cell states
      Qt Quick's menu, read in qqc2-desktop-style's `Menu.qml` at v6.31.0: it fills `Kirigami.Theme.backgroundColor`,
      the Window set's #eff0f1 / #202326, with radius 5, a 1 px line and a shadow y 2, size 8, black 0.3, in place
      of "not read" (kde.md §6's finding)
- [x] [error 0.8.3] (backlog 2174) **The check box's 4, drawn inside its cell.** Breeze's check box is
      `CheckBox_Radius = Frame_FrameRadius - 1`, 4, on a box drawn 2 inside the 20
      cell (Breeze v6.7.5, `kstyle/breezemetrics.h:87-90`,
      `kstyle/breezehelper.cpp:844-863`;
      `docs/archive/todo_v0.8.0_model-completeness-gap-map-kde.md`, K1.53), where kde-breeze
      inherits `defaults.border.corner_radius`, 5, for the whole cell
      (`docs/platform-facts.md` §2.5, the `border.corner_radius` row). The model has
      no field for a box inset inside its cell. egui 0.37's cap, 6 on a 20 box, draws
      either value as stated (`docs/archive/todo_v0.7.2_egui-0.37-rationale.md`, §1.5 C and
      E7); see also *Checkbox: the check box's own corner radius*.
  *Closed 2026-12-24, fixed (180baafd2, d8cc3ba96):* kde-breeze's check box is the 16 px box Breeze draws 2
      inside its 20 px cell (`CHECKBOX_INDICATOR_SIZE`, the cell's 2 in `CHECKBOX_PADDING`; kde.md U35, kde-more.md
      K183), its corners 4.5005, `CheckBox_Radius` 4 at the 1.001 pen's centre line plus half the pen
      (`CHECKBOX_RADIUS`; kde.md D27, probe FP) (tests `a_check_box_and_a_radio_button_are_qt_s_height`,
      `k215_paths_are_the_recorded_ones`). `docs/platform-facts.md` §2.5's KDE `indicator_width` (16),
      `label_gap` (6) and `border.corner_radius` (4.5) cells give them since core round 48 (kde.md §6, U35, U36,
      D27).
- [x] [error 0.8.3] (backlog 1999) **What Breeze draws that the model has no field for.** Left after
      issue #4's leftovers (`docs/issues/0004_kde-leftovers-rationale.md` §3), each
      without a field. (S1–S4) The scroll bar: its 1 px line along its inner edge,
      `Text` at alpha frameContrast (`breezestyle.cpp:8220-8227`), #d3d4d4 / #424445 in
      a list (measured); the handle's outline, its colour at alpha frameContrast
      (`breezehelper.cpp:1283`); the handle of the view that has the focus,
      `focusColor()` (`breezehelper.cpp:298-299`), #b1d9ef / #2a546b (measured); the
      handle while the pointer is on the bar but off it, `WindowText` at 0.25 over the
      window, #bcbebf / #57595b (computed). gpui cannot draw any of the four without an
      upstream change, so they are one unit, the scroll bar's lines and states, for the
      release that sends the scroll-bar request upstream. (L2) A hovered row in a view
      without the focus: two fields, fill and outline, for a state the showcases do not
      track (they switch the selection on the window's activity, not the view's focus).
      In an active window whose line edit has the focus, Breeze draws the view's rows
      without `State_Active`, from the Inactive group (`breezestyle.cpp:4832-4837`): the
      hovered row #ecf5fb / #16232b, the outline's pixel #cce5f7 / #1a3a4b (measured
      2026-11-20, `docs/evidence/breeze-offscreen/2026-11-20/views_light.txt`,
      `views_dark.txt`). (L3) A selected and hovered row, `Highlight.lighter(110)`,
      #44bfff (`breezestyle.cpp:4876`; measured): `QColor::lighter` is Qt's (LGPL), and
      the plain rule (the HSV value times 1.1, clamped) gives #43beff, so it waits for a
      clean-room description of `lighter` and its test vectors. (L4) A list row's own
      box: its margins, its padding beyond them, the highlight's 4.5 radius;
      kde-breeze's `list.border.padding` holds Breeze's highlight margins, not a padding,
      so it needs a field for the inset and a re-reading of every platform's
      `docs/platform-facts.md` §2.15 padding cells under the new meaning. The parked
      0.8.0 work traces some of these
      (`docs/archive/todo_v0.8.0_model-completeness-spec-trace-kde.md` on `v0.8.0-rc1`: K1.92
      the focused handle, K1.172 the selected and hovered row).
      *0.7.2 (2026-11-18):* the check box's, the radio's and the combo box's hover
      outlines are `checkbox.hover_border_color` and `combo_box.hover_border_color` (D6
      of `docs/issues/0004_kde-open-items-rationale.md`); kde-breeze's two stand-in fills
      are gone. Under the pointer Breeze strokes the indicator's outline in the focus
      colour on a radio button and on a checked control as on an unchecked check box, on
      the rectangle the frame is drawn on (`Helper::renderCheckBox`,
      `Helper::renderRadioButton`, `kstyle/breezehelper.cpp:895-907`, `:1041-1054` at
      `f0b1d753`, read 2026-11-15).
      *0.7.2 (2026-11-18):* a toolbar button's hover outline, pressed and checked fills are
      `toolbar.button_*` (D7 of `docs/issues/0004_kde-open-items-rationale.md`). gpui
      draws no hover outline over a checked toolbar button: gpui-component's hover style
      returns early on a selected button (gpui-component 0.10.0 `button/button.rs:754-760`).
      *Issue #4, open items step 6 (0.7.2, 2026-11-19, 836619cd):* Breeze tints a dialog's
      default button only in an active window (breezehelper.cpp:700-702 at breeze
      f0b1d75, `isActiveWindow && defaultButton`; the parked facts'
      `docs/facts/kde/button.toml:1342` on `v0.8.0-rc1` at `78ee0efd`); the model's
      `button.default_button_*` fields hold the active look, and the connectors draw it
      whatever the window's state.
      *Issue #4, open items step 7 (0.7.2, 2026-11-19, a8598668):* the header section's hovered
      and pressed fills are `list.header_hover_background` and `header_active_background`
      (`kde-breeze.toml` `[light.list] header_hover_background`,
      `[dark.list] header_hover_background`), drawn by the showcases' tables; the parked
      trace's K1.177.
      *Issue #4's leftovers, U1 (0.7.2, 2026-11-20, 96ef2531):* a hovered menu item's
      outline is `menu.hover_border_color`, a menu-bar title's fills and text are
      `menu.bar_hover_background`, `bar_open_background` and `bar_hover_text_color` (the
      bar itself takes `toolbar.background_color`), and a hovered list row's outline is
      `list.hover_border_color` (`docs/issues/0004_kde-leftovers-rationale.md` E1, E3,
      E5; `kde-breeze.toml` `[light.menu] hover_border_color`,
      `[light.list] hover_border_color`, and dark).
      *Issue #4's leftovers, U2 and U3 (0.7.2, 2026-11-20, 38ba86af):* the pressed menu
      item is `menu.active_background` and `active_text_color`; the 4 px gap round the
      highlight is `menu.panel_padding_horizontal` and `panel_padding_vertical`, 3 inside
      the panel's 1 px outline; the menu row's least height is `menu.min_row_height`, 29;
      a header section's separators are `list.header_separator_color`; the slider
      handle's hover is its outline, `slider.thumb_border_color`,
      `thumb_hover_border_color`, `thumb_focus_border_color` and
      `thumb_border_line_width`, and kde-breeze's hover fill is gone; a checked flat
      button's pen is `toolbar.button_checked_border_color` (E2, E4, E7, E8, E9). The gap
      of E6 is closed: the KDE reader writes `list.hover_text_color` from the View set's
      `ForegroundNormal`, and `button.border.color` as Breeze's button frame (`kde-breeze.toml`
      `[light.slider] thumb_border_color, thumb_hover_border_color`,
      `[light.toolbar] button_checked_border_color`, and dark).
      *Issue #4's leftovers, E10 (0.7.2, 2026-11-20, 625011c0):* an open combo box's frame
      is `combo_box.open_background` and `open_border_color`, #c3e5f6 / #2f5368 under
      #3daee9 (`kde-breeze.toml` `[light.combo_box] open_background, open_border_color`,
      and dark).
  *Closed 2026-12-24, fixed (core round 59; tests `the_handle_of_the_focused_view_and_of_a_view_without_the_focus`,
      `the_handle_with_the_pointer_on_the_bar_but_off_the_handle`, `the_focused_handle_is_derived_to_breeze_s_measured_pixels`,
      `a_focused_view_s_hovered_row_is_qt_s_raster_pixel`, `the_value_findings_hold`):* the model and kde-breeze
      hold every part (`presets/kde.rs`'s module doc, "Issue #4's states"): S1, the line along the bar's inner edge,
      and S2, the handle's outline (`scrollbar.track`'s and `scrollbar.thumb`'s strokes, K222 disabled); S3 and S4,
      the handle of the focused view and with the pointer on the bar (`UNFOCUSED_VIEW`, `HOVER_WITHIN`, K199's
      fades); L2, a hovered row in a view without the focus; L3, a selected row under the pointer through the
      clean-room `qt_lighter` (K307); L4, a row's own box, its margins, padding and the highlight's corners. The
      connectors draw them: gpui `widgets::ScrollBar` (the track's line per side, a view without the focus), egui
      `native_scroll`, iced `widgets::scroll` (the line on the groove's inner edge, `view`).
      *gpui round 26 (2026-12-24):* gpui's `widgets::ScrollBar` draws the bar's line and the focused view's
      handle (tests `the_tracks_line_is_on_the_inner_edge`, `the_handle_of_a_focused_view_is_its_own`,
      `the_handles_line_pixels_are_breezes`, `widgets/tests/scroll_bars.rs`), and an unfocused view's rows take
      `UNFOCUSED_VIEW`. Left: (L3) the selected and hovered row's `lighter(110)` and (L4) a list row's own box,
      not checked in this round, and the other connectors.
- [x] [error 0.8.3] (backlog 2102) **KDE: a menu's frame is Qt Quick's, its fill Qt Widgets'.**
      `docs/platform-facts.md` §2.6's KDE `background_color` cell records a Qt
      Widgets menu's panel outlined 1 px in
      `frameOutlineColor()`, #c6c8c9 / #4c4e51 (measured), and §2.6's
      `border.*` rows send the menu's frame to the popover ("popup border
      from §2.16"), whose KDE cell is qqc2-desktop-style's Popup, which kde-breeze
      states as #c2c5c9 / #474c51 (`kde-breeze.toml` `[light.popover.border] color`,
      `[dark.popover.border] color`). Since 0.7.1 kde-breeze's menu fill follows Qt
      Widgets, `mix(Window, Base, 0.3)`, and its frame Qt Quick: up to five levels
      apart in a 1 px line. The model's `menu.border.color`, which no preset states
      and which resolves to no line, could carry the Qt Widgets outline; the readers
      that frame a menu from `popover.border` would then read it: the iced
      connector's `styles::aw::menu` and `styles::menu`, and the three showcases'
      window menus (iced `menu_bar_style`, gpui `MenuLook`, egui `menu_modifier`).
      The other way, not taken in step 1: the resolver giving `menu.border` the
      popover's border where a theme states none, so the readers keep reading
      `menu.border` and a theme that states one keeps it; it would make the
      menu's border a border of its own kind, which the model does not give it
      today (`native-theme/src/model/widgets/mod.rs`, `MenuTheme`). Not part of
      `docs/issues/0004_kde-open-items-rationale.md`'s step 1.
  *Closed 2026-12-24, fixed (core round 59; test `the_value_findings_hold`, kde.md D30 at
      `menu.panel(NONE).stroke`):* kde-breeze states the menu's own 1 px line, `frameOutlineColor()`, #c6c8c9 /
      #4c4e51 (`presets/kde.rs` `menu`, kde.md D30, D1, U27), its fill, corners, padding and shadow, so a menu is
      Qt Widgets' in both; the connectors frame a menu from `menu.panel(NONE)` where it states a stroke, else from
      the popover's: gpui `widgets::Menu` and the showcase's `MenuLook` (`FrameFrom::Menu`), egui `menu_frame`
      (`mapping/build.rs`), iced's showcase menu bar (`menu.panel(NONE).stroke where stated, else
      popover.panel.stroke`).
      *2026-12-24 (egui round AF, the stale audit):* the premise no longer holds: kde-breeze's `menu()` states
      the panel's own 1 px line in the separator colour (kde.md D30, Qt Widgets' outline), and egui maps
      `menu.panel(NONE).stroke` onto the menu's `window_stroke` (mapping.md). Left: whether gpui's and iced's
      menus read that line or still the popover's border; no egui test checks the drawn menu outline.
      *gpui round 26 (2026-12-24):* gpui's part is built: `widgets::Menu` draws its panel's line from
      `menu.panel` (test `the_panel_draws_menu_panel_over_popover_panel`, `widgets/tests/menu.rs`, fdbf71f72).
      Left: the iced and egui readers named above, and gpui-component's own `PopupMenu` (backlog 3008).

### Model: the menu bar has no fill of its own

- [x] [1.0] From the M8 T16 review (2026-10-17, finding 10): Breeze fills a
      `QMainWindow`'s tools area, its menu bar and its top toolbars, as one
      area in the Header set's Window colour (`breezestyle.cpp:1341-1347`;
      `breezetoolsareamanager.cpp:118-136`, Breeze f0b1d753), which
      kde-breeze states as `toolbar.background_color` (#dee0e2 / #292c30,
      `docs/platform-facts.md` §2.13). The model has no menu-bar fill, so the
      three showcases draw the menu bar in the window's #eff0f1 / #202326
      above the Header-filled toolbar: a two-tone tools area Breeze does not
      draw. A `menu_bar` fill leaf (registry, inheritance, the three
      connectors' menu bars), or the showcases' chrome taking the toolbar's
      fill for the menu-bar row, would close it.
      *Issue #4 (0.7.1):* Breeze fills a hovered or open menu bar title with the opaque
      hover or focus colour under `HighlightedText` (`breezestyle.cpp:5841-5948`); the
      connectors drew it from `menu.hover_background` until 0.7.1, which now holds the
      item's 30 % tint, so a title's fill joins *KDE: what a Qt application under Breeze
      shows that native-theme does not (issue #4)*, "What Breeze draws that the model
      has no field for".
      *Issue #4 (0.7.1, 2026-11-17, cdd2f191):* the iced connector's `styles::aw::menu` fills the
      bar from `window.background_color` too
      (`docs/issues/0004_kde-open-items-rationale.md` D3), so a field of the bar's
      own would have that reader as well.
      *Issue #4's leftovers (0.7.2, 2026-11-20, 96ef2531):* closed
      (`docs/issues/0004_kde-leftovers-rationale.md` E3). The bar has no field of its
      own: it takes `toolbar.background_color`, the fill of the one tools area Breeze
      paints (`kde-breeze.toml` `[light.toolbar] background_color`,
      `[dark.toolbar] background_color`), which every other bundled preset resolves to
      `defaults.background_color`, as the window's colour; the three showcases' bars and
      iced's `styles::aw::menu` take it. A title's fills, text and padding are
      `menu.bar_hover_background`, `bar_open_background`, `bar_hover_text_color`,
      `bar_padding_horizontal` and `bar_padding_vertical`, which kde-breeze and the KDE
      reader state.

### platform-facts: no shadow rows for the toolbar and the list

- [x] [v0.7.x] From the kde-breeze validator after M4 T36 (2026-10-13):
      `docs/platform-facts.md` has no `shadow_enabled` row for the toolbar and
      the list, so a preset's value for them cites nothing. Add the rows,
      sourced per platform, then state the presets' values with citations.
      M8 T15 (2026-10-17): the rows are in (§2.13 and §2.15
      `border.shadow_enabled`, with `border.color`, `border.corner_radius` and
      `border.line_width`); the presets' half is in *Presets: values the M8
      T15 platform-facts rows disagree with*.
      *Closed 2026-11-20 (0.7.2's documentation audit); its half was done in `bfd41933`
      (M8 T15, 2026-10-17):* the rows are in, and the presets' half is the open entry
      *Presets: values the M8 T15 platform-facts rows disagree with*, so nothing was left here.

### CI: the macOS and Windows legs and the strict-panic steps have not run

- [x] [v0.7.x] M4 added CI test legs for `macos,watch,system-icons` and
      `windows,watch,system-icons` (9ed71649) and strict-panic steps for both
      targets (c373fdb0, `.github/workflows/ci.yml`, *Strict panic lints
      (native-theme, macOS and Windows targets)*, `:82-89`). CI runs on a push to
      `main`, a tag or a pull request (`ci.yml:3-7`), not on a branch push, so
      none of them has run, nor the macOS and Windows runtime tests the M4
      fixes wrote (the watcher, reader and icon tests of T2, T3, T5, T7, T19–T24
      and T26, known-unrun). Run them at the next pull request or push to
      `main`, and fix what fails.
      M8 T21 (2026-10-17): since M8 T11 (60dcffbb) ci.yml has no tag trigger
      of its own (its `on:` block, `ci.yml:6-10`): a `v*` tag runs it inside
      publish.yml, whose `ci-full` job calls it (`workflow_call`) on the
      tag's commit before the upload; a branch push still runs nothing.
      *Closed 2026-11-20 (0.7.2's documentation audit):* every leg and step named above
      passed in CI run 44763409888, on pull request #11 at `4d229998`; the eight macOS and
      Windows test legs had passed at the v0.7.0 and v0.7.1 tags as well, inside
      publish.yml (runs 40580852144 and 44166840093).

### Dependencies: native-theme-gpui holds GPUI Fast below 0.1.16

- [x] [v0.7.x] From 0.7.1's close-out (L3, 2026-11-17): gpui-fast 0.1.16
      added `impl<T: Element> IntoElement for T` (`src/element.rs:146`, the
      same in 0.1.17), which conflicts with gpui-base 0.9.1's own
      `IntoElement` impls (`src/a11y_disabled.rs:63` and the others): E0119,
      and gpui-base 0.9.1 does not compile on GPUI Fast 0.1.16 or later. Its
      requirement, `gpui-fast = "0.1.14"`, lets a fresh resolution take them,
      so the connector's `gpui-fast` feature now turns on a direct
      `gpui-fast = ">=0.1.14, <0.1.16"` (`connectors/native-theme-gpui/Cargo.toml`,
      the dependency's comment). gpui-base 0.10.0 puts those impls under
      `#[cfg(not(feature = "gpui-fast"))]` (`src/a11y_disabled.rs:63-64`) and
      requires gpui-fast 0.1.16. Remove the bound, its comment and
      `dep:gpui-fast` from the feature with the move to GPUI Kit 0.10.0.
      *Done in 0.7.2 (G-A, 2026-11-18):* the bound, its comment and its `dep:` entry
      are gone; the connector requires GPUI Kit 0.10.0, the lock holds gpui-fast 0.1.16.
      *Closed 2026-11-18 in `dca7f3bb`; moved here on 2026-11-20 (0.7.2's documentation audit).*

---

### `ResolvedLayoutTheme`: a public type nothing produces

- [ ] [1.0] For the API review before 1.0 (M3 T9 ruling, 2026-10-12):
      `theme::ResolvedLayoutTheme` is generated by the `ThemeWidget` derive for
      `LayoutTheme` and is public, but no function returns it: `Resolved` has no
      layout, `SystemTheme.layout` is the unresolved `LayoutTheme`, and since
      M3-03 (`828d2d2a`) the layout's range check is the hand-written
      `check_layout` (`native-theme/src/resolve/validate_helpers.rs`), so the
      `check = "non_negative"` attributes on `LayoutTheme` feed generated code
      nothing calls. Decide one of: stop generating the type (hide it: an API
      break), or carry a resolved layout in `Resolved`/`SystemTheme` and let the
      generated check replace `check_layout`. Kept unchanged in M3 because no
      break was approved for it.
  *Closed 2026-11-28 in d159b9f94:* 0.8.0 removed the 0.7.2 model with `LayoutTheme`, `ResolvedLayoutTheme` and `check_layout`; a resolved theme carries its layout (`ResolvedTheme::layout`, `LayoutMetrics`).

### System icons: `SystemTheme::icon` at a size

- [ ] [1.0] From M6-13 (M6 T4): `icons::load_custom_icon(provider, set, color, size)`
      hands `size` to each system set's loader (`FreedesktopLoader::size`,
      `SfSymbolsLoader::size`, `SegoeFluentLoader::size`), but
      `SystemTheme::icon(id, mode, color)` has no size and passes `None`
      (`native-theme/src/lib.rs`, `icons::load_icon_in`), so a system icon
      loaded from the theme comes at the loaders' defaults: a freedesktop
      icon looked up at 24 pixels (a PNG-only one from the theme's directory
      nearest 24), an SF Symbol at 24 points, a Segoe glyph at 32 pixels. M6's
      ruling kept its shape for 0.7.0; a size parameter (or a sized variant)
      is a signature change the maintainer decides with the icon API's
      other 1.0 questions.
  *Closed 2026-11-28 in 0062c74df:* 0.8.0 removed `SystemTheme`; an icon by its role in the theme's set is `icons::load_custom_icon_in(provider, set, icon_theme, color, size)`, which takes the size, with the set and icon theme of the resolved theme (`icons.set`, `icons.theme`).

### GPUI Kit 0.11.0 (released 2026-11-23)

- [x] [v0.7.x] The gpui connector is built and verified against GPUI Kit
      0.10.0 (`docs/COMPATIBILITY.toml`, 2026-11-29). 0.11.0 came out while
      0.8.0 was being built. Supporting it means its new widgets and drawn
      parts themed by the connector and shown in the showcase, not a green
      build alone, so it is a release of its own after 0.8.0, as GPUI Kit
      0.9.x was 0.7.1's. It moves gpui-pre past 0.3.12 too.
  *Closed 2026-12-01 in 83681e20f:* 0.8.1 takes GPUI Kit 0.12.0 (released 2026-11-30) directly, with gpui-pre 0.3.15 and gpui-fast 0.1.20; 0.11.0 got no release of its own.

### Radio: Material's radio is not the checkbox's shape

- [x] [1.0] (backlog 255) Decision for the maintainer (found 2026-09-28, while adding
      `checkbox.radio_dot_diameter`). Material 3's radio differs from its
      checkbox in size and in shape, which the model's shared `CheckboxTheme`
      cannot state: `md.comp.radio-button.icon-size` is 20px
      ([material-web v2.5.0 `_md-comp-radio-button.scss:34`](https://github.com/material-components/material-web/blob/v2.5.0/tokens/versions/v0_192/_md-comp-radio-button.scss#L34))
      while `md.comp.checkbox.container-size` is 18px (`_md-comp-checkbox.scss:32`),
      and the `material-3` preset's one `indicator_width_px = 18.0` makes the
      radio 18; and a checked Material radio is an unfilled ring and a dot,
      both `md.sys.color.primary` (`radio/internal/_radio.scss:126-127`), not
      a filled accent disc with an on-accent dot. Neither token set has a dot
      size: material-web's SVG draws a 10px dot (`radio.ts:108-119`,
      `r="5"` in a 20px viewBox) and Compose `RadioButtonDotSize = 12.dp`
      drawn at radius 6 − 1 (`RadioButton.kt:320-323`), both implementation
      constants. `docs/platform-facts.md` has no Material column, and
      `native-theme/src/presets/documented_sizes.rs:12-15` keeps the
      `material-3` preset from stating a size no platform-facts row documents,
      so the preset states no `radio_dot_diameter` and each toolkit draws its
      own dot. Carrying Material's radio would need a radio indicator width
      and radio-specific colours (or a ring-style flag) in the model.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Material's radio has its own
      size (20), ring and 10 px dot: the model has a `RadioWidget` of its own. `native-theme/src/widgets.rs`
      `RadioWidget`, filled by `presets/material.rs`; drawn at its own size by gpui `widgets/checkbox.rs`
      (`Radio`), iced `radio`, egui-widgets `radio_button.rs`; material.md 34 FIXED ALREADY

### Model: the accent a control is filled with

- [x] [1.0] (backlog 593) D8 of `docs/issues/0004_kde-open-items-rationale.md` found no field that
      is, on every platform, the colour a control is filled with when it is accented:
      `defaults.accent_color` is the raw accent on Windows, where controls take another
      shade (windows-11 #0078d4 against #0067c0 / #4cc2ff for the primary button and the
      checked check box), and the check box's checked fill is a tint on KDE (#c2e4f6).
      gpui-component reads its `primary` token as that colour in thirteen widget files,
      and the connector fills it from `button.primary_background`. A field for it would
      let `primary` follow it rather than the primary button.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The field exists:
      `colors.accent.fill` is the control's accent fill (Windows #0067c0 / #4cc2ff), and the primary button
      takes it. `roles.rs` `AccentColors`; `presets/windows.rs` `accent_fill`; `presets/kde.rs` `button()`
      (primary is `roles.accent.fill`); gpui `mapping.rs` `primary`

### Closed items from The tab gap, the check mark's line, the expander's structure, the text area (2026-09-28)

- [x] [error 0.8.3] (backlog 829) **Card as a group box** (CORE-PLAN3b item 6): KDE's `QGroupBox` pads 8,
      macOS's `NSBox` 5 — awaits the maintainer's ruling on whether a group box
      is the model's card.
  *Closed 2026-12-24, settled by logic and fixed for KDE (`GroupBoxWidget` and kde-breeze's values, 72e9a8795):*
      a group box is not the model's card. On KDE the two share their corners (5), their line's width (1) and their
      padding (7 inside the line), and differ in the rest: a `QGroupBox` is the menu's fill #f4f5f5 / #1c1f22 in a
      1 px `frameOutlineColor` line #c6c8c9 / #4c4e51 with no shadow (kde-more.md K112, K113), where Kirigami's
      `Card` is the View set's #ffffff / #141618 in a line #ced1d4 with Kirigami's shadow layers (§2.26); and a
      group box has a title, centred above its content, whose alignment and padding (`title_align`,
      `title_padding`) a card has no use for. A card variant would carry those title fields and a second fill,
      line and shadow under one widget for one platform's sake, so the model holds a group box of its own beside
      the card (`GroupBoxWidget`: its frame part, `title_align`, `title_padding`; KDE spec §2.7), and kde-breeze
      states each from its own source (correction of core round 50: the close's first reasoning said the two
      differ in every drawn value and that one widget could state only one of them; neither holds, the review of
      round 49, S1): the
      content 8 from the outer edge, 7 inside the 1 px line (K114; the entry's 8 is the outer edge's), the title 5
      below the line and 1 from its sides, the content 10 below the title (test
      `kde_s_group_box_is_qt_widgets_frame_with_a_centred_title`). What is left, the other platforms' group box,
      stands in docs/todo.md as `[error 0.8.4] (backlog 829)` and `[error 0.8.5] (backlog 829)`.

- [x] [1.0] (backlog 824) **iced Basic tabs under adwaita.** The iced_aw tab bar clips "Three"
      ("Thr") at `tab.min_width` 64 (seen before this round in the r9 captures).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The tab is now as wide as its
      widest label needs, so "Three" is not cut. `showcase-iced.rs` `aw_tab_width`, `basic_tabs_width`. Read
      in the code, no picture taken
- [x] [1.0] (backlog 826) **egui Inputs page.** `pages/inputs.rs` computes `input_frame` /
      `text_area_frame` before entering the `Role::Input` scope, so the frame
      reads the outer `Ui`'s widget visuals.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The frames are computed inside
      the input scope now. `pages/inputs.rs`: every `field_frame` and `text_area_frame` call stands in a
      `Role::Input` scope's closure
- [x] [error 0.8.3] (backlog 815) **KDE expander header.** `KCollapsibleGroupBox` puts its 10px arrow in the
      middle of a 20px indicator box at the widget's edge and sizes the header
      as `CT_CheckBox` (text + 2 × 2, at least 20); kde-breeze states
      `expander.header_height_px = 40` and no header padding, while
      platform-facts §2.27 says the KDE height is content-sized. Neither was
      changed in this round.
  *Closed 2026-12-24, fixed (180baafd2, 5e4bd742d):* kde-breeze's expander header is the title's line with
      `CheckBox_FocusMarginWidth` 2 above and below, at least `CheckBox_Size` 20 (`EXPANDER_HEADER_MIN_HEIGHT`,
      `EXPANDER_HEADER_PADDING_VERTICAL`; kde.md D24, U86), 22 at the default font as kde-more.md K201 measured (tests
      `an_expander_header_is_22_high_at_the_default_font`, `an_expander_header_follows_the_ui_font`).

### Validation: a bad `defaults.border` value is reported once per widget

- [x] [v0.7.x] (backlog 1079) From M3 T9's review (M3 Step 8 minors, deferred by M4's plan
      ruling): a non-finite or negative `defaults.border` value is reported
      under `defaults.border` (`native-theme/src/resolve/validate_helpers.rs:787-800`)
      and again for every Full-border widget that inherits it
      (`check_widget_border`, `:517`), each under the widget's own key. Error
      noise, not a wrong result. A fix needs stated-versus-inherited knowledge
      the validator does not have (which widget values came from
      `defaults.border`): report an inherited value once, at its source.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The validator of the 0.7 TOML
      presets is gone. The validator went with the 0.7 model: `native-theme/src/resolve/` does not exist

### kde-breeze: the header's "Verified on" date

- [x] [v0.7.x] (backlog 1208) From the kde-breeze validator after M4 T36 (2026-10-13):
      `native-theme/src/presets/kde-breeze.toml:8` at 2ca74471 says the cited values were
      verified on 2026-10-11 (M2e), but T34 and T36 changed and cited values on
      2026-10-13 (fd4abc64, a7da50c7, 74fc414d). Note the 2026-10-13 values in
      the header.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The TOML file with that header
      is gone, and the Rust builder carries no such date. no `presets/*.toml` in the tree; no "verified on" in
      `presets/*.rs`

### Closed items from Checkbox: a checked checkbox's hover appearance

- [x] [measure 0.8.3] (backlog 55) Research a checked checkbox's hover appearance on each platform in
      `docs/platform-facts.md` **first**, cited to authoritative sources, then
      add a `checkbox` checked-hover `soft_option` to the theme model.
      `CheckboxTheme` (`native-theme/src/model/widgets/mod.rs:178-249`) has one
      `hover_background` (`:230-232`), with no checked counterpart. All 16
      presets that state colours state it, in both modes (the four `*-live`
      presets, removed since in M1-T4-01, carried geometry only), yet §2.5
      of platform-facts has no hover row at all, so none of those 32 values
      is sourced there, and
      only `windows-11` says what its value is: "Fluent checkbox hover fill"
      (`native-theme/src/presets/windows-11.toml` `[light.checkbox] hover_background`), without saying for
      which box state. Native toolkits do style the checked box under the
      pointer as a state of its own: WinUI3
      gives `CheckBoxCheckBackgroundFillCheckedPointerOver` =
      `AccentFillColorSecondaryBrush` against `AccentFillColorDefaultBrush` at
      rest, in both the `Default` (dark) and `Light` dictionaries
      ([CheckBox_themeresources.xaml:57-58](https://github.com/microsoft/microsoft-ui-xaml/blob/2b8c7757ef2dd57234d5d7c3016d136c59a24bad/controls/dev/CommonStyles/CheckBox_themeresources.xaml#L57-L58),
      [:233-234](https://github.com/microsoft/microsoft-ui-xaml/blob/2b8c7757ef2dd57234d5d7c3016d136c59a24bad/controls/dev/CommonStyles/CheckBox_themeresources.xaml#L233-L234)),
      and libadwaita lays a `color-mix(in srgb, currentColor 10%, transparent)`
      image over a `:checked` check on `:hover`
      ([_checks.scss:52-58](https://gitlab.gnome.org/GNOME/libadwaita/-/blob/1.10.0/src/stylesheet/widgets/_checks.scss#L52-58)).
      KDE Breeze (its source at tree `be6e137e`, which is an l10n commit, so
      the tree is cited, not a change) marks hover on the checked and the
      unchecked box alike, and not with a fill: `Style::drawIndicatorCheckBoxPrimitive` passes
      `mouseOver` to `Helper::renderCheckBox`, which then draws a rounded
      outline in `focusColor(palette)` (a neutral-highlight colour where the
      widget asks for one) with no brush, whatever the check state
      ([breezestyle.cpp:4900-4938](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezestyle.cpp#L4900-4938),
      [breezehelper.cpp:897-908](https://invent.kde.org/plasma/breeze/-/blob/be6e137e169e246e67e9a9958d5a4f97bfa69e2e/kstyle/breezehelper.cpp#L897-908)),
      so what Breeze needs is a hover *border* colour, which `CheckboxTheme`
      has no field for either. Still to research: which Breeze release that
      code shipped in and what `focusColor` resolves to in the Breeze colour
      schemes, whether an AppKit checkbox has a hover state at all, the
      resolved colour of each Fluent brush in light and dark, whether
      `windows-11`'s stated `hover_background` is
      `CheckBoxCheckBackgroundFillUncheckedPointerOver`
      (`ControlAltFillColorTertiaryBrush`, `CheckBox_themeresources.xaml:54`,
      and `CheckBox_themeresources.xaml:230` in `Light`), and which state each of the other presets'
      stated values describes. Until the field exists the
      iced connector (`connectors/native-theme-iced/src/styles.rs:544-547`)
      and the egui connector (its rationale's Q-8, §8) show the plain checked box on
      hover, copying the base state (C16); the new field then becomes the
      value they show, with that copy as its `None` fallback.
      M8 T15 (2026-10-17): §2.5 has a `hover_background` row now, with each
      platform's checked and unchecked hover: WinUI 3
      `CheckBoxCheckBackgroundFillCheckedPointerOver` =
      `AccentFillColorSecondary` (the accent at 0.9) against
      `ControlAltFillColorTertiary` unchecked (CheckBox_themeresources.xaml:234,
      :230 at 8463f45); libadwaita a `currentColor` 10 % layer over a checked
      box and a 20 % ring on an unchecked one; Breeze no fill, a
      `DecorationFocus` ring either way; M3 a state layer around the box;
      macOS ❓. The model field is still the one.
      M8 T21 fix round 1 (2026-10-17): the question whether `windows-11`'s
      stated `hover_background` is `ControlAltFillColorTertiary` is also *M6
      close (2026-10-16): items carried to M7, M8, M9a and the presets*,
      "Presets (windows-11): the checkbox's hover fill", which *Presets:
      values the M8 T15 platform-facts rows disagree with* links, and *Hover
      fills: a layer or a replacement*'s fix round 1 line.
      *0.7.2 (2026-11-18):* KDE's hover outline is `checkbox.hover_border_color` since
      0.7.2; this entry stays for the checked box's hover fill of the other platforms.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 1):* K111
      (and K166): Breeze's hover draws one more 1 px line in DecorationFocus over the resting one and keeps the
      fill, for a checked box as for an unchecked one; `presets/kde.rs` `indicator` states the hover rule after the
      checked rule, and the three connectors test it (gpui
      `a_checked_box_under_the_pointer_changes_its_line_not_its_fill`, egui-widgets
      `a_hovered_checked_items_box_is_the_hovered_checked_indicator`, iced `checked_hover_takes_hover_check`). What
      is left, the other desktops' checked hover, stands in docs/todo.md as `[measure 0.8.4] (backlog 55)`.

### KDE fonts: Qt 6's `styleName`, field 16

- [x] [measure 0.8.3] (backlog 1090) Research (M4 T11 ruling, 2026-10-12): a Qt 6 font string can carry a
      `styleName` in field 16, which the KDE reader's parser ignores
      (`parse_qt_font_with_weight`, `native-theme/src/kde/fonts.rs:65`).
      Unverified: whether a set `styleName` overrides fields 4 and 5 (weight
      and style) in Qt's font matching; read `qfont.cpp` at a pinned Qt tag. If
      it does, a KDE font with a `styleName` renders another weight than the
      reader reports. No user report.
  *Closed 2026-12-23, fixed (the ruling on the class (d) items, reviews/design-d-items.md, item 2):* K99 to K101,
      and the probe's K480 in a `QLabel`: the style name wins the face, whatever weight and style the string's
      fields hold. 084705d74 makes the reader take the face the name names (`reader/kde.rs` `name_faces`,
      `with_named_face`; tests `a_style_name_names_the_face_s_weight`, `a_style_name_no_face_has_keeps_the_fields`,
      `the_style_name_is_matched_with_its_case`). What is left: where the string's weight field asks for 700 or more
      over a lighter named face, or its style field for italic over an upright one, Qt emboldens or slants that face
      artificially, which the reader drops without a word; the ruling gives core the report of it, with its limits
      row (class U), written with that build.

### Closed items from platform-facts: a misspelled word's mark

- [x] [measure 0.8.3] (backlog 2502) gpui-component 0.12.0 checks an `Input`'s spelling with a checker the
      application gives (gpui-base 0.12.0 `src/input/base/spelling.rs:72-85`) and
      marks a misspelled word as it marks an error diagnostic: a wavy underline 1px
      thick, both literals (gpui-base 0.12.0 `src/input/base/element.rs:39-57`,
      `diagnostic_highlight_style`, called for the misspellings at `:3362-3369`), in
      the editor's error colour, which gpui-component takes from the highlight scheme's
      `status.error` (`src/input/input.rs:713-718`) and, where the scheme states none,
      from the theme's `red` (`src/highlighter/registry.rs:360-362`). So the gpui
      showcase's spell-checked Input draws the mark in the connector's danger colour
      (`info::inputs::with_spelling`, 55f67f2f7). The model states no look for a
      misspelled word, neither the underline's colour nor its wave nor its thickness,
      and `docs/platform-facts.md` has no row for it. Which mark each platform draws is
      a platform fact nobody has gathered: gather it, with its sources, then add a model
      field for it, which the connector maps where gpui-component can take it.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 3):* K95,
      K96: a wave in the font's underline thickness, Sonnet's #ff0000 in Qt Widgets; `colors.spelling_error` in
      `presets/kde.rs` (7a066f977), in which gpui's `widgets::TextField` draws the wave (`widgets/text_field.rs`).
      egui 0.38.1 and iced 0.14 have no spell checker: a capability those connectors do not offer. What is left, the
      other desktops' mark, stands in docs/todo.md as `[measure 0.8.4] (backlog 2502)`.

### Closed items from Model: a tooltip that moves between neighbours (2026-12-09)

- [x] [measure 0.8.3] (backlog 2540) gpui-base 0.13.0 adds `TooltipDefaults::with_move_transition`
      (`src/tooltip.rs`), for a tooltip that moves between neighbouring controls. The
      model states no rule for such a move, and no platform fact was read for it; the
      gpui connector installs the tooltip's show delay and leaves this setting to the
      application. Gather what each platform does, then decide whether the model
      states it; once it does, `with_move_transition` is the gpui connector's route.
      Found in the GPUI Kit 0.13.0 move (0.8.2).
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 4):* K97:
      Breeze's tooltip jumps to the neighbour; `tooltip.glides` `Some(false)` in `presets/kde.rs` (7a066f977), which
      the gpui connector hands to gpui-base's `TooltipDefaults::with_move_transition` (`lib.rs`); egui's and iced's
      tooltips jump by themselves. What is left, the other desktops' move, stands in docs/todo.md as `[measure
      0.8.4] (backlog 2540)`.

### Tab: the border is the selected tab's, and KDE's live tab colours

- [x] [error 0.8.3] (backlog 149) `kde-breeze` now states `tab.border.color`, `line_width_px`,
      `corner_radius_px` and `shadow_enabled` (`docs/platform-facts.md:1354-1357`,
      §2.11). Breeze strokes only the selected tab; an unselected tab has no
      pen and rounds 5 on the row's outer ends only (breezehelper.cpp:1488-1507,
      breezestyle.cpp:7248-7253), and Windows' cell (`:1341`) is also
      selected-only. `TabTheme::border` (`native-theme/src/model/widgets/mod.rs`)
      does not say which tab its colour, width and radius belong to: document
      that it is the selected tab's, and check that each connector strokes the
      active tab only. `tab.hover_background` (`#3daee933`) replaces the
      unselected tab's fill rather than tinting it (breezehelper.cpp:1497-1502),
      so it is painted over what lies under the tab, the window.
      gpui-component 0.6.6 paints an idle tab `transparent` in every variant
      (`tab/tab.rs:132, 143, 150, 155, 160`) and nothing reads `tokens.tab`, so
      the gpui connector cannot show `tab.background_color`; its contrast
      contract records `kde-breeze/dark` as an exception for the `tab label`
      pair (`IDLE_TAB_SURFACE`, `connectors/native-theme-gpui/src/contract.rs`).
      On the live path the KDE reader (`native-theme/src/kde/colors.rs`) sets no
      `tab` colour, so the full preset's stock-Breeze values
      (`Window.darker(120)`, `mix(Window, WindowText, 0.2)`) stand for any colour
      scheme; computing them from the user's scheme needs `QColor::darker`
      ([qcolor.cpp:2993-3004](https://github.com/qt/qtbase/blob/ef55f427f2c8b410d34f8a7681020a3000cf6866/src/gui/painting/qcolor.cpp#L2993-L3004))
      and `KColorUtils::mix`
      ([kcolorutils.cpp:144-165](https://invent.kde.org/frameworks/kguiaddons/-/blob/7c766f6f99238c13acb8c50d8391600e964f3b8a/src/colors/kcolorutils.cpp#L144-L165))
      ported to the reader, with `[KDE] frameContrast` read from kdeglobals
      (default 0.2, [kcolorscheme.cpp:529-538](https://invent.kde.org/frameworks/kcolorscheme/-/blob/27066d471c93629efee8459d9f69490caa92b7c4/src/kcolorscheme.cpp#L529-L538)).
  *Closed 2026-12-24, fixed (8b4b4ef52):* kde-breeze's tab fills, outline and selected text follow the user's
      scheme (kde.md R6, the part backlog.md's row left): `presets/kde.rs` `derive_s_3_2` gives `tab_background`
      `Window.darker(120)`, `tab_selected_background` the window, `tab_text` WindowText and `tab_frame`
      `mix(Window, WindowText, frameContrast)` from the system's colours (tests
      `a_scheme_unlike_breeze_moves_every_derived_colour`, `derivations_on_breeze_s_own_settings`). The rest was done
      before (backlog.md, the sorting of 2026-12-13): the border is stated per state, and gpui's own `TabBar` draws
      the idle tab's fill.

### Closed items from Presets: colours with no reproducible source

- [x] [error 0.8.3] (backlog 624) These preset colours are reproduced by no platform computation, and
      stay until a source is found (found 2026-09-28, while checking the
      border opacity):
      kde-breeze `defaults.border.color = "#bcc0bf"` (light) is not
      `mix(Window, WindowText, frameContrast 0.2)` = `#c6c8c9`, the colour
      Breeze draws its frames and separators in (`docs/platform-facts.md`
      §2.11 `border.color`); dark `#4d545b` is not `#4c4e51`. The same
      `#bcc0bf` / `#4d545b` are kde-breeze's `slider.disabled_fill_color`,
      `splitter.hover_color`, `switch.unchecked_background` and (at alpha
      `80`) `switch.disabled_unchecked_background`, and the switch's and
      slider's other disabled colours (`#dee0e2`, `#3daee980`, `#fcfcfc80`;
      dark `#2d3035`) are not KColorScheme's Disabled palette either
      (§2.1.6 `disabled_opacity` gives the palette; Breeze has no
      QtWidgets switch). adwaita `defaults.border.color` `#d5d5d5` / `#4a4a4e`
      is not `currentColor` at `--border-opacity` 15 % over the window,
      `#dcdcde` / `#434347` (window text `RGB(0 0 6 / 80%)` over `#fafafb`,
      white over `#222226`). windows-11 dark `defaults.border.color` and
      `disabled_text_color` `#454545` match no WinUI brush
      (`ControlStrokeColorDefault` dark is `#12FFFFFF`,
      `TextFillColorDisabled` dark `#5DFFFFFF`, Common_themeresources_any.xaml).
      Find each one's source, or replace it with the computed platform
      value, citing the computation.
      *M2b Step 7b (2026-10-11):* windows-11's `disabled_text_color` is now
      `TextFillColorDisabled` as the resource gives it (`#0000005c`, dark
      `#ffffff5d`); its dark `defaults.border.color` is still open.
      *M2b fix round 2 (2026-10-11):* windows-11's `defaults.border.color` is
      now `CardStrokeColorDefault` as the resource gives it, `#0000000f` light
      and `#00000019` dark (Common_themeresources_any.xaml:250, :46,
      microsoft-ui-xaml 8463f45; `docs/platform-facts.md:1055`), so its dark
      `#454545` is closed. `splitter.hover_color` keeps the old `#e5e5e5` /
      `#454545` with no source ❓: WinUI 3 has no draggable divider
      (`docs/platform-facts.md:1468`); it is for M3 with the other soft
      options that have no facts row.
      *M2e Step 7 (2026-10-11):* adwaita's `defaults.border.color` is now the
      computed `#dcdcde` / `#434347`, and its popover outline libadwaita
      1.10.0's `RGB(0 0 0 / 5%)`. Still without a source, each marked ❓ in
      `adwaita.toml`'s light defaults: `text_color` `#2e3436` (libadwaita
      1.10.0 `window_fg_color` is `RGB(0 0 6 / 80%)`, `#323237` over
      `#fafafb`, `_colors.scss:32-33`), `warning_text_color` `#2e3436`
      (`warning_fg_color` `RGB(0 0 0 / 80%)`, `#2e2102` over `#e5a50a`,
      `:19-20`), `muted_color` `#929292` (`.dimmed`, and the deprecated
      `.dim-label`, is the text at `--dim-opacity` 55 %, `#8c8c8f` over the
      window, `_labels.scss:14`,
      `_colors.scss:319`), `link_color` `#1b6acb` (`$link_color` is
      `--accent-color`, `oklab(from #3584e4 min(l, 0.5) a b)`, computed
      `#0461be`, `_colors.scss:146`, `:168-170`, `:265`), `focus_ring_color`
      `#3584e4` (`$focus_border_color`, that accent colour at 50 %, `:307`)
      and `shadow_color` `#00000018` (libadwaita has no one shadow colour;
      `shade_color` is `RGB(0 0 6 / 7%)`, `:79`). The GNOME colour cells of
      `docs/platform-facts.md` §2.1.3-§2.1.5 state no value: give them their
      libadwaita 1.10.0 values first, then the preset. adwaita's dark
      defaults are unchecked, and its explicit copies of the old line colour
      (`#d5d5d5` / `#4a4a4e`: separator, splitter, checkbox) stay until their
      rows are checked; so do kde-breeze light's widget-level `#fcfcfc`
      on-selection colours (`menu.hover_text_color`,
      `segmented_control.active_text_color`: `[Colors:Selection]
      ForegroundNormal` by platform-facts §2.6 and §2.25, `#ffffff` in
      Breeze 6.7).
      *M2e fix round 1 (2026-10-11):* kde-breeze's `separator.line_color`
      (`#c4c8c6` / `#3e4550`, no source) is no longer stated: the separator
      inherits `defaults.border.color` (`docs/platform-facts.md:1476`), so
      the unsourced `#bcc0bf` / `#4d545b` above is now its line colour too.
      kde-breeze light's `button.active_text_color`, the text on the accent
      fill, is `#ffffff` (`[Colors:Selection] ForegroundNormal`,
      BreezeLight.colors:95 at v6.7.5).
      *M2 close (2026-10-11):* ios-13's `slider.disabled_track_color`,
      `#c7c7cc` / `#38383a`, has no source and stands out more than the
      sourced enabled track, opaqueFill `#e4e4e5` / `#2b2b2e`
      (`native-theme/src/presets/ios-13.toml`, `[light.slider]` and
      `[dark.slider]`): darker than it in light, lighter in dark. For M3,
      with the other soft-option colours that have no source.
      *M4 T36 (2026-10-13):* kde-breeze's disabled switch thumb, the
      `#fcfcfc80` above, is the handle's Disabled shade since 74fc414d,
      Disabled `[Colors:Button] BackgroundNormal` (`#f0f0f0` / `#272a2e`,
      `docs/platform-facts.md:1523`). kde-breeze's `defaults.border.color` is
      still open, and two facts cells disagree on it:
      `docs/platform-facts.md:1055` gives KDE's `border.color` as "(preset) —
      derived from background", while `:1476` gives the separator, which
      inherits it, as Breeze's `separatorColor()`, mix(Window, WindowText,
      frameContrast). State the computed mix in the preset and the `:1051` cell
      together.
      *M8 T16 (2026-10-17):* kde-breeze's `switch.unchecked_background` is
      qqc2-desktop-style's off track, #e6e7e7 / #3e4144 (90672c08,
      `docs/platform-facts.md` §2.21). *Fix round 1:* adwaita's
      `focus_ring_color` is the computed `$focus_border_color`, #0461be80 /
      #81d0ff80, which §2.1.5 now gives (b70a5968, cff0bc68).
      M8 T21 fix round 1 (2026-10-17): kde-breeze's
      `slider.disabled_fill_color`, `splitter.hover_color` and the switch's
      disabled colours above are also items of *Presets: values the M8 T15
      platform-facts rows disagree with* (kde-breeze, §2.9, §2.17 and §2.21).
  *Closed 2026-12-24, fixed for KDE (180baafd2, 8b4b4ef52):* kde-breeze's `defaults.border.color` is
      `mix(Window, WindowText, frameContrast 0.2)`, #c6c8c9 / #4c4e51 (kde.md D1, measured), derived from the user's
      scheme by `presets/kde.rs` `derive_s_3_2`; a disabled slider draws one groove in the groove's Disabled colour,
      #d9dcdd / #2a2b2e, and no value part (D2, D3), its handle in the Disabled Button colour, #f0f0f0 / #272a2e (D4);
      the splitter's hover and pressed line is `separatorColor()` (D5, fixed before) (tests
      `a_disabled_slider_has_no_value_part`, `derivations_on_breeze_s_own_settings`,
      `a_scheme_unlike_breeze_moves_every_derived_colour` and the kde-breeze snapshots,
      `each_scheme_s_theme_is_its_snapshot`). The entry's other KDE colours went under their own rows (the switch's
      tracks, kde.md D6; the on-selection texts, D7). The §2.1.3 KDE `border.color` cell the entry asked for with
      the preset states the mix, #c6c8c9 / #4c4e51, since core round 48 (kde.md §6, D1). What is left, adwaita's,
      windows-11's and ios-13's colours, stands in docs/todo.md as `[error 0.8.4] (backlog 624)`.

### Closed items from Lists: the selection of a view without the keyboard focus, and Breeze's outline

- [x] [error 0.8.3] (backlog 755) Breeze outlines a selected row 1 px in the selection fill's own colour at
      full opacity (`breezestyle.cpp`:4880-4884, :4888-4893; `breezehelper.cpp`:1705-1709,
      :369-401, at f0b1d753); kde-breeze states no `list.highlight(SELECTED)` stroke, so
      egui keeps its own resting widget line on a selected row (parity exception
      `rest@kde-breeze/light:basic.table.row_2.text`). Stating the stroke would let egui
      draw Breeze's.
  *Closed 2026-12-24, fixed (180baafd2):* kde-breeze's `list.highlight` states a selected row's 1 px line in its
      own fill's colour, hovered or not, in a view with the focus or without (kde.md D38: breezestyle.cpp:4881-4883 at
      breeze v6.8.2; measured #3daee9) (tests `a_selected_row_has_no_hover_outline`,
      `a_hovered_row_without_the_focus_is_over_the_hovered_row_and_under_the_selection`,
      `a_selected_row_in_a_view_without_the_focus_takes_the_inactive_selection`). The parity exception
      `rest@kde-breeze/light:basic.table.row_2.text` and its `menu@` twin in `docs/showcase-exceptions.toml` still
      give "kde-breeze states no outline of a selected row" as their reason: they go with the egui showcase's next
      capture.

### KDE: the live reader's disabled text colour

- [x] [error 0.8.3] (backlog 764) `native-theme/src/kde/colors.rs` reads `defaults.disabled_text_color`
      from `[Colors:View] ForegroundInactive`; Breeze paints disabled text
      from the palette's Disabled group, which KColorScheme derives with the
      scheme's `[ColorEffects:Disabled]` (`docs/platform-facts.md` §2.1.3,
      §2.1.6: Breeze `#a0a1a3`, Breeze Dark `#686a6c`, which kde-breeze
      states). Port KColorScheme's `StateEffects` (`kcolorscheme.cpp:36-101`
      at 27066d47: Fade by `mix`, Darken in KColorUtils' HCY space) to the
      reader, check it against the computed values, and derive the widgets'
      disabled colours from it as the preset states them (Button, View and
      Window sets, `ForegroundLink`); until then the live reader's
      `defaults.disabled_text_color` is not Breeze's.
      M8 T16c (2026-10-17): the switch's disabled outlines join them,
      `switch.disabled_unchecked_track_border_color` (`handleBorderColor` in
      the Disabled Button set, #e2e2e2 / #34373b) and
      `disabled_checked_track_border_color` (Disabled Selection, #e3e5e7 /
      #1f2124; `docs/platform-facts.md` §2.21), which kde-breeze states and the
      reader leaves to the preset.
  *Closed 2026-12-24, fixed (8b4b4ef52):* the KDE reader's colours take KColorScheme's Disabled group through
      the scheme's `[ColorEffects:Disabled]` (kde.md R3, R5): `presets/kde.rs` `derive_disabled_group` gives
      `disabled_text` the Disabled WindowText, and the disabled button, view, check box, switch (its tracks, its
      track's and its handle's lines), toolbar button and the other disabled parts their Disabled sets' colours, in
      Qt's 16 bits where they are mixed further; a disabled link is Kirigami's `LinkButton`'s disabled text (kde.md
      D10) (tests `the_disabled_text_is_the_disabled_window_text`, `a_disabled_part_follows_the_scheme`,
      `the_disabled_colours_are_kept_in_qt_s_16_bits`, `a_scheme_unlike_breeze_moves_every_derived_colour`).

### Closed items from Progress bar: Breeze's groove, the radii, the shadow

- [x] [error 0.8.3] (backlog 835) Found with the progress-bar border (2026-09-28), not changed: Breeze
      fills the groove with the window text at 0.2 × 0.7 over the window
      (`renderProgressBarGroove`, breezehelper.cpp:1204-1219; `#d2d3d5`,
      dark `#3e4144`, computed with Qt 6.11.2 and KF6 KColorUtils) where the
      preset's track inherits `defaults.muted_color`, and rounds it
      `0.5 × ProgressBar_Thickness` = 3 where it inherits
      `defaults.border.corner_radius` 5; libadwaita's trough and fill are
      pills (`border-radius: 99px`, `_scale.scss:1-10`,
      `_progress-bar.scss`); WinUI's track is `ControlStrongStrokeColorDefault`,
      the track's radius 0.5 and the indicator's 1.5
      (ProgressBar_themeresources.xaml:7, :31-32 at 8463f451).
      No preset states `progress_bar.border.shadow_enabled`, so it inherits
      `defaults.border.shadow_enabled` (true) where `docs/platform-facts.md`
      §2.10 gives no shadow on any platform. Correct §2.10 and the presets
      from these sources.
      Windows part done in M2b Step 7 (eff33489): §2.10's track colour and radius
      cite WinUI and windows-11 states them; the shadow is still open.
      macOS part done in M2a Step 7b (be69481a): macos-monterey states no shadow
      for the progress bar (and for the text field, check box, drop-down,
      segmented control and expander), as `docs/platform-facts.md`'s macOS cells give.
  *Closed 2026-12-24, fixed for KDE (180baafd2, 8b4b4ef52):* kde-breeze's progress groove is WindowText at
      0.2 × 0.7 over the window, #d2d3d5 / #3e4144 (kde.md D17, measured), derived from the user's scheme
      (`derive_s_3_2`), and it and the fill are pills of the 6 px groove, `GROOVE_RADIUS` 3 (D18), with no shadow
      (tests `derivations_on_breeze_s_own_settings`, `the_groove_s_line_is_on_the_bar_s_own_side_for_each_orientation_and_direction`,
      `k215_paths_are_the_recorded_ones` and the kde-breeze snapshots, `each_scheme_s_theme_is_its_snapshot`).
      `docs/platform-facts.md` §2.10's KDE `track_color` (#d2d3d5 / #3e4144) and `border.corner_radius` (3) cells,
      which the entry asked to correct, give them since core round 48 (kde.md §6, D17, D18), and its `min_width`
      cell 6 (`PROGRESS_BAR_MIN_WIDTH`, kde.md U54) since core round 49 (the review of round 48). What is left,
      adwaita's, the macOS presets' and ios-13's progress bars, stands in docs/todo.md as
      `[error 0.8.4] (backlog 835)`.

### KDE reader: `switch.thumb_background` and `menu.icon_size` are not read

- [x] [error 0.8.3] (backlog 1194) From M4 T36 (2026-10-13): kde-breeze states the switch thumb as
      `[Colors:Button] BackgroundNormal` (a7da50c7; `docs/platform-facts.md:1523`)
      and the menu icon size as KIconLoader's Small, 16 (`:1268`), but the KDE
      reader writes neither: a custom colour scheme keeps Breeze's thumb, and
      an icon theme whose `SmallDefault` differs keeps 16 (the reader reads
      `SmallDefault` into `defaults.icon_sizes.small` only,
      `native-theme/src/kde/mod.rs:166`). Write both, citing the facts rows,
      and run the `preset-validator` over kde-breeze.
      M8 T16c (2026-10-17): the reader writes `switch.thumb_background`, the
      Button set's background (`SwitchIndicator.qml:29` at qqc2-desktop-style
      v6.31.0; §2.21). `menu.icon_size` is still not read.
  *Closed 2026-12-24, fixed (8b4b4ef52):* kde-breeze's menu icon is the icon theme's small size the reader
      reads, 16 where it states none (kde.md R8) (test `the_menu_icon_is_the_icon_theme_s_small_size`); the switch's
      thumb was read before (M8 T16c).

### KDE reader: the toolbar's Header fill and the window border size

- [x] [error 0.8.3] (backlog 1601) From M8 T16b (2026-10-17): Breeze fills a main window's tools
      area with the Header set only where the window decoration's border
      size is automatic, None or NoSides (kwinrc `[org.kde.kdecoration2]
      BorderSizeAuto` / `BorderSize`; breezehelper.cpp:1904-1941 at breeze
      f0b1d75; `docs/platform-facts.md` §2.13 `background_color`); otherwise
      the toolbar shows the window colour. The KDE reader
      (`native-theme/src/kde/colors.rs`, `populate_colors`) assumes Plasma's
      default, automatic, and gives `toolbar.background_color` the Header
      colour whatever the user set. Read kwinrc's border size, as Breeze
      does, and give the toolbar the window colour where it is another
      size.
  *Closed 2026-12-24, fixed (a764459b1, 8b4b4ef52):* the KDE reader reads kwinrc's `[org.kde.kdecoration2]`
      `BorderSizeAuto` and `BorderSize` (`reader/kde.rs` `decoration_border_size`), and kde-breeze gives the tool bar
      and the menu bar the window's fill where the automatic size is off and the size has sides
      (`presets/kde.rs` `tools_area_drawn`; kde.md R9) (tests `kwinrc_s_border_size_is_read`,
      `a_window_border_size_hides_the_tools_area`).

### Links: Kirigami darkens a pressed link

- [x] [error 0.8.3] (backlog 1945) From M4 T34 (2026-10-13): kde-breeze's link hover and pressed text
      inherit `link.font.color` (fd4abc64), as a Qt rich-text link keeps
      `palette(link)` in every state, but Kirigami's `LinkButton` darkens a
      pressed link, `Qt.darker(linkColor)` (kirigami v6.31.0
      `templates/LinkButton.qml:66`, `:87-93`). The model has no darkening rule,
      so a Kirigami application's pressed link is not modelled. Decide whether
      the model states it (a derived value with that rule) or leaves it to the
      toolkit.
      M8 T21 fix round 1 (2026-10-17): the pressed colour is also an item of
      *Presets: values the M8 T15 platform-facts rows disagree with*
      (kde-breeze, the inherited `link.active_text_color`; §2.28: `Qt.darker`,
      #14405c / #0e4d79).
  *Closed 2026-12-24, fixed (180baafd2, 8b4b4ef52):* kde-breeze's pressed link is Kirigami's `LinkButton`'s,
      `Qt.darker(link)`, #14405c / #0e4d79 (kde.md D11, the rationale's C2), derived from the user's link colour
      (`derive_s_3_2`, `LINK_PRESSED_DARKER`) (tests `a_link_s_hover_pressed_and_disabled_colours_win_over_visited`,
      `derivations_on_breeze_s_own_settings`).

### KDE: the switch's hover and disabled thumb outlines

- [x] [error 0.8.3] (backlog 1960) From M8 T16c (2026-10-17): `SwitchTheme`'s outline fields carry
      the states at least two platforms distinguish (rest and disabled, the
      track on and off; `docs/platform-facts.md` §2.21), and three values only
      qqc2-desktop-style distinguishes are not carried:
      - hover and keyboard focus: the off track's and the handle's outline
        turn `hoverColor`, `[Colors:Button] DecorationHover`, #3daee9 in
        both Breeze schemes (`SwitchIndicator.qml:30`, `:50`, `:78` at
        qqc2-desktop-style v6.31.0; `plasmadesktoptheme.cpp:311`; §2.21
        `hover_unchecked_track_border_color`, `hover_thumb_border_color`);
      - disabled: the handle's outline in the Disabled group, #e2e2e2 /
        #34373b (`plasmadesktoptheme.cpp:267-274`; §2.21
        `disabled_thumb_border_color`).
      The connectors draw the rest outline under the pointer and the enabled
      thumb outline on a disabled switch, so kde-breeze's hovered off switch
      keeps #cccfd2 / #4e5359 where Plasma draws #3daee9. Decide whether the
      model gains hover outline fields (and the KDE reader derives them from
      `DecorationHover`) and a disabled thumb outline.
  *Closed 2026-12-24, fixed (180baafd2, 8b4b4ef52, a764459b1):* kde-breeze's switch states its HOVER and
      FOCUS_VISIBLE
      rules: the off track's and the handle's line in the Button set's DecorationHover, #3daee9 (kde.md D39), derived
      from the user's scheme, whose `[Colors:Button] DecorationHover` the reader reads (a764459b1); and a disabled handle's line from the Disabled group, #e2e2e2 / #34373b (D40) (tests
      `the_switch_follows_the_button_set_s_hover_colour`,
      `asked_about_disabled_the_disabled_checked_indicators_state_their_frame`).

### GNOME: the reader's dark mode does not read `GTK_THEME`

- [x] [error 0.8.3] (backlog 1100) From M4 T15 (ruled 2026-10-12): `detect::system_is_dark` checks
      `GTK_THEME` first (`:dark` or `-dark`, `native-theme/src/detect.rs:560-563`),
      while the GNOME reader takes its mode from the portal's colour scheme,
      then gsettings' `color-scheme` (`color_scheme_is_dark`,
      `native-theme/src/gnome/mod.rs:497`). A `GTK_THEME=Adwaita:dark` session
      reads dark in `detect` and light in the reader. `GTK_THEME` is a
      developer override, not a GNOME setting. Decide whether the reader follows
      it, or `detect` stops reading it, so the two agree.
  *Closed 2026-12-24, fixed (e1833da87):* `detect` reads no `GTK_THEME`: `detect.rs` `linux_is_dark` gives the
      desktop's answer, as the GNOME reader and libadwaita's style manager do (the variable changes what GTK draws in a
      GTK program; `adw-style-manager.c` at libadwaita 1.10.0); `system_is_dark`'s doc says so (test
      `the_gtk_theme_variable_leaves_the_desktop_s_answer`).

### Theme watcher: the trailing debounce has no maximum wait

- [x] [error 0.8.3] (backlog 1145) From M4 T20's review (2026-10-13): the watchers fire once,
      `DEBOUNCE` (300 ms) after the last relevant event of a burst
      (`native-theme/src/watch/mod.rs:253-264`), with no maximum wait: relevant
      writes that keep arriving less than 300 ms apart never fire. Unrealistic
      for settings writes, so harmless today. Decide whether a burst fires at
      the latest after some maximum wait (a value to rule, there is no
      platform source) or record that none is needed.
  *Closed 2026-12-24, fixed (29599a638, 9c5e99f22):* a burst of changes that never pauses for 300 ms fires at
      the latest `MAX_WAIT_MS` 2000 ms after its first message, on Linux, macOS and Windows, through one `burst_wait`
      in `watch/mod.rs`; a value of ours, as `DEBOUNCE_MS` is, its doc giving the reason (tests
      `a_burst_that_never_pauses_fires_after_the_longest_wait`, `the_burst_wait_is_the_sooner_of_both_ends`).

### Linux: button order and `detect_platform` decide by the raw desktop

- [x] [error 0.8.3] (backlog 1166) From M4 T16 (2026-10-12): since 62c13acf the reader, the watcher
      and the icon theme decide by the refined desktop (the font DPI did too until
      0.7.1 made it 96 on every Linux desktop)
      (`DetectionContext::refined_linux_desktop_sync`,
      `native-theme/src/detect.rs:1150`), but `platform_button_order`
      (`native-theme/src/resolve/inheritance.rs:62-71`) and
      `presets::detect_platform` (`native-theme/src/presets.rs:129-142`) still
      read `XDG_CURRENT_DESKTOP` alone. On an unrecognised desktop refined to
      KDE the button order still agrees, through kde-breeze's stated
      `primary_left`, but `list_presets_for_platform` (`:164`) leaves kde-breeze
      out (pre-existing). Make both read the refined desktop.
  *Closed 2026-12-24, fixed (85f4dc403):* `Preset::list_for_platform` asks the refined desktop, as
      `Preset::detect` does (`preset.rs` `platform_tag` through `linux_platform_tag`), so on a KDE session refined from
      `kdeglobals` the list holds kde-breeze (test `the_platform_list_follows_the_refined_desktop`).

### Linux: an application that only resolves presets never gets the portal's answer

- [x] [error 0.8.3] (backlog 1180) From M4 T16 (2026-10-12; the M3-25 split, documented):
      `refined_linux_desktop_sync` asks no portal and caches nothing until a
      system read (`from_system`, `from_system_async`,
      `AccessibilityPreferences::from_system`) has refined the desktop
      (`native-theme/src/detect.rs:1139-1145`), so an application that resolves
      presets without one gets only the `kdeglobals` check: on an unrecognised
      desktop a KDE portal backend without `kdeglobals` stays `Unknown`. Also,
      `invalidate_linux_desktop()` (`:1192`) clears the desktop but no slot
      derived from it. Decide whether the sync path may ask the portal (through
      `pollster`, bounded as the readers are) or whether the docs stay as they
      are; give `invalidate_linux_desktop` the line its doc needs.
  *Closed 2026-12-24, fixed (85f4dc403, ca72383bc):* `refined_linux_desktop_sync` is the refined desktop a
      system read caches, the portal asked, bounded by `PORTAL_DEADLINE`, where `XDG_CURRENT_DESKTOP` names none, so
      `Preset::detect` gives one answer before and after a read; `invalidate_linux_desktop` also clears what was
      detected from the desktop (the icon theme, dark mode, reduced motion and the accessibility preferences), and its
      doc says so (test `invalidating_the_desktop_clears_what_was_read_from_it`).

### Closed items from Readers: what a reader reads for the whole desktop reaches one variant

- [x] [error 0.8.3] (backlog 1671) The KDE, GNOME and Windows readers fill the variant of the
      mode the desktop is in, and the pipeline takes the other from the
      preset (`native-theme/src/lib.rs`, `ReaderOutput::Single`: "The
      pipeline fills the inactive variant from the platform preset.";
      `native-theme/src/pipeline.rs`, "the merge keeps the preset's own
      there"). For what a reader reads for the
      desktop as a whole (the fonts, the scroll bars' overlay mode, the icon
      theme, the caret's blink), an application that switches between light
      and dark by itself and applies the other variant gets the preset's
      value there until the next read: a user who turned blinking off sees
      the caret blink in that mode. The gpui connector is spared it for the
      blink, which gpui-component keeps across its own mode switch. A rule
      for which reader values go into both variants is a design of its own:
      the icon theme and the accent's shades are meant to differ by mode
      (`docs/archive/todo_v0.7.1_caret-blink-rationale.md` B1).
  *Closed 2026-12-24, fixed for KDE (316460df1, 5765d9b99, 47321a02d):* KDE has one icon theme setting, and the user's
      icon theme and its sizes hold in both schemes (the scheme guard before the icon theme went from
      `presets/kde.rs` `resolve()`); where `AutomaticLookAndFeel` is on, the other scheme takes the other global
      theme's icon theme with its colours (kde-more.md K103) (tests
      `the_icon_theme_holds_with_its_sizes_where_the_system_was_in_the_other_scheme`,
      `the_other_scheme_takes_the_other_global_theme_s_icon_theme`,
      `a_package_without_colors_names_its_scheme_in_defaults`). The fonts and the caret were done
      before (backlog.md's row). What is left, adwaita's guard, stands in docs/todo.md as
      `[error 0.8.4] (backlog 1671)`.

### detect: `prefers_reduced_motion` and the reader's block are two caches of one read

- [x] [error 0.8.3] (backlog 1911) From M4's final review (P2-2, 2026-10-13):
      `detect::prefers_reduced_motion()` (`native-theme/src/detect.rs:699`) and
      `accessibility_preferences().reduce_motion` (`:740`) cache one read
      apart; `from_system()` refreshes the second, not the first, so after a
      watched change without `invalidate_caches()` they disagree. T19's
      equality test runs both cold and cannot see it. Fill the reduced-motion
      slot from the reader's block too, or say so in
      `prefers_reduced_motion`'s docs.
  *Closed 2026-12-24, fixed (977c071a4):* a system read stores the reduced motion its context states beside the
      accessibility block (`Theme::read_cached`, `begin_reduced_motion` and `store_reduced_motion`), so
      `prefers_reduced_motion` and `accessibility_preferences` agree after it (test
      `a_system_read_refreshes_the_reduced_motion_slot`).

### KDE: the icon sizes and the icon lookup search the base dirs in different orders

- [x] [error 0.8.3] (backlog 1922) From M4's final review (P3-2, 2026-10-13): the KDE reader looks
      for the icon theme's `index.theme` in KIconTheme's order, the data home,
      the data dirs, then `~/.icons` (`kde_icon_base_dirs`,
      `native-theme/src/kde/mod.rs:198`), and the icon lookup in the Icon
      Theme Specification's, `~/.icons` first (`icon_base_dirs_in`,
      `native-theme/src/icons.rs:899`). Both orders are cited; with a copy of
      the theme in both `~/.icons` and `~/.local/share/icons`, the sizes and
      the icons come from different copies. Rare. Decide whether one order
      serves both, or document it.
  *Closed 2026-12-24, fixed (fe60c7521):* one search order, the lookup crate's (freedesktop-icons 0.4.0: the data
      dirs, the data home, `~/.icons`), for the index, the inheritance chain, `FollowsColorScheme` and the KDE sizes
      alike (`icons.rs` `icon_base_dirs_in`; `kde_icon_base_dirs` gone), so all come from the copy the icons come from
      (tests `the_sizes_come_from_the_copy_the_icons_come_from`, `icon_base_dirs_follow_the_lookup_s_order`,
      `the_lookup_s_copy_of_a_theme_decides_its_chain`).

### Closed items from Icons: StatusCheck's and StatusBusy's freedesktop names

- [x] [error 0.8.3] (backlog 544) The roles' freedesktop names, `emblem-default` for `StatusCheck` and
      `content-loading-symbolic` for `StatusBusy` (`native-theme/src/model/icons.rs`,
      `icon_name`), are what every user of a role loads, in iced and egui too. The gpui
      connector's table, which the widget icons serve, gives `Check` `dialog-ok`,
      `object-select` and `Loader` `process-working-symbolic`, `content-loading`
      (`docs/archive/todo_v0.7.1_gpui-widget-icons-rationale.md` W3): `object-select-symbolic`
      is recorded as the chosen row's check mark on both desktops, `emblem-default` as
      nothing. Review the two with the measurement's rows for each name
      (`docs/evidence/widget-icons/2026-11-19/listing.md`, section 4), drawing the icons again
      from the installed themes where they are to be seen: no drawing of an installed
      theme is kept in the repository.
  *Closed 2026-12-24, fixed for KDE (18e38e416):* `icons/types.rs` `freedesktop_names` loads `StatusBusy` as
      Breeze's still cog `process-working-symbolic`, then `content-loading-symbolic`, and `StatusCheck` as Breeze's thin
      check mark `dialog-ok`, then `emblem-default` (kde-more.md K138: Breeze has no `emblem-default`, and its
      `content-loading-symbolic` is three still dots); the spinner turns the cog (K68) (tests
      `icon_name_freedesktop_status_busy`, `a_role_s_names_start_with_its_name`,
      `breeze_s_spinner_is_its_cog_turned_in_two_seconds`). What is left, Adwaita's two names, stands in docs/todo.md
      as `[measure 0.8.4] (backlog 544)`.

### Closed items from Segmented control: the join and the divider

- [x] [error 0.8.3] (backlog 177) Research in `docs/platform-facts.md` **first**, cited to authoritative
      sources, how each platform's segmented control joins its segments —
      one outline around the row, and whether a segment's corners that meet a
      divider are rounded — and the colour of the divider line between
      segments, then add what the platforms state to `SegmentedControlTheme`
      (`native-theme/src/model/widgets/mod.rs:944-976`), which states the
      divider's width, `separator_width` (`docs/platform-facts.md:991`), and
      no colour or join. Until the model states them, the egui widgets crate
      draws its segments `separator_width` apart as separate segments, with no
      divider line (`docs/archive/todo_egui-widgets-spec.md` §4.4); nothing is to be
      invented in the meantime.
  *Closed 2026-12-24, fixed for KDE (20011d9a0, 180baafd2; `segment_gap` 7a066f977):* KDE's control is
      kirigami-addons' `SegmentedButton` whole (S §3.1), which draws no divider: neighbours overlap by one pixel (`segment_gap` -1) and share one line,
      a highlighted segment on top of its neighbours (kde-more.md K19, K25); kde-breeze states the separator part's
      fill none and its width 0, and each segment's own 1 px line, rounded 6 on the row's outer corners only (K23,
      K24, K26, K247). `docs/platform-facts.md` §2.25's KDE cells give `SegmentedButton`'s facts, cited to K18 to
      K31, in place of the tab bar as a proxy (core round 48) (tests `the_settled_values_are_kde_s`,
      `the_room_the_exceptions_call_unstated_is_kde_s` and the kde-breeze snapshots,
      `each_scheme_s_theme_is_its_snapshot`). What is left, the other platforms' join and divider, stands in
      docs/todo.md as `[error 0.8.4] (backlog 177)` and, for ios-13, `[error 0.8.5] (backlog 177)`.

### Closed items from Model: an inactive window's palette

- [x] [error 0.8.3] (backlog 604) KColorScheme gives an inactive window a palette of its own where a colour
      scheme sets `[ColorEffects:Inactive] Enable=true`: the group's contrast,
      intensity and colour effects (`ContrastEffect`, `IntensityEffect`, `ColorEffect`
      and their amounts and colour) recolour every role of the window, not the
      selection alone (Breeze's schemes set `Enable=false`;
      `docs/facts/kde/tokens.toml:11066-11274` on `v0.8.0-rc1` at `78ee0efd` gives
      Breeze's values and KColorScheme's defaults). The model holds none of it; since
      0.7.2 the KDE reader writes the unfocused selection pair before those effects
      (`docs/issues/0004_kde-open-items-rationale.md` D9). The arithmetic exists on
      `v0.8.0-rc1` at `78ee0efd`, written in a clean room and checked against KDE's
      code: `native-theme/src/platform/kde_effects.rs` (87 lines, with
      `kde_color_common.rs`, which 0.7.2 carries) and its table
      `native-theme/tests/vectors/kde_effects.tsv` (367 lines, sha256
      `653da4a6335be39dee89cd244e79c99c0ff6d0a22f26fc2771e610a3dd6d21fb`). Decide
      whether and how the model carries an inactive window's palette as a whole (every
      colour of an unfocused window, on KDE and on the platforms that dim one), one
      item, not a patch on one field.
  *Closed 2026-12-24, fixed for KDE (8b4b4ef52; the reader's two `[ColorEffects:*]` groups a764459b1; the effects
      over an explicit accent 78ad78d26, the title bars 86b37b86a and 7aa7ce380, the palette's border 2f9ae4c20, the
      unfocused selection 2ad71effd):* the model carries a background window's palette by the
      context: under `ThemeContext::window_active` false kde-breeze takes every colour of the Window, View, Button,
      Selection, Tooltip and Header sets and of the title bars through the scheme's `[ColorEffects:Inactive]`
      contrast, intensity and colour effects where it sets `Enable=true` (the reader's `KdeColorEffects`), derives
      every derived colour again from them and builds the unfocused selection as KColorScheme does
      (`presets/kde.rs` `lay_inactive_effects_over`; the clean-room `platform/kde_effects.rs` and its vector table
      `native-theme/tests/vectors/kde_effects.tsv`); Breeze's own schemes (`Enable=false`) and an active window
      change nothing (tests `a_background_window_takes_the_inactive_effects`,
      `a_background_window_takes_the_effects_over_the_explicit_accent`,
      `a_palette_s_border_passes_through_a_background_window_s_effects`,
      `the_legacy_title_bar_takes_no_inactive_effect`). What is left, the other desktops' background window, stands
      in docs/todo.md as `[error 0.8.4] (backlog 604)`.

### Closed items from Model: a selected row's edge on a device row (2026-12-24)
- [x] [error 0.8.3] (KDE K715) The egui connector's table (egui-widgets `table::Table`) does not read
      `ListWidget::selected_edge_fill`, as the gpui entry above (the query `(query, scale, edge, cover)`).
      Crate: egui-widgets; size S; checked: core round 54's query; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, #164):* `table::Look::edge_rows`, where the theme states
      `list.selected_edge_fills`, cuts a selected row's fills and highlight to the device rows it holds and fills
      each device row an edge cuts that it holds with `selected_edge_fill(query, scale, edge, cover)`, else the
      highlight's fill, as one mesh on the device row; one helper, `edge_cut`, takes the edge's place in the
      window, s × y, the bottom edge's cover fract(s × y), the top's 1 − fract(s × y), a cover of 1/2 to the
      hundredth a tie that goes to the upper row (the top edge's row the neighbour's). Test
      `a_selected_alternate_rows_edge_rows_are_q32s` (K747, K748, K751: kde-breeze light, focused and not, at
      0.9, 0.75, 1.25 and 1.5, at rest and scrolled, every one of the 14 light tints met, 1.5's ties at both
      edges; seen failing first with the helper left out: #3daee9 where Q32 reads #42b0e9);
      `below_one_the_rows_meet_on_whole_device_rows` (K508) takes the tints away, as it reads the plain fills.

### Closed items from Model: a dialog's title beside its close button (2026-12-24)

- [x] [measure 0.8.3] (KDE K269) Kirigami's dialog title beside the close button at scales 1.25 and 1.5 and at a
      fractional title height (`dialog.title_placement`, `DialogTitlePlacement::RoundedHalfUp`). The rule
      `ceil((b − h) / 2)` below the button's box's top was read at whole heights (18 to 35) at scales 1 and 2 and
      below 1 (K269 (4), K334 (4), K405); K334 (3) at 1.25 and 1.5 is the panel's place, not the title's. At a
      fractional `h` the rule's `ceil` and the half rounded up, `floor((b − h) / 2 + 0.5)`, part (`h` 25.4: 5 and
      4), and egui's text heights are fractional. Probe Q33 (`kde-measure/batch/q33-rows.md`) is measuring both;
      its result goes into the variant's doc, which until then names them not measured (review of core round 54,
      S2). Crate: native-theme; size S; checked: kde-more.md K269, K334, K405, the variant's doc; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 56; test `the_dialog_s_title_at_a_fractional_height_as_q33_read`):* probe Q33
      (kde-more.md K753 to K755) read the title at 1, 1.25 and 1.5, light and dark: for a whole height
      `8 + ceil((34 − h) / 2)` holds at 1.25 and 1.5 as at 1 (K753, 216 of 216); at a fractional height Qt lays
      the title out `ceil(h)` high and it stands at `8 + floor((34 − h) / 2 + 0.5)`, the same as
      `8 + ceil((34 − ceil(h)) / 2)` (K754, 432 of 432 each), while `ceil` on the fractional `h` misses 120 of
      432. `DialogTitlePlacement::RoundedHalfUp`'s doc states both forms and the scales read; the name fits the
      rule on the text's height (review of core round 55, minor 3).
- [x] [error 0.8.3] (KDE K269) The egui connector's dialog (egui-widgets `dialog::Dialog`, `half_up`) centres
      the title beside the close button by Kirigami's rule under every preset (its doc: "These two Kirigami rules
      hold under every preset"), as the gpui entry above. Crate: egui-widgets; size S; checked: core round 54's
      field, the code read; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, review AF minor 5):* `dialog::title_line` lays a title beside the
      close button by Kirigami's rule (whole points, the odd point above) only where the theme states
      `dialog.title_placement` `RoundedHalfUp`, else by egui's own centring down the line. Test
      `the_title_beside_the_close_button_stands_by_the_title_placement` (kde-breeze, and adwaita with the close
      button and the placement stated by a patch, against each without the placement: at scale 2 egui's
      centring half a point higher; seen failing first with the rule under every theme: 5 and 6 both ways);
      `the_panel_and_the_title_stand_on_whole_points_the_half_up` keeps K269's 5 under kde-breeze.

### Closed items from Model: Qt's other pixel rules, gated by the data's shape (2026-12-24)
- [x] [error 0.8.3] (KDE K334) The egui date picker ends the names' ground and line by the same rule under every
      preset whose calendar states the names' ground (egui-widgets `date_picker/grid.rs` `names_last_from_one`),
      as the gpui entry above; gate it on `calendar.names_end`. iced's calendar was not found to apply the rule.
      Crate: egui-widgets; size S; checked: core round 56's field, the code read on `v0.8.3-egui` (core round
      55); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `the_names_end_where_the_theme_states_it`):* the date picker's
      `Look` ends the names' ground and line by `names_last_from_one` from 1 up and lays `names_below_one`'s
      layers below 1 only where `calendar.names_end` is `CalendarNamesEnd::CentreInside`; elsewhere both span the
      row to the table's right edge at every scale. The test: adwaita (colours stated apart by a patch, tables
      283 to 300 wide, both ways, at 1, 1.25 and 2) ends at the table's edge, with the end stated by a patch on a
      whole device column within one of it, some short; seen failing first with the rule under every theme
      (adwaita's ends short at 283 and 284). The README's DatePickerButton row.
- [x] [error 0.8.3] (KDE K251) The egui connectors size text by Qt's `QFontMetrics` rules without a datum that names
      them (core round 55's review, M1): egui-widgets `tab.rs` `label` and `least_width` take K257's natural width
      (`native_theme_egui::fonts::natural_width`, which refuses only a face it cannot read) whenever any theme is
      installed, so an Adwaita theme drawn in egui's own fonts gets Qt's tab widths; `combo_box.rs` `EndRoom::of`
      and `bounding_width` take K251's bounding width wherever `combo_box.text_end_room` is stated; `button.rs`
      `spaced_width` takes K257 and K258 wherever `toolbar.button_label_spaces` is stated. Gate them on
      `typography.text_metrics` being `TextMetrics::QtFontMetrics`, which kde-breeze alone states (core round
      56), the toolkit's own measure where it is `None`. Crate: egui, egui-widgets; size S; checked: core round
      56's field, the code read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `a_text_is_measured_as_qt_measures_it_where_the_theme_states_it`):*
      egui-widgets `text::qt_width`, which the tab's `label` and `least_width`, the drop-down's `bounding_width`
      and `button::spaced_width` read, measures a text by Qt's rules only where the installed theme states
      `typography.text_metrics` `QtFontMetrics`, and gives `None` elsewhere, so each site falls back to egui's own
      measure. The test: adwaita, its Qt widths `None` and a text-only tab egui's laid width in its padding, and
      adwaita with the metrics stated by a patch, the core's widths and the label's natural width, at 1 and 1.25;
      seen failing first: Qt's widths under adwaita. The docs of the three sites and the README.
- [x] [error 0.8.3] (KDE K251) The egui connectors size text by Qt's `QFontMetrics` rules without a datum that names
      them (core round 55's review, M1): egui-widgets `tab.rs` `label` and `least_width` take K257's natural width
      (`native_theme_egui::fonts::natural_width`, which refuses only a face it cannot read) whenever any theme is
      installed, so an Adwaita theme drawn in egui's own fonts gets Qt's tab widths; `combo_box.rs` `EndRoom::of` and
      `bounding_width` take K251's bounding width wherever `combo_box.text_end_room` is stated, and `rows_width` and
      `EMPTY_TEXT` an empty box's width by K762's rule (W3); `button.rs` `spaced_width` takes K257 and K258 wherever
      `toolbar.button_label_spaces` is stated. Gate them on `typography.text_metrics` being
      `TextMetrics::QtFontMetrics`, which kde-breeze alone states (core round 56), the toolkit's own measure where it
      is `None`. Crate: egui, egui-widgets; size S; checked: core round 56's field, the code read on `v0.8.3-egui`;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, after core round 57's widening W3; tests
      `a_text_is_measured_as_qt_measures_it_where_the_theme_states_it`,
      `a_drop_downs_rows_are_measured_as_qt_measures_them_where_the_theme_states_it`):* `text::qt_metrics` reads
      `typography.text_metrics`; `text::qt_width` (the tab's natural width, the drop-down's bounding width, the
      tool button's spaces) gives `None` and `rows_width` takes no `EMPTY_TEXT` width without `QtFontMetrics`, each
      site then egui's own measure. The second test (adwaita with `text_end_room` 200, with and without the
      metrics) fails with the gate taken away (egui round AH: `259: egui's own, 120`).
  *The merge, 2026-12-25:* the open copy of this entry (core round 58's split, `Crate: egui-widgets`), which the merge
      restored, removed; it added: every site is in egui-widgets; the egui crate's `fonts::natural_width`,
      `bounding_width` and `space_advance` are the measures those sites call and gate nothing themselves (checked in
      core round 58: no other caller in `connectors/native-theme-egui/src` on `origin/v0.8.3-egui`), so the egui crate
      has no entry.
- [x] [error 0.8.3] (KDE K334) The egui date picker lays the names' ground and line, and its rows, by the same rules
      under every preset whose calendar states the names' ground (egui-widgets `date_picker/grid.rs`
      `names_last_from_one`, `names_below_one`, and `row_height` through `Grid::row_height`, the rows of `H / 7`,
      K487), as the gpui entry above; gate them on `calendar.table_placement`. iced's calendar was not found to apply
      the rules. Crate: egui-widgets; size S; checked: core round 57's field, the code read on `v0.8.3-egui` (core
      rounds 55 and 57); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, after core round 57's rename and widening W2; tests
      `the_names_end_where_the_theme_states_it`, `below_one_the_rows_are_kdes_where_the_theme_states_it`):* the
      grid's `Look::kdate_table` reads `calendar.table_placement` `KDateTable`; `names_last_from_one`,
      `names_below_one` and `row_height` (through `Look::row_height`) apply only there. The rows' test (adwaita
      with `cell_min_height` 24, at 0.9 to 0.5) fails with the gate taken away (egui round AH: `at 0.8: a week
      24.14286 below`).
- [x] [error 0.8.3] (KDE K667) egui-widgets: the connectors draw Qt's mnemonic line (K667 to K673) by the data's shape
      (core round 55's review, S4), gated on `typography.mnemonic_line` being `MnemonicLinePlacement::QtBand`, which
      kde-breeze alone states (core round 56), the toolkit's own underline where it is `None`: `menu/mnemonic.rs`
      `underline` draws it wherever `typography.mnemonic_underline` shows the line (`line_shown`) and the core reads
      the face, a behaviour datum the `windows-11` preset will state in 0.8.4. Crate: egui-widgets; size S; checked:
      core round 56's field, the code read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, c17f5338b; test `the_mnemonic_line_is_qts_where_the_theme_states_it`):*
      `Marked::underline` lays Qt's band only where `typography.mnemonic_line` is `QtBand`, elsewhere egui's own
      underline (epaint's `add_row_hline`). Seen failing first: Qt's band under adwaita.
- [x] [error 0.8.3] (KDE K759) The egui connector lifts egui's click limit wherever an atlas is installed (`plugin.rs`
      `set_click_limit`); gate it on `timings.long_press_clicks` being `Some(true)`, which kde-breeze alone states
      (core round 57), egui's own limit where it is `None`. Crate: egui; size S; checked: core round 57's field, the
      site `prep/datums-decision.md` names, read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `a_long_mouse_press_clicks_where_the_theme_states_it`):* the
      install plugin's `set_click_limit` sets egui's click limit aside only where the installed theme states
      `timings.long_press_clicks` `true`; adwaita keeps egui's own (a press held 1.2 s no click), adwaita with
      it stated by a patch clicks. Not run with the gate taken away; the docs of `ThemeAtlas::install`, the
      plugin's and the README's *A long press* cite K759, and the connectors' `[measure 0.8.3]` entry of the
      source citations dropped its long-press item.
- [x] [error 0.8.3] (KDE K252) The egui connector lays every stroke of a pass by Qt's thin line drawer while a theme's
      atlas is installed (`pixels::thin_strokes`, run from the plugin's `output_hook`, its passes through
      `native_theme::qt_pen_path`; K252, K388, K389), and `mapping.rs` `focus_underline_rect` and
      `FocusUnderline::drawn_color` lay a tab's focus underline by `pixels::ThinPen` and `DeviceBox::of_widget` (core
      round 57, W1), under every preset, as the gpui entry above; gate them on `layout.raster_rule`. Crate: egui; size
      S; checked: core round 56's field, the code read on `v0.8.3-egui` (core round 55); release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; tests `a_thin_line_is_qts_where_the_theme_states_the_raster_rule`,
      `a_focus_line_is_its_own_rectangle_where_the_theme_states_no_raster_rule`):* the install plugin's
      `output_hook` runs `pixels::thin_strokes` only where `layout.raster_rule` is `QtRaster`;
      `focus_underline_rect` and `FocusUnderline::drawn_color` take the rule and lay the line as Qt's thin pen and
      `DeviceBox::of_widget` only under it, elsewhere the line's own rectangle cut to the widget, its colour as it
      is. The tests: adwaita, and adwaita with the rule stated by a patch (the thin line); adwaita's `None` and
      `QtRaster` (the focus line). The showcase's tests under windows-11 and macos-monterey now expect egui's
      own strokes. Not run with the gate taken away; the K252 and K164 tests under kde-breeze stand unchanged.
      *Widened 2026-12-24 (egui round AH, review AG M1; test
      `the_grids_thin_pen_is_qts_where_the_theme_states_the_raster_rule`):* egui-widgets `table::grid_line`, the
      body's lines between columns and rows and the line at the last column's far edge, laid them below scale 1
      by Qt's thin pen under every theme; it takes the rule too (`table::qt_raster`), egui's own line where it is
      `None`. The test: adwaita at 0.75, its list scope's column line a point wide, with and without the rule
      stated.
- [x] [error 0.8.3] (KDE K252) egui-widgets strokes Breeze's marks with Qt's pen join (`marks.rs` `MITRE_LIMIT`, the
      mitre cut at twice the width, and `clipped`; K36, K42) under every preset; gate them on `layout.raster_rule`
      being `RasterRule::QtRaster`, egui's own join where it is `None` (core round 57, W1). Crate: egui-widgets; size
      S; checked: core round 57's doc of `QtRaster`, the code read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `a_sharp_turn_is_cut_where_the_theme_states_the_raster_rule`):*
      `marks::shape` cuts a corner past `MITRE_LIMIT` (`clipped`) only where the installed theme states
      `layout.raster_rule` `QtRaster`; elsewhere every corner is mitred as epaint's own miter join lays it, the
      model's "corners are mitred" (`MarkShape::Lines`). The test: adwaita, and adwaita with the rule stated
      by a patch, a V turning about 174 degrees; it fails with the gate taken away (egui round AH: `egui's mitre
      reaches 4.0449524`).

### Closed items from Model: the interaction and placement datums of the sweep (2026-12-24)
- [x] [error 0.8.3] (KDE K178) egui-widgets draws the check mark along its lines under every preset whose mark it
      draws (`check_box.rs`, `marks::along`). Gate it on `checkbox.check_reveal`, which kde-breeze alone states (core
      round 57), the toolkit's own where it is `None`. Crate: egui-widgets; size S; checked: core round 57's field,
      the sites `prep/datums-decision.md` names, read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `without_the_reveal_stated_the_whole_mark_fades_in`):* the check
      box draws its mark along (`marks::along`) only where `checkbox.check_reveal` is `DrawnAlong`; elsewhere
      the whole mark fades in at the fade's opacity. The test is kde-breeze with the datum taken away (no other
      preset states the stated mark and the indicator's fade this path needs); it fails with the gate taken
      away (egui round AH: the opacities `[8.177988, 11.581388, 14.97629]` in place of the whole mark's), the K178 test `checking_draws_the_mark_along_and_fades_it_in` holds the drawn case.
- [x] [error 0.8.3] (KDE K266) egui-widgets does so under every preset (`button.rs` `in_tool_margin`, `in_tool_box`).
      Gate it on `toolbar.item_centring`, which kde-breeze alone states (core round 57), the toolkit's own where it is
      `None`. Crate: egui-widgets; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names,
      read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `a_tool_box_stands_odd_point_below_where_the_theme_states_it`):*
      `button::in_tool_box`, which `in_tool_margin` and a `ButtonKind::Tool` button lay in, grows a tool box to its
      row with the odd point below only where `toolbar.item_centring` is `OddPixelBelow`; elsewhere the box is
      its margin's and the row's own centring places it. The test: adwaita, a widget 31 high in a row of 48,
      and adwaita with the centring stated by a patch; it fails with the gate taken away (egui round AH: `stated
      false: 8 below`).
- [x] [error 0.8.3] (KDE K181) egui-widgets centres a menu item's label by K181's rule under every preset (`menu.rs`,
      the row's `middle`); the sweep called the rule "the odd one above", which K181 contradicts, so check which the
      code does against the test `a_menu_item_s_label_stands_as_k181_read`'s twelve fonts. Gate it on
      `menu.label_centring`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`.
      Crate: egui-widgets; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on
      `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `a_menu_items_label_takes_k181s_top_where_the_theme_states_it`):*
      the menu row's `middle` makes the line's top whole only where `menu.label_centring` is `OddPixelBelow`,
      else egui's middle. The check the entry asks: the code makes the top `floor(t + 0.5)`, the half the lower
      one, and `a_menu_items_label_is_on_the_row_measured` (K181's nine sizes, the baselines Breeze read) and
      `a_menu_items_label_is_on_its_row` hold it; it was not compared with the twelve-font formula of the core
      test named. The new test is kde-breeze with the datum taken away (no other preset states the menu label's
      line height the rule needs); it fails with the gate taken away (egui round AH: `9 pt at 1.25: 24, not 23`).
- [x] [error 0.8.3] (KDE K237) egui-widgets does so under every preset (`progress_bar.rs`). Gate it on
      `progress_bar.label_layout`, which kde-breeze alone states (core round 57), the toolkit's own where it is
      `None`. Crate: egui-widgets; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names,
      read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `the_text_takes_its_box_where_the_theme_states_the_layout`):*
      `progress_bar::Label::of` lays the text in K237's box only where `progress_bar.label_layout` is
      `QProgressBar` (and `label_gap` is stated); elsewhere egui's own text over a groove of the whole length.
      The test: adwaita with `label_gap` 4, with and without the layout; it fails with the gate taken away (egui
      round AH: `stated false: the fill 0 to 95.6`).
- [x] [error 0.8.3] (KDE K267) egui-widgets' table and views do so under every preset (`table.rs`, `views.rs`
      `Pairing`, `Presses`); egui's `plugin::raise_passes` raises the tall row by Ctrl+End (K569) as one of them. Gate
      it on `list.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`.
      Crate: egui-widgets; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on
      `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AH; tests
  `a_tables_keys_and_pairing_are_qts_where_the_theme_states_the_interaction`,
  `the_first_install_alone_raises_the_passes`):* `table::qt_item_view` gates the kept current item, the Escape
      lock and the keys (`take_keys`, `leave`), the title's stop, the focus a press or a Tab gives, `Presses` and the
      reveal wait; under `None` a left press chooses its row, egui's own `double_clicked_by` is reported as the double
      click, no row takes the focus, a right or a middle press chooses nothing, `Rows::clicked_with_ctrl` answers
      `false` for a press (no Ctrl+click turns the chosen row over), and a press outside the view counts toward no
      pairing (egui pairs clicks alone). `ThemeAtlas::install` calls `plugin::raise_passes` only for an atlas whose
      theme states `QtItemView` in either scheme. The tests: adwaita with and without the datum stated by a patch
      (Down moves the current row under Qt alone; Qt's pair at the second press, egui's at its release), and an
      adwaita install that leaves the passes, then kde-breeze's that raises them; both failed with their gate taken
      away (`Some(2)` against `Some(1)` at Down; passes 3 against 1). The test also holds, under adwaita and under
      Qt, a Ctrl+click on the chosen row, a right and a middle press, and a press on the header, outside the view,
      dragged away (no click) before a double click on the row below it, which Qt pairs with the row's first press
      and egui does not; with the gates of the four taken away (`clicked_with_ctrl`'s, the press's choice, the fake
      click, `Presses` and egui's own double click) each failed under adwaita (`a Ctrl+click: None`, `Secondary:
      Some(3)`, `Middle: Some(4)`, `a press outside: []`, and egui's double click at its release).
- [x] [error 0.8.3] (KDE K278) egui-widgets' sidebar does so under every preset (`sidebar.rs`). Gate it on
      `sidebar.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`.
      Crate: egui-widgets; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on
      `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AH; test
  `without_the_page_lists_model_stated_the_sidebar_is_press_only`):* `sidebar::page_view` gates the walk's keys,
      the arrows' focus lock, Ctrl, the press's focus, Qt's pairing and the reveal; under `None`, and without an
      atlas, a left press chooses its item and egui's own double click is reported. The test: adwaita and no atlas
      (Down, a right and a middle press, a left press, egui's double click at its release, a Ctrl+press on the
      selected item that chooses it and deselects nothing, and, under adwaita, a press beside the side bar beyond
      egui's interact radius, dragged away (no click), before a double click on the item, which KPageView pairs
      with the item's first press and egui does not; without an atlas the side bar is egui's own selectable labels);
      the K360 and K301 tests run under kde-breeze and adwaita with the datum stated. It failed with the gate taken
      away (`Some(1)` at Down); with the Ctrl, press and pairing gates taken away every case after Down failed
      (`a right press`, `nothing at the press`, `egui's double click at its release`, `a Ctrl+press`, `a middle
      press`, `a press outside`).
- [x] [error 0.8.3] (KDE K555) egui-widgets' menu does so under every preset (`menu.rs`, `menu/current.rs`). Gate it
      on `menu.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`.
      Crate: egui-widgets; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on
      `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AH; test `without_qmenus_model_stated_the_menus_keys_are_eguis`):*
      `menu::q_menu` gates `current::state` (one highlight, Home, End, the page keys, Return, Space, Escape in a
      submenu and the letters in an open menu), Return's close of the chain, a submenu's opening keys, the bar's
      Left and Right, the right press on the bar and the title with no entries (egui's `MenuButton` with an empty
      menu under `None`). The menu's waits and the context menu's place and dismissal stay their own data's; Alt
      and a title's letter stay `typography.mnemonic_underline`'s. The test: kde-breeze, adwaita with the datum
      stated, adwaita (End and Right bind nothing, Escape closes); it failed with the gate taken away (`["Quit"]`
      lit at End).
  *Amended 2026-12-24 (egui round AI, review AH M2; test
  `under_adwaita_a_chosen_row_gives_the_field_no_focus_back`):* the closure above left one site out: the bar's
      focus, `current::Bar::of`'s `give_focus_back` and `keep_focus_before` (QMenuBar's, K568, K571, K572), ran
      under every preset; it runs now only where `q_menu`. With the gate taken away the test fails (the field
      focused again after a row chosen under adwaita).
- [x] [error 0.8.3] (KDE K185) egui-widgets' combo box does so under every preset (`combo_box.rs`,
      `combo_box/items.rs`). Gate it on `combo_box.interaction`, which kde-breeze alone states (core round 57), the
      toolkit's own where it is `None`. Crate: egui-widgets; size S; checked: core round 57's field, the sites
      `prep/datums-decision.md` names, read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AH; test
  `without_qcomboboxs_model_stated_a_drop_downs_keys_are_eguis`):* `combo_box::q_combo_box` gates `items::opening`,
      the closed drop-down's `passing_enter`, `closed_keys`, `open_keys`, `hold_focus`, `hold_arrows`, `close`'s
      focus, `current_row` (the chosen row under `None`, never scrolled to) and its forced transparent frames, and
      in the editable form the same keys, the focus kept after Enter and after a press on the arrow; under `None`
      a row's look takes egui's own state (`look::pass_state`). `enter_passes` stays
      `combo_box.list_enter_reaches_parent`'s, its own datum. The test: kde-breeze, adwaita with the datum
      stated, adwaita and no atlas, both forms (Down, F4, a press that opens, a press on a row); it failed with
      the gate taken away (`"Blueberry"` at Down). Tests that opened a non-KDE list by F4 now open it by Space,
      egui's click, or state the datum.
- [x] [error 0.8.3] (KDE K264) The egui connector answers Escape and lays a field's text side by Qt's rules under
      every preset (`ext.rs` `native_scope`, `Role::Input`; `plugin::mark_focused_field`; `field.rs`). Gate it on
      `input.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`. Crate:
      egui; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on `v0.8.3-egui`;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AH; test `escape_is_eguis_where_the_theme_states_no_line_edit`):*
      `native_scope` marks the focused field for Escape only where `input.interaction` is `QLineEdit`, and
      egui-widgets' `Field` sets its Escape filter (the spin box's, K270) only then. The text side (K246) needs no
      gate: egui's field knows no direction and puts the text at the left, where K246 puts it too; the doc says
      so. A multi-line field is gated on `input.interaction` too: `text_area.interaction` (core round 58) is not
      on `v0.8.3-egui`, and its own gate waits for that merge. The test: a single-line and a multi-line field
      under adwaita (the focus goes at the first Escape) and kde-breeze (kept); it failed with the gate taken away
      (`[true, true, true]`). The spin box's keys and typing (K243) are a new entry in `docs/todo.md`.

### Closed items from Model: a table header's lines on device pixels (2026-12-24)
- [x] [error 0.8.3] (KDE K721) The egui connector's table header (egui-widgets `table.rs`: `in_title`, the
      separator clipped to its title, and the empty area's thin line, K454, K458) draws Qt's line rules wherever
      the theme states `list.header_separator`'s fill, as the gpui entry above; gate them on
      `list.header_line_placement`. Crate: egui-widgets; size S; checked: core round 55's field, the code read on
      `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG; test `the_headers_lines_are_qts_where_the_theme_states_their_placement`):*
      `table::aliased_clipped` gates the thin pen of the lines between titles, their clip to the title
      (`in_title`) and the empty rest's thin line on `list.header_line_placement` `AliasedClipped`; elsewhere
      each line is laid as its rectangle. The test is kde-breeze with the datum taken away (no other preset
      states the header separator's fill this path needs), at 0.8, 0.75 and 0.5; it fails with the gate taken
      away (egui round AH: `0.8: unstated` `(true, false)` against `(false, true)`).

### Closed items from Model: a press outside an open context menu (2026-12-24)
- [x] [error 0.8.3] (KDE K705) The egui connector's context menu does not read `layout.context_menu_dismissal`,
      as the gpui entry above. Crate: egui; size S; checked: core round 49's field, the review of round 49 (M2);
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, from the audit of round 58):* the egui connector's
      `popups/context.rs` reads `layout.context_menu_dismissal` (`consume_outside_press`), and egui-widgets'
      `menu::ContextMenu` with it; tests `a_press_outside_a_context_menu_is_used_up_where_the_theme_says_so`
      and `inside_a_dialog_a_press_outside_a_context_menu_is_used_up_where_the_theme_says_so`, run green.

### Closed items from Model: a part's clip on whole device pixels (2026-12-24)
- [x] [error 0.8.3] (KDE K449) The egui connector does not read `PartStyle::clip`, as the gpui entry above.
      Crate: egui; size S; checked: the review of round 49 (S5); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, from the audit of round 58):* the clip is read where egui-widgets
      lays the cells: `indicator.rs` `clip_box` (`PartClip::DevicePixelBox`) and the table through it; test
      `see_through_lines_show_the_measured_edge_pixels`, run green. The egui crate's own widgets draw no
      part the clip applies to.













## Toolkit Connectors

### Closed items from Model: one `*_text_color` field, two meanings

- [x] [error 0.8.3] (backlog 1005) For M3: `docs/platform-facts.md` §2.1.4's
      `danger_text_color`, `warning_text_color`, `success_text_color` and
      `info_text_color` are the body text beside a status colour on macOS
      and KDE (footnote ¹) and the text on the status fill on Windows and
      GNOME (footnote ²; libadwaita 1.10.0's `destructive_fg_color`,
      `success_fg_color`, `warning_fg_color` and `accent_fg_color`,
      `_colors.scss:13`, `:17`, `:20`, `adw-style-manager.c:161`, since M2e
      fix round 1). So kde-breeze states the window text (`#232629`) and
      adwaita white (`#ffffff`) for the same field, and gpui maps it to
      `danger_fg`, the text on the fill
      (`connectors/native-theme-gpui/src/colors.rs:208`). Give the model
      one meaning per field (or two fields), then restate the presets.
      M8 T21 (2026-10-17): no longer for M3, which closed on 2026-10-12
      (ledger "## M3") without naming this entry, and no milestone of the
      review is assigned.
      M8 T21 fix round 1 (2026-10-17): [1.0], not [v0.7.0]: a model change
      that no plan schedules fits neither of the header's `[v0.7.0]` clauses.
  *Closed 2026-12-24, fixed in the model and for KDE (the two fields 7b427a938; kde-breeze 180baafd2):* the model
      gives each meaning its own field: `StatusColors::foreground` is text on the solid status colour,
      `StatusColors::standalone` the status colour as text on the window and the view. KDE writes no text on a
      solid status colour; its status colour is itself a text and line colour (kde-more.md K121). kde-breeze
      states `standalone` the colour itself and leaves `foreground` unstated, the crate's default, which
      `ResolvedTheme::states` reports (`RequiredValue::StatusForeground`) (tests
      `a_kde_status_colour_is_its_own_text_colour`, `kde_leaves_the_spinner_s_ring_and_the_status_text_unstated`);
      `docs/platform-facts.md` §2.1.4's KDE text cells say so (core round 49). What is left, the other presets
      restated by the two meanings, stands in docs/todo.md as `[error 0.8.4] (backlog 1005)` and `[error 0.8.5]
      (backlog 1005)`.

### Closed items from platform-facts: which part of a control the focus ring surrounds

- [x] [error 0.8.3] (backlog 558) `docs/platform-facts.md` states each platform's focus-ring colour, width
      and offset (§2.1.5) but not which part of a checkbox, radio button or
      slider the ring surrounds — the indicator or knob alone, or the whole
      control with its label. The egui connector's focus ring surrounds those
      three, and the egui widgets crate's painted `Slider`, around their whole
      response until this is recorded (`docs/archive/todo_egui-widgets-spec.md` §2.5).
      Research it per platform from
      source (Breeze's style, libadwaita's CSS, WinUI's templates, AppKit's
      measured rendering) with citations, then register the shape there.
      *Issue #4 (2026-11-13):* KDE answered from Breeze `f0b1d753`: the keyboard-focus
      band surrounds a line edit, text edit, spin box, combo box, push or tool button
      whole, from 1 px inside to 1 px outside (`breezestyle.cpp:6642-6651`), and a check
      box's or radio button's indicator or a slider's handle alone (`:6652-6708`).
      kde-breeze and the KDE reader state Breeze's band since 0.7.2; the question of the
      part it surrounds stays, and so does what Breeze draws on a keyboard-focused tab:
      the facts' list of the widgets that get the band names no tab bar
      (`docs/platform-facts.md` §2.1.5, `focus_ring_color`, KDE), while
      `widgets::TabBar` draws the band inside the tab.
  *Closed 2026-12-24, fixed for KDE (kde-breeze 7a066f977):* Breeze rings a check box's indicator, a radio
      button's circle and a slider's handle alone, never the label: a keyboard focus puts a band 2 wide round the
      16 px box (offset 0, corners 5), round the circle (offset 0) and on the handle's outline's centre line
      (offset -0.5005) (kde-more.md K139); the label gets its own 1 px line under its text, on any focus (K205).
      The model registers the shape by the part that carries it: kde-breeze states the ring on
      `checkbox.indicator`, `radio.indicator` and `slider.thumb` (test
      `the_focus_rings_the_indicator_and_the_handle`). A keyboard-focused tab gets no band but one 1 px line, #3daee9,
      under the current tab's label (K164, K252, where Highlight and DecorationFocus are both #3daee9; the preset
      follows DecorationFocus; tests `a_tab_s_label_and_focus_line_follow_k252`,
      `a_focused_tab_draws_a_line_under_its_label`). `docs/platform-facts.md` §2.1.5's KDE cells say both (core
      round 49). What is left, the other platforms' part, stands in docs/todo.md as `[error 0.8.4] (backlog 558)`
      and `[error 0.8.5] (backlog 558)`.

### Closed items from Presets: a spinner stroke width platform-facts does not give

- [x] [error 0.8.3] (backlog 385) `docs/platform-facts.md` §2.23 gives the spinner a stroke width on
      Windows only — macOS draws fins, KDE and GNOME rotate an icon — and
      states **(none)** for the other three (`docs/platform-facts.md:1601`),
      yet `macos-monterey`, `kde-breeze` and `adwaita` each state
      `stroke_width_px = 2.0` in both variants
      (`native-theme/src/presets/macos-monterey.toml`,
      `native-theme/src/presets/kde-breeze.toml` and
      `native-theme/src/presets/adwaita.toml`, each `[light.spinner] stroke_width_px`
      and `[dark.spinner] stroke_width_px`). Run the
      `preset-validator` agent over the three presets against §2.23. The
      field is required in `ResolvedSpinnerTheme` — every preset must resolve
      it — so removing the value needs a decision in the model first: make
      `stroke_width` optional, with a connector keeping its toolkit's own
      stroke for `None`, or record in §2.23 a source for a ring's stroke on
      those platforms. The egui widgets crate paints its spinner arc from this
      field where the icon set has no animated indicator
      (`docs/archive/todo_egui-widgets-spec.md` §4.3).
      Found again 2026-09-28 (iced review): §2.23 gives KDE and GNOME no
      `min_diameter` either (**(none)**, `docs/platform-facts.md:1600`), yet
      `kde-breeze` and `adwaita` (and their `-live` twins, until M1-T4-01
      removed them) state `min_diameter_px = 16.0` in both variants.
      `min_diameter` is required in `ResolvedSpinnerTheme` too
      (`native-theme/src/model/widgets/mod.rs`, `SpinnerTheme`, no
      `soft_option`), so the same model decision covers both
      fields; the presets keep the values until it is made.
  *Closed 2026-12-24, decided in the model and fixed for KDE (the required values a8e9e118c; kde-breeze
      7a066f977):* `stroke_width` and `min_diameter` stay required, and a preset that states neither is reported:
      `ResolvedTheme::states` answers `false` for `RequiredValue::SpinnerStrokeWidth` and `SpinnerMinDiameter`,
      whose values are then the crate's defaults, libadwaita's 2 and 16
      (`RequiredValue::DEFAULT_SPINNER_STROKE_WIDTH`, `DEFAULT_SPINNER_MIN_DIAMETER`). kde-breeze states neither:
      KDE's spinner is the icon `process-working-symbolic` turned (`SpinnerKind::Icon`), with no ring and no least
      size (kde.md D21, D22, U59, U60; kde-more.md K68), 32 in a room of 36 (test
      `kde_leaves_the_spinner_s_ring_and_the_status_text_unstated`). What is left, the values the other presets
      carry `(uncited)` from 0.7.2, stands in docs/todo.md as `[error 0.8.4] (backlog 385)` and, for ios-13 and
      material-3, `[error 0.8.5] (backlog 385)`.

### Closed items from native-theme-egui connector

- [x] Implement the connector by its plan,
      `docs/archive/todo_v0.6.0_egui-connector-plan.md` — tasks in execution order,
      each with its gate and commit point — per
      `docs/archive/todo_v0.6.0_egui-connector-spec.md` (rationale:
      `docs/archive/todo_v0.6.0_egui-connector-rationale.md`). Targets egui 0.36.2.
      Archiving the three documents is the plan's last task.
- [x] **The egui showcase: the gpui application, with per-instance Widget
      Info.** Part of v0.6.0, not deferred
      (`docs/archive/todo_v0.6.0_egui-connector-spec.md` §10.4, §13.2; plan Tasks 31,
      34–36). Tick when those tasks pass their gates; the iced showcase's
      entry (*The iced showcase: per-instance Widget Info* below) stays open.
- [x] Add an MSRV CI job (spec §12.4; a task of
      `docs/archive/todo_v0.6.0_egui-connector-plan.md`). The workspace floor of `1.88.0`
      was measured on 2026-08-10, but nothing re-checks it: every CI job
      installs `@stable`, there is no `rust-toolchain.toml`, and
      `scripts/check_release.sh` has no MSRV check. The job is the one spec §12.4
      spells out, three `cargo check --all-features --locked` runs: the
      workspace except the gpui and egui connectors at `1.88.0` (re-measured
      2026-09-25, clean; since 2026-09-07 `native-theme` itself uses
      `slice::as_chunks`, stable since 1.88.0, so the floor cannot drop below
      that), the egui connector at `1.95`, and the gpui connector at `1.95.0`
      after installing the gpui system libraries (re-measured 2026-09-19 on
      the 0.6.4 closure: 1.95.0 builds, 1.94.0 fails on `std::hint::cold_path`
      in gpui-pre 0.3.5's `src/profiler.rs`, lines 473 and 494).
- [x] Cross-target warning hygiene (done 2026-09-24). The 5 Windows and 3
      macOS warnings measured on 2026-09-07 are gone (1dc99f82), and CI's
      Windows and macOS test legs now run `cargo check -p native-theme
      --all-features` with warnings denied (`.github/workflows/ci.yml:83-87`,
      b35432a9), as the cross-target section of `scripts/check_release.sh` does.
      Re-measured 2026-09-25 on rustc 1.98.1: `cargo check -p native-theme`
      for `x86_64-pc-windows-msvc` and `x86_64-apple-darwin`, each with and
      without its platform feature, reports no warning.
- [x] [v0.7.0] For M7: the base style's `extreme_bg_color` comes from
      `scrollbar.track_color` (`connectors/native-theme-egui/src/mapping.md:432`,
      `connectors/native-theme-egui/src/style/base.rs:202`), which
      `macos-monterey` states transparent, the overlay scroll bar's clear track
      (`native-theme/src/presets/macos-monterey.toml:193`, `:646`). egui 0.36.2
      also fills a `ProgressBar`'s track (`egui/src/widgets/progress_bar.rs:140`)
      and `Frame::canvas` (`egui/src/containers/frame.rs:231`) with it, so on
      macOS a plain `ProgressBar` outside the progress-bar role, and an app's
      canvas or plot frame, lose their fill. The role cell rewrites it from
      `progress_bar.track_color` (`connectors/native-theme-egui/src/style/roles.rs:542`);
      the base mapping does not. Decide which theme colour the base
      `extreme_bg_color` takes.
      `windows-11` states the track transparent too since M2b Step 7b, WinUI's
      `SubtleFillColorTransparent`, `#ffffff00` in light and dark
      (`native-theme/src/presets/windows-11.toml:239`, `:799`;
      `docs/platform-facts.md:1304`), so the same holds there.
      M7 T14 (2026-10-16): egui paints the scroll-bar groove from the slot,
      at the three `spacing.scroll.*_background_opacity` when floating and at
      1 when solid (`egui/src/containers/scroll_area.rs:1485-1511`). Where the
      bar is an overlay one and its stated track fully transparent
      (macos-monterey, macos-tahoe), the base style writes the three
      opacities 0 and `extreme_bg_color` takes `input.background_color`,
      egui's own meaning of the slot (`egui/src/style.rs:1513`); elsewhere it
      keeps `scrollbar.track_color`. windows-11 states its transparent track
      in solid mode, where the groove is painted at opacity 1, so its slot
      stays transparent: the README's *Limits* records it, and mapping.md's
      `scrollbar.track_color` row is DERIVED with the condition.
  Archived 2026-10-17 (M8 T21): ticked in 4fa37c3f.
- [x] [v0.7.0] For M7: the left and right panels fill with
      `sidebar.background_color`
      (`connectors/native-theme-egui/src/style/frames.rs:190-193`), which
      `windows-11` states transparent since M2b Step 7b, WinUI's docked
      `NavigationView` pane, `#f3f3f300` / `#20202000`
      (`native-theme/src/presets/windows-11.toml:379`, `:939`). eframe
      0.36.2's root `Ui` "has no margin or background color"
      (`eframe/src/epi.rs:173`), and its default `clear_color` is
      `rgba(12, 12, 12, 180)` (`epi.rs:248-252`), so an ordinary eframe app
      shows that near-black behind the sidebar, under windows-11 light's
      `#000000e4` text. The egui showcase hides it: its `clear_color` returns
      `panel_fill` (`connectors/native-theme-egui/examples/showcase-egui/app.rs:891-893`).
      Decide whether the connector documents or supplies a `clear_color`, or
      what a transparent panel fill means. For M6: gpui depends on the app's
      root background the same way; gpui-base 0.7.1's `Root` paints none
      (`gpui-base/src/root.rs:281-309`), and the gpui showcase sets one
      (`connectors/native-theme-gpui/examples/showcase-gpui/app.rs:2227`).
      M6 T15 (2026-10-15), the gpui half: a README paragraph under Quick
      start. gpui-base 0.7.3's `Root` paints none (`src/root.rs:280-310`),
      but gpui-component 0.7.3's root plugin, which `gpui_kit::init`
      registers, fills every `gpui_kit::open_window` root with the theme's
      `background` (`window.background_color`; gpui-component
      `src/root.rs:444-452`), so only a view opened with gpui's own
      `cx.open_window` paints its own (`cx.theme().background`, as the
      showcase's root view does, `app.rs:2213`). The egui half stays M7's.
      M7 T13 (2026-10-16), the egui half: a recipe, no API. The panel fill
      is theme data and stays as stated; what shows through it is eframe's
      `App::clear_color`, which only the application sets. The README's
      *Window background* section, the crate docs' and `ThemeAtlas::install`'s
      doc say that eframe paints it behind every panel and that an
      application returns `visuals.panel_fill.to_normalized_gamma_f32()`,
      the theme's `defaults.background_color`, as the showcase does
      (`connectors/native-theme-egui/examples/showcase-egui/app.rs:895-897`).
  Archived 2026-10-17 (M8 T21): ticked in be1fbf49.
- [x] [1.0] Implement the companion widget crate, `native-theme-egui-widgets`, per
      `docs/archive/todo_egui-widgets-spec.md` (rationale:
      `docs/archive/todo_egui-widgets-rationale.md`): a switch, a slider, a spinner, a
      segmented control and link wrappers. Milestone undecided; it starts after
      the connector, whose API it consumes. When it is scheduled, re-verify the
      spec against the connector as built, then write its plan.
      *Closed: done in `adf5cc80` (2026-09-28) and shipped in v0.6.0, the crate
      `connectors/native-theme-egui-widgets`; moved here on 2026-11-20 (0.7.2's documentation
      audit).*
- [x] [upstream] (backlog 2562) Possible upstream egui issue: a `Button` given `frame_when_inactive(false)`
      changes size with its state. At rest egui lays it out with
      `Frame::new().inner_margin(..)`, no stroke, and hovered or pressed with
      the full frame, whose `bg_stroke` width adds to its outer size
      (`egui/src/widgets/button.rs:364-368`, egui 0.36.2; the full frame's
      margins, `egui/src/widget_style.rs:162-165`, cancel its stroke and
      expansion, the bare margin does not), so it grows on hover by twice
      the resting stroke width less the resting expansion: by twice the
      border's width wherever a style gives the resting entry a border, as
      native-theme-egui's do where the theme's border has a width
      (`BorderEntries`, `connectors/native-theme-egui/src/style/states.rs:38-43`). `Button::selectable` (`:81`), behind `selectable_label` and
      `selectable_value`, takes the same path. The egui showcase draws its
      Ghost buttons in a style scope instead (`demo::ghost`: the full frame in
      every state, the resting fill and border colour transparent), and
      `a_ghost_button_keeps_its_size_when_hovered_and_pressed` checks it.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed upstream: egui now hides
      the frame and keeps its margin. egui 0.38.0 theme/default_style.rs (`painted_frame.invisible()`),
      widgets/button.rs; our use: egui showcase `demo::ghost`
- [x] [measure 0.8.3] (backlog 2600) **egui 0.37's submenu gap, for the facts.** A submenu opens egui's
      2.0 points from its menu's frame (`MenuConfig::submenu_gap`, new in 0.37): a
      field of the menu's configuration, not of the `Style`, so the mapping has no
      row for it, and no theme value reaches it (the connector's README says so). No
      platform fact gives a submenu's offset from its menu, and the model has no
      leaf for it. Gather it, then a model leaf (E4).
  *Closed 2026-12-23, measured (2e61d502a):* probe Q3 (K481 to K483) measured a `QMenu` submenu under
      Breeze at scale 1: under KWin Wayland it overlaps its menu by 4 px, its top edge level with the item
      that opened it; on X11 by 5 px, its first item level with the item; confirming K84 and K85. The
      model's leaf is `menu.submenu_offset`, which native-theme-egui-widgets' `menu::SubMenu` takes
      (`MenuConfig::submenu_gap`, the handed response moved down); the test
      `a_submenu_lies_where_each_session_places_kdes` lays both sessions' figures. kde-breeze's own value,
      neither session's, is the entry "kde-breeze's submenu place is neither session's" in `docs/todo.md`.
- [x] [measure 0.8.3] (limits, 2026-12-23: Below scale 1 at a scale the probes did not read, or with rows of
      another height) egui-widgets, `date_picker`, the names' row: Below scale 1 at a scale the probes did not
      read, or with rows of another height, the calendar's rows are laid at egui's row height, not at the height
      of KDE's table. Where the probes read it (167 at 0.2 to 0.4, 169 at 0.5 and 0.6, 168 at 0.7 to 0.9, for
      rows 24 high at 1 as KDE's), the calendar lays its rows at KDE's table height (193e595bb, `row_height`).
      At any other scale below 1, and under a theme whose rows are not 24 high (another font or text scale),
      KDE's table was not measured; the pen's lower row, the line, the fill's last row and the tie columns
      follow the calendar's own height (at the scales read, rows of 24 give 16 tie columns other than KDE's).
      Crate: egui; size S; checked: the reviews of round 1 (minor 4) and round 2 (item 1), test
      `below_one_the_names_row_lays_kdes_cells`; release in the sorting: 0.8.3. Entered for 0.8.3, the KDE
      release: what a measurement must settle is settled before its release (the rationale's C14).
  *Closed 2026-12-23, measured (a6665d16a):* probe Q4 (K484 to K488, 264 runs at 22 scales and six
      fonts) found the rule: KDE's table is its hint 7 (h + 6) plus what its window gains or loses by the round
      trip round(round(s Wh) / s), half up; the per-scale readings were the probes' window's (Wh 291).
      `date_picker::row_height` lays it where the theme states the rows' height, Wh the popup's height with the
      grid at its own; tests `kdes_table_takes_its_windows_rounding` and
      `below_one_the_calendar_paints_the_names_layers`.
- [x] [measure 0.8.3] (limits, design run 6: The calendar is measured at scale 1 only) style.rs,
      `TextStyle::centre_baseline`; widgets/calendar.rs: The calendar is measured at scale 1 only, the
      baseline rule at other scales on one control. K187's sizes and places are not measured at other scales
      (all sizes logical); from right to left its places and keys are (K235). K188's formula is measured at
      scales 1, 1.25 and 2 on a plain combo box (K240). Crate: native-theme, connectors; size S; checked:
      K187, K188: `kde-measure/design-run-6/` holds scale 1 only, left to right; release in the sorting:
      0.8.3. Since: kde-more.md K327 (51a324c7c) confirms K242's sizes and baselines at 1.25, 1.5 and 2 and
      right to left at 1 and 2; right to left at 1.25 and 1.5 is not measured (K327's verdict).
  *Closed 2026-12-23, measured:* K357 (probe P11) and K477 (probe Q2, a repeat) read right to left at 1.25 and
      1.5: every part mirrors (x' = 284 - x - w), baselines on K242's rule both ways; K327 the sizes at 1.25, 1.5
      and 2; K484 to K488 below 1. egui's calendar mirrors at 1, 1.25, 1.5 and 2 (test
      `right_to_left_every_part_mirrors_at_every_scale`); gpui's and iced's calendars were not checked here. K357 was read light and dark: the line and the names' ground end at device column 353 (1.25) and 424 (1.5) both ways as K334's rule gives, 7 of 7 baselines on K242's 23-high rule both ways; KQ-2.3 repeated it byte for byte.
- [x] [measure 0.8.3] (backlog 2589) **egui 0.37's rubber band, for the facts.** egui 0.37 gives a scroll
      area momentum and overscroll, `spacing.scroll.kinetic` (`decay_time` 0.5,
      `stop_distance` 0.5, `rubber_band` true; `egui-0.37.0/src/style.rs:851-884`).
      The connector leaves them at egui's values and records them in
      `connectors/native-theme-egui/mapping.toml` as unwritten, "input behaviour, no
      native leaf": no platform fact says what any platform does with momentum or
      overscroll, under reduced motion or otherwise, and the model has no leaf for
      either. The rubber band is visible. Gather the facts; then decide between
      writing `decay_time` 0 and `rubber_band` false under reduced motion, as the
      connector already writes `scroll_animation`, and a model leaf for momentum
      scrolling (`docs/archive/todo_v0.7.2_egui-0.37-rationale.md`, E4).
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 5):* K79,
      K80: no overshoot by wheel or touch pad; `layout.overscroll` `Some(false)` in `presets/kde.rs` (7a066f977),
      which the egui connector writes to `spacing.scroll.kinetic.rubber_band` (`style/base.rs`); under reduced
      motion it writes `decay_time` 0 and `rubber_band` false (`style::finish`; K110). egui's run-out after a touch
      drag, by a time constant where Qt Quick's flick slows at a constant 1500 px/s² (K80), has no field:
      limits.md's row of 2026-12-23, class U, with its `[toolkit]` entry. What is left, the other desktops' bounce
      and momentum, stands in docs/todo.md as `[measure 0.8.4] (backlog 2589)`.
- [x] [error 0.8.3] (backlog 2577) **A widget font's own family is drawn in the body's face.** The egui
      connector draws every theme font but `defaults.mono_font` in the light variant's
      `defaults.font` face, so a widget font that states a family of its own is drawn in
      the body's family. The KDE reader states `menu.font` and `toolbar.font` from
      `menuFont` and `toolBarFont`, and the Windows reader `window.title_bar_font`,
      `menu.font`, `tooltip.font` and `status_bar.font` from `NONCLIENTMETRICS`. The route
      would be a `FontFamily::Name` per family, which the connector never emits: epaint
      panics at a `Name` a style names before `set_fonts` binds it
      (`docs/archive/todo_v0.6.0_egui-connector-spec.md` §8.1, and §14 item 8, which
      records the limit). It waits for an epaint hook or a `FontId` that can name a family
      with no registered key. Ledger M9-157 carries the evidence; the egui showcase names
      the face drawn (`DrawnFamily::OtherFont`, M9c T10 fix round 1, 79769ea9).
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 5d870e3a5 (E2) gives each family,
      weight and slant that is not its chain's a `FontFamily::Name` of its own, served by a font provider the
      install plugin registers before a style names it (`native_theme_egui::fonts`), so a widget font that states
      a family of its own is drawn in it. Test `a_menu_font_of_another_family_is_the_face_the_galley_uses`.
      The showcase's names of it (egui round AG, review AF M2): `DrawnFamilies::drawn_at` names the stated
      family where the font plan has a face of it, its substitute where a `FontFamilyUnavailable` note names one,
      and the body's face only where the plan has none or the face failed epaint's parse, so Widget Info's family
      rows and the status bar name the face drawn; tests `a_widget_font_of_another_family_is_named_by_the_face_egui_draws`
      and `a_dark_family_of_its_own_is_named_by_the_face_egui_draws`, each with a fixture plan with and without
      the face.
- [x] [error 0.8.3] (backlog 2606) **A range counterpart in native-theme-egui-widgets.** egui 0.37's
      `RangeSlider` paints its handles through egui's own slider code
      (`slider_core::paint_handle`), so at rest its knobs take the rail's colour, the
      limit the widgets crate's `Slider` exists to lift for a single value; the egui
      showcase's Widget Info on the Range page says so. A range slider in the
      widgets crate would draw both knobs from `slider.thumb_color`
      (`docs/archive/todo_v0.7.2_egui-0.37-rationale.md`, E10).
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 7b6fe9d63 (E6) adds
      `slider::RangeSlider` to native-theme-egui-widgets, both knobs drawn from `slider.thumb(state)`. Test
      `the_knobs_of_a_range_fade_apart` (d5228cacc), each knob's line colour per state.
- [x] [error 0.8.3] (backlog 2613) **native-theme-egui-widgets' drop-down measures its text part with
      `ButtonStyle`'s framed margin.** `ComboBox` takes the room the frame takes as
      `button_padding` with the resting stroke and expansion applied without a
      layout shift (`connectors/native-theme-egui-widgets/src/combo_box.rs`,
      `ComboBox::show_ui`). It does not handle `visuals.button_frame == false`,
      where egui's `ButtonStyle` uses `Frame::new()` with no margin
      (`egui-0.37.0/src/theme/default_style.rs`, `StyleProvider<ButtonStyle>`). It
      also uses the resting stroke and expansion where egui uses the current
      state's; the two differ only where a theme varies them by state. Found in
      0.7.2's E-B review (2026-11-18).
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* f40021750 (E5): `scope::button_margin`
      takes no margin where `visuals.button_frame` is false and the current state's stroke and expansion. Test
      `the_drop_down_measures_its_text_in_the_frame_egui_draws`, hovered and with `button_frame` off.
- [x] [error 0.8.3] (KDE K282) egui, marks: Shift with a key is measured, MATCH, where `Rows::row`'s doc says
      "Shift with another key than Tab, not measured, acts as the key alone" (K282). Decided:
      reviews/design-batch-triage.md §3.3 item 10. Lane: egui.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* bfd5dc27c drops the "not measured"
      mark: `Rows::row`'s doc and the README say Shift with another key acts as the key alone (K282). Tests
      `alt_keys_are_left_and_shift_moves` (Shift+Down as Down) and
      `the_lists_left_and_right_with_a_current_item_do_nothing` (the showcase).
- [x] [error 0.8.3] (KDE K286) egui, verify (K355): replaced rows keep the body's scroll offset (clamped to
      the rows left); the focus coming back by Tab with no current cell makes the first enabled row's first
      cell current, unselected, and scrolls nothing; Down then selects the next row. Decided:
      reviews/design-probes-p1p8.md §3.3 item 6. Lane: egui; no file of the crate cites K355 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* e5d5f8a88. Test
      `rows_replaced_keep_the_offset_and_the_focus_back_scrolls_nothing`, both bodies (K355).
- [x] [error 0.8.3] (KDE K287) egui, marks: the row made current where every row after a removed current row
      is disabled is measured, MATCH (K287), where `Table::rows_removed`'s doc says "where every row after
      them is disabled, not measured, the nearest before them that is not". Decided:
      reviews/design-batch-triage.md §3.3 item 10. Lane: egui.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* bfd5dc27c drops the "not measured"
      mark from `Table::rows_removed`'s doc (K287) and builds the case. Test
      `a_removal_with_every_row_after_it_disabled_goes_back`.
- [x] [error 0.8.3] (KDE K289) egui, a sort or a move (M14, K289): `Table::rows_reordered`, told in the pass
      after the change with `rows_key` kept: the current item and a pending choice move with the item; nothing
      is chosen anew and nothing scrolls; shown in the showcase if its table sorts. Decided:
      reviews/design-batch-triage.md §2.3, §3.3 item 4. Lane: egui; no `rows_reordered` in the crate at
      dbdcee5bf (gpui's part is built, a04a93673, iced's 801977a41).
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 6d7aa068b adds
      `Table::rows_reordered`: the current item and a pending choice move with the item, nothing is chosen anew
      and nothing scrolls. Test `rows_reordered_move_the_current_item_and_scroll_nothing`. The showcase's table
      does not sort, so it shows nothing of it.
- [x] [error 0.8.3] (KDE K290) egui, marks: Ctrl with PageDown and PageUp is measured, MATCH (K290), where
      `Rows::row`'s doc says "Ctrl with PageDown or PageUp is not measured, the same rule applied"; the
      showcase list's Ctrl keys already match. Decided: reviews/design-batch-triage.md §3.3 item 10. Lane:
      egui.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* bfd5dc27c drops the "not measured"
      mark from `Rows::row`'s doc and the README (K290). Test
      `the_lists_eight_keys_with_no_current_item_choose_the_first_enabled_row` presses the showcase list's
      Ctrl+PageUp and Ctrl+PageDown.
- [x] [error 0.8.3] (KDE K291) egui, marks: Tab and Shift+Tab past two or more disabled rows side by side, and
      Shift+Tab wrapping onto a disabled last row, are measured, MATCH (K291), where `Rows::row`'s doc says
      "not measured, the same rule applied". Decided: reviews/design-batch-triage.md §3.3 item 10. Lane: egui.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* bfd5dc27c. Test
      `tab_passes_several_disabled_rows_as_kde_measured`.
- [x] [error 0.8.3] (KDE K293) egui, verify (K349): the showcase's `list_keys` with no current item: Left,
      Right, Ctrl+PageUp, Ctrl+PageDown, PageUp, PageDown, Down and Ctrl+Down each select the first enabled
      row; its "plain ones not measured" mark goes. Decided: reviews/design-probes-p1p8.md §3.3 item 7. Lane:
      egui; the triage's part (§3.3 item 3) is built (c2ce5bae1), and no file of the crate cites K349 at
      dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 1e75ca36b drops the "plain ones not
      measured" mark from the showcase's `list_keys`. Test
      `the_lists_eight_keys_with_no_current_item_choose_the_first_enabled_row`.
- [x] [error 0.8.3] (KDE K298) egui, verify (K354): tests of `Table::rows_removed` with blocks: the place
      above the view (the new current row n rows above it); the block starting before the current row; and the
      place past the new last row (K298: row 9 current with row 10 disabled of 12, the view at the top; K354:
      rows 20 to 29 and rows 5 to 22 of 40), which must end at the new end and leave no reveal pending; per
      pixel, in the test's own row heights: the place cut at the top is brought to the top, wholly shown
      nothing, below its bottom to the view's bottom; a fix only if one fails. Decided:
      reviews/design-probes-p1p8.md §3.3 item 3. Lane: egui; the triage's verify of X1 is built (eca82470b)
      and the probe ruling's X1 sentence (§3.3 item 4, dbdcee5bf); at dbdcee5bf K354 is cited, by its draft name, in the
      doc and the README alone, by no test.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* e5d5f8a88 ends a removal whose place
      lies past the new last row at the new end (a NaN scroll before). Tests
      `a_removal_whose_place_lies_past_the_new_last_row_ends_at_the_new_end` (K298's case, K354's blocks of 40,
      one starting before the current row) and `a_removal_in_a_view_at_part_of_a_row_scrolls_by_pixels` (per
      pixel).
- [x] [error 0.8.3] (KDE K304) egui, verify: a disabled row's icon against the row's colours (M27, K304; the
      model gives the disabled icon, K224). Decided: reviews/design-batch-triage.md §2.16, §3.3 item 9. Lane:
      egui; no file of the crate cites K304 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 66a343f65, verified, no code change.
      Test `a_disabled_rows_picture_is_qts_disabled_icon`.
- [x] [error 0.8.3] (KDE K308) egui, verify: a selected cell leaves the grid line as it is (M31, K308).
      Decided: reviews/design-batch-triage.md §2.8, §3.3 item 9. Lane: egui; no file of the crate cites K308 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 6460a3f12, verified. Test
      `a_selected_row_leaves_the_grid_as_it_is`.
- [x] [error 0.8.3] (KDE K310) egui, verify: one check at scale 2 (M33, K310), where the harness can draw at
      2. Decided: reviews/design-batch-triage.md §2.8, §3.3 item 9. Lane: egui; no file of the crate cites
      K310 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 6460a3f12: a table without the focus
      draws its hover from the Inactive group. Test `the_hover_at_scale_2_is_breezes`, seen failing without the
      change.
- [x] [error 0.8.3] (KDE K319) egui, verify: a disabled box fades as an enabled one (M41, K319), where the
      crate draws the check fade. Decided: reviews/design-batch-triage.md §3.3 item 9. Lane: egui; no file of
      the crate cites K319 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 6460a3f12, verified. Test
      `a_disabled_box_fades_as_an_enabled_one`.
- [x] [error 0.8.3] (KDE K326) egui's date picker (`date_picker.rs`, `date_picker/grid.rs`): a Sunday that is
      today keeps the holiday colour #800000, bold, where KDE's paint order puts it over today's #9b59b6;
      verify, fix if today's colour wins. Decided: reviews/design-batch-triage.md §2.17, §3.3 item 8. Lane:
      egui; no file of the crate cites K326 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 75cad18d4, verified. Test
      `a_sunday_that_is_today_keeps_the_holiday_colour`.
- [x] [error 0.8.3] (KDE K327) egui's date picker: the line under the names ends by K334's device-pixel rule,
      in place of K242's "one device pixel short at every scale"; right to left the arrows' icons are swapped.
      Decided: reviews/design-batch-triage.md §2.17, §3.3 item 8 (as gpui's item 12). Lane: egui; no file of
      the crate cites K327 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 1e798b531 ends the line under the
      names by K334's rule (test `the_names_ground_and_line_end_where_kdes_do`); d3c334bac swaps the arrows right
      to left (test `right_to_left_every_part_mirrors_at_every_scale`).
- [x] [error 0.8.3] (KDE K330) egui's date picker, verify: after a click on the month's or the year's arrow
      the focus goes to the day grid (M52, K330: KDE's press gives no widget the focus). Decided:
      reviews/design-batch-triage.md §2.17, §3.3 item 8. Lane: egui; no file of the crate cites K330
      at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 75cad18d4, verified. Test
      `a_click_on_an_arrow_leaves_the_focus_in_the_days`.
- [x] [error 0.8.3] (KDE K336) egui, verify: the widgets' number field (`spin_box.rs`) against K270 and the
      row (M58, K336; Qt Quick's `SpinBox` differs, and the crate follows Qt Widgets). Decided:
      reviews/design-batch-triage.md §2.14, §2.17, §3.3 item 9. Lane: egui; no file of the crate cites K336 at dbdcee5bf.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 47669cdb3, verified. Tests
      `an_emptied_field_keeps_escape_and_gives_the_number_back_as_the_focus_leaves` and
      `escape_in_a_dialogs_number_closes_it_and_sets_the_typed_value`.
- [x] [error 0.8.3] (backlog 2552) Map the platform font-rendering preferences (see Core API above) onto
      `Visuals::text_options` (`egui/src/style.rs:1001`) and the faces egui
      draws with. Map `font_hinting` (default `true`,
      `epaint/src/text/mod.rs:61`) from a stated no-hinting preference, and a
      stated light hint style onto each face's `FontTweak::hinting_target`
      (`epaint/src/text/fonts.rs:242`; `SmoothHinting::light`, `:340-348`) on
      the faces `fonts::font_definitions` assembles (connector spec §4.9). The
      other `TextOptions` fields and the two preferences egui cannot express
      are settled in the connector spec (§3.4, §5.10, §14 items 41–42).
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 3a874cb14 (E15) maps the
      model's `FontHinting`: `None` turns `text_options.font_hinting` off, `Slight` asks skrifa's light mode on
      the faces the connector assembles. Tests `hinting_none_turns_eguis_hinting_off` and
      `every_hinting_but_none_draws_the_same_pixels` (the decided equivalence). Antialiasing and subpixel
      order egui cannot express (mapping.md).
- [x] [error 0.8.3] (egui review AF minor 5, 2026-12-24: a Kirigami title rule under every preset)
      native-theme-egui-widgets `dialog::Dialog` (`title_line`): a title beside the close button is laid on the
      line's top and half the room it leaves, the odd point above, a whole point at every scale (kde-more.md K255,
      K269: Kirigami's title 25 high beside the 34 of the close button's box stands 5 below its top), under every
      preset, where egui's own centring would stand it on the half point. No datum of the model states this
      rule, so it is a KDE rule applied where no theme states it. Left: a datum that states the title's place
      beside the close button (core), read by the dialog where stated and egui's centring elsewhere, and the
      other presets' values where their platforms state one. Crates: native-theme and egui-widgets; size S;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG):* core round 54 states the datum (`DialogWidget::title_placement`,
      `DialogTitlePlacement::RoundedHalfUp`, kde-breeze alone), and the dialog reads it: the entry
      *(KDE K269) The egui connector's dialog* in *Closed items from Model: a dialog's title beside its close
      button (2026-12-24)* says how and by which test.
- [x] [error 0.8.3] (KDE K341) egui, the tab's focus line, where its tabs can close or elide: as gpui's
      (centred in the text rect, the label's bounding width with 0.5 each side; under an elided label the
      drawn text, D3 not copied, limits row L-6, class F). Decided: reviews/design-batch-triage.md §2.18, §3.3
      item 7. Lane: egui; no file of the crate cites K341 at dbdcee5bf.
  *Closed 2026-12-24, does not arise (egui round AG, from the audit of round 58):* no egui tab closes or
      elides: egui-widgets' `tab.rs` has no close button and no elision, and the showcase's tab focus line
      (`demo.rs` `tab_focus_line`) lays the label with `TextWrapMode::Extend`, so the label's box is its
      whole text. The case K341 reads (a closable or elided tab) has no egui counterpart to build.

### Closed items from native-theme-gpui connector

- [x] [error 0.8.3] (backlog 3815) gpui-component's `Theme::motion` (`MotionTokens`, eleven fields: four
      durations, three easings, two springs and two `Rems` travel distances,
      `src/theme/motion.rs:8-20`) stays at upstream's default, because
      `ResolvedTheme` has no motion field at all; KDE exposes
      `AnimationDurationFactor` and GNOME `enable-animations`, which
      native-theme reads only as the boolean `reduce_motion`
      (`native-theme/src/kde/mod.rs:255-261`, `src/detect.rs:768-780`). Decide
      whether native-theme should model motion — durations, easings,
      distances — which is a core-type change.
      2026-10-15: since c1208377 (M6 T5, M6-01) `apply` no longer overwrites
      `motion` with upstream's defaults: it copies the installed theme's before
      the write, as upstream's `Theme::change` leaves it (gpui-component 0.7.3
      `src/theme/schema.rs:1064-1108`), so a value the application set
      survives a theme switch; the connector still sets none.
      M8 T21 fix round 1 (2026-10-17), the duplicate rule: the lines of the entry
      "**Model motion.** The big one" (*native-theme-gpui connector*, *Follow-ups
      from the v0.5.9 showcase and contract work*; 923471e9; its "argued above"
      means its place in `docs/todo.md` at b2524822), all but its 2026-10-15 line,
      which is the line of that date above:
      **Model motion.** The big one, argued above: `Theme::motion` is a
      writable field of twelve tokens that eighteen-plus widgets read, and
      `apply` overwrites all of it with `Default::default()` because
      native-theme states no motion. KDE has `AnimationDurationFactor`,
      Windows has `SPI_GETCLIENTAREAANIMATION`, and
      `detect::prefers_reduced_motion()` already exists. A `MotionSpec` on the
      theme plus one line in `apply` would light up Checkbox, Switch, Slider,
      Accordion, Collapsible, Progress, ProgressCircle, TabBar, TabPanel,
      Carousel, the charts and the plot tooltip at once. Decide first whether
      a *theme* should carry motion at all, or whether this belongs with the
      accessibility preferences.
  *Closed 2026-12-24, decided and fixed for KDE (the model's `MotionTokens` 7b427a938; kde-breeze's `fast`
      3a94f9c84 and `standard` 7a066f977; gpui's durations 6e602f04d):* a theme carries motion:
      `ResolvedTheme::motion_tokens` (`fast`, `standard`, `emphasized`, two springs, `theme_change`), which the
      reduce-motion preference collapses or scales. kde-breeze states `fast`, Breeze's 100 ms in 10 steps, each
      from breezerc where it sets them, and `standard`, Kirigami's 200 ms `QuadInOut` (kde-more.md K49, K50, K60,
      K62), both scaled by `AnimationDurationFactor`; `emphasized` none (K58), no spring and no theme change
      (tests `breeze_s_animations_follow_breezerc_and_the_factor`, `kirigami_s_parts_take_kirigami_s_durations`,
      `breeze_s_digitized_animations_take_breezerc_s_steps`,
      `no_motion_or_an_animation_scale_of_0_removes_the_dialog_s_entrance`). gpui's `apply` installs `fast` and
      `standard` as gpui-component's `duration_fast` and `duration_normal`; its curves, springs and distances
      stay the application's, as gpui-component draws each with every duration and for many parts. What is left,
      the other platforms' tokens, stands in docs/todo.md as `[error 0.8.4] (backlog 5858)` and `[error 0.8.5]
      (backlog 5858)`.

- [x] [error 0.8.3] (backlog 4220) **A sidebar width and a tooltip delay are missing from the model.** Both
      have receivers: `Sidebar` reads the caller's own style width and falls
      back to 255px only when none is set (`sidebar/mod.rs:195-201`), and gpui
      takes a hover delay on the element carrying the tooltip
      (`gpui-pre/elements/div.rs:735`) -- but only on a tooltip set on an
      element: `Button::tooltip` goes through `Root`'s overlay, whose 500ms
      `SHOW_DELAY` is a module const (`gpui-base/tooltip.rs:14`), so for a
      button the delay has no receiver at all. `SidebarTheme` and
      `TooltipTheme` state neither, so both notes were "hardcoded" for
      something the application can partly set already. Check `platform-facts.md` for what the four
      platforms state — a hover delay at least is a documented system setting
      on Windows (`SPI_GETMOUSEHOVERTIME`).
      *GPUI Kit 0.7.3 (2026-10-14):* the Button half is no longer true. A
      Button's tooltip delay has a receiver, `Button::tooltip_show_delay`
      (`button/button.rs:422`), and the overlay's 500ms show delay and 300ms
      grace are no longer module consts but the application-wide
      `TooltipDefaults` (`gpui-base/tooltip.rs:58-108`), which a trigger's own
      delay overrides (`:227-229`). gpui's own `.tooltip()` still defaults to
      500ms (`gpui-pre/elements/div.rs:53`) and takes `tooltip_show_delay`
      (`:1708`). The 0.7.3 work's G2 closes the tooltip half with a model
      value; the sidebar width stays open.
      *G2 (2026-10-14):* the tooltip half is done. `tooltip.show_delay_ms`
      is model data (3ddfe91a), stated by `kde-breeze` 700, `adwaita` 500,
      `windows-11` 800 and `material-3` 0 from `platform-facts.md` §2.7, and
      unset on macOS and iOS, which state none. Its receivers: gpui's `apply`
      installs it as the `TooltipDefaults` show delay and `tooltip_show_delay`
      carries it to GPUI's own `.tooltip()` (0ae7be3c, b95ebe2b), egui's atlas
      writes `interaction.tooltip_delay` (73e8c5ca), iced's
      `tooltip_show_delay` is for `Tooltip::delay` (138c2674). The sidebar
      width stays open.
  *Closed 2026-12-24, fixed for KDE (`SidebarWidget::width` a8e9e118c; kde-breeze 7a066f977):* the tooltip
      half closed with G2, above. The sidebar's width is `SidebarWidget::width`, which gpui's connector hands its
      `Sidebar`; kde-breeze states 300, KPageView's flat list, fixed, as KDE's sidebar is Qt Widgets' (kde-more.md
      K116: KDE has no single number; Kirigami's `GlobalDrawer` is as wide as its content, 144 to 450) (test
      `the_small_fields_are_kde_s`). What is left, the other platforms' width, stands in docs/todo.md as `[error
      0.8.4] (backlog 4220)` and `[error 0.8.5] (backlog 4220)`.

- [x] **v0.5.9: the showcase as an application** — real chrome (the
      TitleBar as the window's title bar with menus, a toolbar sized by a new
      `geometry::toolbar`, Sidebar navigation, draggable panels, an inspector,
      a status bar) and Widget Info per widget instance, innermost wins.
      Rationale, spec and plan:
      [`todo_v0.5.9_showcase-app-rationale.md`](archive/todo_v0.5.9_showcase-app-rationale.md),
      [`-spec.md`](archive/todo_v0.5.9_showcase-app-spec.md),
      [`-plan.md`](archive/todo_v0.5.9_showcase-app-plan.md). Written 2026-09-22 at
      the maintainer's request, awaiting approval; nothing implemented.
      **Implemented 2026-09-23** (plan Tasks 1–25, from 1e159a7 on the
      v0.5.9 branch, not pushed); the three documents are archived, the spec
      with *As built* notes where the build departed from it.
- [x] Map `WidgetMetrics` → gpui-component per-widget styling — done in
      v0.5.8 for every widget with a reachable seam (`geometry` module,
      `base_layer`); the inner-element remainder is the upstream PR list
      below (v0.5.8 spec §14).
- [x] [upstream] **File the gpui-fast issue: in test mode a partly reused
      frame keeps every bound the last frame drew.** For the maintainer to
      file on longbridge/gpui-fast (an agent files nothing). Under
      `test-support`, gpui-fast 0.1.7's and 0.1.8's `finish_retained_frame`
      (`src/fast/retained.rs:1360-1371`, identical in both) copies all of
      the rendered frame's `debug_bounds` into the next frame whenever any
      subtree was reused, so
      `VisualTestContext::debug_bounds` still finds an element the new frame
      no longer draws. Our repro: five showcase tests that assert an element
      is gone failed on GPUI Fast and pass on gpui-pre (the sixth failure of
      the first GPUI Fast run, `a_checkbox_toggles_on_click_enter_and_space`,
      was our harness: its view's `on_change` changed state without
      `cx.notify()`). Our draw helpers work around it with `window.refresh()`
      before `window.draw(cx)` (`connectors/native-theme-gpui/examples/showcase-gpui/tests.rs`,
      `draw`; `connectors/native-theme-gpui/src/widgets/tests.rs`, `redraw`);
      once a release fixes it, the workaround can go (the helpers' comments
      say why it is there). Found 2026-10-12; reproduced 2026-10-14 at
      `5a719b99` (the `refresh()` taken out of `draw`: exactly these five
      fail, 178 pass). The issue, ready to paste:

      > **Title:** test-support: a partly reused frame keeps the
      > `debug_bounds` of elements it no longer draws
      >
      > gpui-fast 0.1.7 and 0.1.8 (identical at the lines below) with
      > `test-support` (through gpui-kit 0.7.3's `gpui-fast` and
      > `test-support` features), Linux.
      >
      > `finish_retained_frame` (`src/fast/retained.rs:1360-1371`) ends every
      > frame that reused a subtree by copying **all** of the rendered frame's
      > debug bounds into the new one:
      >
      > ```rust
      > #[cfg(any(test, feature = "test-support"))]
      > if window.next_frame.retained.reused_any() {
      >     // Reused subtrees do not paint, and the bounds they would have
      >     // recorded for tests to find them by are last frame's.
      >     for (selector, bounds) in &window.rendered_frame.debug_bounds {
      >         window
      >             .next_frame
      >             .debug_bounds
      >             .entry(selector.clone())
      >             .or_insert(*bounds);
      >     }
      > }
      > ```
      >
      > So once any part of a frame is reused, `VisualTestContext::debug_bounds`
      > returns last frame's bounds for an element the new frame did not draw,
      > and a test that asserts an element is gone (a hidden side panel, a
      > tab's content after a switch, a menu row that moved into the title
      > bar) fails. A reused layer range's own bounds are already carried, moved
      > by its offset, in `src/fast/layers/reuse.rs:214-220`; the copy above
      > also carries every selector outside the reused subtrees. Expected:
      > only the reused subtrees' bounds carry forward, so an element that is
      > no longer drawn has none.
      >
      > Repro: native-theme's gpui showcase
      > (https://github.com/tiborgats/native-theme, `connectors/native-theme-gpui`).
      > Its test helper `draw` (`examples/showcase-gpui/tests.rs`) calls
      > `window.refresh()` before `window.draw(cx)` as a workaround (`refreshing`
      > turns reuse off, `retained.rs:1090`, `splice.rs:302`). Without that
      > line, `cargo test -p native-theme-gpui --features gpui-fast --example showcase-gpui`
      > fails these five, which pass on gpui-pre 0.3.9 and on gpui-fast with the
      > line:
      >
      > - `the_dragged_width_survives_the_toggle`: "View > Toggle Side Panel did
      >   not hide the side panel", left `Some(Bounds { origin: Point { x: 0px,
      >   y: 72px }, size: Size { 330px × 614px } })`, right `None`
      > - `toggling_the_side_panel_mid_drag_is_safe`: "Ctrl+B did not hide the
      >   side panel", left `Some(Bounds { origin: Point { x: 0px, y: 72px },
      >   size: Size { 321px × 614px } })`, right `None`
      > - `the_inspectors_theme_tab_lays_out`: "the Theme tab still shows the
      >   Widget tab's title", left `Some(Bounds { origin: Point { x: 6px,
      >   y: 307px }, size: Size { 128px × 18px } })`, right `None`
      > - `the_status_bar_names_the_hovered_widget`: "the status bar drew None,
      >   and its hover label was laid out at Some(Bounds { origin: Point {
      >   x: 1194px, y: 8975px }, size: Size { 72px × 18px } })" (the frame drew
      >   no label, yet its bounds are found)
      > - `under_client_decorations_the_title_bar_holds_the_menus`: "a menu-bar
      >   row is drawn beside a title bar", left `Some(Bounds { origin: Point {
      >   x: 0px, y: 0px }, size: Size { 1280px × 26px } })`, right `None`

      *Closed by G3 T4 (2026-10-22, c3c1cef9), not filed:* gpui-fast 0.1.9 fixed it
      (its release notes: "remove debug bounds for elements no longer drawn", PR #74;
      the notes list it with #75, which aligns composited scroll content's bounds);
      0.1.10's `finish_retained_frame` (`src/fast/retained.rs:1372-1385`) copies
      no debug bounds forward, and `reuse_paint` copies the reused range's only
      (`src/window.rs:4134-4143`). Both draw helpers call `window.draw(cx)` alone; the five
      tests above pass on GPUI Fast without the `refresh()`. Three other tests had leaned on
      its full frame and no longer do (the controller's ruling, spec §2.3): the checkbox
      harness's `on_change` notifies its view, the loading bar's test delivers the next
      frame through `Window::simulate_next_frame`, and
      `a_target_a_recordless_frame_took_away_does_not_win_when_drawn_again` draws the full
      frame spec §2.4 asks for with its own `window.refresh()`.

- [x] [upstream] **File the gpui-kit issue: on gpui-pre a labelled `Separator`
      draws its label at the line's end.** For the maintainer to file on
      longbridge/gpui-kit (an agent files nothing). gpui-component 0.8.0's
      `Separator` lays its label out in a `justify_center` row, the label
      `mx_auto` and the line an absolute child (`src/separator.rs:79-80`,
      `:136`, `:147`). gpui-pre 0.3.9 takes taffy `0.13.0`, whose
      `distribute_remaining_free_space` gives the free space to the auto
      margins (`src/compute/flexbox.rs:1721`) and then offsets the item by the
      same free space for `justify-content` (`:1750`), so the label moves by
      the free space twice. taffy 0.14.0, which gpui-fast 0.1.10 pins
      (`=0.14.0`), sets the free space to zero once the margins have taken it
      (`:2140`), as CSS does, so GPUI Fast centres the label. gpui-component
      pins `gpui-pre = "=0.3.9"`, so no gpui-pre build can take taffy 0.14.
      Our repro: the gpui showcase's Layout page, at rest on gpui-pre, draws
      "Section Break" at content x 1169–1249 on a 938 px line that starts at
      311, where GPUI Fast draws it at 740–820 (G3 Task 9's captures,
      `docs/archive/todo_v0.7.0_code-review-findings.md`, *G3*). The screenshot scripts
      build the showcase on gpui-pre, so its screenshots show the label at
      the end. Found 2026-10-22 (G3 Task 9). The issue, ready to paste:

      > **Title:** Separator: on gpui-pre the label is drawn at the line's
      > end, not centred
      >
      > gpui-component 0.8.0 on its default core, gpui-pre 0.3.9 (taffy
      > 0.13.0), Linux.
      >
      > `Separator::horizontal().label("Section Break")` draws the label
      > flush with the line's right end. With the `gpui-fast` feature
      > (gpui-fast 0.1.10, taffy `=0.14.0`) the same separator centres it.
      >
      > The separator's row is `justify_center()` and the label `mx_auto()`
      > (`src/separator.rs:136`, `:147`). taffy 0.13.0's
      > `distribute_remaining_free_space` (`src/compute/flexbox.rs`) gives
      > the line's free space to the auto margins (`:1721`) and then, for
      > `justify-content`, offsets the item by the same free space again
      > (`:1750`): on a 938 px line with an 80 px label the label starts
      > 858 px in, where centred it starts 429 px in. taffy 0.14.0 sets the
      > free space to zero once auto margins have taken it (`:2140`), as CSS
      > does.
      >
      > Either change fixes it on gpui-pre: gpui-pre on taffy 0.14, or the
      > label without `mx_auto()`, which `justify_center()` centres on both
      > cores.

      *Closed by G4 T6 (2026-10-27, 26186e33), not filed:* gpui-pre 0.3.10 lays out on
      taffy 0.15.0, whose `distribute_remaining_free_space` leaves no free space for
      `justify-content` once the auto margins have taken it ("The auto margins have
      absorbed all of the free space, leaving none for `justify-content`", taffy
      0.15.0 `src/compute/flexbox.rs:2274-2275`, 0.15.1 `:2320-2321`), so gpui-pre
      centres the label as GPUI Fast does. The showcase test
      `the_labelled_separator_centres_its_label` finds the label's box, the one quad
      inside the Separator filled with `tokens.background` and narrower than it
      (gpui-component 0.8.1 `separator.rs:149`), and holds its centre within a pixel
      of the Separator's on both cores: in the test window, at scale 2, the Separator
      spans x 311–1270 and the label 745–836, both centred at 790.5, on gpui-pre and
      on GPUI Fast. The Linux screenshot scripts capture the Basic page, so none of
      them showed the label.

- [x] [v0.7.0] **Regenerate the gpui screenshots and review the showcase's visible
      changes.** The v0.5.9 showcase-app plan (Tasks 1–25) changed what the
      gpui showcase draws, and nobody has looked at it on screen: the plan's
      tasks lay it out headlessly and never ran
      `scripts/generate_screenshots_gpui.sh`, which is maintainer-run because
      it drives the desktop. Changes to check, by task:
      - Task 9, the toolbar: the preset Combobox and the icon-set Select have
        no literal width (they take `combo_box.min_width` and grow with their
        content, where both were 260px); the icon buttons are laid out at a
        labelled Button's height, `h_8` (2rem); on kde-breeze the items touch,
        because `toolbar.item_gap` and the toolbar padding are 0 there, and a
        vertical Separator's line overflows its 0px box. *Superseded by the
        unstated-sizes plan below:* the three theme controls moved to the
        Sidebar's header, the toolbar is padded, and the Separator is gone.
      - Task 10: the window is 1380px wide (`NAV_WIDTH` 200 + 880 for the
        page + `INSPECTOR_WIDTH` 300), with the Sidebar, the resizable panels
        and the inspector. *Superseded, then restored:* `NAV_WIDTH` was 205
        while the Mode row was a switch; with the Mode row a Select it is 200
        again, and the window 1380px. *Superseded by the showcase-layout
        plan below:* two panels, and the window 1180px.
      - Task 12: the Preferences sheet is 600px wide (`PREFERENCES_WIDTH`).
      - Task 14: page headings are sized to their text (`self_start`), not
        the page's width.
      - Task 16: List, Tree and DataTable row text takes the theme's list
        font; the alignment of the standalone outgoing Bubble (`ml_auto` in
        its block wrapper).
      - Task 18: the strikethrough sample is no longer also underlined; the
        masked sample masks only the secret, with its caption as page text.
      - Task 19: the Layout page's Settings sidebar is upstream's 250px (the
        showcase's `sidebar_width(140)`, which upstream clamped to 160, is
        gone); GroupBox content is plain text, so it takes the GroupBox's
        colour.
      - Task 20: the Dialog and the two Sheets take upstream's default sizes
        (448px, 350px); the Popover content lost its extra `p_4`; the Open
        Dialog and Click for Menu triggers take `geometry::button`; the
        Dialog's Close button sits at the footer's right; menu rows turn
        their text `accent_foreground` on hover.
      - Task 21: the HoverCard content lost its `container_margin` inset
        inside the card's own padding.
      - Task 22: the Spin card turns (a Transform indicator, drawn as a mask
        in the foreground colour) where it pulsed; choosing gpui-component's
        built-in icon set shows its icons.
      - Task 24: section headings are `text_base` (1rem), where they were
        13px.

      The v0.5.9 unstated-sizes plan
      ([archive](archive/todo_v0.5.9_unstated-sizes-and-chrome-ux-plan.md))
      changed more, again without a look on screen. Sides are top / right /
      bottom / left:
      - **The chrome.** The panel toggles are at the two ends of the status
        bar, which is taller for them (the toggles are `h_6`). The theme
        settings are labelled in the Sidebar's header. The toolbar holds
        Command Palette, Reload Theme and Preferences. The title reads
        `native-theme-gpui <version> showcase`. `NAV_WIDTH` is 200 and the
        window 1380 wide. The Sidebar's icons are `icon_size_small`. The
        Icons page has an Icon Sizes section. The Mode row is a Select
        (System / Light / Dark), like the Theme and Icon set rows; the status
        bar shows the resolved mode. On KDE, `PanelRight` is
        `sidebar-expand-right`. The vertical Separator is no longer shown
        anywhere: widget coverage counts types, not variants. *Superseded
        by the showcase-layout plan below:* the Sidebar, its header, the
        rail, the inspector panel and the second toggle are gone.
      - **Windows:** popover 15/16/17/16; dialog 24; card and group box 12;
        list rows 0/12 (were 4/12); menu rows 4/11/5/11 (were 8/11/8/11);
        tooltip 6/9/8/9; button top 5 (gpui and iced); input 5/6/6/10, its
        right side 10 → 6 (gpui and iced); select and combobox 5/–/7/12, the
        right side upstream's; the toolbar gains a 4px left padding.
      - **GNOME:** popover 8; list rows 2/2/2/2 (were 8/12); the toolbar
        loses its 47 minimum, sizes to its content and gains 6 on every side;
        status bar 6/10; dialog 32/24/24/24, and upstream also uses the top
        and bottom as the gaps between its sections and its content; select
        and combobox gain vertical 5.
      - **KDE:** dialog 10; the toolbar loses its 40 minimum and gains 6 on
        every side; status bar 3/14/2/2 (the right is the size grip's
        empty 14px); select and combobox gain vertical 6;
        the live reader's button 5 → 6.
      - **macOS:** dialog 20; toolbar 0/8/0/8; select and combobox
        horizontal becomes upstream's, with vertical 3; the live reader's
        button 12 → 8; select and combobox are 26px at scale 1 (upstream's
        `h_8`; the stated 21 cannot shrink it).
      - **Live Windows only:** reader button 12 → 11, input 12/12 → 10/6,
        menu 12 → 11, tooltip 8 → 6/9/8/9, toolbar `item_gap` 4 → 0.
      - **The colour-scheme presets** (ten at 40px, material at 64px): the
        toolbar sizes to its content, and the showcase's own toolbar padding
        applies where nothing is stated. Their dialog and status bar draw
        gpui-component's padding, where they drew 0.
      - **Every preset:** the popover and hover card, which drew 0; the
        input, select and combobox now draw their stated padding.
      - **Control heights:** the stated height at text scale 1 (the Windows
        button was 33 for 32; macOS controls at 96 DPI were 27 for 22),
        growing with the platform's line height above 1.
      - **The Textarea** keeps its own 90px, and the single-line padding is
        cleared from it.

      The v0.5.9 showcase-layout plan
      ([archive](archive/todo_v0.5.9_showcase-layout.md)) changed the
      window's shape, again without a look on screen:
      - **The frame.** The window asks for server-side decorations. On KDE,
        KWin grants them, so the title bar, the window controls, the
        corners and the shadow are KWin's decoration (Breeze by default),
        and the menus sit in a menu-bar row above the toolbar. The window
        draws gpui-component's `TitleBar` only where a compositor refuses
        (GNOME's Mutter); under KWin the Layout page shows one as a sample.
        The screenshot scripts capture the active window with
        `spectacle -a -b -n`; check that the captures hold KWin's frame, as
        whether Spectacle includes a window's decoration is its own setting.
        (Since 2026-09-27 the scripts' shared helper, `scripts/capture_window.sh`
        (then `capture_size.sh`), fails a capture no larger than the window's
        content, so one without the frame fails the script. Since 2026-09-28 it
        also makes the showcase's
        window the active one before capturing, and fails unless the window's
        content appears pixel for pixel inside the capture.)
      - **The layout.** Two panels: the side panel (`LEFT_PANEL_WIDTH`
        300) holds the Theme, Mode and Icon theme rows, a Separator and the
        inspector; the content panel has a TabBar of the pages above the
        page. The window is 1280 × 720 (1180 × 850 until 2026-09-27). The status bar has one toggle, at
        its left end. The Layout page shows an expanded and a collapsed
        `Sidebar`.

      *GPUI Kit 0.8.1 (2026-10-27, G4):* the screenshots the release asset run
      changes. Every committed gpui, iced and egui screenshot is still
      v0.6.1's (`docs/assets/PROVENANCE.toml`, commit `8db3da0e`), and each
      Linux capture of G4's parity run differed from the committed PNG, so the
      run replaces all of them; material-3's are written as new
      `linux-material-3-*` files, since the preset was renamed and the
      committed ones are still `linux-material-*`. Of what G4 itself changed:
      - The Layout page's labelled Separator now has its label centred on the
        line on gpui-pre as well (gpui-pre 0.3.10 lays out on taffy 0.15).
        No screenshot shows it: every capture path passes `--tab basic`.
      - The parity run moved nothing against the iced and egui showcases but
        six status-bar keys that differed at M9x and agree now: material-3's
        status bar y and height and its toggle's x and y, and
        catppuccin-mocha's toggle x and y.
      - The ColorPicker's hex text, where a channel rounds differently
        (gpui-base 0.8.1 rounds each channel, `color_picker.rs:71`), is on the
        Inputs page, which no screenshot shows either.
      *Closed 2026-10-27 by `b933efe0` (the v0.7.0 release asset run, captured from
      `bcde8141`):* every gpui, iced and egui screenshot regenerated, 12 per toolkit,
      and looked at, each Linux one beside its iced and egui counterpart: the KWin
      frame is in every Linux capture, the title reads "native-theme-gpui 0.7.0
      showcase", the parity step found 887 differences, all excepted. The gpui
      showcase's other ten pages were captured under kde-breeze light and looked at:
      the labelled Separator's label is centred, the Layout page shows the expanded
      and the collapsed `Sidebar` and the TitleBar sample, the masked label masks only
      the secret, the Icons page has its Icon Sizes section, the Textarea keeps its
      90px. What only opens on input (the
      Dialog, the two Sheets, the Popover, the HoverCard, the menus' hover colours)
      was not opened on screen; that look is the open `[v0.7.x]` entry *gpui
      showcase: look at the overlays that open on input*.

- [x] [upstream] **`unicode-properties` back to 0.1.4 when gpui-fast-web
      unpins it.** gpui-fast-web 0.1.7, GPUI Fast's wasm platform crate, asks
      for `unicode-properties = "=0.1.3"`, and a lockfile resolves every
      target, so since the connector's `gpui-fast` feature (v0.7.0) the
      workspace's Cargo.lock holds 0.1.3 (it was 0.1.4) for every user of it:
      gpui-pre-web and `rustybuzz`, which the usvg of gpui-pre and of
      gpui-component's resvg depend on (`cargo tree --workspace -i
      unicode-properties --target all`, 2026-10-14; native-theme's own resvg
      has no text support and does not reach it). Once a gpui-fast-web
      release drops the exact pin, `cargo update -p unicode-properties` and
      check the lockfile is back on 0.1.4.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* gpui-fast-web 0.1.10 still pins
      `unicode-properties = "=0.1.3"`, so the lockfile stays on 0.1.3.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* gpui-fast-web 0.1.12 still pins
      `unicode-properties = "=0.1.3"` (`Cargo.toml:53-54`), so the lockfile stays on
      0.1.3.
  *Closed 2026-11-17 in cdd0c3c9:* gpui-fast-web 0.1.15 asks for
  `unicode-properties = "0.1.3"` without the exact pin (its `Cargo.toml:53-54`; 0.1.12
  `"=0.1.3"`); `cargo update -p unicode-properties` moved the lock from 0.1.3 to
  0.1.5, for gpui-pre-web 0.3.12 and rustybuzz 0.20.1; the checks D.6 names passed.
- [x] [1.0] (backlog 2674) **For M6: two defects in gpui's pressed button fill, shown by
      `macos-tahoe`** (M2a Step 9). macOS 26 draws the push button in a
      translucent fill, `#00000014` / `#ffffff14` (`docs/platform-facts.md:1177`),
      and no source gives its pressed fill, so the connector derives one.
      (1) `tc.button_active = tc.button.blend(tc.secondary_active)`
      (`connectors/native-theme-gpui/src/colors.rs:355`): `Hsla::blend` keeps
      the base's alpha, so a translucent layer over a translucent base is not
      composited (alpha 0.0784 where source-over gives 0.1507). (2)
      `derive::active_color` lightens a near-black base multiplicatively
      (`derive.rs:40-49`), which leaves pure black unchanged: in macos-tahoe
      light the pressed fill equals the idle fill, so pressing shows no
      change. The gpui contract excepts macos-tahoe for both
      (`contract.rs`): `PRESSED_OVER_TRANSLUCENT` fails once (1) is fixed,
      `DERIVED_PRESSED_FILL` once the pressed fill is opaque or stated. The
      hover fill is not affected: `macos-tahoe` states `macos-monterey`'s
      opaque `button.hover_background` (`#e0e0e5` / `#444446`), carried and
      marked "no macOS 26 source" (`docs/platform-facts.md:1192` is ❓; the
      inherited window colour is a wrong safety net,
      `docs/inheritance-rules.toml:167`), so the contract's check that a
      `TRANSLUCENT_BUTTON_FILL` combination's hover layer is opaque holds
      for that stated value.
      (1) fixed (M6 T9, 2026-10-15): `colors::over` composites the pressed
      layer source-over, so macos-tahoe light's `button_active` covers
      0.1507 (`pressed_fill_over_a_translucent_fill_is_source_over`), and
      the contract's `PRESSED_OVER_TRANSLUCENT` exception is gone. (2) stays:
      `DERIVED_PRESSED_FILL` still holds, the pressed fill is derived and
      translucent on both variants.
      M8 T21 fix round 1 (2026-10-17): no longer for M6, which closed on
      2026-10-16; it stays [1.0], with no milestone of the review assigned.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The pressed fill is now stated
      by both macOS presets and taken as stated; (1) was fixed before. gpui colors.rs `button_active_bg`;
      macos.md row 10 FIXED ALREADY; both contract exceptions are gone
- [x] [upstream] (backlog 2954) **File the gpui-fast issue: gpui-fast-macros 0.1.20 needs Rust 1.100
      and declares no `rust-version`.** For the maintainer to file on
      longbridge/gpui-fast (an agent files nothing). gpui-fast-macros 0.1.20 calls
      `str::trim_prefix` (`src/derive_inspector_reflection.rs:169`), which Rust 1.99.0
      refuses as unstable (E0658, `trim_prefix_suffix`; measured on gpui-pre-macros
      0.3.15's same call, `connectors/native-theme-gpui/Cargo.toml`, the comment on
      `rust-version`) and 1.100.0 builds, while its manifest declares no
      `rust-version`; 0.1.19 does not call it. gpui-fast 0.1.16, 0.1.17 and 0.1.19
      require `^0.1.16`, `^0.1.17` and `^0.1.19` of it, which 0.1.20 meets, so a fresh
      resolve of GPUI Kit 0.10.0 or 0.11.0 on GPUI Fast takes it and fails below Rust
      1.100 (measured on 0.10.0 with Rust 1.95.0 while 0.8.1 was specified); with
      gpui-fast-macros held at 0.1.19 it builds. Found 2026-12-01 (0.8.1). The
      request, a draft not sent without the maintainer's approval:

      > **Title:** gpui-fast-macros 0.1.20 needs Rust 1.100 but declares no
      > `rust-version`
      >
      > gpui-fast-macros 0.1.20 calls `str::trim_prefix`
      > (`src/derive_inspector_reflection.rs:169`), stable since Rust 1.100, and its
      > manifest declares no `rust-version`. gpui-fast 0.1.16 to 0.1.19 accept it
      > (`^0.1.16` and the like), so a fresh resolve of an earlier GPUI Kit on GPUI
      > Fast fails on an older toolchain with an unstable-feature error instead of
      > Cargo's version-aware resolution keeping 0.1.19. Could gpui-fast-macros
      > declare its `rust-version`, or keep such a change out of a patch release?

      *GPUI Kit 0.13.0 (2026-12-09):* gpui-fast-macros 0.1.22 calls
      `line.strip_prefix(' ').unwrap_or(&line)` in its place (gpui-fast-macros 0.1.22
      `src/derive_inspector_reflection.rs:170`) and still declares no `rust-version`;
      gpui-fast 0.1.22 requires `^0.1.22` of it. gpui-pre-macros 0.3.16 still calls
      `line.trim_prefix(' ')` (`src/derive_inspector_reflection.rs:169`). The 0.13.0
      release notes say "Rust 1.100 is the minimum" (#4332). Whether 0.1.22's closure
      builds below Rust 1.100 was not measured. The draft above is about 0.1.20 and
      the resolve of an earlier GPUI Kit, and is unchanged.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Touches only connector releases
      on GPUI Kit 0.10.0 and 0.11.0; ours now requires 1.100 itself. Upstream still declares no
      `rust-version`, and the request is unsent. native-theme-gpui Cargo.toml `rust-version = "1.100.0"`;
      gpui-fast-macros 0.1.22 no longer calls the function. The released 0.7.2 and 0.8.0 stay as they are on
      crates.io
- [x] [error 0.8.3] (KDE K279) gpui's "not measured" for M4, whether a model view acts as the item widget,
      becomes measured: the item widgets' rules hold for model views (K279, 53 of 53 pairs), cited where the
      crate's docs and limits rows say it. Decided: reviews/design-batch-triage.md §3.2 item 14 (marks). Lane:
      gpui; no file of the crate cites K279 at 5c65addd4.
  *Closed 2026-12-24, fixed:* the crate cites K279 where it said "not measured" (6e71f064b):
      `widgets/current_item.rs`'s module doc gives the rules as measured the same on `QListView` and
      `QTableView` over a model (K279), and no "not measured" on model views is left in the crate or its README
      (grep, gpui round 26). A text; no test applies.
- [x] [error 0.8.3] (KDE K308) gpui, verify: a selected cell leaves the grid line as it is (M31, K308); the
      core's citation is built (7d3a45cdb). Decided: reviews/design-batch-triage.md §2.8, §3.2 item 13. Lane:
      gpui; no file of the crate cites K308 at 5c65addd4.
  *Closed 2026-12-24, fixed:* e5c01115f; test `a_selected_row_leaves_the_grid_line_as_it_is`
      (`widgets/tests/tables.rs`): focused and not, every cell of a selected row keeps its `list.grid_color`
      line down its right edge and along the row, and no line of another colour lies on it.
- [x] [error 0.8.3] (gate 1 item 2b) gpui, the routes of the Basic page's spinner and focus frames: the core
      applied the work folder's `prep/spinner-homes-of-showcase-elements.patch` to `docs/showcase-elements.toml`
      (the four model-only homes `spinner.kind`, `room`, `period_ms` and `fade`, and the Spinner element's homes
      with them). egui's showcase tests (489) and iced's (297) pass on it; gpui's
      `every_listed_leaf_has_a_route` fails on the four (`basic.spinner.indicator`: no route; the spinner's Widget
      Info in `info/feedback.rs` writes `room` and `period_ms` as text, not as routes of `info::leaves::how`), and
      on the focus frame's homes iced's b096b52ab listed (`list.item_focus(FOCUSED)` on `basic.list.row_1` and
      `basic.table.row_1`, `list.item_focus(FOCUSED|DISABLED)` on `basic.list.row_3`: fill, line colour and
      width, the four margins, corners: 24 more). Lane: gpui; route the 28 homes the test names.
  *Closed 2026-12-24, fixed:* the spinner's routes in 666092b72 (`spinner.kind`, `room` and `period_ms` in the
      showcase's `info/leaves.rs`; `spinner.fade` named not drawn, with its own class E row and entry) and the
      24 focus-frame homes in d77afc3f4; test `every_listed_leaf_has_a_route` (examples/showcase-gpui/tests.rs)
      passes on the elements file of 6416aadb0 (run in gpui round 26).
- [x] [error 0.8.3] (KDE K326) gpui's date field (`date_field.rs`): a Sunday that is today keeps the holiday
      colour #800000, bold, where KDE's paint order puts it over today's #9b59b6; verify, fix if today's
      colour wins. Decided: reviews/design-batch-triage.md §2.17, §3.2 item 12. Lane: gpui; no file of the
      crate cites K326 at 5c65addd4.
  *Closed 2026-12-24, fixed:* e67009e1c; test `a_sunday_that_is_today_is_bold_in_the_holiday_colour`
      (`widgets/tests/date_field.rs`): today's Sunday in the holiday colour (K326's #800000), bold, chosen or
      not.
- [x] [error 0.8.3] (KDE K341) gpui's `tab_bar.rs`, the tab's focus line: with a close button it is centred in
      the text rect (x 8, width W - 36), not in the tab; its width is the label's bounding width with 0.5 each
      side; under an elided label it spans the text that is drawn (KDE's line past the label into the next tab
      is a KDE defect, D3, not copied: limits row L-6, class F, which limits.md does not hold yet). Decided:
      reviews/design-batch-triage.md §2.18, §3.2 item 11. Lane: gpui; no file of the crate cites K341 at 5c65addd4.
  *Closed 2026-12-24, fixed in part, the rest no longer true:* the line's width, the label's box with half the
      line's width past it on each side, by the tests `a_keyboard_focused_tab_draws_the_line_under_its_label`
      and `below_scale_one_the_tabs_line_is_one_device_row_at_the_scale` (`widgets/tests/tab_underline.rs`, the
      latter on K341's box); gpui's `widgets::TabBar` draws no close button and never elides a label (its doc;
      27364ebb8), so the text rect a close button narrows and the elided label do not arise. limits.md still
      holds no row L-6 (class F) for KDE's line past an elided label.
- [x] [error 0.8.3] (backlog 3664) kde-breeze states `button.hover_background = "#93cee9"` in both modes
      under a `#fcfcfc` label in dark mode: 1.67:1 (the pressed pair is 2.43
      in light mode). platform-facts records the KDE source as "`[Colors:Button]
      DecorationHover` **blend**" (`platform-facts.md` §2.3, the button's
      `hover_background` row, before M8 T15), and `#93cee9` is
      the raw `DecorationHover`, which Breeze paints as an outline — so the
      preset may be recording the unblended colour as a fill. Found 2026-09-21
      by the iced contrast report; for `preset-validator` to judge. The same
      report shows `solarized` (both modes) and `tokyo-night` light with *idle*
      button labels at 3.6–4.1:1.
      *M2e fix round 1 (2026-10-11):* the same unblended `#93cee9` is
      kde-breeze's `checkbox.hover_background`, `scrollbar.thumb_hover_color`,
      `slider.thumb_hover_color` and `combo_box.hover_background` in both
      modes and `list.hover_background` and `sidebar.hover_background` in
      light; dark's list and sidebar hover is `#2e4a5e`. The facts cells
      give no colour: "`[Colors:View] DecorationHover` blend"
      (`docs/platform-facts.md:1379`, `:1435`), "(Breeze src) thumb hover"
      (`:1306`). `segmented_control.hover_background` and
      `expander.hover_background` (`#dee0e2`, dark `#31363b`, which is no
      BreezeDark colour) have no facts row. Values unchanged until a source
      gives them.
      M8 T21 (2026-10-17): since M8 T15 that row's KDE cell
      (`docs/platform-facts.md:1192`) reads "← `background_color`: no hover
      fill" (breezehelper.cpp:693-707), hover being the `Highlight` outline;
      the button's `#93cee9` is listed in *Presets: values the M8 T15
      platform-facts rows disagree with* ("From M8 T15 (2026-10-17)", fix
      round 2).
      M8 T21 fix round 1 (2026-10-17): the button half is fixed: since
      dc1b81aa (M8 T16) kde-breeze's `button.hover_background` is the rest
      fill, `#fcfcfc` / `#292c30` (`kde-breeze.toml`
      `[light.button] hover_background`, `[dark.button] hover_background`), §2.3's "no
      hover fill". `#93cee9` stays in `checkbox.hover_background`,
      `scrollbar.thumb_hover_color`, `slider.thumb_hover_color` and
      `combo_box.hover_background` in both modes and in light's
      `list.hover_background` and `sidebar.hover_background`; *Presets: values
      the M8 T15 platform-facts rows disagree with* lists the checkbox's, the
      slider's and the combo box's, and the scroll bar's only as the source of
      `thumb_active_color`, so the list and sidebar hovers and the solarized
      and tokyo-night label contrasts are this entry's alone.
      M8 T21 fix round 1 (2026-10-17): the
      `segmented_control.hover_background` `#dee0e2` / `#31363b` above is also
      in *M6 close (2026-10-16): items carried to M7, M8, M9a and the
      presets*, "Presets (kde-breeze), found by M6 T16b's", and in *Presets:
      values the M8 T15 platform-facts rows disagree with* (kde-breeze,
      §2.25).
      *Issue #4 (0.7.1, 2026-11-14, abb3b761):* the list half is fixed: `list.hover_background`
      is Breeze's `Highlight` at alpha 0.3, #3daee94d in both modes
      (`docs/platform-facts.md:1435`; `kde-breeze.toml` `[light.list] hover_background`,
      `[dark.list] hover_background`), not #93cee9 / #2e4a5e. `sidebar.hover_background`
      keeps #93cee9 / #2e4a5e: its source is Kirigami, which was not read. The
      checkbox's, slider's and combo box's #93cee9 wait for Breeze's hover outlines
      (*KDE: what a Qt application under Breeze shows that native-theme does not
      (issue #4)*, "What Breeze draws that the model has no field for"). The solarized
      and tokyo-night label contrasts stay this entry's.
      *0.7.2 (2026-11-18):* the check box's and the combo box's #93cee9 are gone; the
      slider's and the sidebar's stay.
      *Issue #4's leftovers (0.7.2, 2026-11-20, 38ba86af):* the slider's #93cee9 is gone
      (`docs/issues/0004_kde-leftovers-rationale.md` E8: its hover is the handle's
      outline); the sidebar's stays.
  *Closed 2026-12-24, fixed (180baafd2, 0495733df, 8b4b4ef52):* the last `#93cee9`, kde-breeze's sidebar hover, is a
      hovered list row's, Highlight at 0.3 as Qt's raster lays it with a line of Highlight at 0.8 (kde.md U21:
      KDE's sidebars are item views), derived from the user's scheme (8b4b4ef52) (test
      `a_focused_view_s_hovered_row_is_qt_s_raster_pixel`). The solarized and tokyo-night button labels are those
      palettes' own colours (backlog.md's row).
- [x] [error 0.8.3] (backlog 3732) The progress bar's fill on its track is below AA on 32 of 34 (the iced
      contract, measured 2026-10-11: macos-tahoe light 1.02, adwaita light
      1.21; material-3 is the exception). It is the platform's own accent-on-muted
      pair, emitted exactly — an indicator, not text — but it is the first
      thing that looks like a bug when the showcase is opened.
  *Closed 2026-12-24, fixed for KDE (180baafd2):* kde-breeze's progress track is Breeze's faint groove,
      #d2d3d5 / #3e4144 (kde.md D17), not the secondary text's grey (test `derivations_on_breeze_s_own_settings`, the
      kde-breeze snapshots). The other desktops' tracks, the rows backlog.md names (gnome.md 3.8, macos.md 100, 101),
      are `[error 0.8.4] (backlog 835)`'s.
- [x] [error 0.8.3] (backlog 3737) No bundled preset states `segmented_control.background_color`, so it
      inherits the window background — the colour gpui-component fills the
      *selected* segment with. Since v0.5.9 maps the segmented track from that
      field, track and selected segment are one colour until the presets state
      the platform's track.
  *Closed 2026-12-24, fixed for KDE (180baafd2, 20011d9a0):* kde-breeze's segmented control has no track, as
      kirigami-addons' `SegmentedButton` has none (kde-more.md K18; kde.md D8, U22 and U84 settled by the rationale's
      C12, kde-more.md O2): the track's fill and line are none and its padding 0; each segment fills itself with the
      Window set's background, #eff0f1 / #202326 (K20), a selected one with its BackgroundAlternate, #e3e5e7 /
      #292c30, in a DecorationFocus line (K21, K24), so the track and the selected segment are no longer one colour
      (tests `the_room_the_exceptions_call_unstated_is_kde_s` and the kde-breeze snapshots,
      `each_scheme_s_theme_is_its_snapshot`). What is left stands in docs/todo.md as `[error 0.8.4] (backlog 3737)`,
      the macOS presets' track, and `[error 0.8.5] (backlog 3737)`, ios-13's.

- [x] [measure 0.8.3] (backlog 3649) 174 of 512 text-on-background pairs sit below WCAG AA across the 16
      presets in both modes (measured 2026-09-20, before macos-tahoe; 16
      presets; alpha composited; on 2026-10-11 the gpui contract test
      `no_pair_contrasts_worse_than_the_platforms_own` prints 284 sub-AA lines
      over a larger pair set, 23 asserted pairs and the reported ones × 34
      combinations, so the two counts are not comparable). Most are
      the platform's own choice — macOS ships `success_color = "#34c759"` with
      white text at about 2.2:1 — and the connectors must not override a
      platform. But some look like preset data errors rather than platform
      facts, and `preset-validator` should judge them: `material-3` light and
      dark give `tab.active_text_color` and `tab.active_background` values
      that leave the label on its own fill, and `nord` dark puts
      `input.placeholder_color` at 1.36 against the field. The contrast test
      added in v0.5.9 prints the whole list on every run, so it stays visible.
  *Closed 2026-12-24, settled for KDE (core round 50, computed from the snapshots
      `native-theme/tests/snapshots/kde-breeze.{light,dark}.json`, WCAG 2 contrast, a translucent colour laid over
      its background):* of 60 text-on-background pairs of kde-breeze's colour roles (each surface's text and muted
      text on its fill, selection and accent text on their fills, each status role's text on its fill and its
      standalone colour on the window and the view, the link, the visited link, the disabled text and the caret
      on the window and the view), 33 sit below 4.5 (21 light, 12 dark). Each is Breeze's own scheme colour as the
      preset cites it (the muted text, #ffffff / #fcfcfc on #3daee9 at 2.49 / 2.43, the standalone status colours,
      the links, the disabled text), or the status text the model's required defaults give where Breeze has no
      such pair (error 4.26, success 2.87, info 2.49, `RequiredValue::DEFAULT_*_FOREGROUND`, KDE spec §2.1). None
      is a preset data error; the connectors must not override them. The other presets' part stands as
      `[measure 0.8.4] (backlog 3649)` and `[measure 0.8.5] (backlog 3649)`.
      *Core round 51 (2026-12-24), the review of round 50 (S4):* this settles kde-breeze's colour roles alone. The
      entry's own examples are widget-level pairs (a tab's label on its fill, a field's placeholder on the field),
      which round 50 did not compute for kde-breeze; that part stands open as `[measure 0.8.3] (backlog 3649)`,
      and the bundled palettes' part (`nord`'s placeholder at 1.36) is filed again in the 0.8.4 entry.
- [x] [measure 0.8.3] (backlog 3649) kde-breeze's widget-level text pairs below WCAG AA: core round 50 computed
      the 60 pairs of its colour roles alone (docs/archive/todo_closed.md), while the entry's examples of a data
      error are widget-level: a tab's label on the tab's fill (`tab.label` on `tab.tab`, each state), a field's
      placeholder on the field (`input.placeholder` on `input.field`). Left: every text-on-fill pair the model
      states for kde-breeze, light and dark, at each state a rule names (a widget's label on its part's fill, a
      translucent fill laid over the surface below it), each pair below 4.5 judged as Breeze's own colour or a
      preset data error. Crate: native-theme; size S; checked: the colour roles' computation (core round 50), the
      review of core round 50 (S4); release in the sorting: 0.8.3.
  *Closed 2026-12-24 (core round 52, computed by a Python script over the snapshots
      `native-theme/tests/snapshots/kde-breeze.{light,dark}.json`, no Rust; the script and its 590 lines of output:
      scratch-keep `todo_v0.8.3_correct-values/reviews/core52-contrast/`; the calendar's, the menu's section label
      and the window title added in core round 53, the review of round 52, S1, by `s1_pairs.py` over the same
      snapshots, scratch-keep `todo_v0.8.3_correct-values/reviews/core53-contrast/`):* each widget's text part laid on the
      stack of its own fills (the list's label on its view, row and highlight; a menu's on its panel and item; a
      tab's on its bar and tab; a text without a fill of its own on the window, a rich text's on the view; a
      progress bar's beside its groove, K237), each part evaluated at rest and at every state set a rule of those
      parts names, for every variant a rule names, a translucent fill laid over what is below it and a
      translucent text colour over its ground; WCAG 2 contrast. Round 52's script: 292 rows light and 292 dark, each a pair at one state set and
      variant: 127 and 116 of them below 4.5, of those 85 and 85 a disabled widget's text, which WCAG 2 (1.4.3) does not hold to a ratio: of their 15 text colours as shown,
      12 stand in kde.md, kde-more.md or platform-facts.md as measured or sourced, and 3 are such a colour at the
      opacity the preset cites (a switch's label at 0.6, qqc2-desktop-style's `Switch.qml`; the dark menu
      shortcut at `MENU_SHORTCUT_ALPHA`) laid over the window or the menu. The
      lowest ratio of each pair, enabled, light / dark:

      | pair | light | dark |
      |---|---|---|
      | `button.label` on `body` | 2.49 (`Primary`) | 2.43 (`Primary`) |
      | `input.placeholder`, `text_area.placeholder` on `field` | 4.21 | 7.62 |
      | `input.helper_text`, `text_area.helper_text` on the window | 3.69 | 6.64 |
      | `input.text`, `text_area.text` on `field` | 15.21 | 17.68 |
      | `link.label` on `container` | 3.77 (rest, hover), 4.09 visited | 1.77 pressed, 3.38 visited |
      | `list.item_label` on `container`, `row`, `highlight` | 2.07 (selected and hovered), 2.49 selected | 2.02, 2.43 |
      | `sidebar.item_label` on `container`, `item` | 2.07, 2.49 | 2.02, 2.43 |
      | `menu.item_label` on `panel`, `item` | 2.49 pressed | 2.43 pressed |
      | `menu.shortcut` on `panel`, `item` | 1.92 pressed | 1.88 pressed |
      | `menu_bar.item_label` on `bar`, `item` | 2.49 hover, open | 2.43 hover, open |
      | `tab.label` on `bar`, `tab` | 9.08 | 10.77 |
      | `toolbar.button_label` on `bar`, `button` | 9.13 | 8.04 |
      | `combo_box.label` on `field`; `item_label` on `list`, `item` | 11.49; 10.85 | 8.00; 9.26 |
      | `segmented_control.label` on `track`, `segment` | 12.04 | 13.67 |
      | `list.header_label` on `container`, `header` | 12.47 | 9.66 |
      | `message.label`, `tag.label`, `badge.label` on `container` | 10.33, 10.49, 6.55 | 10.79, 8.87, 7.53 |
      | `breadcrumb.item_label` on `container`, `item` | 14.20 | 16.10 |
      | `expander.header_label`, `group_box.title` | 13.33, 13.92 | 15.39, 16.14 |
      | `checkbox`, `radio`, `switch` and `progress_bar` labels, `calendar.title` on the window | 13.33 | 15.39 |
      | `status_bar.label`, `popover.text`, `tooltip.text`, `dialog.title`, `dialog.body` | 13.33 to 15.21 | 13.67 to 17.68 |
      | `rich_text.code_label`, `number`, `quote_label` on the view | 15.21 | 17.68 |
      | `calendar.holiday` on the view | 10.95 (on #ffffff) | 1.66 (on #141618) |
      | `calendar.holiday` on `refused_day_fill`, `refused_day_hover_fill` | 9.87, 10.95 | 1.67, 1.64 |
      | `calendar.holiday` on the selection | 4.40 (on #3daee9) | 4.40 (on #3daee9) |
      | `menu.section_label` on `menu.panel` | 5.47 | 8.53 |
      | `window.title` on `window.title_bar` | 11.49 | 13.67 |

      The enabled rows of round 52 below 4.5 hold 14 (light) and 10 (dark) pairs of a text part and a colour pair,
      7 and 5 distinct colour pairs (recounted in core round 53 from `enabled-below.tsv`).

      Each enabled pair below 4.5 is KDE's own colour or, for `Primary`, the preset's construction from them, none a preset data error: the selection's and the accent's
      pair, Highlight #3daee9 with HighlightedText #ffffff / #fcfcfc (a selected row, a pressed menu item, a
      hovered or open menu bar title: platform-facts.md §2.6, §2.15), a selected row under the pointer in
      #44bfff (measured, K478 and K479; `Highlight.lighter(110)` a fit, not read, K478), the shortcut at 0.7 of the
      label's colour (`MENU_SHORTCUT_ALPHA`, platform-facts.md §2.6, measured 178/255), the placeholder in the
      View set's ForegroundInactive #707d8a (platform-facts.md §2.4), the helper text #707d8a / #a1a9b1 (K333,
      measured), the links #2980b9 and #9b59b6, the scheme's `[Colors:View]` ForegroundLink and ForegroundVisited
      (platform-facts.md §2.28), and the pressed link #0e4d79 in dark, `Qt.darker` of #1d99f3 (kde.md D11: a sourced
      choice, Kirigami's `LinkButton`, not a measurement). The `Primary` button is the preset's own construction,
      not a measured KDE colour: platform-facts.md §2.3 ("Breeze has no primary-button variant"; its fill is the
      accent, its text the accent's text), the same pair. The calendar's holiday #800000 below 4.5 (dark on the
      view 1.66, on the refused day's fills 1.67 and 1.64; on the selection 4.40 in both schemes) is KDE's measured
      colour: K187 (Sunday #800000 on #ffffff / #141618 in both schemes, also chosen, on #3daee9), K236 (a refused
      day keeps its text, a Sunday's #800000) and K326 (a chosen Sunday that is today, #800000 on #3daee9). Not computed: `menu_bar.item_label` at rest (no
      colour stated: the toolkit's own) and `badge.label` without a variant (a badge always has one); the icons
      and glyphs (not text). So the connectors must not
      override these pairs. The other presets' part stands as `[measure 0.8.4] (backlog 3649)` and
      `[measure 0.8.5] (backlog 3649)`.
- [x] [error 0.8.3] (KDE K302) gpui, marks: scale 2, light and right to left (M1, M2, M3, K302) are
      measured, MATCH, where the crate says not measured; not measured stays scale 1.25, and light and right
      to left for M4 to M26 but M8 and X1. Decided: reviews/design-batch-triage.md §3.2 item 14. Lane: gpui;
      no file of the crate cites K302 at 5c65addd4.
      *gpui round 26 (2026-12-24):* `widgets/current_item.rs` cites K302 for scale 2, light and right to left.
      Left: the crate does not say that scale 1.25, and light and right to left for M4 to M26 but M8 and X1,
      stay not measured.
  *Closed 2026-12-24, fixed (gpui round 27):* `CurrentItem`'s doc (`widgets/current_item.rs`) now says the rules
      are not measured at scale 1.25, nor in light and right to left beyond the cases K302 names. A doc entry: no
      test.
- [x] [error 0.8.3] (KDE K310) gpui, verify: one check at scale 2 (M33, K310: the model's 1 logical px line
      and the table's 0.5 logical inside stroke), where the harness can draw at 2; the core's citation is
      built (7d3a45cdb). Decided: reviews/design-batch-triage.md §2.8, §3.2 item 13. Lane: gpui; no file of
      the crate cites K310 at 5c65addd4.
      *gpui round 26 (2026-12-24):* the list's hover line at scale 2 is tested against K310, light and dark,
      focused and not (test `a_hovered_rows_line_is_breezes_at_scale_two`, `widgets/tests/lists.rs`, official
      GPUI only, db50bdc7f). Left: the table's 0.5 logical inside stroke at scale 2 has no test.
  *Closed 2026-12-24, fixed (gpui round 27):* the table's part is tested: test
      `an_unfocused_tables_hovered_cell_is_breezes_at_scale_two` (`widgets/tests/tables.rs`, official GPUI only:
      at scale 2 in a table without the focus the hovered cell's edge pixel is #cae4f6 light and #1a3b4d dark, its
      fill #ecf5fb and #16232b, K310's); `a_hovered_rows_line_is_breezes_at_scale_two` rerun, passing.
- [x] [error 0.8.3] (KDE K327) gpui's date field: the line under the names ends by K334's device-pixel rule,
      in place of K242's "one device pixel short at every scale"; right to left the arrows' icons are swapped.
      The limits part is built (3be0e7923). Decided: reviews/design-batch-triage.md §2.17, §3.2 item 12. Lane:
      gpui; no file of the crate cites K327 at 5c65addd4.
      *gpui round 26 (2026-12-24):* the names' line by K334's rule is built (test
      `the_names_end_follows_k334_at_every_scale`, `widgets/tests/date_field.rs`, e67009e1c). Left: right to
      left, `right_to_left_the_calendar_is_mirrored` asserts the arrows' places and actions swapped, not their
      icons.
  *Closed 2026-12-24, fixed (gpui round 27):* right to left the icons are asserted swapped: test
      `arrows_by_name_and_the_fallback_without_them` (`widgets/tests/date_field.rs`, `by_name`: right to left the
      year's and month's back buttons hold `arrow-right-double` and `arrow-right`, the on buttons `arrow-left` and
      `arrow-left-double`); `the_names_end_follows_k334_at_every_scale` and
      `right_to_left_the_calendar_is_mirrored` rerun, passing.
- [x] [error 0.8.3] (gpui audit, row 1, `reviews/audit-none-gpui.md`) The gpui connector's check box, radio button,
      switch and segmented control take no Enter, which goes on to the dialog (K177, K234), under every preset
      (`widgets/checkbox.rs` `space_only`, `widgets/switch.rs`, `widgets/segmented.rs`). Left: a datum for these
      controls' interaction (core), then the rule only where it is stated; under `None` gpui-base's own, Enter and
      Space each acting (gpui-base 1.0.0 tests `enter_and_space_each_emit_once`,
      `enter_and_space_report_one_native_keyboard_activation_each`). Crates: native-theme, gpui; size S; checked:
      the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, abd9b3529):* `space_only` keeps Enter from a check box, radio, switch
      and segment only where `button.interaction` states `QAbstractButton` (`button::qbutton`, core round 65);
      elsewhere gpui-base's controls toggle on Enter and Space. Test `under_adwaita_enter_toggles`, seen failing
      with the gate forced on.
- [x] [error 0.8.3] (gpui audit, row 2) The gpui connector draws a push button, a tag's button, a segment and a check
      box pressed while Space is held, Escape lifting it and the key's repeat ignored (K177, K166), under every
      preset (`widgets/button.rs` `SpaceHold`, `space_held`, `space_held_row`). Left: a datum (core), then the rule
      only where it is stated; under `None` gpui's own, the click at Enter's or Space's release and no pressed look
      from a key (gpui 0.3.0 `elements/div.rs`). Built with M3's push-button keys once the datum exists. Crates:
      native-theme, gpui; size S; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, abd9b3529):* the Space hold (`SpaceHold`, `space_held`,
      `space_held_row`) of a push button, a tag, a segment and a check box, and a button's Space click waiting for
      its armed press, only under `button.interaction` `QAbstractButton`; elsewhere gpui's keyboard click and no
      pressed look from a key. Test `under_adwaita_space_held_draws_no_press`, seen failing with the gate forced
      on.
- [x] [error 0.8.3] (gpui audit, row 3) Inside the gpui connector's dialog Enter presses the focused push button or
      link instead of accepting the dialog (K234), under every preset (`widgets/keys.rs` `BUTTON`, `LINK`). Left: a
      dialog interaction datum (core), then the rule only where it is stated; under `None` gpui-base's dialog, Enter
      `Confirm` and Escape `Cancel` (gpui-base 1.0.0 `dialog.rs` `init`). Crates: native-theme, gpui; size S;
      checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, abd9b3529):* `keys::button(qt)` and the link's `NativePresses` claim
      Enter only under `button.interaction`; elsewhere Enter on a focused button of a dialog is the dialog's
      `Confirm`, and gpui-component's button in gpui-component's dialog leaves it to the dialog. Tests
      `under_adwaita_the_dialog_is_gpui_components` (the Enter on the rejecting button accepts) and
      `enter_presses_a_button_of_ours_in_components_dialog` (without a theme, Enter twice the dialog's).
- [x] [error 0.8.3] (gpui audit, row 4) In the gpui connector's dialog Control+Enter accepts from anywhere, a text area
      included (K585, K586), under every preset (`widgets/keys.rs` `DIALOG`, `widgets/overlay.rs`). Left: the
      dialog interaction datum (core), then the rule only where it is stated; under `None` gpui-base binds Enter and
      Escape alone. Crates: native-theme, gpui; size S; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, abd9b3529):* the dialog takes `keys::DIALOG`, Control with Enter, only
      under `dialog.interaction` `QDialog` (`overlay::qdialog`). Test
      `under_adwaita_the_dialog_is_gpui_components` (Control with Enter in a text field accepts nothing). Under
      kde-breeze core round 66's `KirigamiDialog` will take its place, and its rules then follow.
- [x] [error 0.8.3] (gpui audit, row 5) The gpui connector's dialog puts the focus on its first control, or on the
      accepting button where that control is a push button, keeps it on the dialog where only the close button is
      there, and orders Tab as the body, the buttons, the close button (K234), under every preset
      (`widgets/overlay.rs` `enter`, the body's `tab_group`). Left: the dialog interaction datum (core), then the
      rule only where it is stated; under `None` gpui-component's dialog, the focus on the first focusable control
      (its test `opening_keeps_focus_the_application_chose`). Crates: native-theme, gpui; size S; checked: the
      audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, abd9b3529):* `overlay::enter` skips the close button and goes on to
      the accepting button only under `QDialog`; elsewhere the focus goes to the first Tab stop, as gpui-
      component's `Root::schedule_initial_focus`. An Enter held since the dialog opened is dropped only under
      `QDialog` too. The Tab order (body, buttons, close button) is gpui-component's own as well, the close button
      painted last (its test `opening_focuses_the_first_button`). Test
      `under_adwaita_the_dialog_is_gpui_components`, seen failing with the gate forced on.
- [x] [error 0.8.3] (gpui audit, row 6) The gpui connector's dialog closes at the release outside of a press that came
      down outside too (K189), under every preset (`widgets/overlay.rs`, the scrim's handlers). Left: the dialog
      interaction datum (core), then the rule only where it is stated; under `None` gpui-base's backdrop, closing at
      the press (`dialog.rs`, `on_any_mouse_down`). Crates: native-theme, gpui; size S; checked: the audit; release
      in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, abd9b3529):* the scrim closes at the release of a press outside only
      under `QDialog` (K189); elsewhere at the left press, as gpui-base's backdrop does (`dialog.rs`,
      `on_any_mouse_down`). Test `under_adwaita_the_dialog_is_gpui_components`.
- [x] [error 0.8.3] (gpui audit, row 7) The gpui connector's dialog's close button shows `window-close-symbolic` at
      rest and `window-close` hovered or pressed (K136, K191), under every icon set (`widgets/overlay.rs`
      `close_button`, `swapped`). Left: a datum or an icon role (core), then the swap only where it is stated; under
      `None` gpui-component's `IconName::Close`. Crates: native-theme, gpui; size S; checked: the audit; release in
      the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (the datums decision §12; gpui round 29):* `window-close-symbolic` and `window-close`
      are freedesktop names, which `ByName` resolves only where `icons.set` is the freedesktop set, so the swap
      stands only there; under every other set the close button is `IconRole::WindowClose`'s icon, else gpui-
      component's. Test `under_another_set_the_close_icons_are_the_roles` (Material's set, the icon theme holding
      both files).
- [x] [error 0.8.3] (gpui audit, row 8) The gpui connector's message close button (`dialog-close`, K191), tag
      remove button (`edit-delete-remove`) and date field today button (`go-jump-today`) take Breeze's icon file
      names before the role. Filed by the round 28 review's S4, not in docs/todo.md before.
  *Closed 2026-12-24, already built (the datums decision §12; gpui round 29):* these are freedesktop names, which
      `ByName::icon_name` returns only for `IconSet::Freedesktop`, and `flat_tool` falls back to
      `IconRole::WindowClose`; under every other set the role's icon is drawn. Test
      `under_another_set_the_close_icons_are_the_roles` (Material's set: no `dialog-close` on the message's close
      button). `go-jump-today` has no role: the row 9 entry says so.
- [x] [error 0.8.3] (gpui audit, row 9) The gpui connector's date field lays the whole `KDateComboBox` and `KDatePicker`
      and takes their keys (K235, K187, K268, K272) where the theme states `calendar.table_placement` for the grid's
      look alone (`widgets/date_field.rs` `DateField`, `grid_key`, `field_key`; `widgets/keys.rs` `DATE_FIELD`).
      Left: a datum for the picker's layout and keys (core: a wider `calendar.table_placement` or a
      `calendar.interaction`), then the rule only where it is stated; under `None` gpui-component's `DatePicker`
      (Enter, Escape, Delete, Backspace) and gpui-base's `Calendar::handle_key` (the arrows, Home and End, Page Up and
      Page Down a month, with Shift a year). The today button's `go-jump-today` is a freedesktop name with no icon
      role, so under every other set the today button is not shown (the review of round 28, S4). Crates:
      native-theme, gpui; size M; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, 2a46bb82e):* `grid_key` takes KDE's date picker's keys (K235, K925)
      and `field_key` the closed `KDateComboBox`'s only under `calendar.interaction` `KDatePicker` (core round
      65); elsewhere gpui-base's `CalendarState::handle_key` (the arrows, Home and End the week's ends by the
      locale's first day, Page Up and Page Down a month, with Shift a year, Enter and Space take the date) and
      gpui-component's `DatePicker` on the closed field (Enter opens, Delete and Backspace take the date away,
      `DateFieldEvent::Clear`). The picker's layout follows `calendar.table_placement` `KDateTable`, whose doc now
      states the picker round the table (K187, K242, K272). Test `the_grids_keys_are_the_kits_without_kdatepicker`
      (adwaita and kde-breeze; the old `grid_key` took no Home under adwaita). Left open: the core doc leaves the
      closed field's keys to the toolkit's own under `KDatePicker` too (not measured), while the connector keeps
      K187's KDE keys there; reported to the coordinator, not changed.
- [x] [error 0.8.3] (gpui audit, row 10) The gpui connector's tab bar selects with Left and Right, stopping at the
      ends, and with Home and End (K231, K164) wherever the focus stays on the selected tab
      (`widgets/tab_bar.rs` `keys_select`, gated by the data's shape). Left: a `QTabBar` datum (core), then the rule
      only where it is stated; under `None` gpui-base's `Tabs`, the arrows moving the focus with wrapping, Home and
      End moving it, Enter and Space selecting. Crates: native-theme, gpui; size S; checked: the audit, the K251 and
      K667 entries; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, d6a17face):* `keys_select` selects with Left and Right, stopping at
      the ends, only under `tab.interaction` `QTabBar` (core round 65); Home and End there do nothing (K231,
      K936); elsewhere gpui-base's `Tabs` (the arrows moving the focus with wrapping, Home and End, Enter and
      Space selecting). Test `home_and_end_do_nothing_under_qtabbar` (kde-breeze and adwaita). The Control keys,
      Control with Tab and the wheel (K936, K937) are not built: filed as their own entry.
- [x] [error 0.8.3] (gpui audit, row 11) The gpui connector's Alt+letter keys click or focus controls, take turns and
      break ties as Qt does (K616 to K679) where the theme states `typography.mnemonic_underline`, whose doc states
      only when the line shows (`widgets/mnemonic.rs` `mnemonic_keys_on`). Left: that doc widened to the keys, or a
      datum of their own (core). Crates: native-theme, gpui; size S; checked: the audit; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed (core round 65):* `typography.mnemonic_underline`'s doc now states the keys too (K616
      to K679: which control a key clicks or focuses, the turns and the ties), so `mnemonic_keys_on` reads a datum
      that states them; no connector change.
- [x] [error 0.8.3] (KDE K303) gpui, the scroll after a press on a row (K348, rule R1): a press on a row
      scrolls nothing; one double-click interval (`timings.double_click_ms`) after it the view scrolls the
      least that shows the then current item whole. `TableMirror` (`cell_pressed` chooses the row without
      `reveal`; the press, in a row table and in a cell table, starts the wait; at its end `reveal` of the
      current cell's row; tests with the test clock, the reorder's case too now that M14 is built, a04a93673)
      and the showcase's list (`SampleListDelegate`, the same wait; first verify what the component's own list
      and cell table do at a click: a scroll at once is a limits row of class U). The limits row is the probe
      ruling's L-1 (class M, all three connectors; D once probe P1b is in). Decided:
      reviews/design-probes-p1p8.md §2.1, §3.2 items 1 and 2, §5. Lane: gpui; no file of the crate reads
      `double_click_ms` at 5c65addd4 (iced's part is built, b495ee64a).
      *gpui round 26 (2026-12-24):* built and tested for a row table and the showcase's list: the wait is
      K503's, the interval and 100 ms (tests `a_pressed_row_is_shown_whole_the_interval_and_100_ms_later`,
      `widgets/tests/tables_mirror.rs`, and `a_pressed_list_row_is_shown_whole_the_interval_and_100_ms_later`,
      examples/showcase-gpui/tests.rs). Left: no test presses a table that selects cells, or reorders the rows
      during the wait.
  *Closed 2026-12-25, fixed (gpui round 26, f670e0d9e; the audit of the open entries after the merge):*
      `widgets/current_item.rs` `PressSeen` and the `TableMirror` wait `timings.double_click_ms` and K503's 100 ms
      after a press, then show the current row whole (tests
      `a_pressed_row_is_shown_whole_the_interval_and_100_ms_later`, `widgets/tests/tables_mirror.rs`, and
      `a_pressed_list_row_is_shown_whole_the_interval_and_100_ms_later`, the showcase's list). Not tested, as the
      round 26 note says: a press in a table that selects cells, and a reorder during the wait.
- [x] [error 0.8.3] (gpui audit, row 12) The gpui connector's scroll bar jumps at a track press and holds it for a drag
      (K345), gives the view the focus at a press (K212) and asks a held handle HOVER wherever the pointer is
      (Breeze), under every preset (`widgets/scroll_bar.rs`, the press handler). Left: a scroll bar interaction
      datum (core), then the rules only where it is stated; under `None` gpui-base's `scrollbar.rs`, a thumb press
      dragging, a track press moving the thumb's centre there with no hold, nothing focused. Crates: native-theme,
      gpui; size S; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, c7376b95a):* a track press holds the handle that jumped under it,
      gives the view the focus and takes every button only under `scrollbar.interaction` `QScrollBar` (K345, K212;
      core round 65); elsewhere gpui-base's `scrollbar.rs`: the track press moves the handle's middle there and
      holds nothing, nothing is focused, the left button alone. Test
      `a_track_press_holds_and_focuses_only_under_qscrollbar` (adwaita and kde-breeze).
- [x] [error 0.8.3] (gpui audit, row 14) A disabled `ViewFrame` hands the focus on to the next Tab stop (Qt, not
      measured), under every preset (`widgets/inert.rs` `keep_focus_out`). Left: a datum (core), then the hand-off
      only where it is stated; under `None` the kit's three views keep their Tab stops. Crates: native-theme, gpui;
      size S; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, c7376b95a):* a disabled `ViewFrame` hands the focus on
      (`keep_focus_out`) only under `list.interaction` `QtItemView` (core round 65); elsewhere the view keeps its
      Tab stop. Test `without_qtitemview_a_disabled_view_keeps_its_tab_stop` (adwaita).
- [x] [error 0.8.3] (gpui audit, row 16) The gpui connector's radio dot grows or shrinks with its opacity at its size's
      share (K53) wherever `radio.dot` states a transition (`widgets/checkbox.rs` `dot_motion`); its circle keeps the
      unchecked line while the dot changes (K179, `Drawn::off`) under every preset, where the check box's waits for
      `checkbox.check_reveal`. Left: a datum for the dot's motion (core), then both rules only where it is stated;
      under `None` gpui-component's opacity spring.
      Crates: native-theme, gpui; size S; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, c7376b95a):* the dot's growth (`dot_motion`, K53) and the circle's
      unchecked line while it changes (K179) only under `radio.dot_reveal` `BreezeGrow` (core round 65); elsewhere
      gpui-component's opacity spring and the line changing with the fill. Test
      `without_the_reveals_the_line_changes_with_the_fill` (both reveals off and on, the check box too, on a
      preset whose indicators state no fades, given a transition; the review of round 28, S2).
- [x] [error 0.8.3] (gpui audit, row 17) The gpui connector's switch fills its track as unchecked with the checked fill
      up to the thumb during the slide (K190) wherever `switch.thumb` states a transition (`widgets/switch.rs`
      `Frames::of`, `slides`). Left: a datum for the track's motion (core), then the rule only where it is stated;
      under `None` gpui-component's `switch.rs`, the track's colour changing by state at once. Crates: native-theme,
      gpui; size S; checked: the audit; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, c7376b95a):* the track filled up to the sliding thumb (K190) only
      under `switch.slide_fill` `BreezeTrack` (core round 65); elsewhere the state's track colour at once, as
      gpui-component's `switch.rs`. Test `without_slide_fill_the_track_is_the_states_at_once`.
- [x] [error 0.8.3] (gpui audit, row 18) The gpui connector's slider and scroll bar keep a held thumb's hovered look
      wherever the pointer is (Breeze) wherever their fades are stated (`widgets/slider.rs` `fading_thumb`, the
      scroll bar's thumb query). Left: a datum (core), then the rule only where it is stated; under `None` the
      toolkit's own (not verified in gpui-base). Crates: native-theme, gpui; size S; checked: the audit; release in
      the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 29, d6a17face and c7376b95a):* a held slider thumb takes the pressed look
      only under `slider.interaction` `QSlider` (K918 to K921, core round 66), elsewhere drawn hovered as gpui-
      component's `ThumbInteraction::is_active` ring; a held scroll bar handle keeps HOVER with PRESSED only under
      `scrollbar.interaction` `QScrollBar` (K206), elsewhere PRESSED as gpui-base's dragged handle. Tests
      `without_qslider_a_held_thumb_is_drawn_hovered` (qt off and on) and the scroll bar's five-fill tests.
- [x] [error 0.8.3] (KDE K806) The gpui connector does not follow KDE's caret beyond its blink in gpui-base's text
      field and text area: kde-breeze states that a read-only field shows no caret (`caret.shown_in_read_only`
      `Some(false)`, K803), that a single-line field keeps it solid while typed in and restarts the blink at each
      key's release (`input.caret_typing` `SolidUntilRelease`, K806) and a multi-line one shows it at each press and
      keeps blinking (`text_area.caret_typing` `ShownAtPress`, K807), and that a line of both directions draws one
      caret with a direction flag (`caret.direction_mark` `QtFlag`, K808). Crate: gpui; size S; checked: K803 to
      K808, K954, K955; release in the sorting: 0.8.3.
      *Core round 67 (2026-12-24):* the same datum holds a held key (K954, K955, probe Q42): it blinks from its press
      until it repeats and stays shown while it repeats, and a modifier's press leaves the blink's phase, its
      release restarting it.
  *Closed 2026-12-24, fixed where gpui-base lets it (gpui round 28):* a focused read-only field (the `Input`'s
      `readonly`) draws no caret where `caret.shown_in_read_only` is false (`widgets/text_field.rs` `layered`, the
      editor style's caret clear; test `a_read_only_field_draws_its_caret_as_the_theme_states`, kde-breeze and the
      datum cleared); under `input.caret_typing` `SolidUntilRelease` a single-line field's blink starts again, shown,
      at each key's press (`App::observe_keystrokes`, after the action) and release (`typing_keeps_the_caret`; test
      `typing_keeps_the_caret_as_the_theme_states`: held 400 ms shown, 450 ms after the release shown, 550 ms
      hidden; the datum cleared, hidden at 400 ms as gpui-base's). Left as class U rows of limits.md ("gpui's caret
      beyond its blink"): `text_area.caret_typing` `ShownAtPress` (K807) and `caret.direction_mark` `QtFlag` (K808),
      gpui-base keeping its blink's phase and state crate-private; README Limits "The caret beyond its blink". Not
      measured and as built: a key held past the shown half and before the auto-repeat (the caret hides at 500 ms).
  *Closed 2026-12-25, fixed (gpui round 29, 3d25f23c9):* the held key and the modifier as core round 67 states
      them (K954, K955): a modifier's press no longer restarts the blink and its release does; a held key blinks
      from its press until it repeats, each repeat a press. The read-only caret, the text area's `ShownAtPress`
      and the direction flag stood since round 28. Test `a_held_key_and_a_modifier_keep_the_caret_as_kde_does`.
- [x] [measure 0.8.3] (KDE K806) widgets/input.rs, `CaretTyping::SolidUntilRelease` past the blink's half period: K806
      read the caret of a `QLineEdit` held solid for keys held up to 450 ms, so whether a key held longer than the
      blink's shown time (`caret.blink_on_ms`) and released before its first repeat still shows the caret is not known
      (the review names 500 ms and a 600 ms repeat delay; not verified here); the gpui connector restarts the blink at
      the press and at the release (`typing_keeps_the_caret`), which hides the caret then (the gpui lane's review of
      round 28, a question; kept as it is by the coordinator). Crate: native-theme; size S; checked: K806. Run: probe
      Q42, a `QLineEdit` with a key held past the blink's shown time and released before its repeat, the caret read
      every 16 ms, light, at 1; release in the sorting: 0.8.3.
  *Closed 2026-12-25, measured (probe Q42, K954, K955; core round 67):* a key held past the shown half and
      released before its repeat blinks from its press, hidden one shown half after it (490 to 623 ms at a flash
      time of 1000), and its release starts the blink again; built in the gpui connector (3d25f23c9).
- [x] [error 0.8.3] (KDE K950) The gpui connector draws the window's tools area (core round 68): where
      `window.tools_area_placement` is `Some(ToolsAreaPlacement::QtMainWindow)`, the showcase's `chrome::window_top`
      and `menu_bar` and the toolbar rows (`geometry`'s toolbar refinement) draw `window.tools_area(_)`: row F from
      `foot_row` with the menu bar's and the top tool bars' logical heights, the block's `fill` on rows 0 to F
      after the top bars' fills and the bottom side's line on row F, on rule R's device rows (K721), before the
      content below; the content draws no second fill over row F; a tool bar outside the window's top area (a page
      sample, at the bottom, at a side) shows no line under kde-breeze (K951); under `None` nothing changes.
      Crate: gpui; size M; checked: the work folder's `prep/datums-decision.md` §14.4, K950, K951; test: the four
      cases at scale 1 drawn with one line, on rows 30, 41, 71 and 0, and the menu bar alone at 2 (rows 59 and 60
      the line, 61 the block); release in the sorting: 0.8.3.
  *Closed 2026-12-25, fixed (gpui round 29):* `chrome::tools_area` lays the menu-bar row and the toolbar on the
      window's tools area where `window.tools_area_placement` is `QtMainWindow`: the block in `tools_area`'s fill
      over logical rows 0 to F under the bars, F being `foot_row` of the two bars' laid heights, and the bottom
      side's line on row F over them, on K721's rule R device rows; with neither bar the line on row 0; under a
      client-side TitleBar the TitleBar stands above it, and a page's toolbar sample draws no line (kde-breeze's
      `toolbar.bar` states none since core round 68). Under `None` the bars alone, as before. Test
      `the_tools_area_draws_its_line_on_the_foot_row` (rows 30, 41, 71 and 0 at 1, rows 59 and 60 the line and 61
      the block at 2, adwaita none), seen failing with rule R broken.
- [x] [error 0.8.3] (KDE K952) The gpui connector draws the window icon (core round 68): where
      `window.window_icon_rule` is `Some(WindowIconRule::KWinDecoration)` and `window.caption_layout` has
      `CaptionButtonKind::WindowIcon` at an end, `TitleBar` gets the application's icon, or the rule's fallback
      (`wayland`, under the freedesktop icon set alone), as that end's first item, in the box of
      `caption_button(WindowIcon, _)` at its margin, `geometry::title_bar` stating the leading padding 0 under the
      rule, the icon fitted by the rule; the crate offers the icon element and the showcase passes its icon in
      `demo::title_bar` and `title_bar_sample`; under `None` gpui-component's own bar, with no icon. Crate: gpui;
      size M; checked: the work folder's `prep/datums-decision.md` §14.7, K915, K952, K953; test: the Layout
      sample under kde-breeze at 1 shows a 24 box at (6, 6), and a 16 px icon at (10, 10) to (25, 25); release in
      the sorting: 0.8.3.
  *Closed 2026-12-25, fixed (gpui round 29):* `icons::window_icon` gives the icon element for `TitleBar`'s leading
      end where `window_icon_rule` is `KWinDecoration` and `caption_layout.leading` starts with `WindowIcon`: the
      `caption_button(WindowIcon)` box at its margin, an icon of pixels smaller than the box at its own size and
      centred, any other at `caption_icon(WindowIcon).size`; `icons::WindowIcon::new` converts an application's
      icon once, `WindowIcon::fallback` loads `wayland` under the freedesktop set alone; `geometry::title_bar`
      states the leading padding 0 under the rule. The showcase, which has no icon of its own, passes the fallback
      in `demo::title_bar` and `title_bar_sample`. Under `None` gpui-component's bar, no icon. Test
      `the_title_bar_sample_shows_the_window_icon_where_the_theme_places_it` (kde-breeze: the box at (6, 6), 24 x
      24, a 16 px icon at (10, 10) 16 x 16, a 64 px one at the box; adwaita none), seen failing with the padding
      kept. Not built: an icon at the trailing end (no preset states one, its margin is measured from the leading
      corner only), right to left (not measured); the icon comes after gpui-component's start window controls
      where the desktop's button layout puts any at the left.
  *Closed again 2026-12-26 (gpui round 34), the open copy of core round 69's wording merged here:* what core round
      69 added was built since: a monochrome icon in `caption_icon(WindowIcon, _)`'s colour (K970, 361e7c96c; test
      `a_monochrome_theme_icon_takes_the_caption_icons_colour`, since round 34 also under a scheme with no Header
      group, which keeps the icon's own ink) and the title bar laid out in `title_bar_direction` (K972, gpui round
      30, e8482190f; tests `the_window_icon_lies_in_the_title_bars_direction` and
      `the_caption_buttons_follow_the_layout_in_the_title_bars_direction`). The values as corrected: a box of 20 at
      margin 4 in a bar 28 high under KWin's default title font and button size (K952 as corrected 2026-12-25, K914;
      core round 75), and since core round 77 the box, its margin and the bar by the title font and the button size
      (K1119 to K1135); `the_title_bar_sample_shows_the_window_icon_where_the_theme_places_it` reads them from the
      datum since round 34, not the 24 box at (6, 6) of the first closing.

### Closed items from Upstream PR candidates from v0.5.8 (Tier U)

- [x] ~~a determinate `ProgressCircle` has no size receiver the theme can
      feed~~ -- wrong, found 2026-09-22: `ProgressCircle` applies the caller's
      refinement after its per-Size arm (`progress/progress_circle.rs:187-194`),
      so a `.size()` reaches it. What is missing is a model value for a
      determinate circle's diameter, which is ours, not upstream's.
- [x] an iterable `IconName::ALL` generated by `icon_named!` — landed
      upstream in gpui-kit 0.6.1 without our PR: `gpui_kit_assets::IconName`
      covers the full Lucide catalog (1830 variants) with `ALL`, `PartialEq`,
      `Debug` and `Hash`; gpui-component's `IconName` stays a 101-variant
      compatibility enum (same set as 0.6.0) that converts into it via
      `From`. The connector-side follow-up is listed above.
- [x] spec v0.5.9 §2.2's action table lacks `SetPreset(key)`, which the
      command palette's preset entries run (Task 12): add it with the
      palette as its one caller (the toolbar's Combobox installs a preset
      through its own `Change` event). Added to the archived spec's §2.2 as
      an *As built* note (Task 25).
- [x] [v0.7.0] `tokens.tab`, `tokens.list`, `sidebar_primary` and
      `sidebar_primary_foreground` are read by nothing in 0.6.4 outside
      `theme/` (an idle tab is `transparent`, `tab/tab.rs:132-160`). The
      connector maps them anyway, and the contract marks pairs over them as
      inert so they are not counted as coverage.
      M8 T21 fix round 1 (2026-10-17), the duplicate rule: the lines of the entry
      "`ThemeColor::tab` and `ThemeColor::list_even` are slots nothing paints"
      (479e7284). Tagged [v0.7.0], that entry's tag, not [upstream]: its second
      remedy, the contract recording the slots as write-only, is the connector's
      own:
      `ThemeColor::tab` and `ThemeColor::list_even` are slots nothing paints.
      The connector writes both on every `apply` and both have contract rows
      (`contract.rs:420`, `:354`), but no `theme().tab` is read anywhere in
      gpui-component or gpui-base (declared `theme_color.rs:261`, defaulted
      `schema.rs:996`), and `list_even` is read only as `table_even`'s
      fallback (`schema.rs:1005`) — which never fires, because the connector
      writes `table_even` too (`contract.rs:391`). Every gate is green on
      both: they are written, so no coverage check notices, and they are read
      nowhere, so no widget can disagree with them. Either upstream should be
      asked to read them or the contract should record them as write-only.
      M8 T21 fix round 1 (2026-10-17): the list half overlaps
      "**`geometry::list` could paint the list.**" (*Follow-ups from the
      v0.5.9 showcase and contract work*), which would give
      `list.background_color` a receiver.
  *Closed 2026-10-26 in c77b6f77 (D4):* the second remedy. The contract keeps the five rows, the true mapping, so the day upstream reads a slot it carries the theme's colour, and names the slots in `WRITE_ONLY` (`connectors/native-theme-gpui/src/contract.rs`), each with its gpui-component 0.8.0 evidence (an idle tab `transparent` in every variant, `tab/tab.rs:173`-`:212`; `list` read only as the schema fallback of `list_even`, `list_head` and `table`, `theme/schema.rs:971-972`, `:1006`; `list_even` only as `table_even`'s, `:1009`; the two sidebar slots read nowhere): the coverage tripwire prints them and leaves them out of the coverage it counts, and `every_write_only_slot_is_a_row_and_not_coverage` holds each to one plain row that is not counted. The two list pairs leave `INERT_SURFACES`: their surface is now `geometry::list`'s fill, which is painted. Asking upstream to read the slots is the `[upstream]` entry "gpui-component reads `tokens.tab` …" in its place.
- [x] [v0.7.0] the gpui connector reads `AccessibilityPreferences::high_contrast`
      nowhere but its accessor (`native-theme-gpui` `lib.rs:615-617`,
      `is_high_contrast`): `to_theme` and `apply` build the same theme with it
      set or unset, so the showcase's Preferences toggle changes only the
      stored value and the status bar's flag. Decide what it should change
      (a high-contrast preset, or the contrast rule's thresholds) or say in
      the connector's docs that it is carried and not applied.
      For `adwaita` the platform's rules are known (M2e, 2026-10-11):
      libadwaita 1.10.0 applies high contrast as `prefers-contrast: more`
      (`adw-style-manager.c:270-284`): `--border-opacity` 50 %,
      `--dim-opacity` 90 %, `--disabled-opacity` 40 % (`_colors.scss:323-329`)
      and per-widget rules in 32 stylesheet files. The GNOME reader carries
      the flag (portal `contrast`, else `org.gnome.desktop.a11y.interface
      high-contrast`, in `native-theme/src/gnome/mod.rs`'s
      `accessibility_from_gnome_data` and `build_gnome_variant`);
      no preset or connector applies it.
  *Closed 2026-10-26 in c77b6f77 (D4):* carried, not applied, by design. High contrast belongs in the theme data, which a reader fills with what the platform draws under it. The Windows reader writes the high-contrast system colours (`apply_sys_colors`), the GNOME reader libadwaita's high-contrast focus ring, and the macOS reader's system colours follow Increase Contrast (`docs/evidence/os-probe/2026-10-26-run-40320895749/os-probe-macos-14/increase-contrast-on/probe.toml`). A connector-side transform would invent behaviour no platform states, and on Windows apply it twice; no platform has a high-contrast preset beyond Windows' system colours, which the reader reads live. The three connectors' docs say so in one word-identical row. The rest of libadwaita's rules move to the `[1.0]` entry *The GNOME reader applies libadwaita's high-contrast rules*.
- [x] [upstream] (backlog 3027) a foreground token for the status bar. `StatusBar` labels everything
      with `muted_foreground` (`status_bar.rs:95`) over `tokens.status_bar`;
      measured against the platform's own `status_bar.font.color` on its
      `status_bar.background_color` that is worse on 32 of the 32 preset/mode
      combinations (measured 2026-09-21, 16 presets; nord dark: 1.69 against
      9.25). Since v0.5.9
      `geometry::status_bar` carries the platform's colour — upstream applies
      the caller's refinement after its own text colour, so it wins — but an
      application that does not use the builder gets the muted label. The
      gpui contract reports the token pair on every run.
      *GPUI Kit 0.9.1 (2026-11-17):* still so, at the same lines; `StatusBar` labels
      everything with `muted_foreground` (gpui-component 0.9.1 `src/status_bar.rs:95`)
      over `tokens.status_bar` (`:93`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our builder, which the
      README gives for every StatusBar: the bar is lettered in the platform's colour. gpui mapping/builders.rs
      `status_bar`, `geometry::status_bar`
- [x] [upstream] (backlog 3129) gpui-component reads `tokens.tab`, `tokens.list`,
      `list_even`, `sidebar_primary` and `sidebar_primary_foreground`
      nowhere outside `theme/` in 0.8.0 (the connector's contract names
      them in `WRITE_ONLY`, with the evidence: `connectors/native-theme-gpui/src/contract.rs`).
      Ask upstream to paint them (an idle tab's fill, a `List`'s or
      `Tree`'s fill, the sidebar's primary button), or to drop them.
      From the v0.7.0 entry closed 2026-10-26 (D4).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1 reads `tokens.tab`,
      `tokens.list`, `list_even`, `sidebar_primary` and `sidebar_primary_foreground`
      nowhere outside `src/theme/`.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Each of the five has a way to
      the screen but the sidebar's two, which no platform states. Resting tab: `widgets/tab_bar.rs`; a list's
      fill: `geometry::list` (`list.container(NONE)`); `list_even`: `table_even` (colors.rs). Searched
      gpui-component 0.13.0 outside theme/: none is read
- [x] [upstream] (backlog 3165) `Checkbox` and `Radio` draw their unchecked border with `theme.input`
      (`checkbox.rs:238`, `radio.rs:188`), the *text input's* border colour.
      native-theme records `checkbox.unchecked_border_color` separately and the
      two differ on 18 of the 34 preset/mode combinations (re-counted
      2026-10-11) — windows-11 light wants `#00000072` where the input border
      is `#0000000f`. The token is
      named `input`, so the connector feeds it the input border; upstream needs
      a checkbox border token.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1 draws the unchecked
      border with `theme.input` (`src/checkbox.rs:249`, `src/radio.rs:196`).
      *GPUI Kit 0.13.0 (2026-12-09):* changed: the unchecked border is now
      `muted_foreground`, no longer the input's border token (gpui-component 0.13.0
      `src/checkbox.rs`, `unchecked_border_color`, `:260-262`, which the check box and
      the radio both call, `src/checkbox.rs:294`, `src/radio.rs:202`; release notes:
      "raise the contrast of unchecked `Checkbox` and `Radio` borders", #4384). There
      is still no check box border token, so gpui-component's own check box and radio
      still cannot take `checkbox.unchecked_border_color`; the gpui showcase's Widget
      Info claims their border at `muted_foreground`.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our own widgets, which
      draw the theme's outline. gpui widgets/checkbox.rs (`Checkbox`, `Radio`); gpui-component's own takes
      `muted_foreground`
- [x] [upstream] (backlog 3193) a control's radius should not shrink with its size: an `XSmall`
      `InputGroupButton` takes `radius / 2` (`input/group.rs:590-593`) and
      `Button` does the same for its small and large roundings
      (`button/button.rs:593-595`), where a platform records one radius per
      widget whatever its size. `geometry::button` and
      `geometry::input_group_button` restore it per call site.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so. `Button`'s `ButtonRounded::Small`
      and `Large` are `radius * 0.5` and `radius * 2.0` at gpui-component 0.8.1
      `button/button.rs:660-665` (0.8.0 `:646-651`); an `XSmall` `InputGroupButton` is
      rounded `radius_tokens().sm` (`input/group.rs:602-603`, unchanged since 0.8.0),
      which is `radius / 2.` (`theme/mod.rs:580`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `Button`'s `ButtonRounded::Small` and
      `Large` are `radius * 0.5` and `radius * 2.0` at gpui-component 0.9.1
      `src/button/button.rs:660-665`; an `XSmall` `InputGroupButton` is rounded
      `radius_tokens().sm` (`src/input/group.rs:602-603`, the file unchanged), which is
      `radius / 2.` (`src/theme/mod.rs:588`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our builders, which
      state the one radius for every size. gpui mapping/geometry.rs `button`, `input_group_button`. Whether a
      platform's radius follows the size is the entry at 3183 (M)
- [x] [upstream] (backlog 3236) `InputGroupButton` should hover with the platform's button hover, not
      `muted`: `render_in_group` hardcodes `cx.theme().muted` (halved in dark)
      for an in-group addon button (`input/group.rs:544-583`), which is the
      muted-background slot, not a hover colour. Measured on kde-breeze light
      it gives `#dbdcdd`, 20 units from the `#eff0f1` field, while KDE's
      `[Colors:Button] DecorationHover` (our `secondary_hover`) is `#93cee9` at
      57 — so the addon button is grey while every other button in the window
      is blue. `secondary_hover` / `button_secondary_hover` is the token it
      wants.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `render_in_group` hovers an in-group
      ghost button with `cx.theme().muted`, halved in dark (gpui-component 0.9.1
      `src/input/group.rs:552-595`, the colours at `:558-559`, the hover at `:590`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our variant, which
      hovers in the platform's colour. gpui mapping/variants.rs `ghost_button`; demo.rs uses it with
      `geometry::input_group_button`
- [x] [upstream] (backlog 3284) `Tab` keeping the caller's height, radius and text size (its render writes its own into the style bag the caller's setters fill, `tab/tab.rs:801-808`)
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still so; the lines are `tab/tab.rs:958-966`
      in gpui-component 0.8.0 (`.h(height)` … `.rounded(radius)`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1 writes its own
      height, text size and radius at `src/tab/tab.rs:961-969` (`.h(height)` …
      `.rounded(radius)`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our own tab bar. gpui
      widgets/tab_bar.rs (`TabBar`, `Tab`)
- [x] [upstream] (backlog 3307) `Size::Size` honoured by `Checkbox` and `Switch`
      *GPUI Kit 0.9.1 (2026-11-17):* still so; a `Size::Size` gets the Medium indicator
      in gpui-component 0.9.1's `Checkbox` (`src/checkbox.rs:230-235`) and the Medium
      track and thumb in its `Switch` (`src/switch.rs:194-203`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our own widgets, which
      take the theme's exact sizes. gpui widgets/checkbox.rs, widgets/switch.rs
- [x] [upstream] (backlog 3375) button label text size independent of rem
      M8 T21 fix round 1 (2026-10-17): the same label is "PR: Button: let the
      caller's text size reach the label" (*native-theme-gpui connector*,
      *Upstream PRs to gpui-component*).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; the label's size is `button_text_size`,
      the rem sizes `text_xs`, `text_sm` or `text_base` by the button's `Size`
      (gpui-component 0.9.1 `src/sizing.rs:337-343`), set on the content element at
      `src/button/button.rs:782`.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our builder: the label
      goes in as the button's child at the platform's size, as the README's recipe shows. gpui
      mapping/geometry.rs `button_label`
- [x] [error 0.8.3] (backlog 3266) a scrollbar thumb inset per axis. gpui-base takes one inset for both
      directions and draws the thumb `2 × inset` shorter than its clamped
      length (gpui-base 0.7.3 `scrollbar.rs:1211-1216`); the connector centres
      the thumb with `(groove_width − thumb_width) / 2` and pays for the two
      insets in `min_length` (`base_layer::scrollbar_styles`), so the drawn
      thumb is at least `scrollbar.min_thumb_length`, but a proportional thumb
      is still `2 × inset` shorter than its share of the track (13 px on
      kde-breeze, 11 px on windows-11). A cross-axis inset alone would centre
      the thumb without shortening it.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still so at gpui-base 0.8.0: the thumb is
      drawn `2 × inset` shorter (`scrollbar.rs:1225`) than its length, now
      `viewport / content × track` clamped to `min_length` and the track
      (`:1219-1220`).
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so; gpui-base 0.8.1's `scrollbar.rs`
      keeps the lines above (`:1219-1220`, `:1225`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-base 0.9.1 draws the thumb
      `2 × inset` shorter (`src/scrollbar.rs:1230`) than its clamped length
      (`:1224-1225`).
      *gpui round 26 (2026-12-24):* `widgets::ScrollBar` draws the handle at its full share of the track, no
      inset off its ends (tests `the_handle_is_its_full_share`, `the_painted_handle_is_its_full_share`,
      `widgets/tests/scroll_bars.rs`, d110bf59c). Left: the scroll bars gpui-component's own widgets draw keep
      gpui-base's `2 × inset`; no limits.md row records it apart from this entry.
  *Closed 2026-12-25, fixed (gpui round 26, d110bf59c; the audit of the open entries after the merge):* the
      connector's own `widgets::ScrollBar` draws the handle at its full share of the track (tests
      `the_handle_is_its_full_share`, `the_painted_handle_is_its_full_share`, `widgets/tests/scroll_bars.rs`). The
      bars gpui-component's own widgets draw keep gpui-base's `2 × inset`, which no limits.md row records (the round
      26 note).
- [x] [error 0.8.3] (backlog 3334) the `Link` widget should read `link_hover` and `link_active`. It computes
      both from the one token instead — `link.opacity(0.8)` hovered,
      `link.opacity(0.6)` pressed (`link.rs:80, 85`) — while the two tokens
      exist, the connector writes them from `link.hover_text_color` and
      `link.active_text_color` (`colors.rs:258-259`, `:304-305`), and a `Button::link()`
      *does* read them (`button/button.rs:1139, 1215`). So the fix is two
      lines in one widget, and it is the narrowest upstream change this audit
      has found: not a missing token, an inconsistency between two readers of
      the same pair. While there: a `Link` is underlined unconditionally
      (`link.rs:78`) and `link.underline_enabled` is a modelled bool with no
      receiver — a caller's refinement cannot remove a decoration, because
      `refine` only overrides on `Some` and `text_decoration_none` sets `None`
      (`gpui-base/styled.rs:79`, derive-refineable `refine`). Found 2026-09-22.
      M9a T15 (2026-10-18, 8524e44d): the underline half is closed, by
      e6b2034e: `geometry::link` removes the resting underline where
      `link.underline_enabled` is false with a zero thickness
      (`text_decoration_0`), a `Some` the refinement carries over upstream's
      `text_decoration_1`, and a Link's hover and press still underline. The
      gpui showcase's Link info now says so (`ios-13.toml`
      `[light.link] underline_enabled`, false). The `link_hover` and
      `link_active` half stays.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* the `link_hover` and `link_active` half still
      so: gpui-component's `link.rs` is unchanged, and a `Button::link()` reads the
      two tokens at 0.8.1 `button/button.rs:1219`, `:1295` and `:1337` (0.8.0 `:1205`,
      `:1281`, `:1323`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so, for the `link_hover` and `link_active`
      half; gpui-component 0.9.1's `Link` computes both from `link` (`src/link.rs:80`,
      `:85`, the file unchanged), and a `Button::link()` reads the two tokens at
      `src/button/button.rs:1224`, `:1300` and `:1342`.
      *GPUI Kit 0.12.0 (2026-12-01):* `TextView` reads `link_hover` since 0.12.0:
      gpui-component 0.12.0 gives its style `with_link_hover(theme.link_hover)`
      (`src/text/mod.rs:54`; no such call in 0.11.0), which gpui-base 0.12.0 draws on a
      hovered link (`src/text/inline.rs:1378`), and it reads no `link_active`. `Link`
      still reads neither: it computes both from `link` (`src/link.rs:80`, `:85`, the
      file unchanged since 0.10.0), while a `Button::link()` reads the two tokens at
      `src/button/button.rs:1261`, `:1338` and `:1380`.
      *gpui round 26 (2026-12-24):* `widgets::Link` letters `link.label` per state (test
      `a_link_letters_each_state`, `widgets/tests/link.rs`, dc4525b94). Left: gpui-component's own `Link`
      computes its hover and press from `link`; no limits.md row records it apart from this entry.
  *Closed 2026-12-25, fixed (gpui round 26, dc4525b94; the audit of the open entries after the merge):* the
      connector's own `widgets::Link` letters `link.label` in each state (test `a_link_letters_each_state`,
      `widgets/tests/link.rs`). gpui-component's own `Link` still computes its hover and press from `link`, which no
      limits.md row records (the round 26 note).

### Closed items from Upstream PRs to gpui-component

- [x] [upstream] PR: expose scrollbar dimensions as theme-configurable
  *Closed 2026-11-17:* resolved before GPUI Kit 0.9: gpui-base styles the track's and
  the thumb's width (gpui-base 0.9.1 `src/scrollbar.rs:644-682`), which the connector
  writes (`connectors/native-theme-gpui/src/base_layer.rs`, `scrollbar_geometry` and
  `scrollbar_styles`); the table's fixed 16 px is *GPUI Kit, from issue #4*, request
  (1).
- [x] [upstream] Report: a single-select `Combobox` misses a change after a search.
      It decides that the selection changed by comparing the selection's
      `IndexPath`s before and after `on_will_change`
      (gpui-component 0.6.6 `src/combobox.rs:183-196`, and `:459-468` in
      `handle_item_select`), and the default `on_will_change` stores the
      row in the *filtered* list. Choosing, after a search, an item that
      lands in the row the current selection has — typing "nord" and
      pressing Enter while `default`, also row 0, is selected — emits no
      `Change` and no `Confirm` and leaves the popup open. The gpui
      showcase works around it in `PresetDelegate::on_will_change`
      (`examples/showcase-gpui/support.rs`), which records each chosen preset at
      its row in the unfiltered list. Upstream could compare by value, or
      store unfiltered indices. Found 2026-09-22 (showcase-app plan, Task 9).
  *Closed 2026-11-17 in 64dc1654:* gpui-component 0.9.0 compares the selection's
  values before and after `on_will_change` (0.9.1 `src/combobox.rs:184-200`,
  `:467-483`), so the default hook emits the change; the showcase's
  `PresetDelegate::on_will_change` is removed in 64dc1654, and
  `the_theme_settings_switch_the_preset` passes on both cores without it. Upstream's
  v0.9.0 release notes name PR 3449 (`docs/todo_v0.7.1_gpui-kit-0.9.1-rationale.md`
  at e866ea6c, §1.4, S3; the notes were not re-read for this line).
- [x] [upstream] PR: let a consumer supply the icons gpui-component's widgets build for
      themselves. Several widgets name a Lucide `IconName` as they render,
      with no setter, so an application that draws its own icons from
      another set -- the gpui showcase's chrome follows the icon-set Select
      and draws no icon where the chosen set has none -- still shows
      gpui-component's Lucide in them, mixing two sets. Read in
      gpui-component 0.6.6: `SidebarToggleButton`'s PanelLeftClose /
      PanelLeftOpen (`src/sidebar/mod.rs:351-359`), the `Caret` chevron of a
      `Select`, `Combobox` or dropdown `Button` (`src/select.rs:59`), the
      check mark of a chosen list row (`src/searchable_list/item.rs:42`,
      `src/searchable_list/adapter.rs:130`), an empty list's Inbox
      (`src/select.rs:279`, `src/combobox.rs:261`), the window controls
      (`src/title_bar.rs:148-151`), the close button of a `Dialog`
      (`src/dialog/dialog.rs:698`) and of a `Sheet` (`src/sheet.rs:204`),
      the `Command` palette's search icon and check mark
      (`src/command/state.rs:851`, `:767`), a `PopupMenu`'s check mark,
      external-link and submenu chevron (`src/menu/popup_menu.rs:1167`,
      `:1209`, `:1334`, `:1373`), the `Settings` search field's icon
      (`src/setting/settings.rs:152`) and a `NumberInput`'s minus and plus
      (`src/input/number_input.rs:155`, `:185`). One way in is an optional
      icon-provider hook on the theme that these call sites ask first,
      falling back to today's `IconName`. The showcase's icon-set Select
      names the ones its chrome shows (`info::chrome::icon_set_select`).
      Found in the final review of the v0.5.9 showcase-app work
      (2026-09-23).
      Added since: `SpeechButton`'s Mic / Square (`src/speech/button.rs:96-100`,
      0.7.1).
      *GPUI Kit 0.7.3 (2026-10-14):* `Diff` adds its own: ArrowDown, ArrowUp
      and ChevronsUpDown or ChevronDown on a folded hunk's expand buttons
      (`src/diff/mod.rs:993`, `:1000`, `:1006-1010`), ChevronRight or
      ChevronDown on a file's collapse button (`:1194-1198`), and Plus on the
      add-annotation button (`:1546`).
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* `Diff`'s icons are at `src/diff/mod.rs:998`,
      `:1005`, `:1011-1015` (the folded hunk's buttons), `:1199-1203` (the
      file's collapse button) and `:1551` (Plus), the same icons.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so; gpui-component 0.8.1 has no hook
      (its `theme/` is unchanged). Of the files that changed, the `Dialog`'s close
      button is `src/dialog/dialog.rs:859` and the `Sheet`'s `src/sheet.rs:211` (0.8.0
      `:802`, `:204`), the `Command` palette's search icon and check mark stay at
      `src/command/state.rs:953`, `:869`, and `Diff`'s icons are at
      `src/diff/mod.rs:1014`, `:1021`, `:1027-1031`, `:1215-1219` and `:1567` (0.8.0
      `:998`, `:1005`, `:1011-1015`, `:1199-1203`, `:1551`).
      *GPUI Kit 0.9.1 (2026-11-13):* `SpeechIndicator`, new and shown on the Inputs page,
      adds its own: the stop glyph's Square, shown under the pointer
      (`src/speech/indicator.rs:130`).
  *Closed 2026-11-17:* closed as a request: gpui-component 0.9.0 has the hook,
  `set_icon_resolver`, which every `Icon` drawn from an asset path asks for the path,
  the icons its widgets build included (gpui-component 0.9.1 `src/icon.rs:77-106`).
  The work that uses it is the open entry *gpui: the widgets' own icons follow the
  theme's icon set*.
- [x] [upstream] **Document `gpui_kit::GPUI_FAST`.** gpui-kit 0.10.0's constant
      (`src/lib.rs:122`, `#[doc(hidden)]`, in 0.9.1 too) says what it is for
      ("Crates layered on the Kit that keep a backend feature of their own check it
      at compile time to stay in step"), but it is hidden from the documentation, and
      a hidden item may go in any release a caret requirement admits, so the gpui
      connector does not use it. Documented, it would let the connector check at
      compile time that its `gpui-fast` feature matches gpui-kit's, for a message
      naming the fix where an application turns on only `gpui-kit/gpui-fast` and
      gets E0119 (whether that message would show beside E0119 was not tried)
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T7). A draft, not sent
      without the maintainer's approval:

      > **Title:** Document `GPUI_FAST`
      >
      > `gpui_kit::GPUI_FAST` is `#[doc(hidden)]`, while its comment asks crates
      > layered on the Kit with a backend feature of their own to check it at compile
      > time. Could it be documented as public API, so such a crate can rely on it?
  *Closed 2026-12-01 in 83681e20f:* not needed: both cores now implement `IntoElement` for every `Element` (gpui-pre 0.3.15 `src/element.rs:145`, gpui-fast 0.1.20 `src/element.rs:146`), so the connector's `A11yDisabled` copy has no impl of its own and the E0119 the message was to explain no longer arises; the connector's code outside its tests has no engine gate left (the `gpui-fast` gates left are in the test-only `src/widgets/scene_read.rs` and the tests). `GPUI_FAST` is still `#[doc(hidden)]` at gpui-kit 0.12.0 (`src/lib.rs:119-122`).
- [x] [upstream] (backlog 4856) PR: Button: let the caller's text size reach the label —
      `button_text_size` on the content element (`button/button.rs:749`)
      shadows a size set on the button; honouring the instance style's text
      size there, or a public `content_style`, would retire the child-label
      pattern of `geometry::button_label`.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: the content element's
      `button_text_size` is gpui-component 0.8.1 `button/button.rs:780` (0.8.0
      `:766`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; the content element's `button_text_size`
      is gpui-component 0.9.1 `src/button/button.rs:782`, and its `content_style` is
      `pub(crate)` (`:307`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed as 3375: the label as a
      child with our builder. gpui mapping/geometry.rs `button_label`; README quick recipe
- [x] [upstream] (backlog 4873) PR: DataTable: `Styled`, or a text-size setter, so the cell size need
      not go through `Size::Size`.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1's `DataTable` is not
      `Styled` and has no text-size setter: its setters are
      `src/table/data_table.rs:105-176`, and its size comes through `Sizable`
      (`:178-186`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Fixed by our builder: the cells
      take the platform's text size through the row height. gpui mapping/geometry.rs `data_table_size`;
      showcase test on its row height
- [x] [measure 0.8.3] (backlog 4741) PR: let a scroll container keep the wheel to itself. gpui dispatches
      `ScrollWheelEvent` in the bubble phase to every scroller whose hitbox is
      under the pointer and stops at none of them (gpui-pre-0.3.5
      `src/elements/div.rs`, `Interactivity::paint_scroll_listener`, and
      `HitboxId::should_handle_scroll`, `src/window.rs:810-812`), so a wheel
      turned inside a nested widget scrolls the page behind it by the same
      delta. None of gpui-component's scrolling widgets takes itself out of
      that list: `List`/`ListState` (`src/list/list.rs`, `render_items`),
      `Tree` (`src/tree.rs`, `RenderOnce for Tree`) and the `Scrollable`
      wrapper (`src/scroll/scrollable.rs`, `RenderOnce for Scrollable<E>`)
      render plain `div()`s with no `occlude`, which upstream uses only for
      overlays (`src/popover.rs:282`, `src/dialog/dialog.rs:572`). A consumer
      can work around it — `.occlude()` on the element that holds the
      scroller, which is what the gpui showcase now does — at the price of
      blocking hover and tooltips for everything behind that box; a consumer
      cannot get scroll chaining (the page moving on once the inner scroller
      reaches its end), because nothing reports that end to the ancestor.
      G3 T5 (2026-10-22): gpui-component 0.8.0 wraps each of its scrolling
      widgets in gpui-base's `ScrollBounce` (`src/scroll/scrollable.rs:188`,
      `src/list/list.rs:603`, `src/tree.rs:127`, `src/table/state.rs:2727`,
      `src/diff/mod.rs:557`, `src/message_scroller.rs:383`,
      `src/setting/page.rs:233`, `src/sidebar/mod.rs:455`,
      `src/command/state.rs:1033`), which keeps the wheel: in the capture
      phase the innermost area under the pointer that can scroll claims it
      and stops its propagation (gpui-base 0.8.0 `src/scroll_bounce.rs:248-270`,
      `:556-610`); gpui-base's editor claims it in the capture phase too, and
      scrolls and stops it in the bubble phase, before the page's listener
      (`src/input/base/element.rs:478-495`, `src/input/base/state.rs:2706-2776`).
      So none of the gpui showcase's eight scroll `.occlude()`s remains (the
      DataTable, List, Tree, MessageScroller, Scrollable Area, Settings frame,
      code Editor and Diff), each removed alone behind
      `a_nested_scroller_keeps_the_wheel_to_itself` on both cores. The
      Settings frame was GPUI's own `overflow_y_scroll` div, but the Settings
      fills it, so the frame never scrolled (its dead `overflow_y_scroll` went
      in G3 T6); what does is the Settings' page
      list, wrapped at `setting/page.rs:233`. The occlusions covered whole demo
      boxes, so the page now also scrolls over a box's parts that do not
      scroll (its padding and border, the Settings' heading, sidebar search
      field and resize handle) and over an inner area whose content fits, as
      native toolkits do. Still open: scroll chaining (at its end the inner
      area keeps the wheel, and stretches where bounce is on, on macOS, iOS
      and Android, gpui-base `src/scroll_bounce.rs:170-178`, instead of
      handing over, upstream's test
      `the_innermost_area_takes_the_whole_gesture`, `src/scroll_bounce.rs:970`),
      and GPUI's own `overflow_*_scroll` divs, whose listener still moves
      every scroller under the pointer, so a nested one still needs
      `.occlude()` (the test failed, on both cores, when tried on 2026-10-22
      with the Scrollable Area's viewport made such a div and not occluded).
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still open as G3 T5 left it. gpui-component
      0.8.1 wraps its scrolling widgets in gpui-base's `ScrollBounce` at
      `src/scroll/scrollable.rs:209`, `src/list/list.rs:611`,
      `src/table/state.rs:2799`, `src/diff/mod.rs:573` and `src/command/state.rs:1034`
      (0.8.0 `:188`, `:603`, `:2727`, `:557`, `:1033`; `tree.rs`,
      `message_scroller.rs`, `setting/page.rs` and `sidebar/mod.rs` keep their lines).
      gpui-base 0.8.1's claim is `src/scroll_bounce.rs:248-270` and `:556-617`, its
      bounce default `:170-178` and upstream's test
      `the_innermost_area_takes_the_whole_gesture` `:1006`; the editor claims the
      wheel at `src/input/base/element.rs:496-513` and scrolls and stops it at
      `src/input/base/state.rs:2842-2912`. gpui-pre 0.3.10 calls the wheel event
      `ScrollEvent`; its `overflow_*_scroll` listener (`src/elements/div.rs:3383`, the
      bubble-phase listener `:3398-3399`) still moves every scroller under the pointer
      and stops none (`HitboxId::should_handle_scroll`, `src/window.rs:829`). The
      overlays' `occlude`s are gpui-component 0.8.1 `src/popover.rs:306`, `:353` and
      `src/dialog/dialog.rs:725`, `:789`, `:881`; the `:282` and `:572` above named
      other lines at 0.8.0.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1 wraps its scrolling
      widgets in gpui-base's `ScrollBounce` at `src/scroll/scrollable.rs:209`,
      `src/list/list.rs:611`, `src/tree.rs:127`, `src/table/state.rs:2929`,
      `src/diff/mod.rs:621`, `src/message_scroller.rs:413`, `src/setting/page.rs:291`,
      `src/sidebar/mod.rs:455` and `src/command/state.rs:1039`, and the overlays'
      `occlude`s are `src/popover.rs:306`, `:353` and `src/dialog/dialog.rs:725`,
      `:789`, `:882`. gpui-base 0.9.1's claim is `src/scroll_bounce.rs:248-270` and
      `:556-620`, its bounce default `:170-178` and upstream's test
      `the_innermost_area_takes_the_whole_gesture` `:1009`; the editor claims the wheel
      at `src/input/base/element.rs:770-786` and scrolls and stops it at
      `src/input/base/state.rs:2919-2991`. Two cases the entry does not mention: a
      horizontal area whose content fits passes a swipe that moves vertically to its
      parent (`src/scrollable_mask.rs:553-561`), and sideways packets keep the
      overscroll stream alive (`src/scroll_bounce.rs:575-577`). gpui-pre 0.3.12's
      `overflow_*_scroll` listener (`src/elements/div.rs:3385`, the bubble-phase
      listener `:3400-3401`) still moves every scroller under the pointer and stops none
      (`HitboxId::should_handle_scroll`, `src/window.rs:822`).
      *GPUI Kit 0.13.0 (2026-12-09):* changed in part: gpui-base 0.13.0's `ScrollBounce`
      records a `ScrollKey` for a `VirtualListScrollHandle`, so the area that scrolls a
      virtual list keeps the wheel inside a scrolling page
      (`src/scroll_bounce.rs:146-167`, `:262-289`; release notes #4363). No scroll chaining was found: upstream's test
      `the_innermost_area_takes_the_whole_gesture` is still there (`:1023`). gpui-pre
      0.3.16's `HitboxId::should_handle_scroll` is `src/window.rs:838`.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 9):* K127:
      Qt Widgets hands the wheel on at an area's end at once; `layout.scroll_chaining` `Some(true)` in
      `presets/kde.rs` (7a066f977), read by gpui's `widgets::WheelChain` (tests
      `the_wheel_at_an_inner_end_moves_the_page`, `with_no_chaining_the_page_stays_at_an_inner_end`), egui's
      `scroll.rs` and iced's `widgets/scroll.rs`. By the ruling's reading gpui-base 1.0.0 hands the wheel on itself
      too, so the upstream request is no longer needed. What is left, the other desktops' wheel, stands in
      docs/todo.md as `[measure 0.8.4] (backlog 4741)`.

### Closed items from native-theme-iced: the same audit (found 2026-09-20, fixed in v0.5.9)

- [x] (`styles::menu`: `selected_background` ← `menu.hover_background`.) Menu/pick-list highlight takes the platform accent: `Palette.primary`
      (`palette.rs:41`) feeds `overlay/menu.rs:658` `selected_background`,
      where the platform's field is `menu.hover_background`. Exactly the gpui
      defect. `primary.strong` is also read by focused-input border, radio dot,
      pick-list hover border, checkbox hover fill and scroll-thumb hover, so
      the fix is an explicit `menu::Style`, not an override of the token.
- [x] (Palette: `secondary.base` ← `input.placeholder_color`, labelled by the window text, `secondary.strong` a copy of it; `styles::text_input`, `text_editor` and `pick_list` state the placeholder exactly.) `button.background_color` is written into `secondary.base.color`
      (`extended.rs:109`), which iced reads as *placeholder text*
      (`text_input.rs:1769`, `text_editor.rs:1476`, `pick_list.rs:910`). On
      adwaita light that is `#e8e8e8` on a `#fafafb` field — about 1.15:1, so
      the placeholder is invisible. `input.placeholder_color` exists and is
      never read.
- [x] (`styles::scrollable`, per axis.) Hovered/dragged scrollbar thumb takes the accent
      (`scrollable.rs:2385, 2414`); `scrollbar.thumb_hover_color` and
      `thumb_active_color` exist and are never read.
- [x] (Each role has its own function: `scrollable`, `toggler`, `menu`, `pick_list`, `text_input`, `container_card`, `button`, `rule`, `checkbox`.) `defaults.surface_color` drives nine unrelated roles
      (`extended.rs:111`): scrollbar rail, unchecked switch track, menu panel,
      closed pick-list, disabled input, rounded box, button hover, rule,
      several checkbox states. Each has its own native field. An "off" switch
      is currently indistinguishable from the page on adwaita.
- [x] (`styles::text_input` / `text_editor`: `selection` ← `input.selection_background`.) Text selection takes a 40% accent tint (`text_input.rs:1771`) rather
      than `input.selection_background`; the connector's own
      `selection_color()` helper is never used in `to_theme`.
- [x] (Every style function emits its widget's own `border.*`; `styles::rule` takes `separator.line_color`.) Borders, dividers, rails and tracks come from a lightness deviation of
      the window background, not from `defaults.border.color` /
      `input.border.color` / `checkbox.unchecked_border_color`; the
      connector's `border_color()` helper is never written into the theme.
- [x] (`secondary.strong` is now a copy of `secondary.base`; `styles::button` states hover and pressed from `button.hover_background` / `active_background`, composited over the idle fill.) `apply_overrides` writes only `.base` entries, so `.weak` / `.strong`
      keep values generated from the unoverridden palette: a button painted
      with the platform's surface jumps to an unrelated tone on hover, and
      `button.hover_background` is never read.
- [x] (`font_size` and `mono_font_size` take the preferences and `from_system` returns them; `to_theme` does not, because a palette has nothing for them to act on — reduced transparency and reduced motion have no receiver in iced.) `to_theme` takes no `AccessibilityPreferences` (`iced/src/lib.rs:113`),
      so text scaling, reduced transparency and reduced motion never reach an
      iced application at all.
- [x] (`widgets`, `iced_aw` and the four icon features; the icon features are in `default`.) The iced connector declares no `[features]`, so a consumer depending on
      it alone gets `native_theme::icons::load_icon` returning `None` for every
      icon; the gpui connector forwards the four icon features.
- [x] [1.0] (backlog 3593) The iced `geometry` gap stays: the connector has no counterpart of the
      gpui connector's `geometry` module, because iced takes geometry through
      builder methods on each widget. Native values with a builder receiver
      (`Checkbox::size` / `Radio::size` ← `checkbox.indicator_width`,
      `::spacing` ← `label_gap`, `Toggler::size` ← `switch.track_height`,
      `ProgressBar::girth` ← `progress_bar.track_height`, the rule's thickness
      ← `separator.line_width`, `pick_list::Handle::Arrow { size }` ←
      `combo_box.arrow_icon_size`) are named in the style functions' doc
      comments and applied by the showcase; spacing comes from the model's
      `LayoutTheme`, which is public on `Theme` / `SystemTheme` and needs no
      connector API. `scripts/check_widget_coverage.py` keeps *widget*
      coverage visible; nothing mechanical yet lists native geometry fields
      that no iced builder receives.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The connector now has
      `button_padding`, `input_padding`, `combo_box_padding`, `control_line_height`, `at_least`,
      `pick_list_handle`, `switch`, `radio`. `src/mapping.rs` and README "Metrics, fonts & kerning". Only the
      wish for a mechanical list of fields without a receiver is left (F).

### Closed items from Research

- [x] `checkbox.indicator_color` inherited `defaults.text_color` until v0.5.9,
      against `platform-facts.md` §2.5 (on-accent on all four platforms);
      corrected to `defaults.accent_text_color`. The test that ties
      `docs/inheritance-rules.toml` to the proc-macro attributes
      (`uniform_rules_all_accounted_for`) checks that each key is *present* on
      both sides and never compares the inheritance **target**, so the
      published rule file can drift from the code with no test noticing. Add a
      target-level assertion, then audit the other rules against
      platform-facts the way this one was found.
      Done 2026-10-11 (890edc88): `uniform_rules_all_accounted_for` checks
      the 86 rules' sources, 67 against the derive's recorded `inherit_from`,
      4 against the border inventory and 15 against a hand-kept list.
- [x] The showcase's "Text Input" tooltip claims the input background is
      `background`; `Input` paints `Theme::input_background()`, which equals
      `background` only in light mode (gpui-component 0.6.4
      `src/theme/mod.rs:379-385`). Noticed while adding the InputGroup section
      in v0.5.9; correct the tooltip (and check the sibling widgets' claims).
      **Done in the v0.5.9 showcase-app work:** the Input, Textarea,
      NumberInput, OtpInput, Checkbox, Radio, Select and Combobox infos take
      their fill claim from one mode-aware helper (`info/chrome.rs`,
      `input_background`).
- [x] [v0.7.0] Make the layout-dump gate deterministic: `--dump-layout` records the
      Widget Info and status-bar readout of the element under the pointer
      (`chrome.info.*`, `chrome.status_bar.shown`), so a before/after
      comparison differs with where the pointer sat (v0.6.1 had to filter
      those keys); park the pointer outside the window during a dump, or
      leave those keys out of the dump.
  *Closed by M8 T12 (2026-10-17, fc2fa811):* the dump ignores the pointer
      (Step 6 ruling): under `--dump-layout` each showcase keeps the window's
      own pointer off its widgets with its capture shield (gpui's and iced's
      `CliArgs::shields_pointer`, egui's `CliArgs::shields_pointer` read by
      `raw_input_hook`), so the keys stay in the list and the comparator, the
      Widget Info rows hold their hint and `chrome.status_bar.shown` is not
      drawn; `--pointer X,Y` still holds a pointer of its own. Each showcase's
      `a_layout_dump_is_the_same_under_the_pointer` checks it. Two live dumps
      of each showcase are byte-identical. The release asset run now compares
      the three at rest (c20daadc).
  Archived 2026-10-17 (M8 T21): ticked in 70ead29f.
- [x] [1.0] (backlog 3723) `button.hover_text_color` and `button.active_text_color` equal
      `button.font.color` in all 16 presets, so the per-status label rows of
      both contracts cannot tell hover or pressed from idle today. Either the
      platforms really keep the label, or the presets never recorded it.
      *Re-measured 2026-10-11 (17 presets):* the hover label equals the idle
      one in all 34 combinations; the pressed label differs in three:
      kde-breeze light (`#ffffff` against `#232629`) and windows-11 in both
      modes (`#0000009e` against `#000000e4`, dark `#ffffffc5` against
      `#ffffff`).
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The builders now state the
      label per state with a source, and equal is what the platforms draw. Label rules in the seven light
      snapshots (Windows and macOS 12-15 differ when pressed); material.md 42, kde.md D7.
- [x] [1.0] (backlog 3742) kde-breeze states `switch.thumb_diameter == switch.track_height` (18/18),
      so `styles::toggler` emits a thumb inset of zero there. Breeze does draw
      a handle as tall as its groove; confirm against Breeze's metrics.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The track is 12 and the handle
      18, as Kirigami draws it. `presets/kde.rs` `SWITCH_TRACK_HEIGHT`, `SWITCH_THUMB_DIAMETER`, both cited.
- [x] [1.0] (backlog 3745) Since v0.5.9 the iced connector writes `background.base.text` from
      `defaults.text_color`, where iced's `readable()` used to substitute a
      higher-contrast colour below 6.0:1. That now shows the platform's own
      4.13 (solarized light), 4.75 (solarized dark) and 4.52 (tokyo-night
      light) window text. If those are preset errors rather than the themes'
      own values, the presets are where to correct them.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The colours are the themes' own
      (base00, base0, `fg`), so nothing is to be corrected. `palette/bundled.rs`, each slot cited to upstream.
- [x] [1.0] (backlog 3751) How a platform draws a *disabled checked* checkbox is not modelled.
      `platform-facts.md` §2.5 records no disabled indicator colour; the one
      disabled mechanism it records for a checkbox is `disabled_opacity`
      (dim the accent fill and the on-accent mark together). The model instead
      gives one `checkbox.disabled_background` for checked and unchecked alike,
      and `checkbox.disabled_opacity` has **no receiver** in native-theme-iced
      (iced's `checkbox::Style` has no opacity; it would have to be multiplied
      into the emitted alphas). Since v0.5.9 `styles::checkbox` paints the
      disabled mark with `checkbox.disabled_text_color` on that fill — the
      platform's own disabled pair, 1.07–4.02:1 over the 34 combinations (the
      iced contract's report, 2026-10-11), where in v0.5.9 the on-accent mark
      on the neutral fill was worse than the platform's own in 26. Decide
      whether the model should state a disabled *checked* fill (or the
      connector apply `disabled_opacity`), then revisit that arm; it is
      one match arm plus `native_checkbox_mark` in the contract.
      Half settled 2026-09-28 by the disabled rule (`docs/platform-facts.md`
      §2.1.6: a connector applies the disabled colours *and*
      `disabled_opacity`; the data makes the one the platform does not use an
      identity): `styles::checkbox` now multiplies every disabled colour's
      alpha by `checkbox.disabled_opacity`, and where no `disabled_background`
      is stated (adwaita) a disabled box is its enabled self, checked fill and
      on-accent mark included. What stays open is a platform that dims by
      colour and draws a checked box differently from an unchecked one
      (Breeze's Disabled palette has a Selection set, `#e3e5e7` / `#1f2124`,
      computed with KColorScheme 6.30.0): the model's one
      `disabled_background` cannot say so.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The model can tell a disabled
      checked box from a disabled empty one, and all seven presets do. `checkbox.indicator(DISABLED |
      CHECKED)` in all seven snapshots; iced `checked_disabled_background` in `mapping/styles.rs`
- [x] [1.0] (backlog 3777) Audit the other `docs/inheritance-rules.toml` rules against
      platform-facts the way `checkbox.indicator_color` was found: the
      second half of `docs/archive/todo_closed.md`, *Closed items from
      Research*, "`checkbox.indicator_color` inherited `defaults.text_color`
      until v0.5.9", which 890edc88 left open.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* 0.8.0 removed the inheritance;
      the file is a record nothing reads. Header of `docs/inheritance-rules.toml`. Values that came from it
      and stayed wrong are in the fact files (rationale section 0, cause 3).

### Closed items from What the audit turned up that is ours to fix

- [x] **A `DataTable` can take the platform's row height today.** `Size::Size(px)`
      returns the pixel value verbatim from `table_row_height`
      (`sizing.rs:57-65`), and `table_cell_padding` has *no* `Size::Size` arm
      (`:67-95`), so it falls to the same Medium edges a default table already
      uses — `DataTable::with_size(Size::Size(px(list.row_height)))` changes
      the row height and nothing else. `list.row_height` is modelled and
      `geometry::list_item` already applies it to `List` and `Tree` rows.
      Caveat worth reading before using `Size::Size` more widely: `smaller()`
      maps it to `v * 0.2` and the private `as_f32` returns the raw pixels
      where the enum arms return 0..3, so anything ordering sizes numerically
      misreads it.
      **Done in v0.6.1:** `geometry::data_table_size`. Since gpui-component
      0.7.1 the same `Size::Size` is also what keeps the cells from `text_sm`
      (`sizing.rs:323-333`).
- [x] **"Not themeable" has become a bucket, and that is the volume complaint.**
      Of its 247 entries, 207 now carry an upstream citation, a Tier U verdict
      or a named model gap — the audit's output. The other **40 are not
      resolvability claims at all**: they are API and demo facts that no theme
      on any platform could set. A `ContextMenu`'s trigger is right-click, a
      `PieChart` takes an `inner_radius`, an `OtpInput` has two groups, a
      `Sheet` can be placed on any of four edges, the chart panels list nine
      such options between them. Every one is true and every one is filed
      under a heading that says the theme cannot set it — which is also true,
      and useless: a reader scanning for *what the native theme did* has to
      step over them.

      The fix is a fourth section, not a deletion — that information is worth
      having, just not under that heading. `widget_tooltip` and
      `widget_tooltip_themed` would take one more slice and `hover_info` a
      sixth argument, across 107 call sites: mechanical, and large enough that
      it wants a decision first. Proposed heading: **"This demo:"**, leaving
      "Not themeable" for what the audit actually produced. Decide before the
      next pass, because every note corrected in the meantime is a note that
      may have to move. Two found while
      auditing: a `Select`'s and a `Combobox`'s caret are painted with
      `muted_foreground` (`select.rs:593`, `combobox.rs:655`), and a
      `DropdownButton`'s with the button variant's own foreground at 75%
      (`button/button.rs:732`). All three are theme reads no panel claims,
      because a claim carries a swatch and these are parts of a widget rather
      than the widget. The omission report does not catch them either — the
      files are cited, so their fields count as named. Decide whether the
      colours section should cover a widget's *parts*, and if so whether
      `muted_foreground` on a caret is even right: the platform states
      `combo_box.font.color` for the trigger, and a dimmed arrow is upstream's
      choice, not the platform's.
      **Closed by the v0.5.9 showcase-app work:** the per-instance
      `WidgetInfo` has a fourth section, *This instance*, for the API and
      demo facts, and *Not themeable* keeps the resolvability verdicts. The
      parts question stays open: a Select's and a Combobox's caret are
      still a *Not themeable* note that says its colour is themed
      (`muted_foreground`), not a colour claim with a swatch.
- [x] **A `geometry::toggle`.** A `Toggle` applies the caller's refinement
      last (`button/toggle.rs:215`) *and* folds it into its checked style
      (`:207-212`, gpui-base `toggle.rs:91-101`), so `segmented_control`'s
      `segment_height`, padding, font and -- on a checked toggle --
      `active_background` and `active_text_color` all have a receiver. Only
      an unchecked toggle's hover is out of reach (Tier U: it is set with
      `.hover()` on the base element). Found 2026-09-22 from a panel that
      called the whole thing Tier U.
      **Done in v0.6.1:** `geometry::toggle` carries the text alone:
      `button.font`'s size and weight and the platform's line height, over the
      `text_sm` gpui-component 0.7.1 sets on a Medium `Toggle`.
- [x] **The showcase's animated icons read the platform, not gpui's switch.**
      The frame timer checks `detect::prefers_reduced_motion()`
      (`showcase-gpui.rs:1947`, before the example became a module tree),
      while the spinning icons go through
      `with_animation`, which honours `App::reduce_motion`
      (`gpui-pre elements/animation.rs:74-80`) -- the switch `apply_system_theme`
      forwards the platform's preference into, and one an application can
      also set itself. Reading `cx.reduce_motion()` would make the two agree.
      **Done (d1045eb):** the Icons page and the frame timer both read
      `cx.reduce_motion()`. Under reduced motion the timer still wakes; each
      tick returns without advancing a frame (`app.rs`, the frame timer).
- [x] **The model's toolbar is read by nothing.** `ToolbarTheme` states
      `bar_height`, `item_gap`, `icon_size`, `font`, `border` and
      `background_color`, every bundled preset states the first two (KDE 40px
      and 0, Adwaita 47px and 6, iOS 44px and 8), and the KDE reader fills
      `toolbar.font` from `toolBarFont` -- and no line in either connector
      reads any of them. There is no `geometry::toolbar`, so the showcase's
      application-drawn toolbar borrows the button's control height, the
      generic `widget_gap` (6px on KDE, where the platform says 0), the
      `container_margin` and gpui-component's `tab_bar` colour, and
      `icon_size_toolbar` reads `defaults.icon_sizes.toolbar` rather than
      `toolbar.icon_size` (which inherits it, so they only differ where a
      platform states a toolbar-specific size). A toolbar is the textbook
      application-drawn row, so this is the builder an application needs
      most. Found 2026-09-22.
      **Done (b3dea4f):** `geometry::toolbar` carries `bar_height` (as a
      minimum height), `item_gap`, the `border` padding, `background_color`
      and the `font` size and weight, and `icon_size_toolbar` reads
      `toolbar.icon_size`. The showcase's toolbar is drawn with both. What
      checking the presets against platform-facts §2.13 found is the next
      item.
      **Update (v0.5.9 unstated sizes):** Adwaita's 47px above is the
      headerbar's; GNOME's `.toolbar` row sets no minimum height (platform-facts
      §2.13, corrected per ruling R6). `toolbar.bar_height` is `Option<f32>`
      now, adwaita, kde-breeze and the colour-scheme presets state none, and
      `geometry::toolbar` sets its minimum height only where one is stated.
- [x] **KDE's toolbar height has no source, and no preset states a toolbar
      padding.** Checked 2026-09-22 against platform-facts §2.13 before
      `geometry::toolbar` relied on the presets:
      - `kde-breeze.toml:198`/`:478` and `kde-breeze-live.toml:113`/`:272`
        state `bar_height_px = 40.0`, where §2.13's KDE column says
        **(none)** -- sizes to content (`platform-facts.md:1340`). The value
        has no source. It entered in e3ecee8 (2026-03-27, the per-widget
        preset migration), which replaced KDE's `[widget_metrics.toolbar]`
        -- `item_spacing = 0.0` and `padding = 6.0`, no height -- with a
        `[toolbar]` table that added `height = 40.0`. 40 is the toolbar
        height the removed generic `default.toml` and the community presets
        carry; no comment in the preset, no platform-facts row and no reader
        states it (`kde/metrics.rs:95` sets only `item_gap`). It survived the
        renames in 1b97af1 and 51d44ea, and the v0.5.4 audit saw it and
        passed it as "OK -- reasonable"
        (`docs/archive/v0.5.4_native-theme.md:3474`). A preset has to state
        something, because `ResolvedToolbarTheme::bar_height` is a plain
        `f32`; so `geometry::toolbar` applies it as `min_h`, a floor the row
        may grow past, not a fixed height. Whether the model should let KDE
        leave it unstated is the open question.
      - No preset states `toolbar.border.padding_*`, so it resolves to 0 on
        every preset (a widget border's padding defaults to 0,
        `resolve/validate_helpers.rs:337`) and `geometry::toolbar` pads the
        row by 0. §2.13 states 6 for KDE (`ToolBar_ItemMargin`), 6 for GNOME,
        8 (measured) for macOS and 4 left / 0 right for Windows. Every preset
        had a `toolbar.padding` until 1b97af1 (2026-04-07, the schema rename
        per property-registry.toml) dropped it without carrying it to
        `[toolbar.border] padding_horizontal_px`.
      - The Windows reader sets `toolbar.item_gap = 4.0`
        (`windows.rs:240`, `:296`) where §2.13 and `windows-11.toml:217`
        say 0.
      The rest agrees with §2.13: bar height 38/47/48 (macOS, GNOME, Windows
      compact), item gaps 8/6/0 (macOS, GNOME, Windows) and 0 (KDE), and the
      toolbar icon size, which every preset leaves to
      `defaults.icon_sizes.toolbar` (22 KDE, 16 GNOME, 20 Windows, 24 macOS
      small mode). No preset value was changed.
      **Done (24da5c1, 70d705f), all three findings:**
      - `toolbar.bar_height` is `Option<f32>` (24da5c1), and kde-breeze and
        kde-breeze-live no longer state one (70d705f). Nor do adwaita, whose
        47 was the headerbar's (ruling R6), and the colour-scheme presets,
        whose 40 (material's 64) had no source. `geometry::toolbar` sets its
        minimum height only where one is stated; macos-sonoma's 38 and
        windows-11's 48 remain.
      - An unstated padding side resolves to `None`, not 0, and the native
        presets state §2.13's toolbar padding: KDE 6 and GNOME 6 on every
        side (both cells corrected: Qt pads a toolbar's items on all four
        sides, `qtoolbarlayout.cpp:87-89`; libadwaita's `.toolbar { padding:
        6px }`), macOS 0/8/0/8, Windows 0/0/0/4.
      - The Windows reader's `toolbar.item_gap` is 0.
      The gate `native-theme/src/presets/documented_sizes.rs` now holds the
      presets and the readers to §2.13. Plan:
      [archive/todo_v0.5.9_unstated-sizes-and-chrome-ux-plan.md](archive/todo_v0.5.9_unstated-sizes-and-chrome-ux-plan.md).
- [x] (Three copies, iced, gpui and egui: now `AccessibilityPreferences::text_scale_factor` and `scaled` in the core crate, which all three call; their crate docs say what each flag does.) `text_scale_factor` (finite and positive, else 1) is written twice, once
      per connector; a method on `AccessibilityPreferences` in the core crate
      would state it once.
- [x] **macOS: the Sidebar icon runs into its rail item's padding.** Under
      macos-sonoma at 96 DPI (rem 17.33px) the icon rail's items are 30px
      wide, and gpui-component's `p_2` on every side (sidebar/menu.rs:284)
      leaves about 12.7px, so the 16px icon runs about 1.7px into the
      padding on each side. It still lies inside its item. The padding is
      upstream's; measured in v0.5.9 Task 5. *Re-measured at 72 DPI*, the
      DPI macOS resolves at and the only one the showcase shows macos-sonoma
      at (it is offered on macOS alone): rem 13px, items 34px wide, `p_2`
      6.5px, so 21px remains and the 16px icon fits inside the padding. The
      96 DPI case does not arise.
- [x] [1.0] **The showcase's pages: the application's own values, as the chrome
      has them.** The unstated-sizes spec §3.1 rule — a named showcase
      constant only where the theme states nothing, for an element the
      showcase draws itself, with its comment and its info saying so — is
      applied to the toolbar row and the Sidebar header only. The pages
      still use `with_gap` (`support.rs`), which leaves a gap absent where
      `layout.widget_gap` is unstated, so gpui's own default gap
      applies. Every bundled preset states `widget_gap` today, but windows-11's
      6 is itself unsourced (platform-facts §2.20 says (none), see the
      follow-up plan above), so the question becomes live when that plan
      removes it.
      *Closed by M9a T11 (2026-10-18, 73ded48d, bc9ed52c):* the pages apply
      `window_margin`, `section_gap` and `widget_gap` as the Basic page does;
      where the theme states none they draw none
      (`docs/todo_code-review-findings.md`, *Step 6 — fix plan, M9a
      (2026-10-17)*, "Ruling: the pages (M9-022)"), so no page constant is
      added; the chrome's §3.1 constants stay. The distances of another role
      the pages keep (the Icons page's icon grids, the room beside the Layout
      page's Carousel, the Theme Map's swatch gaps) are named showcase
      constants, each with its comment and its Widget Info line. windows-11's
      unsourced `widget_gap` stays in the *Follow-up plan* table.
- [x] [v0.7.0] **Carry `defaults.line_height` to the code editor.** `Editor` sets
      `relative(1.5)` and then applies the caller's refinement last, with a
      comment saying that is deliberate so a text style set on the editor
      refines over it (`input/editor.rs:137-143`, `:159`).
      `defaults.line_height` is modelled — 1.4 on the bundled defaults — so
      nothing new has to be modelled: it wants a builder, or a line in an
      existing one.
      **Update (v0.5.9 unstated sizes):** `control_height` is gone, and the
      builders now apply the line height themselves: `geometry::button`,
      `input`, `select`, `combobox`, `menu_item` and `list_item` set
      `defaults.line_height` as the control's line height (`with_height_rule`
      in `geometry.rs`). So an `Input` or `Textarea` refined with
      `geometry::input` takes it over upstream's `1.25rem` rows
      (`input/input.rs:699`, set before the caller's refinement at `:719`).
      The `Editor` is what remains.
  *Closed 2026-10-26 in c77b6f77 (D4):* `geometry::editor(n)`, `defaults.line_height` and nothing else, over the `relative(1.5)` upstream's `Editor` sets on its `Input` first (gpui-component 0.8.0 `src/input/editor.rs:157`), which refines the caller's style last (`:174`); its font is already the theme's mono font (`:155-156`). The gpui showcase's `demo::editor` applies it and its Widget Info gives the builder's line. `editor_carries_the_platforms_line_height_alone` checks it over every preset and mode, and the showcase's `the_code_editor_is_refined_by_geometry_editor` the Editor it builds.
- [x] [v0.7.0] **`geometry::list` could paint the list.** `ThemeColor::list` has no
      reader (the contract says so at `contract.rs:1784`) and a `ListItem`
      paints no idle background, so `list.background_color` reaches nothing.
      On the bundled presets it falls back to the window background
      (`resolve/inheritance.rs:143-144`), so nothing is lost there; on a live
      KDE system it is `[Colors:View] BackgroundNormal` (`kde/colors.rs:91`),
      the view background rather than the window's, and that is dropped. `geometry::list` lands on the element around the rows, which
      is exactly where a fill belongs, and carries only the border
      (`geometry.rs:362-369`). One `.bg()` would carry it. Found 2026-09-22.
  *Closed 2026-10-26 in c77b6f77 (D4):* `geometry::list` fills the list view with `list.background_color` (`list_paints_the_list_background`, every preset and mode): neither a `List`, a `Tree` nor a `ListItem` at rest paints a fill (gpui-component 0.8.0 `src/list/list_item.rs:225-233`, `:257-265`). The gpui showcase's List and Tree drop the fill they painted by hand, the same colour, and the leaf route names the builder; the contract's two list pairs take the builder's fill as their surface.
- [x] [v0.7.0] **`Switch::color` is a receiver nothing feeds.** `switch.checked_background`
      is modelled and every preset states it; `ThemeColor` has no field for
      it, which is what `colors.rs`'s Issue 51 note and the contract's
      `NoReceiver` entry record -- but `Switch::color` (`switch.rs:95`) takes
      it per instance. A helper, or a `variants::` function like
      `ghost_button`, would reach every switch an application builds. Found
      2026-09-22.
      M6 T16c (2026-10-16, 12be97dd): with `widgets` the leaf reaches
      `SwitchLook` (the connector's own switch draws it), so the contract's
      `NoReceiver` entry for it exists only without `widgets`.
  *Closed 2026-10-26 in c77b6f77 (D4):* `variants::switch_color(n)`, `switch.checked_background` from the `Native` view the geometry builders take, for `Switch::color` (gpui-component 0.8.0 `src/switch.rs:101-106`; the `primary` token otherwise, `:181-184`). The gpui showcase's gpui-component switches use it; the contract's `NoReceiver` entry, which stays without `widgets` because a `Switch` built without `.color` drops the value, and `colors.rs`'s Issue 51 note name it. `switch_color_is_the_platforms_checked_track` checks it over every preset and mode, and that it differs from `primary` somewhere.
- [x] [v0.7.0] **The code editor's background is a fixed colour.** `Theme::editor_background`
      returns the highlight theme's `editor.background` and falls back to
      `input_background()` only when that is unset (`theme/mod.rs:389-394`).
      The connector installs `HighlightTheme::default_dark/light()`
      (`lib.rs:192-196`), whose `editor.background` is `#0a0a0a` and `#ffffff`
      (`theme/default-theme.json:314`, `:114`), so the fallback never fires
      and every code editor -- the `Editor` widget and any `Input` in code
      mode (`input/input.rs:640-641`), gutter included -- paints a fixed
      near-black or white whatever the platform. Every `HighlightThemeStyle`
      field is public, so the connector can clone the default and clear
      `editor_background` (letting upstream fall back to the platform's input
      background) or set it, and the same goes for `editor_active_line`, the
      gutter and the line-number colours. The syntax colours themselves are a
      separate question: native-theme models none. Found 2026-09-22.
  *Closed 2026-10-26 in c77b6f77 (D4):* the highlight theme the connector installs, in `to_theme` and in the `ThemeConfig` that `Theme::change` reads, is upstream's default for the mode with `editor_background` = `input.background_color`, the field's fill, as `geometry::input_fill` gives a text field (a code editor is an `Input` in code mode, gpui-component 0.8.0 `src/input/input.rs:720-722`), and `editor_gutter_background` that fill over `window.background_color`, opaque wherever the window is, as gpui-base wants the gutter over the text scrolling under it (`src/input/base/element.rs:3352-3358`; windows-11's field fill is translucent). Clearing `editor_background` would have landed on `input_background()`, the border token mixed toward transparent in dark (`src/theme/mod.rs:485-499`). The current line, the line numbers, the invisibles and the syntax colours stay upstream's scheme: the model states none of them (`config::highlight_style`). `the_code_editor_takes_the_platforms_field_fill` checks both fills over every preset and mode, and the Editor's Widget Info claims them.
- [x] [v0.7.0] **The iced connector reads nothing of the model's toolbar.** The gpui
      connector gained `geometry::toolbar` in v0.5.9, which carries
      `toolbar.bar_height`, `item_gap`, the `toolbar.border` padding,
      `background_color` and the `toolbar.font` size and weight
      (`connectors/native-theme-gpui/src/geometry.rs`, `toolbar`). The iced
      connector has no counterpart: nothing under
      `connectors/native-theme-iced/src/` reads `resolved.toolbar` (the one
      `toolbar` there is `defaults.icon_sizes.toolbar`, in a test of
      `icon_sizes`), and the iced showcase draws no toolbar. Parity means an
      iced reader of the same fields, and a toolbar row in the iced showcase
      to show it. Found in the final review of the v0.5.9 showcase-app work
      (2026-09-23).
      Named in the iced colour-leaf coverage test (M5 T12b, 9c46d834).
      M9b T19 (2026-10-22): the showcase half is not open, and "the iced
      showcase draws no toolbar" no longer holds: the iced showcase has drawn
      a toolbar row since the v0.5.9 chrome (`toolbar` in
      `connectors/native-theme-iced/examples/showcase-iced.rs`), which reads
      `resolved.toolbar` itself: `icon_size`, `background_color`, the
      `toolbar.border` padding, line width and colour, `item_gap` and
      `bar_height`. The connector half stays open: nothing under
      `connectors/native-theme-iced/src/` reads `resolved.toolbar` yet, and a
      reader is a connector API, which M9b leaves to this entry (M9b's fix
      plan, the ruling on what leaves M9b, item 5).
      M9b final fix (2026-10-22): the showcase's reads include
      `toolbar.font` too, the M9b T19 line left it out: `toolbar` hands
      `font: &t.font` to every item, and the bar's `Surface::Toolbar` takes
      `toolbar.font.color` as its text colour.
  *Closed 2026-10-26 in 2eca456a (D5):* the connector half, in the shape C-01 gave the dialog: `styles::toolbar(&resolved)`, the container a consumer draws its toolbar in (fill `toolbar.background_color`, text `toolbar.font.color`, iced's border, shadow and snap: the edge is the rule under the bar), `styles::toolbar_rule(&resolved)`, that rule in `toolbar.border.color` (the edge gpui's `geometry::toolbar` draws as `border_b`), and the crate-root `toolbar_padding(&resolved, default)`, `toolbar_item_gap`, `toolbar_bar_height` (the outer height, the rule included; `None` where the platform states none, KDE and GNOME, docs/platform-facts.md §2.13) and `toolbar_border_line_width`. Contract rows for the three colours; the toolbar's `UNREAD_COLOURS` entry is gone and `contract-leaves.toml` moves the three leaves to the new rows. The iced showcase's toolbar calls the API (`Surface::Toolbar` and `Line::Toolbar` go) at the same values, so its dump is unchanged; its fallbacks (`layout.container_margin`, `TOOLBAR_PADDING`, `TOOLBAR_GAP`) stay the showcase's. The toolbar font stays the showcase's to hand its items: plan §1 for 3417 gives the connector the colours and the geometry, not the font.
- [x] [1.0] (backlog 4207) **A gate the audit broke, and what that says about the others.** Writing
      `(select.rs, Caret::render)` into a note made `Caret` a "shown" widget
      in `check_widget_coverage.py`, because the gpui side read string
      literals as code — on the explicit reasoning, written into its own
      docstring, that the tightened match made literals harmless. It did not:
      the audit's citations have exactly the matched shape. Fixed by stripping
      literals on both sides, which then revealed that `Dialog`, `AlertDialog`
      and `Sheet` had been passing on prose mentions too. Worth asking of
      every other gate here: **which of them reads prose as evidence?** The
      builder-coverage and omission tests in `showcase.rs` already separate
      code from notes (`without_comments_or_strings`, `string_literals_only`),
      so they are clean; the citation gate reads only string literals by
      design. This one was the outlier, but nothing checked that.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The gate strips literals on
      both sides now. `check_widget_coverage.py`, module documentation and `strip_literals`. Its weak half is
      the entry at 4362.
- [x] [1.0] (backlog 4276) **A tab's `min_height` has a receiver nobody uses.** A `Tab` takes the
      caller's style first and then sets its own per-Size `.h()`, text size and
      colours over it (`tab/tab.rs:780-810`), but it never sets `min_h`, and
      the layout honours a minimum over a height. So `tab.min_height` (and
      `min_width`, and a font weight, which the tab sets nowhere either) would
      reach a tab the application builds -- there is simply no `geometry::tab`.
      The showcase builds its tabs from strings, so it would need to build
      `Tab`s to use one. Found 2026-09-22.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* `widgets::TabBar` draws the
      theme's least height and width. gpui widgets/tab_bar.rs (`TabBar`), which draws the theme's least height
      and width
- [x] [1.0] (backlog 4531) **The colour-scheme presets' sizes have no source.** The eleven
      colour-scheme presets (the four catppuccin, dracula, gruvbox,
      material, nord, one-dark, solarized, tokyo-night) carry sizes that
      were copied rather than sourced: their toolbar's 40 was the height
      the removed generic `default.toml` carried, and material's header
      cites Material 3 for its colours only. v0.5.9 removed only their
      `bar_height_px` (40, material 64). Decide, field by field, what a
      colour-scheme preset's size is: a value with a source, or absent, so
      that the toolkit's default or the application's stands.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Those presets are palettes now:
      colours only, laid over a native preset. `palette/bundled.rs`.
- [x] [error 0.8.3] (backlog 4130) **There is no ambient `font.weight`.** The `geometry::` builders that
      carry a font spec already carry the weight with it — `with_text` sets
      `font_weight` alongside the size (`geometry.rs:80-83`), which covers
      `input`, `menu_item`, `list_item`, `tooltip`, `status_bar`,
      `dialog_title`, `dialog_description`, `table`, `checkbox` and the rest,
      plus `button` since v0.5.9. What has no weight is everything *outside*
      a builder-styled element: gpui-component's `Theme` has no font-weight
      field, and `Root::render` sets the family, the rem size and the
      foreground but not a weight (`root.rs:582-596`), so a plain `Label`, a
      heading or any text an application draws in a `div()` renders at gpui's
      default rather than the platform's. **The route is cheap**: `Root` is
      `Styled` and applies the caller's refinement last (`root.rs:574-578`,
      `:596`), and an application constructs it — the showcase does, at
      `Root::new(showcase, window, cx)` — so one `.font_weight()` there
      cascades the platform's body weight to the whole window, builders
      included. Decide whether the connector should offer that as a root
      helper. Found 2026-09-22 from a `Label` panel that called its font
      weight hardcoded when in fact nothing sets one.
  *Closed 2026-12-24, fixed:* c4d01d3b1: `apply` registers a plugin of `Root` that lays the texts under it in
      the body's weight and slant; tests `a_root_lays_its_texts_in_the_body_weight_and_slant` and
      `root_text_carries_the_body_weight_and_slant` (`widgets/tests/root_text.rs`).
- [x] [error 0.8.3] (backlog 4562) **WinUI's combobox arrow column: a model extension.** Per-side padding
      is done (v0.5.9). WinUI measures its combobox's right padding, 0, to
      a separate 38px arrow column (platform-facts §2.24), a structure the
      model has no field for, so windows-11 states WinUI's right padding, 0
      (`native-theme/src/presets/windows-11.toml`
      `[light.combo_box.border] padding_right_px`,
      `[dark.combo_box.border] padding_right_px`), and no field
      carries the column. An arrow-column field (or a
      right padding that includes it) would let a connector with such a
      column draw it.
  *Closed 2026-12-24, fixed:* the model states the column, `combo_box.arrow_area_width` (windows-11: 38), and
      gpui's `widgets::DropDown` lays it; test `the_arrow_column_is_each_themes` (`widgets/tests/drop_down.rs`,
      52fa28240).
- [x] [error 0.8.3] (backlog 4261) **`geometry::button` gives every variant a border, and hover takes it
      back.** The builder sets `.border(button.border.line_width)` and
      `.border_color(button.border.color)` (`geometry.rs:132-133`), and Button
      applies it last (`button/button.rs:690`) -- so Primary, Secondary, the
      filled variants, Ghost, Link and Text all get a platform-coloured edge
      upstream draws only on Default and outline buttons. On hover and press
      upstream's own hover style sets `border_color` again
      (`button/button.rs:1136`, `:1213`), and gpui applies a hover style after
      the base refinement (`gpui-pre elements/div.rs:3408-3432`), so the edge
      turns `primary`, `border` or a `button_*` token -- or `transparent` on
      Ghost, Link and Text, where it vanishes. Decide whether the builder
      should set a border only for the variants that have one (a separate
      `geometry::flat_button`, or a width-free variant), and note that the
      hover colour itself is out of reach: a refinement cannot set a hover
      style. Not checked visually. Found 2026-09-22.
      *gpui round 26 (2026-12-24):* `widgets::Button` draws each variant's own line, or none, in each state
      (test `every_button_state_draws_its_body`, `widgets/tests/button.rs`, f0441a2d4). Left: `geometry::button`
      on gpui-component's own `Button` still sets one border on every variant; no limits.md row records it apart
      from this entry.
  *Closed 2026-12-25, fixed (gpui round 26, f0441a2d4; the audit of the open entries after the merge):* the
      connector's own `widgets::Button` draws each variant's own line, or none, in each state (test
      `every_button_state_draws_its_body`, `widgets/tests/button.rs`); `mapping/geometry.rs` `button`'s doc says so
      ("(4261)"). `geometry::button` on gpui-component's own `Button` still sets one border on every variant, which no
      limits.md row records (the round 26 note).

### Closed items from Follow-ups from the v0.5.9 showcase and contract work

- [x] [1.0] **Markdown headings are sized from a fixed 14px.** gpui-base draws a
      heading at `rems(2.)`..`rems(1.)` resolved against `heading_base_font_size`
      (`gpui-base text/node.rs:2891-2901`), which defaults to `px(14.)`
      (`gpui-base text/style.rs:88`), and gpui-component's
      `base_text_view_style` never sets it (`text/mod.rs:34-61`) -- so an H1 is
      28px on every platform while the body text around it follows the
      platform font. `TextViewStyle::with_heading_base_font_size` and
      `with_heading_font_size` are public; find out whether an application can
      install its own `TextViewDefaults` without upstream overwriting them on
      the next theme change, and then whether the platform's `text_scale`
      roles should drive the heading sizes. Found 2026-09-22.
      *Closed by gpui-component 0.7.3 (2026-10-14):* fixed upstream. gpui-base
      0.7.3 has no `heading_base_font_size`: a heading is the body size
      times its level's ratio, 1.8, 4⁄3, 17⁄15, 1, 14⁄15 and 13⁄15, every level
      semibold (`gpui-base text/node.rs:2867-2876, 2883-2888`), and the body
      size follows the rem the connector sets from `defaults.font.size`.
      Headings keep TextView's ratios rather than the platform's
      `text_scale` roles: editors size their headings their own way, not as
      the OS sizes its titles (the maintainer's decision for v0.7.0), and
      gpui-component builds TextView's defaults from the theme itself
      (`text/mod.rs:35-62`), so the connector installs nothing. It moves to
      the archive at the next prune.
  Archived 2026-10-17 (M8 T21): ticked in c0fa1b02.

- [x] [1.0] Two focus claims hold only while `Theme::focus_ring` is on — the
      Switch panel's ring and the DataTable panel's keyboard-focus line: with
      it off a bordered element's border is tinted instead
      (`styled.rs:269-271`). Every bundled preset turns it on
      (focus_ring_width > 0), so nothing is false today; branch the claims as
      the Carousel panel does if a preset ever states 0.
  *Closed (0.7.2, 2026-11-18, 0a6b7d1c):* the DataTable panel's keyboard-focus line was
  already conditional ("with the focus ring outside it where the theme's focus_ring
  is on", in `connectors/native-theme-gpui/examples/showcase-gpui/info/data.rs`),
  and the Switch panel's ring claim is now branched on `t.focus_ring`, as
  the Carousel panel's is; kde-breeze, windows-11 and material-3 show gpui-component's
  band only for a focus that followed a key
  (`docs/issues/0004_kde-open-items-rationale.md` D4).
- [x] [1.0] (backlog 3882) **Finish auditing the Widget Info "Not themeable" entries for
      *resolvability*.** 257 entries over 107 panels; 99 cite an upstream
      symbol, 158 do not, and an uncited one is an assertion nobody checked.
      The audit is not "is this sentence accurate" but "could the connector
      do something about it" -- those are the same question, because "not
      themeable" is itself a claim about resolvability.

      Method, one entry at a time: (1) does native-theme model a field for
      this property; (2) does a `geometry::` builder carry it; (3) does
      upstream apply the caller's refinement to the element that would
      receive it, or to an ancestor of it. A "no" at (3) with a "yes" at (1)
      is Tier U, not an absence, and the note should say which.

      Scoped by where the answer can differ: **70 of the 158 are under
      widgets native-theme models no counterpart for at all** (Alert, Tag,
      Badge, Kbd, the charts, Avatar, Breadcrumb, Skeleton, the text
      samples) -- those claims are true, but because of *our* model rather
      than upstream, so the note should say that and the fix is a model
      addition. The other **88 sit under one of the 27 modelled widgets**
      and are where a resolvable gap can hide.

      Three done, and the hit rate justifies the rest: a Button's
      `font-weight` was called hardcoded on ten panels and was simply not
      carried -- fixed, `geometry::button` now applies it. A Separator's
      thickness and a Slider's track height and thumb size are genuinely
      unreachable, but the model carries all three, so they are Tier U
      (already in "inner geometry exposed", now under *Upstream PRs to
      gpui-component*, "PR: expose checkbox/radio indicator size as theme
      token") and the notes now say so
      rather than "hardcoded".

      Forty more checked 2026-09-22, and the largest single finding is a
      **whole category the model is missing**: `Theme::motion` is a public,
      writable `MotionTokens` field (`gpui-component/theme/mod.rs:170`,
      `theme/motion.rs:8-20`: four durations, three easings, two springs, two
      distances) read by at least eighteen call sites — `Checkbox`, `Switch`,
      `Slider`, `Accordion`, `Collapsible`, `Progress`, `ProgressCircle`,
      `TabBar`, `TabPanel`, `Carousel`, the charts and the plot tooltip. The
      connector replaces the whole `Theme` on every `apply` and so overwrites
      `motion` with `Default::default()`, because **native-theme models no
      motion at all** (`model/animated.rs` is animated *icons*: frames and
      transforms, nothing about widget transitions). Four "animation:
      hardcoded" notes were therefore false — Progress, Accordion,
      Collapsible and the Switch's timing all read the theme — and the notes
      now say whose gap it is. Five others are true literals with no token
      behind them (Skeleton, Notification, Sheet, Dialog, Spinner), and the
      Carousel's note already had it right. **Decide whether to model motion**:
      the platforms do state some of it (KDE's `AnimationDurationFactor`,
      Windows' `SPI_GETCLIENTAREAANIMATION`, the existing
      `prefers_reduced_motion()` detect), and a `MotionSpec` would light up
      those eighteen readers at once.

      Also corrected: a `Button Sizes` panel called padding and min-height
      "varies per Size" where upstream copies the caller's style *before* the
      Size arm and re-applies it after (`button/button.rs:576`, `:690`), so a
      refinement wins — that demo simply omits it on purpose, and the note now
      says so. `TabBar`'s padding looked like the same shape
      (`tab/tab_bar.rs:517-518`), and that was wrong for the bar in question:
      the showcase's `TabBar` is an Underline one, whose bar and tabs have no
      horizontal padding at all, and its spacing is a per-Size gap on an inner
      row the refinement never reaches (corrected in the sixth pass below).
      The three `Link` notes became Tier U and an upstream PR candidate above.

      Six more were wrong in the plainest way — they described upstream
      inaccurately. A `Tree`'s "indent per depth level" and "hardcoded
      ChevronRight" are in neither this demo nor upstream: `Tree::new` takes a
      `render_item` closure and `tree.rs` draws no row content at all, so both
      are the application's to draw and this demo draws neither. A
      `DropdownButton`'s arrow is a `Caret` reached through
      `Button::dropdown_caret`, and its colour is the button variant's own
      text colour at 75% — themed, where the note said hardcoded. An `Alert`'s
      variant icon is a default that `Alert::icon` replaces. A `Tooltip`'s
      delay is the application's only for a tooltip set on an element: a
      `Button`'s goes through `Root`'s overlay, whose 500ms is a module const
      (corrected in the sixth pass). A
      `Sidebar`'s 255px is a fallback the caller's own `.w()` displaces. And a
      `DataTable`'s row height has an escape hatch.

      A third batch found the mistake behind several of the others at once:
      **gpui-component sets the rem to `Theme::font_size`** (`root.rs:582`), so
      a `rems()` or a `text_base()` upstream is already the platform's size.
      Six Button panels had called their label size Tier U when it is
      `button_text_size` — `text_xs`/`text_sm`/`text_base`, a fixed ratio of
      the platform's body text.
      0.7.1 (2026-10): no longer true of a Medium Button label —
      `button_text_size` is `text_sm` at Medium (`sizing.rs:337-343`); see the
      `Size::Size(px)` item below and `geometry::button_label` (v0.6.1).
      The `Headings` panel listed px figures that
      were its rem ladder at a 16px rem, which no bundled preset produces. A
      `Buttons with Icons` panel listed its icon colour as not themeable when
      it follows the button's own text token, and its icon size is rems too.
      And an `Editor`'s line height is only what the widget sets *first*:
      upstream applies the caller's refinement last and says in a comment that
      this is on purpose. Seven more were true and gained the citation that
      proves it — Breadcrumb, Clipboard, Calendar and DatePicker glyphs built
      inline with no setter, `DescriptionList` spacing, `Empty`'s dashed
      border, and a `ButtonGroup` that has no gap to set because it joins its
      buttons by turning edges off.

      A fourth pass sharpened the three remaining `inner element (Tier U)`
      notes that could be checked cheaply. All three are Tier U, but each was
      hiding half the answer: a `Checkbox`'s indicator and a `Select`'s caret
      are sized in rems and so already follow the platform's font, and the
      caret's *colour* is themed. What is genuinely unreachable is the
      absolute-px field the model states beside each -- `indicator_width`,
      `arrow_icon_size` -- because both consumers fold `Size::Size` into the
      catch-all arm.

      A fifth pass took the "unmodelled widget" bucket, and it collapsed:
      Alert, Tag, Kbd and Breadcrumb are each `Styled` and apply the caller's
      refinement after their own paddings, so "hardcoded" was wrong about
      every one of them -- what is absent is a model, not a receiver. That
      pass put `Badge` in the same list, and the sixth pass found it does not
      belong there: `Badge::render` applies the refinement to the wrapper
      around the badged element (`badge.rs:116`), and the pill is an absolute
      child built after it with its own literals, so nothing reaches it.
      Two outright falsehoods fell out with it: a `Kbd` was said to use a
      monospace font, and `kbd.rs` sets no family at all, so it inherits the
      window's platform UI font; and a `Label`'s "font weights: hardcoded"
      turned out to be the opposite -- nothing sets a weight anywhere, which
      is now its own item above.

      After five passes: sixty-three entries audited, thirty-one wrong. The
      73 left uncited were set aside as "API facts no theme could set" --
      and that label was itself unchecked.

      **A sixth pass (2026-09-22) read all 73: sixteen were wrong, and four more were themed facts filed under the wrong heading.** A
      disabled `Button`'s cursor is the default arrow, not `not-allowed`. The
      `Loading Button` demo showed no spinner at all, because a `Button` draws
      its spinner *in place of its icon* and that one had none (the demo now
      has one). An `Input`'s placeholder is painted with `muted_foreground`,
      a theme field, where the note said it was not -- and the model states
      `input.placeholder_color` from each platform's own placeholder colour, so
      that is Tier U. A `DatePicker` defaults to `%Y/%m/%d`, not `YYYY-MM-DD`.
      An `AvatarGroup` drops the fourth avatar with no marker, because its
      overflow marker is a `⋯` avatar, not a `+N` count, and only
      `.ellipsis()` adds it. `Empty`'s "hardcoded 2rem" is rems and settable.
      Markdown headings are sized from a **fixed 14px**, not from the base
      font. The code `Editor`'s background is a fixed `#0a0a0a`/`#ffffff`,
      because the highlight theme the connector installs sets one and the
      `input_background()` fallback is never reached. A `Popover`'s anchor is
      an `Anchor`, not a `Corner`; a `Sidebar`'s children implement
      `SidebarItem`; a `ContextMenu` needs `InteractiveElement` too; a
      candlestick's colours are `chart_bullish`/`chart_bearish`, not green and
      red. And the **`AppMenuBar` was empty**: it reads gpui-base's
      `GlobalState` menus, which only `set_app_menus` fills, and the showcase
      only called `cx.set_menus` (fixed: it now fills both).

      Fifteen entries in all were themed facts filed under "Not themeable":
      those four -- the icon sizes and paddings the `Attachment`, `Toolbar` and
      `Dialog` demos apply themselves -- the `Dialog`'s footer gap, and the ten
      Button panels' font-weight, carried by `geometry::button` since the
      first pass. They are config lines now.

      Re-reading found three of this audit's own corrections wrong -- the
      `Badge` padding (above), the `Tooltip` delay and the `TabBar` padding --
      and three more cited entries: the `Badge`'s text and size notes, and a
      `SidebarToggleButton` icon called hardcoded that is 1rem.

      **The colour claims have the same failure, and the gate cannot see
      it.** The citation gate checks that the cited line reads the named
      token -- not that the line is on this widget's path, in this demo's
      variant. Ten claims named the wrong token and passed: the navigation
      `TabBar` is an Underline bar, and its "active bg `tab_active`" and "bar
      bg `tab_bar`" are the `Tab` variant's (an Underline bar has no fill and
      marks the active tab with a `primary` underline); a `Calendar` has no
      `popover` fill; a `Collapsible` paints neither the `accordion` fill nor
      the `border` it was given; a `Rating`'s empty star, a `Pagination`'s
      page numbers and a `SidebarToggleButton`'s icon are not `foreground`;
      a `Combobox` row hovers with `accent`, not `list_hover`; and a
      `GroupBox`'s edge is the card's, through `geometry::group_box_content`.
      Nine more had the right token at a line borrowed from another widget,
      and five config lines were wrong (three `radius` lines the builders
      override or the variant ignores, a `Calendar` that is `radius_lg`, and
      a `ProgressCircle` that draws `spinner.diameter` at 75%).

      Tally after six passes: 136 "Not themeable" entries audited, 47
      wrong, 15 misfiled across the section, and three of the corrections
      themselves wrong.

      **A seventh pass (2026-09-22) read the 100 entries that already
      carried a citation when the audit began** and had not changed since
      -- the prose gate held their symbols, nothing held their meaning.
      Seventeen were wrong and nine more were true but hid the resolvable
      half. The wrong ones repeat the earlier shapes. "Hardcoded" said of
      rems a refinement reaches: a `Bubble`'s padding, a `Message`'s slot
      gap, a `Marker`'s row gap, a `TitleBar`'s 34px (settable; the model
      states no title-bar height). Fills called absent that are painted: an
      unchecked `Checkbox`, a `Radio` and an `OtpInput` box are all
      `input_background()`, and a `Carousel` does draw a `ring` focus ring.
      And plain misreadings: a `Radio`'s indicator is a circle, not half the
      theme radius; a `Textarea`'s rows are Input's 1.25rem, not the font's
      line height; an `Alert`'s tints are its colour faded into transparent
      white, not mixed toward white; `sheet.margin_top` is gpui-component's
      own setting, not a native-theme field; gpui *does* have a motion switch
      and `with_animation` honours it; the spacing tokens have a reader (a
      `Dialog`'s viewport margin), they just have no field behind them. Two
      Tier U verdicts were wrong the other way: a `Toggle` folds the caller's
      refinement into its *checked* style, so `segmented_control`'s active
      colours reach a checked toggle, and its size is settable too.

      The colour claims beside them had the same rate. **A named `Avatar`
      takes no theme colour at all** -- fill, initials and edge are OKLCH
      literals hashed from the initials, twelve hues -- so the three claims
      on that panel and one on `Message` described an anonymous avatar the
      demo does not show. An `OtpInput`'s digits are `foreground`, not the
      `secondary_foreground` of a masked asterisk. `MessageScroller`'s jump
      button is refined to `background`/`border`/`foreground` over its
      `secondary` variant. And **the theme's `shadow` flag has one reader**:
      `ButtonVariant::shadow` is `false` for every variant but `Custom`
      (`button/button.rs:1050-1055`), so the "shadow" config line on eleven
      panels -- six buttons, Input, NumberInput, Checkbox, Radio, Slider --
      described nothing on screen.

      Tally: 236 "Not themeable" entries audited, 64 wrong, 15 misfiled.

      **An eighth pass (2026-09-22) read every remaining colour claim
      against the code that paints the demo**, not only the cited line. The
      recurring error is a claim that names upstream's token where a
      `geometry::` builder the demo applies has replaced it: ten builders set
      a corner radius and seven a colour, and they land last. So the
      "border-radius: radius" line on eighteen panels -- ten buttons,
      Textarea, InputGroup, NumberInput, Combobox, Select, Radio, Dialog,
      AlertDialog -- showed a radius the builder overrides, and is gone; a
      Radio's and a Select's label colour is the platform's font colour, not
      the `foreground` the claim named (both now say "upstream"). Four claims
      described a variant the demo does not build: an icon badge, a `Label`'s
      highlights, an outline `Kbd`'s edge, an empty `ColorPicker` swatch (the
      demo's has a value, painted with itself). Three had no reader at all:
      `ThemeColor::list` on List and Tree, and `group_box` on a Settings page,
      whose groups are `GroupBoxVariant::Normal`. And the code `Editor`'s
      edge is the Input frame's `input`, while the `border` it claimed paints
      the indent guides. Fourteen more cited a line from another widget
      (InputGroup, NumberInput, Combobox and DatePicker borrowed `Input`'s;
      DataTable borrowed the declarative `Table`'s header and a column
      selection line for its row selection).

      Tally for the colour claims: 374 read, 30 wrong, 25 cited on a
      borrowed line; for the config lines, 36 wrong (eleven `shadow`, twenty
      radii, five others). The audit of the Widget Info panels is complete:
      every "Not themeable" entry, colour claim and config line has now been
      read against the source that paints it.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The entry itself ends with "The
      audit ... is complete"; what it found stands in entries of its own. Entry text. The 485 notes there
      today were not read again.
- [x] [measure 0.8.3] (backlog 4148) **Model the widgets the panels keep apologising for.** Alert, Tag, Kbd
      and Breadcrumb all turn out to have the *same* answer: each is `Styled`
      and applies the caller's refinement after its own paddings
      (`alert.rs:204`, `tag.rs:266`, `kbd.rs:253`, `breadcrumb.rs:175`), so
      upstream is not the obstacle — native-theme simply states no such
      widget, so there is nothing to carry. `Badge` is the exception, and an
      earlier version of this item listed it wrongly: its refinement lands on
      the wrapper around the badged element (`badge.rs:116`), and the pill is
      an absolute child built after it, so a badge model would also need an
      upstream receiver. Worth checking
      `platform-facts.md` for what the four platforms state about each before
      deciding; several (a KDE/Adwaita "tag" or "badge") may have no platform
      source at all, which would be the honest reason not to model them.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 8):* K117 to
      K126: the model's `message`, `tag`, `badge` and `breadcrumb` widgets (72e9a8795) with kde-breeze's values,
      drawn by the gpui connector's `widgets::{Message, Tag, Badge, Breadcrumb}`; the egui and iced READMEs say
      their toolkits have no such widget (iced maps `iced_aw`'s badge). KDE has no key cap (K124): a shortcut is
      plain text, as gpui's `widgets::Menu` draws it. limits.md's L177 is class D since. What is left, the other
      desktops' controls, stands in docs/todo.md as `[measure 0.8.4] (backlog 4148)`.

### Connectors: `native` and `watch` passthrough features in gpui and egui

- [x] [v0.7.0] For M6/M7 (ruling M5-02, 2026-10-14): the iced connector
      forwards native-theme's readers and watcher as two features, both off
      by default as in core, `native = ["native-theme/native"]` and
      `watch = ["native-theme/watch", "dep:iced_futures"]`
      (`connectors/native-theme-iced/Cargo.toml:42-46`; M5 T3, 80b9ad13),
      and its README's Quick start and Features sentence name them. The gpui
      connector has neither: every build turns on native-theme's `linux`,
      `macos` or `windows` through a per-target dependency
      (`connectors/native-theme-gpui/Cargo.toml:81-88`), and `watch` is on
      for its dev-dependencies only (`:96`). The egui connector forwards
      `watch` (`connectors/native-theme-egui/Cargo.toml:33`) but has no
      `native`, and turns the readers on per target the same way (`:46-51`).
      Give both iced's two passthroughs and name them in their READMEs. In
      both, an off-by-default `native` in place of the per-target readers
      means a default build no longer reads the OS, a change their
      CHANGELOGs state.
      gpui done (M6 T3, 2026-10-15): `native = ["native-theme/native"]` and
      `watch = ["native-theme/watch", "dep:futures"]` in place of the
      per-target reader lines, the dev-dependencies' native-theme with
      `native` and `watch`, the README's Quick start, Features table and
      sentence, the CHANGELOG's *Breaking Changes*; `check_release.sh`, CI,
      the crates.io workflow, the canary and `update_compatibility.sh` build
      the connector with `native,watch`. egui stays (M7).
      egui done (M7 T3, 2026-10-16): `native = ["native-theme/native"]` in
      place of the per-target reader lines, beside the `watch` it had; the
      dev-dependencies' native-theme with `native` and `watch`; the widgets
      crate forwards both (M7-33); the README's Quick start, Features table
      and sentence, the widgets README's Features sentence, the CHANGELOG's
      *Breaking Changes*. The egui legs of `check_release.sh`, CI, the
      crates.io workflow, the canary and `update_compatibility.sh` build both
      crates with `--all-features`, and `check_features.sh` each feature
      alone, so no gate line changed.
  Archived 2026-10-17 (M8 T21): ticked in 36620c8e.

### READMEs: the dependency-version check beyond iced

- [x] [v0.7.0] For M6/M7/M8 (ruling M5-20, 2026-10-14): the iced README's
      `toml` blocks are checked against the workspace's minor by
      `the_readme_depends_on_this_release`
      (`connectors/native-theme-iced/src/compat.rs:311`; M5 T11, b0efe9e3),
      so a release cannot publish a README that names the previous minor.
      The same literals stand unchecked in the gpui README
      (`native-theme = "0.6"`, `native-theme-gpui = "0.6"`,
      `connectors/native-theme-gpui/README.md:104-105`), the egui README
      (`native-theme-egui = "0.6"`,
      `connectors/native-theme-egui/README.md:124`), the core README
      (`native-theme = { version = "0.6", features = ["native"] }`,
      `native-theme/README.md:180`) and the build README
      (`native-theme-build = "0.6"`, `native-theme-build/README.md:30`).
      Give each crate the same check: gpui in M6, egui in M7, core and build
      in M8.
      gpui done (M6 T3, 2026-10-15): `the_readme_depends_on_this_release`
      and its parser test in `connectors/native-theme-gpui/src/compat.rs`,
      beside the floor checks; the README's two `toml` blocks (the Quick
      start, *Runtime theme change*) name 0.6 until the 0.7.0 bump, which
      the test then fails until they follow. egui, core and build stay.
      egui (M7 T3, 2026-10-16): no third copy of the check (the M6 T3
      ruling); the egui README's Quick start and the widgets README's new one
      name 0.7, the coming release's minor, and M8's one workspace check (the
      *For M8* entry on the README check) takes both READMEs with core's and
      build's.
  *Closed by M8 T9 (2026-10-17, 9246c7de):* one workspace check,
      `scripts/check_readme_versions.py`, holds every README's `toml` blocks
      (the root's, core's, build's, the three connectors' and egui-widgets')
      to one rule: each `native-theme` and `native-theme-*` dependency names
      the workspace version's `major.minor`, so the release bump moves every
      README at once and the check holds them there (the Step 6 amendment,
      no rule predicting the next version from the CHANGELOG). The egui and
      egui-widgets READMEs name the workspace's 0.6 again, not 0.7 as M7 T3
      wrote them; the gpui, iced, core and build READMEs name 0.6 until the
      0.7.0 bump. `scripts/check_release.sh` (both modes), ci.yml's
      documentation job and publish.yml run it.
      2026-10-17 (M8 T11): publish.yml no longer runs it itself; it calls
      ci.yml, whose documentation job runs it, on the tag's commit.
  Archived 2026-10-17 (M8 T21): ticked in 304544ed.

### Closed items from Connectors: a public theme builder that takes the mode

- [x] [v0.7.0] All three connectors (M5 T4 ruling, 2026-10-14): iced's
      public `to_theme(&resolved, name)` leaves `Extended::is_dark`, which
      iced uses for the window title bar, to iced's lightness test of the
      background, because a `ResolvedTheme` carries no mode
      (`connectors/native-theme-iced/src/lib.rs:317-328`); `from_preset`,
      `from_system` and `SystemThemeExt::to_iced_theme` pass the mode to the
      private `to_theme_in` (`:330-335`). An application that resolves a
      theme itself, as the iced showcase's `load_adwaita_fallback` does
      (`connectors/native-theme-iced/examples/showcase-iced.rs:1152-1168`,
      `to_theme` at `:1162`), gets the guess. Nothing differs today: no
      bundled preset is misjudged by the test (the M3-15 ruling), and
      adwaita's backgrounds agree with their modes. Decide on a public
      builder that takes the mode, which the showcase's fallback would then
      use. In the siblings: gpui's `to_theme` takes `is_dark: bool` already
      (`connectors/native-theme-gpui/src/lib.rs:213-219`), where M1-T7-06's
      `Loaded` carries `mode: ColorMode`; egui's `to_theme` compiles one
      variant into both of egui's styles
      (`connectors/native-theme-egui/src/ext.rs:134-137`), and
      `ThemeAtlas::builder` takes the two variants and `Builder::os_mode`
      (`connectors/native-theme-egui/src/atlas.rs:599`).
  *Closed by M8 T4 (2026-10-16, 8d0e029f):* iced's `to_theme_in(resolved, name, mode: ColorMode)` is public, `to_theme` calls the private `Option` form and its doc points at `to_theme_in`, and the showcase's `load_adwaita_fallback` builds its theme with it in the mode it resolved (`Resolved::mode`). gpui's `to_theme(.., is_dark: bool, ..)` stays (the line below); egui needs nothing (`Builder::os_mode` takes both variants).
  Archived 2026-10-17 (M8 T21): ticked in b1fcb373; its "above", "below" and "next entry" mean `docs/todo.md` at 6980aa05.

### Contracts: the connectors' widgets

- [x] [v0.7.0] A design question for all connectors (M5 T7 ruling,
      2026-10-14): the iced contract covers every palette slot the
      connector writes and every field of a `styles::*` output
      (`connectors/native-theme-iced/src/contract.rs:1-3`), so a widget of
      the connector's own is outside it. iced's `Spinner` draws a
      freedesktop indicator's `currentColor` in `defaults.text_color` and a
      Material or Lucide one in `spinner.fill_color`
      (`connectors/native-theme-iced/src/spinner.rs:126-132`), and only its
      unit test `a_symbolic_freedesktop_indicator_is_drawn_in_the_text_colour`
      (`:359`) checks the first. Decide whether a contract also rows a
      widget's reads, in iced (`Spinner`), gpui (the theme-drawn widgets of
      its `widgets` feature, `connectors/native-theme-gpui/Cargo.toml:32-35`)
      and native-theme-egui-widgets, or a widget's unit tests stay its only
      check.
  *Closed by M8 T7 (2026-10-16, c94f1a1b, c645b2d5, 637f8fef):* a connector's own widget is a sink of a colour-leaf coverage test, with no second contract (Step 6 ruling), in all three. iced: the `Spinner` reads the theme through `spinner::Look::of`, and two accessor rows read it (`spinner.fill_color`, the arc and a bundled set's tint; `defaults.text_color`, a freedesktop indicator's `currentColor`), which `every_colour_leaf_reaches_a_row_or_is_named` requires each leaf to reach and its splice drift check holds to the leaf. gpui: the seven `widgets` Looks were sinks of its coverage test already (M6 T16). egui: the ruling's premise that native-theme-egui-widgets reads only the atlas's cells was wrong; it reads leaves from `resolved_for` too, and since c645b2d5 each widget reads its colours through one `Look` (the spinner, switch, slider, links, progress bar, radio button, segmented control and painted expander; the drop-down reads none; since 637f8fef the spinner's carries `defaults.text_color` to a freedesktop indicator as its icon key's tint, where the connector's `load_color` read it), which `each_widget_draws_in_the_colour_leaves_it_lists` (the crate's `tests.rs`) splices every colour leaf against in all 34 combinations: a widget whose `Look` moves under a leaf its `WIDGET_READS` row does not list fails it, as does a listed leaf that moves it nowhere, and `every_look_is_read_by_the_coverage_test` requires every `Look` the crate defines to be spliced. The one colour read the egui widgets make outside a `Look` is the expander's arrow over egui's own header, drawn by the connector's `expander_icon` and rowed by `connectors/native-theme-egui/mapping.toml:2727-2729` (`expander.arrow_color`, `tested_by = "T18(f)"`). The atlas's cells stay `mapping.toml`'s rows. In all three a read added outside the widget's Look later would not be seen: the widgets still take the whole `ResolvedTheme`.
  Archived 2026-10-17 (M8 T21): ticked in 80c6cf02.

### gpui-fast pins `taffy = "=0.15.0"`

- [x] [upstream] gpui-fast 0.1.12 requires taffy at exactly 0.15.0
      (`Cargo.toml:344-345`), where gpui-pre 0.3.10 takes it with a caret
      (`Cargo.toml:524-525`). So a workspace that builds both cores, ours
      among them, locks gpui-pre to taffy 0.15.0 too, while an application on
      gpui-pre alone resolves 0.15.1. Our CI and the dependency canary
      therefore cannot test the taffy that applications on the default core
      get. G4 measures it once, in its plan's Task 6. For the maintainer to
      raise upstream (an agent files nothing); re-check it at the next GPUI Kit
      upgrade.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* measured once: gpui-pre on taffy 0.15.1 lays
      the showcase out as on 0.15.0. Emptying the connector's `gpui-fast` feature does
      not drop gpui-fast from Cargo.lock, which keeps an optional dependency that an
      enabled feature names weakly: `gpui-fast?/test-support` in the `test-support`
      features of gpui-kit 0.8.1 (`Cargo.toml:81-82`, with `gpui-fast-platform?`),
      gpui-base 0.8.1 (`:48`) and gpui-component 0.8.1 (`:75`), which the connector's
      dev-dependency turns on (`connectors/native-theme-gpui/Cargo.toml:104`). So the
      measurement patched gpui-fast instead, in the working tree only: a copy of
      gpui-fast 0.1.12 outside the repository with its taffy requirement relaxed to
      `"0.15.0"`, a `[patch.crates-io]` entry for it in the root Cargo.toml, and
      `cargo update -p taffy --precise 0.15.1`, after which `cargo tree -i taffy`
      shows gpui-pre 0.3.10 on taffy 0.15.1. The gpui-pre suite passed (`cargo test -p
      native-theme-gpui --features native,watch --all-targets`: 387, 331 with one
      ignored, 18, and three ignored), `the_fallback_stack_copy_is_gpuis` and
      `the_labelled_separator_centres_its_label` among them, and the `--dump-layout`
      runs for kde-breeze and adwaita, light and dark, on the Basic and Layout pages,
      are byte-identical to the 0.15.0 build's. The root Cargo.toml and Cargo.lock
      were restored and the copy deleted. The pin stays a gap at the next upgrade: our
      lock cannot carry 0.15.1 while gpui-fast pins 0.15.0.
  *Closed 2026-11-17 in 30b3e6d5:* gpui-fast 0.1.15 asks for taffy `"0.15.0"` without
  the exact pin (its `Cargo.toml:347-348`; 0.1.12 `"=0.15.0"`, `:344-345`), as
  gpui-pre 0.3.12 does (`Cargo.toml:527-528`); `cargo update -p taffy` moved the lock
  to 0.15.1, which both cores now build on; the checks D.6 names passed.

### gpui: the widgets' own icons follow the theme's icon set

- [x] [v0.7.x] gpui-component's widgets draw their own Lucide glyphs — a
      `Select`'s or `Combobox`'s caret, the check mark beside a chosen row, an
      empty list's Inbox and the like — whatever the theme's icon set, until
      the connector or the gpui showcase sets the application's icon resolver
      (`set_icon_resolver`, gpui-component 0.9.1 `src/icon.rs:77-106`), which
      every `Icon` drawn from an asset path asks first.
      *GPUI Kit 0.10.0 (2026-11-18):* three more: the Spinner's own
      `IconName::Loader` on a loading `Button` that sets no `loading_icon`
      (gpui-component 0.10.0 `src/spinner.rs:25`; a loading button without an icon
      shows the spinner too, `src/button/button.rs:777-786`), the mixed check box's
      `IconName::Minus` (`src/checkbox.rs:230-250`, `:284-290`, `:354-370`), and
      `ChevronLeft` in a right-to-left layout, where the widgets' chevrons mirror
      (`docs/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, §1.3 and §1.5).
      *Closed 2026-11-19 by `dce5a987` (the connector's `icons::WidgetIcons`) and
      `352062e8` (the gpui showcase installs it):* gpui-component's widgets draw the
      theme's icon set under Lucide, Material and a freedesktop theme; under SF
      Symbols and Segoe Fluent they keep gpui-component's glyphs, the open entry
      *gpui: the widgets' own icons under SF Symbols and Segoe Fluent*; the three
      icons its line of 2026-11-18 names are names of the connector's tables and are
      served with the rest.

---

### gpui: the editor's status colours are partly upstream's scheme

- [x] [error 0.8.3] (backlog 5194) The connector installs gpui-component's default highlight scheme
      and replaces only the editor's fill and its gutter's
      (`connectors/native-theme-gpui/src/config.rs`, `highlight_style`). The scheme
      states status colours of its own (gpui-component 0.9.1
      `src/theme/default-theme.json:113-128`, `:315-340`): in light mode `warning`
      (#C99401), `hint` (#9e5dff), `created`, `modified` and `deleted`; in dark mode
      `hint`, `created`, `modified`, `deleted`, the backgrounds of `error`, `hint`,
      `info`, `success` and `warning`, and the borders of `error`, `hint`, `info`
      and `warning`. A colour the scheme leaves
      unstated falls back (`src/highlighter/registry.rs:358-463`): `error`,
      `warning`, `info` and `success` to the theme's `red`, `yellow`, `blue` and
      `green`, which the connector maps from the platform's danger, warning, info
      and success colours (`connectors/native-theme-gpui/src/colors.rs`,
      `assign_base_colors`); `hint` to the theme's `cyan`, which the same
      function derives; a
      background to the window's background blended with its colour at 0.2; a
      border to its colour; `created`, `modified` and `deleted` to `success`,
      `warning` and `error`. So an editor's warning diagnostics are upstream's
      #C99401 in light mode and the platform's warning colour in dark mode, and
      the three colours 0.9.0 added are upstream's in both. The diagnostic
      underline takes `error`, `warning`, `info` and `hint`
      (`src/input/input.rs:570-575`), and the diagnostic popover letters its text in
      the severity's colour on that colour's background, framed in its border
      (`src/input/popovers/diagnostic_popover.rs:42-59`,
      `src/highlighter/diagnostic_styles.rs:6-34`); `success`, `created`,
      `modified` and `deleted` are read by no widget. The showcase shows no
      diagnostic.
      The status colours are one public field with a default
      (`HighlightThemeStyle::status`, `registry.rs:485-486`; `StatusColors` derives
      `Default`, `:318`). Computed from the presets' colours on a white background
      (`docs/todo_v0.7.1_gpui-kit-0.9.1-rationale.md` at e866ea6c, N9; not on each preset's own
      window colour): clearing them all makes `hint` the derived cyan, its contrast
      against white falling from 3.84 (upstream's purple) to 1.57 on adwaita, 1.50
      on kde-breeze and 1.48 on macOS, and to about 1.4 on its own tint, where the
      popover letters it. Clearing all but `hint`'s three (through the style's
      serialised form, since the single colours are private) changes one colour a
      widget draws in light mode, `warning` lettered on its tint: upstream's reaches
      2.27; the platform's warning colour gives 1.86 on adwaita, 1.87 and 1.95 on
      the two macOS presets, 1.43 on nord, 2.30 on kde-breeze, 3.98 on windows-11
      and 4.82 on material-3. In dark mode both are mixed: `info` gains (the stated
      `info.background`, #0059D1, lies under the platform's info text today), and
      so does `hint` when all are cleared; `warning` and `error` lose a little. The model's warning
      colour is made for a filled badge or an icon and has no counterpart for a
      diagnostic's text. To do: show one diagnostic of each severity in the gpui
      showcase's editor, judge both modes, and then decide between keeping the
      scheme's colours, clearing them all or all but `hint`'s, or a model colour for
      diagnostic text. Until then the connector's documentation says the status
      colours are partly upstream's (`config.rs`, `highlight_style`; the crate
      documentation's `input` row).
      *GPUI Kit 0.10.0 (2026-11-20):* still so: the scheme's status colours are unchanged
      (gpui-component 0.10.0 `src/theme/default-theme.json:114-129`, `:317-342`), and
      `src/highlighter/registry.rs`, `src/highlighter/diagnostic_styles.rs` and
      `src/input/popovers/diagnostic_popover.rs` are as in 0.9.1; the underline's colours
      are `src/input/input.rs:584-589`.
      *GPUI Kit 0.12.0 (2026-12-01):* still so: the scheme's status colours are unchanged
      (gpui-component 0.12.0 `src/theme/default-theme.json:114-129`, `:317-342`; the file
      changed only in its link keys), and `src/highlighter/registry.rs`,
      `src/highlighter/diagnostic_styles.rs` and `src/input/popovers/diagnostic_popover.rs`
      are as in 0.10.0. The input now hands the error, warning, info and hint colours to
      gpui-base's editor (`src/input/input.rs:713-718`), which draws a diagnostic's wavy
      1px underline in them (gpui-base 0.12.0 `src/input/base/element.rs:39-57`,
      `diagnostic_highlight_style`) and, new in 0.12.0, a misspelled word's in the error
      one (`:3362-3369`; *platform-facts: a misspelled word's mark* above). The scheme
      states no `error`, so it is the theme's `red` (`src/highlighter/registry.rs:360-362`),
      which the gpui showcase's spell-checked Input shows (`info::inputs::with_spelling`).
      *GPUI Kit 0.13.0 (2026-12-09):* still so: the scheme's status colours are unchanged
      (gpui-component 0.13.0 `src/theme/default-theme.json` changed only in the
      selection, `:65` and `:273`), and so are the fallbacks
      (`src/highlighter/registry.rs` changed only in its `singleton`, `:546-575`). The
      underline's colours are `src/input/input.rs:713-717`. New in gpui-base 0.13.0,
      diagnostic tags: a `Hint` tagged unnecessary or deprecated gets no underline,
      deprecated code is struck through and unnecessary code faded (gpui-base 0.13.0
      `src/input/base/element.rs`, `diagnostic_highlight_style`, `:45-71`; release
      notes #4239). The underline is still 1 px and wavy (`:60-64`), and a misspelled
      word still takes it as an error with no tags (`:3486-3491`).
  *Closed 2026-12-24, fixed:* 1e943830a decided for the theme's colours: `apply` installs the editor's status
      colours from the theme (`config.rs`, `status_colors_of`): error, warning, information and success their
      standalone text where stated, else the fill; deleted, modified and created the error's, the warning's and
      the success's; the hint the window's muted text; upstream derives the tints and borders from these. Test
      `the_editor_status_colours_are_the_themes` (`src/config.rs`). The showcase's editor shows no diagnostic of
      each severity.

### gpui: the theme-drawn slider beside upstream's keys and `SetValue`

- [x] [error 0.8.3] (backlog 5309) From GPUI Kit 0.10.0 gpui-component's `Slider` is a tab stop and
      answers the arrows, Page Up and Page Down (ten steps), Home, End and
      AccessKit's numeric `SetValue`, and emits `Release` after a key's `Change`
      (gpui-base 0.10.0 `src/slider.rs:430-463`, `:501-525`, `:726-735`). The
      connector's `widgets::Slider`, built from gpui-base's parts (`SliderTrack`,
      `SliderIndicator`, `SliderThumb`) with a key handler of its own, has neither
      Page Up and Page Down, nor `SetValue`, nor that `Release`, and upstream's
      handlers are on `gpui_base::Slider` alone, so they do not run beside it; the
      connector's README says so (*Assistive technology*). Bring the theme-drawn
      slider to upstream's keys and actions: about half a day by estimate. The page
      step of ten is a toolkit's literal with no desktop's fact behind it
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T5).
      *GPUI Kit 0.13.0 (2026-12-09):* still so; upstream's keys and `SetValue` run on
      `gpui_base::Slider` alone (gpui-base 0.13.0 `src/slider.rs`: the `"pageup"` key
      `:609`, `SetValue` `:815`, the `Release` after a key `:552`). New in 0.13.0:
      `SliderState::set_min`, `set_max` and `set_step` (`:313-345`).
  *Closed 2026-12-24, fixed:* 9022b4868: `widgets::Slider` takes upstream's keys and `SetValue`; tests
      `keys_and_set_value_match_base` (the arrows, Page Up and Page Down, Home, End and Shift move it as
      gpui-base's own slider over the same state, value by value, with the same `Change` then `Release` events)
      and `set_value_lands_as_bases` (`widgets/tests/sliders.rs`).

### gpui: the theme-drawn vertical separator takes no height in a row as tall as its content

- [x] [error 0.8.3] (backlog 5420) `widgets::Separator::vertical` is a line as tall as its container
      (`h_full`). Measured on GPUI Kit 0.12.0 and 0.13.0 alike (a probe test beside a
      40 px box, not committed, 2026-12-09): 0 px tall in a row whose height comes from
      its content, the row's height in a row of stated height or inside a
      `self_stretch` box. gpui-component's own vertical separator is `h_full` too
      (gpui-component 0.13.0 `src/separator.rs`). Since 0.8.2 the widget's doc says so
      (`connectors/native-theme-gpui/src/widgets/separator.rs`, `Separator::vertical`).
      The work left: whether the line should stretch by itself, which a row wants and a
      column does not. Found in the GPUI Kit 0.13.0 move (0.8.2), older than it.
  *Closed 2026-12-24, fixed:* 8a8e6b5af; test `a_vertical_separator_takes_its_rows_height`
      (`src/widgets/tests.rs`): as tall as its row in a row centring its items, in one aligning them at the
      start and in one 40 high from a sibling.

### gpui showcase: a number sample with bounds

- [x] [error 0.8.3] (backlog 5432) From GPUI Kit 0.13.0 a number field with bounds disables its step button
      at `min` or `max` (gpui-base 0.13.0 `src/number_input.rs`, `NumberInput`,
      `is_number_step_at_bound`), its glyph `muted_foreground` at half (gpui-component
      0.13.0 `src/input/number_input.rs`). The gpui showcase draws it only in the
      Preferences sheet (the text scale, bounds 1.0 and 2.25), whose Widget Info states
      it; the showcase's two number samples state no bounds
      (`connectors/native-theme-gpui/examples/showcase-gpui/demo.rs`, `number_input`).
      The work: a
      bounded number sample whose disabled step button is drawn in the theme's disabled
      colours. Found in the GPUI Kit 0.13.0 move (0.8.2).
  *Closed 2026-12-24, fixed:* the Inputs page's bounded number sample (b053546fe); test
      `a_step_button_at_its_bound_is_lettered_disabled` (`widgets/tests/text_fields.rs`, GPUI Fast only,
      72ec4abd0): at the upper bound the increment's arrow in `input.step_arrow(DISABLED)`'s colour, the
      decrement's at rest (K46).

## Publishing Prep

- [x] Publish to crates.io (v0.5.8 released 2026-09-07, tag `v0.5.8`)

---

## This cycle (v0.7.0)

### egui showcase: its gpui-component citations miss the code they name

- [x] [v0.7.0] For M9c (G3 Task 3b, 2026-10-21): four `GC/` citations in the egui showcase
      point at other code, at gpui-component 0.7.3 already and at 0.8.0, which the
      workspace builds now. Their 0.8.0 lines, read in the registry's gpui-component 0.8.0:
      - `connectors/native-theme-egui/examples/showcase-egui/chrome.rs`, `page_tabs`' doc,
        the tab bar's page menu: `GC/tab/tab_bar.rs:554-584` (the tab row) is `:699-732`,
        `TabBar::render`'s Ghost `menu` Button, the selected tab's item `checked`.
      - The same file, the doc of the dialog title row: `GC/dialog/dialog.rs:696-701` is
        `:749-756` (the `DialogTitle`) and `:789-804` (the Ghost close button,
        `IconName::Close`).
      - `connectors/native-theme-egui/examples/showcase-egui/demo.rs`, `GHOST_NOTE` and the
        `ghost` scope's doc: `GC/button/button.rs:973, :1063` is `:1008` (`bg_color`'s
        `Ghost` arm, `transparent`) and `:1098` (`border_color`'s).
  *Closed by M9c T1 fix round 1 (2026-10-23, f95b7f23):* the four citations name the
      locked gpui-component 0.8.0 by version and path at the lines above, each read back:
      `page_tabs`' doc `src/tab/tab_bar.rs:699-732`; the dialog title row's
      `src/dialog/dialog.rs:749-756` and `:789-804`; `GHOST_NOTE` and the `ghost` scope's
      doc `src/button/button.rs:1008` and `:1098`.

### Showcases: the strict panic lints do not reach the showcase examples

- [x] [v0.7.0] `scripts/check_release.sh` and `.github/workflows/ci.yml` run
      `scripts/check_strict_panic.sh` on each connector with `--lib`
      (check_release.sh, *strict-panic (native-theme-gpui, native, watch)*),
      so the three showcase examples get clippy's default lints alone, where
      the M9 constraints hold them to the strict ones. M9a's final fix
      (2026-10-18) ran it over the gpui showcase:
      `bash scripts/check_strict_panic.sh -p native-theme-gpui --example showcase-gpui --features native,watch`
      finds 45: 42 `arithmetic_side_effects`, 2 `indexing_slicing` and 1
      `integer_division`, in demo.rs (17), app.rs (6), info/layout.rs (5),
      inspector.rs (4), main.rs (3), pages/data.rs and pages/layout.rs (2
      each), and info/feedback.rs, pages/basic.rs, pages/feedback.rs,
      pages/mod.rs, speech.rs and support.rs (1 each). Some of the arithmetic
      is on gpui's `Pixels`, an `f32` whose operators do not panic, the rest
      on integers and one `Duration` sum (main.rs, `held`). Fix them, then
      add the example's line to check_release.sh's strict-panic section and
      to ci.yml's strict-panic step, beside the connector's. M9b's iced
      showcase (`--example showcase-iced`) and M9c's egui showcase
      (`--example showcase-egui`) need the same run.
      M9a T21 (2026-10-18): the gpui half is closed. `30c49fc1` fixes the
      45 (integer arithmetic saturating or checked, the `Duration` sum
      through `saturating_add`, the integer division through `div_euclid`,
      the two indexings through `Value::get` and a slice pattern, `Pixels`
      arithmetic in `f32` through `f32::from` and `px`, as the connector's
      widgets spell it), and `259a8146` adds the example's line, with
      `native,watch` and with `gpui-fast,native,watch`, to check_release.sh's
      strict-panic section and ci.yml's two gpui strict-panic steps. The
      iced and egui showcases' runs stay open, for M9b and M9c.
      M9b T1 (2026-10-20): the iced half is closed. The run found 40 at
      `c0d6d530` (21 `arithmetic_side_effects`, 17 `indexing_slicing`, 2
      `exit`); `1d57e42d` moved the showcase onto the shared crate, which
      took 19 of them with the code it replaced (the command-line parser,
      the hex parser, the exits through `cli::refuse`), and `f6ed4f75` fixes
      the other 21 (the `const` `Tab::ALL` check by slice pattern, counters
      saturating, the animation frames through a zip, `.get()` and
      `checked_rem`, the grids as slice chunks, the frame check's arithmetic
      saturating). `1bacf203` adds the example's line,
      with `iced_aw,watch,native`, to check_release.sh's strict-panic section
      and ci.yml's iced leg, and splits each connector's step in ci.yml so
      that the library and the showcase run as steps of their own. The egui
      showcase's run stays open, for M9c.
      M9c T1c (2026-10-23): the egui half is closed. The run found 13 at
      `1bea8cf5` with `--all-features` and with the default features, all
      `arithmetic_side_effects`: pages/basic.rs (7), demo.rs (3), chrome.rs
      (2) and pages/icons.rs (1); 12 with `--no-default-features` (the
      semibold registration compiles only with `system-fonts`), 12 for
      x86_64-apple-darwin (the Theme menu's frame is not compiled there) and
      13 for x86_64-pc-windows-msvc. `f183d015` fixes
      them (the 1-based row numbers and the registration count saturating;
      egui's `Rect`, `Margin` and `Vec2` operators spelled in `f32` as epaint
      and emath compute them, so nothing drawn moves), and `3d471f65` adds
      the example's lines, with `--all-features` and `--no-default-features`
      and with `--all-features` for the two targets, to check_release.sh's
      strict-panic section and ci.yml's egui leg, each a step of its own.
  *Closed by M9c T1c (2026-10-23, f183d015, 3d471f65):* the three showcase examples hold
      the strict panic lints, in check_release.sh's strict-panic section and ci.yml's
      gpui, iced and egui legs.

### iced showcase: Widget Info claims a substituted family
- [x] [v0.7.0] For M9b: the iced and gpui showcases name a family the system lacks by its stated name alone while it is drawn in the platform's substitute. iced: since 2fcc26fb the family the showcase asks for (`resolved_family`, `connectors/native-theme-iced/examples/showcase-iced.rs:12466-12477` at 2fcc26fb; since d91ff927 `font_from_database` in that file, through `native_theme_iced::font`) is `system_font_family`'s, which is the platform's substitute where the system lacks the stated family; `family_label` (`:12376-12386` at 2fcc26fb) returned the stated name alone wherever the drawn family is the one asked for, so `font_row_drawn` says "button.font, family, size and weight" for windows-11's "Segoe UI" drawn in fontconfig's match (Adwaita Sans on one Linux system); before 2fcc26fb the same row said "Segoe UI (not found; drawn in generic sans-serif: …)". gpui: the inspector's Theme tab (`connectors/native-theme-gpui/examples/showcase-gpui/inspector.rs:215-229`) shows the stated `font.family` under `font_family` and notes "drawn as" only for macOS's `.SystemUIFont`, while `Theme::font_family` holds `font_family`'s substitute (`connectors/native-theme-gpui/src/lib.rs:311`, `:747-750`), and its `mono_font_family` row has no note at all. Widget Info and the inspector must name the drawn family in both, e.g. "Segoe UI (not on this system; drawn in the platform's substitute, Adwaita Sans)". egui names it, in another place: its Theme panel's Notes section lists the atlas's `Note::FontFamilyUnavailable { family, substitute }` (`connectors/native-theme-egui/examples/showcase-egui/info.rs:1114-1121`), while its Fonts section just below (`:1129-1135`) prints the stated `font_family` and `mono_font_family` with no note; M9b makes the two sections agree.
      M8 T21 (2026-10-17): each half is its showcase's milestone: iced's
      Widget Info M9b's, gpui's inspector M9a's, egui's two Theme panel
      sections M9c's.
      M9a T4 (2026-10-18): gpui's status bar font item and its inspector's
      Theme tab `font_family` and `mono_font_family` rows name the drawn
      family through the shared crate's `status::family_label` (f3e058ee),
      e.g. on one Linux system windows-11's "Segoe UI (not on this system;
      drawn in the platform's substitute, Adwaita Sans)". gpui's listed Widget Info font
      rows still print the stated family: they wait for M9c T10's
      drawn-family argument to `values::leaf_value`. The entry stays open.
      M9b T12 (2026-10-22): iced's own font lines name the drawn family
      through the shared crate's `status::family_label` (d91ff927): the
      font rows (`font_row_drawn`), the Theme fonts lines
      (`widget_tooltip_themed`), the inspector's Theme tab and the Display
      page's font line, and the status bar's family item through
      `status::environment`, e.g. on one Linux system windows-11's "Segoe UI
      (not on this system; drawn in the platform's substitute, Adwaita
      Sans)". gpui's inspector half was M9a's (M9a T4, above). iced's listed
      Widget Info font rows still print the stated family: they wait for
      M9c T10's drawn-family argument to `values::leaf_value`. The entry
      stays open.
  *Closed by M9c T10 (2026-10-23, a02f1dd7, 337e0de0):* the egui showcase names the
      family egui draws (`demo::DrawnFamilies`, from the atlas's
      `Note::FontFamilyUnavailable`: its substitute, or egui's own face where it names
      none) in the status bar's font item (`status::environment_drawn`), the Theme
      tab's Fonts `font_family` and `mono_font_family` rows, which so agree with its
      Notes section, and Widget Info's whole-font and `*.font.family` rows, listed and
      `mapping.toml` alike; the three showcases' listed Widget Info font rows name it
      through the drawn-family lookup the shared crate's `values::leaf_value` and
      `info::ListedInfo::new` now take: gpui's `status::family_label` of the
      connector's `font_family`, iced's label of what it draws (`listed_family`),
      egui's `DrawnFamilies::font_label`; e.g. on one Linux system windows-11's
      "Segoe UI (not on this system; drawn in the platform's substitute, Adwaita
      Sans)". A host-conditioned test in each showcase reads the rows
      (`every_font_label_names_the_drawn_family`,
      `a_listed_font_row_names_the_family_iced_draws`,
      `a_listed_font_row_names_the_family_gpui_draws`).

### gpui showcase: a family the platform names no substitute for is labelled as stated

- [x] [v0.7.0] Found by the M9c T10 review (Minor 2, 2026-10-23): the gpui showcase labels a theme font's family by the family gpui is asked for, `native_theme_gpui::font_family` (`connectors/native-theme-gpui/src/lib.rs:752-761`), in Widget Info's listed font rows (`inspector::listed`'s lookup, `connectors/native-theme-gpui/examples/showcase-gpui/inspector.rs:567` at 79769ea9), the status bar's font item and the inspector's Theme tab (`font_rows`, M9a T4). Where the system lacks the family and the platform names no substitute, `font_family` returns the stated family: on macOS and Windows always (`native_theme::fonts::substitute_family` is `None` there, `native-theme/src/fonts.rs:286-288`, `platform_substitute` `:370-381`), and in a build without `system-fonts` (`connectors/native-theme-gpui/src/lib.rs:779-783`). gpui then draws the first font of its own fallback stack that resolves, `.ZedMono` first (gpui-pre 0.3.9 `src/text_system.rs:255-266`, `resolve_font` `:370-378`), so the three sites name the stated family alone while gpui draws another: adwaita on Windows reads "Adwaita Sans". Name what gpui draws: ask gpui's text system whether the family's `font_id` resolves, and where it does not, label gpui's fallback stack (a form of the shared crate's `status::DrawnFamily`), as the egui and iced showcases name their toolkit's own face.
  *Closed by M9c T10b (2026-10-24, 43b918d4, d1176bde):* the three sites name the family
      gpui's text system draws: `inspector::DrawnFamilies`, built once an install with the
      panel's look, asks `TextSystem::resolve_font` and `get_font_for_id` (gpui-pre 0.3.9
      `src/text_system.rs:370-388`, `:354-362`; gpui-fast 0.1.10 `:372-374`, `:356-364`) of
      each family gpui is asked for, and a family drawn under another is the shared crate's
      new `status::DrawnFamily::FallbackStack`: "Noto Sans (gpui finds no face of it; drawn
      in the first family of gpui's fallback stack it finds, DejaVu Sans)", or, where the
      platform's substitute is not found either, "NoSuchFamily-T10b (not on this system;
      gpui finds no face of the platform's substitute, Noto Sans; drawn in the first family
      of gpui's fallback stack it finds, DejaVu Sans)". A text system that lists no font
      (the test platform's `NoopTextSystem`) is not asked. Two tests run the showcase on a
      text system that holds the named families alone (`HeldFamilies`):
      `a_family_gpui_finds_no_face_of_is_named_by_its_fallback` and
      `a_family_gpui_finds_is_named_as_stated`.

### check_widget_coverage.py discovers no chart

- [x] [v0.7.0] gpui-component's charts derive `IntoPlot`, not `IntoElement`, so `scripts/check_widget_coverage.py` discovers none of them. Teach it `IntoPlot`, then show what it finds — today `RadarChart` and `SankeyChart`, which no showcase shows.
  *Closed 2026-10-26 in d2d4a3af and b1b8f095 (C-07):* the script discovers `#[derive(IntoPlot)]` (d2d4a3af), and RadarChart and SankeyChart are shown (b1b8f095).

### Presets: material-3's platform-facts citations have drifted

- [x] [v0.7.0] For M2d (found 2026-10-14 in G2 Task 10's preset audit). About 60 comment lines in each variant of `native-theme/src/presets/material-3.toml` cite a `docs/platform-facts.md:N` line 1–4 lines away from the row they describe: for example, the tooltip's `font.color` cites `:1280` (`font.weight`) where the row is `:1282`, and the list's `header_font` cites `:1425-1426` (the selection rows) where the rows are `:1427-1428`. G2 Task 10 fixed the four pairs beside its new fields (`a440e812`). The values are not affected; only the line numbers are. The other native presets have no such drift: their remaining mismatches are deliberate cross-row citations, such as a disabled colour citing `disabled_opacity` or an unchecked background citing the widget's `background_color`. Method: for each `# platform-facts.md:N` comment, compare the property name of row N (and of each row in a range) with the key on the next line, as `<sub-table>.<key>` without `_px`/`_ms`/`_pt`. M2d re-cites material-3 against the Compose release it pins anyway; a gate doing this check in `check_release.sh` would stop the drift from coming back.
      M8 T16 (2026-10-17): material-3's four §2.20 layout values
      (`material-3.toml` `[layout] widget_gap_px, container_margin_px, window_margin_px, section_gap_px`:
      6, 6, 10, 18) have no source: the
      Material cells are "(none)" (`docs/platform-facts.md` §2.20), and the
      preset-validator check found none. They join the four `layout.*` rows
      of *Follow-up plan: the other sizing fields a platform leaves
      unstated*; the preset keeps them, as they pad all three showcases'
      chrome.
      G3 T12 (2026-10-22): two pairs re-pointed by content, from the G3 Task 11
      review: the toolbar's `font.size` comments (`[light.toolbar.font]`,
      `[dark.toolbar.font]`) cited `:1384`, §2.13's table rule, and now cite
      `:1386`, the `font.size` row; the toolbar's `border` comments
      (`[light.toolbar.border]`, `[dark.toolbar.border]`) cited `:1394`,
      `background_color`, and now cite `:1397-1399`, the
      `border.corner_radius`, `border.line_width` and `border.shadow_enabled`
      rows. The rest of the entry stays open.
  *Closed 2026-10-26 in 7bea7d81 (C-08):* `scripts/check_preset_citations.py` is the gate (check_release.sh and CI); all 104 drifted material-3 lines are re-pointed by content (the dialog's `body_font.color` among them, which a whole-font row had hidden); the other presets' cross-row citations pass by stated rules, and one windows-11 citation by named exceptions since d296edf7, which re-pointed windows-11's two `active_background` comments to their own row.

### iced: an application style that reads `window.background_color`

- [x] [v0.7.0] iced paints an application's background from its base style, `theme::Style.background_color` (`iced_core-0.14.0/src/theme.rs:222-230`), which `Base::base` takes from the palette's background (`theme.rs:291-293`, `:328-336`), under this connector `defaults.background_color`; nothing reads `window.background_color`. It inherits `defaults.background_color` (`docs/inheritance-rules.toml:157`) and equals it in all 34 bundled combinations, so nothing differs today (M5 T12a ruling C4). Add a style for `application(..).style(..)` (`iced-0.14.0/src/application.rs:394-399`), a `styles::application(resolved)` whose background is `window.background_color` and whose text colour is the base style's, with its contract row. The colour-leaf coverage test names the leaf for this entry (`connectors/native-theme-iced/src/contract/derived.rs:1353-1365`).
  *Closed 2026-10-26 in b3591c62 (C-02):* `styles::application(resolved)`, background `window.background_color`, text colour the base style's (`defaults.text_color`), with two contract rows (`styles::application.background_color`, `.text_color`); the leaf left `UNREAD_COLOURS`, and the iced showcase passes it to `application(..).style(..)`.

### iced: dialog is unmapped

- [x] [v0.7.0] The iced connector maps no `DialogTheme` field, and its contract lists none as unreachable: iced 0.14 has no dialog widget. `iced_aw`'s `Card` could carry the maxima, `Card::max_height` and `Card::max_width` taking an `f32` (`iced_aw-0.14.1/src/widget/card.rs:144`, `:151`); the minima, the button gap and order, the fonts and the border would still have no receiver of their own. Decide whether a `Card` is the dialog's receiver.
  Named in the iced colour-leaf coverage test (M5 T12b, 9c46d834).
  G2 Task 13 (2026-10-14): the new `dialog.entrance` has no receiver either: iced 0.14 and `iced_aw` 0.14.1 have no dialog widget, so nothing animates a dialog's entrance; the crate docs' *Theme Field Coverage* (`connectors/native-theme-iced/src/lib.rs`) names it among the values iced has no receiver for.
  *Closed 2026-10-26 in fad5f7f7 (C-01):* the controller's ruling: an `iced_aw` `Card` is not the dialog's receiver (its head, body and foot take styles of their own; only its maxima match). The dialog is the consumer's `container`: `styles::dialog` (fill, border, body text colour, each with a contract row), `dialog_padding`, `dialog_max_width`, `dialog_max_height`, `dialog_min_width` and `dialog_min_height` (the minima as a floor in the content, with the C-01 review's fix), `dialog_title_font_color` (an accessor row), and `dialog_button_gap` and `dialog_button_order` under the gpui connector's names (the egui connector has `dialog_button_order`); `dialog.entrance` and `.icon_size` are `UNREACHABLE` with their reasons, and the `UNREAD_COLOURS` "dialog" entry is gone. The iced showcase's dialogs use them.

### GNOME reader: title and heading sizes ignore the user's font

- [x] [v0.7.0] `adwaita.toml`, which the GNOME reader merges over, states fixed sizes for the text scale (`caption` 9pt, `dialog_title` 15pt, `display` 20pt; `[light.text_scale]`, `[dark.text_scale]`) and for `dialog.title_font` (15pt; `[light.dialog.title_font] size_pt`, `[dark.dialog.title_font] size_pt`). libadwaita sizes them as a percentage of the base font (`.caption` 82%, `.title-2` 136%, `.title-1` 181%; `docs/platform-facts.md:746-755`), so these are its sizes at the default 11pt only, and live mode ignores a user who sets another font. The GNOME reader (`native-theme/src/gnome/mod.rs`) reads the font but sets none of them; it should derive them from the font it reads, as the KDE reader derives its headings from the body font (`native-theme/src/kde/fonts.rs`, `HEADING_LEVEL_1_FACTOR` and `HEADING_LEVEL_2_FACTOR`). The preset half is done: the `-live` preset is removed (M1-T4-01, 2026-10-11).
  *Closed 2026-10-26 in 67aa7b4b (C-03):* the GNOME reader derives, from the size of the font it reads, `text_scale.caption` (82%, `.caption`), `text_scale.dialog_title` and `dialog.title_font` (136%, `.title-2`) and `text_scale.display` (181%, `.title-1`), the shares libadwaita states (`docs/platform-facts.md:746-755`, :1485-1488, :1561); the weights and `text_scale.section_heading`, which inherits the base size, stay the preset's. At GNOME's default 11pt the sizes round to adwaita.toml's (9, 15, 20, 15pt); the text-scaling factor is reported apart and applied once by the connectors (M2e).

### gpui: the base-palette repair writes colours without their tokens

- [x] [v0.7.0] Latent: the observer's base-palette repair (`connectors/native-theme-gpui/src/lib.rs` `repair_base_palette`, `:1370-1387`) writes the 12 base colours (`red` … `cyan_light`) onto `ThemeColor` without their `tokens`. Harmless while no widget reads `tokens.red` … `tokens.cyan_light`; check at every gpui-component bump.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still harmless: no gpui-component or gpui-base
      0.8.0 source reads `tokens.red` … `tokens.cyan_light` outside `theme/`
      (`grep -rnE 'tokens\.(red|green|blue|yellow|magenta|cyan)'` over both
      crates' `src` finds none).
  *Closed 2026-10-26 in e92c288a (C-04):* the tokens are on the styled `Theme`, not on `ThemeColor`: `Theme::tokens: ThemeTokens` (gpui-component 0.8.0 `src/theme/mod.rs:154`), whose `red` … `cyan_light` (`src/theme/theme_color.rs:533-544`) a rebuild resets with the colours. `colors::copy_base_palette` now takes the `Theme` and writes each colour's solid token (`From<Hsla> for ThemeToken`, `:30-37`) beside it, and `repair_base_palette` probes a clone of it; `the_base_palette_repair_keeps_the_tokens_with_the_colours` holds all 12 tokens to the native colours after a rebuild (red's upstream token differs, so it proves the write).

### egui: the focus ring inside an Expander's body takes the expander's radius

- [x] [v0.7.x] The companion crate's `Expander` draws its body in the caller's style (round 4 review, item 17 I1), but the connector's install plugin rings a focused widget there with `expander.border.corner_radius`: `native_scope` records the scope's `Ui` with `Role::Expander`'s radius (`connectors/native-theme-egui/src/ext.rs:103-106`), and the ring takes the innermost recorded scope round the widget (`src/plugin.rs:595-613`, `:646-651`); the body's `Ui` records none. Add a public hook to native-theme-egui that sets a style on a `Ui` and records that `Ui`'s radius from it with `replace = true`, as `native_set_style` does for a role's cell, and call it in the `Expander`'s body wrapper (`connectors/native-theme-egui-widgets/src/expander.rs`, `Expander::show`) with the caller's style. Predates the round.
  *Closed 2026-10-26 in 64bd92be (C-05):* `NativeThemeUiExt::native_set_style_with_ring(style)` (a free `set_scope_style` at first; the C-05 review moved it onto the trait) sets `style` on the `Ui` and records its `widgets.active.corner_radius` for the focus ring with `replace = true`, as `native_set_style` does for a role's cell (nothing is recorded without an atlas); `Expander::show`'s body wrapper calls it with the caller's style, and the `Expander` doc (473899a7's) says the ring takes the caller's radius. `a_widget_focused_in_the_body_is_ringed_at_the_callers_radius` holds the body's ring to a plain button's over four presets, where a `Role::Expander` scope rings at another radius (and fails, by mutation, with the old `set_style`).

### gpui: the theme-drawn widgets' focus ring

- [x] [v0.7.0] The connector's `Checkbox`, `Radio`, `Slider` and `Switch` draw the focus ring through gpui-component's `focus_ring_style`, upstream's 3px at half the ring colour's alpha (`styled.rs:11-12`); the model states `defaults.focus_ring_width` and `focus_ring_offset`, which reach none of them.
  *Closed 2026-10-26 in 753cda70 (C-06):* `widgets::FocusRing` draws the model's ring for the connector's `Checkbox`, `Radio`, `Slider` and `Switch` in place of gpui-component's `focus_ring_style` (3 px at half `ThemeColor::ring`'s alpha, gpui-component 0.8.0 `src/styled.rs:11-12`, `:301-327`): `defaults.focus_ring_color` as stated, `focus_ring_width` wide, the outer edge the element's bounds grown by `focus_ring_offset + focus_ring_width` and the corners grown as much, floored at 0, an absolute child against the padding box, as iced's `focus_ring::RingLook::quad` and egui's `paint_focus_ring` draw it; no ring where the width is not positive or a value not finite; where the ring is inset at the edge (`offset == -width`, adwaita) a band inside the edge, or the element's own border in the ring's colour where it has one (the C-06 review's fix). `the_focus_ring_is_the_themes` checks the band's bounds, width, colour and corners for an outside and a straddling ring, the inset tint and the no-ring cases; `a_switch_told_not_to_draws_no_focus_ring` checks the switch's option.

### OS probe: macOS renders for the sidebar, the title bar and the list header

- [x] [v0.7.0] `sidebar.background_color` has no source on macOS: the sidebar
      is `NSVisualEffectView.Material.sidebar`, a material with no colour
      (`docs/platform-facts.md:1370`), yet `macos-monterey` and `macos-tahoe`
      state `#e8e8ed` / `#262626`. The OS probe resolves its colours with
      Reduce Transparency on and renders no material. Have it render a
      sidebar-material `NSVisualEffectView` with Reduce Transparency on and
      off, in both appearances, on each macOS image; then state the cell
      from the renders and the presets follow (found in M2a Step 8's
      re-audit, 2026-10-11).
- [x] [v0.7.0] `window.title_bar_background` and `list.header_background`
      are ≈ `defaults.surface_color` on macOS, "measured", with no render
      cited (`docs/platform-facts.md:1160`, `:1429`). In `macos-monterey`
      dark both inherit `controlBackgroundColor` `#1e1e1e` under a window of
      `#323232`. Render a titled window and an `NSTableView` with a header
      on the probe images, in both appearances, and check both cells against
      the renders (found in M2a Step 8's re-audit, 2026-10-11).
  *Closed 2026-10-26 in 8c219626 (evidence and facts 2245393c, dc1be6bd):*
  - os-probe run 40320895749 (`docs/evidence/os-probe/2026-10-26-run-40320895749/`, D1's
    key-window section) made a titled window key on every macOS image and captured it with a
    sidebar-material `NSVisualEffectView` (state active), an `NSTableView` with its header and a
    segmented control.
  - A calibration strip read exact in every capture.
  - Reduce Transparency was on (the images' setting), with a second pass off. The facts cells
    :1160, :1370, :1429, :1636 and :1637 state the measured values.
  - macos-monterey (macOS 14 and 15, which agree) and macos-tahoe (macOS 26, as 27 but for the
    dark selected segment, #067dff) state them.
  - Run 40324458365 (`docs/evidence/os-probe/2026-10-26-run-40324458365/`) adds the title bar of a
    window that is not key, #ececec / #141414 on macOS 14 and 15 (facts :1166, macos-monterey's
    `inactive_title_bar_background`), and shows wallpaper tinting off drawing every value the same.
  - The selected segment in a key window is not `selectedContentBackgroundColor`: macOS 14 and 15
    draw it raised and neutral (#ffffff / #666666) with the ordinary label colour, and macOS 26
    draws it #0077f9 / #077dff, which no NSColor the probe reads gives.

### OS probe: the selected segment in a key window

- [x] [v0.7.0] `segmented_control.active_background` on macOS is
      `selectedContentBackgroundColor` (`docs/platform-facts.md:1636`), whose
      value macOS 26 reports unchanged (probe 26 `:324`, `:398`), but the OS
      probe renders each control in a borderless window it never orders
      front, so never key (probe `:514`), and there the selected segment is
      not that colour: white, and white at alpha 74/255 in dark, on macOS
      14.8.9 and 15.7.9; black or white at alpha 50/255 on macOS 26
      (`renders/aqua/` and `renders/darkAqua/segmented_control-regular@2x.png`
      under `docs/evidence/os-probe/2026-10-11-run-38129819806/`, measured
      2026-10-11). Have the probe render a segmented control with a selected
      segment in a key window, in both appearances, on each macOS image;
      then the facts cell follows, and `macos-monterey` and `macos-tahoe`
      (which carries monterey's value, marked so) follow the cell (found in
      M2a Steps 8–12, 2026-10-11).
  *Closed 2026-10-26 in 8c219626 (evidence and facts 2245393c, dc1be6bd),* with *OS probe: macOS renders for the sidebar, the title bar and the list header* above, whose closing has the runs: the selected segment in a key window is not `selectedContentBackgroundColor`: macOS 14 and 15 draw it raised and neutral (#ffffff / #666666) with the ordinary label colour (facts :1636, :1637), and macOS 26 draws it #0077f9 / #077dff (#067dff dark on 27), which no NSColor the probe reads gives; macos-monterey and macos-tahoe state them.

### Closed items from KDE: the batch measurement's rows the core still builds (2026-12-23)

- [x] [measure 0.8.3] (KDE K303) The KDE reader's double-click interval, which the scroll after a press on a
      row waits for (KP-1, rule R1): the reader fills `timings.double_click_ms` from the key K83's source
      names. First one run in the batch's harness: the key set in the probe's private kdeglobals, and
      `QStyleHints.mouseDoubleClickInterval()` read back; then the read, through the project's clean room for
      that file. If the run shows the key does not reach Qt, no read is built and the row says so; backlog
      5892's sentence on the slot is updated. Decided: reviews/design-probes-p1p8.md §3.1 item 4 (nothing
      waits for it: the connectors read the field whether the preset or the reader states it). Lane: core; at
      its head 76ddd2443 `reader/kde.rs` fills no `double_click_ms`.
  *Closed 2026-12-23, fixed (c151b52cb; the run is K361):* `reader/kde.rs` `double_click_interval` reads kdeglobals'
      `[KDE] DoubleClickInterval` into `SystemOverrides::double_click_ms` (K361: absent 400, `=250` 250,
      `=900` 900); no key states nothing and kde-breeze's 400 (K83) stays; a value that is not a whole
      number of milliseconds is reported in the read's diagnostics and not read (test
      `scalars_as_the_0_7_2_reader_parses_them`, which also resolves kde-breeze over the read). The
      reader fixture `high-dpi.ini` holds `DoubleClickInterval=250`, value-findings' entry KDE K361.
      backlog 5892's sentence on the slot says so.
- [x] [error 0.8.3] (KDE K361) The KDE reader fills `timings.double_click_ms` from kdeglobals
      `[KDE] DoubleClickInterval`: K361 measured that the key reaches Qt (absent 400, `=250` 250, `=900`
      900, in `QStyleHints.mouseDoubleClickInterval()` and `QApplication.doubleClickInterval()`), and no
      reader sets `SystemOverrides::double_click_ms` (`reader/mod.rs`) at 5c89e9539, so with the key set
      the theme states kde-breeze's 400 where KDE's Qt takes the user's interval; the wait after a press on
      a row (K348, rule R1) runs on it. The read goes through the project's clean room for the file K83
      cites (khintssettings.cpp); backlog 5892's sentence on the slot is updated. Decided:
      reviews/design-probes-p1p8.md §3.1 item 4, whose first step, the run, is K361. On v0.8.3-core the
      entry `[measure 0.8.3] (KDE K303)` asks for that run; it closes into this one. Lane: core; checked:
      K361 (`batch_p15_dclick.py`, `out_p15_dclick_light_x1_{nokey,dc250,dc900}.txt`).
  *Closed 2026-12-23, fixed (c151b52cb):* `reader/kde.rs` `double_click_interval` reads kdeglobals'
      `[KDE] DoubleClickInterval` into `SystemOverrides::double_click_ms` (K361: absent 400, `=250` 250,
      `=900` 900); no key states nothing and kde-breeze's 400 (K83) stays; a value that is not a whole
      number of milliseconds is reported in the read's diagnostics and not read (test
      `scalars_as_the_0_7_2_reader_parses_them`, which also resolves kde-breeze over the read). The
      reader fixture `high-dpi.ini` holds `DoubleClickInterval=250`, value-findings' entry KDE K361.
      backlog 5892's sentence on the slot says so.
- [x] [error 0.8.3] (KDE K334) The dialog title's height, `dialog.title`'s `line_height` under
      kde-breeze, is not the height of Kirigami's title K334 (4) measured at two of its seven fonts: 20 at
      8 pt where K334 measured 21, 30 at 12 pt where it measured 29 (7 pt 18, 9 pt 22, 11 pt 28, 13.5 pt
      33 and 14 pt 35 agree). The preset copies `typography.title1`'s line (`dialog`), Kirigami's heading
      of the body's size × 1.35 (`HEADING_LEVEL_1_FACTOR`), laid as a Qt Widgets text line:
      `text_scale_entry` takes `font_px` (Qt's whole pixel size, `qt_whole_px`: 10.8 pt = 14.4 px → 14,
      16.2 pt = 21.6 px → 22) and `text_line_px` (ascent + descent in Qt's 1/64 px, rounded up, K173);
      Kirigami's `Heading` is a Qt Quick `Text`. The egui dialog lays its title at that stated line
      (`dialog::title_label`), so its title beside the close button stands by K334's rule for the height
      the theme gives (the test `the_title_beside_the_close_button_stands_by_kdes_rule`). Lane: core (the
      cause is the theme's value, not the connector's); checked: K334 (4), the egui dialog's test at
      K334's seven fonts.
  *Closed 2026-12-23, fixed (core round 26, before the entry, 4d6bca48e on v0.8.3-egui, reached the
      core's tree):* `presets/kde.rs` `title1_size` lays Kirigami's level-1 heading at the nearest half point of
      1.35 times the body (`TITLE1_STEPS_PER_PT`), a fit to the measured heights, not read from Kirigami:
      10.8 pt is laid as 11 (15 px, 21 high) and 16.2 as 16 (21 px, 29 high), and all eight measured
      heights hold, K334 (4)'s seven and K255's 25 at 10 pt (test
      `the_dialog_s_title_is_as_high_as_kirigami_s`, `typography.title1` and `dialog.title`). The level-2 heading
      (`typography.headline`) keeps 1.2 times the body unrounded: none was measured; the entry
      `[measure 0.8.3] (KDE K334)` asks for it.
- [x] [error 0.8.3] (KDE K334) gpui: (1) the date field's names' ground and the line under them by the
      device-pixel rule (M56, K334), in place of K242's "one device pixel short at every scale"; (4) verify
      the dialog's title beside the close button at y = 8 + ceil((34 - h) / 2), h the title's height, at
      K334's sizes (`overlay/centred.rs`). Decided: reviews/design-batch-triage.md §2.17, §3.2 items 12 and
      13. Lane: gpui; no file of the crate cites K334 at 5c65addd4.
  *Closed 2026-12-23, fixed:* both parts stand built and tested in gpui: (1) the names' ground and
      line end by K334's device-pixel rule at every scale (`date_field.rs`, the tests
      `the_names_end_follows_k334_at_every_scale`, `the_names_line_and_the_text_follow_kdes_cell_less_one`;
      below scale 1 the per-cell row stays open in its own limits row, "the names' row below 1, per cell");
      (4) the title beside the close button at y = 8 + ceil((34 - h) / 2), K334's seven heights at scales
      1 and 2 (`overlay/centred.rs`, test `the_title_beside_the_close_button_stands_at_k334s_place`), at the
      heights core's K334 closure now states (`title1_size`).
- [x] [measure 0.8.3] (KDE K334) Kirigami's level-2 heading, `typography.headline` under kde-breeze with
      a system font: the preset lays it at 1.2 times the body unrounded, where the level-1 heading's eight
      measured heights (K334 (4), K255) hold only at the nearest half point of 1.35 times the body
      (`presets/kde.rs` `title1_size`, a fit, not read from Kirigami). Whether level 2 is laid at the half
      point too was not measured. Run: a level-2 `Heading` at a 9 pt body (10.8 pt: 14 px unrounded, 15 at
      the half point) and at 12 pt (14.4 pt: 19 px, 19 at the half point, a control), its height and its
      font's `pixelSize` read from the item; the level-1 heading's `pixelSize` at 8 and 12 pt beside it,
      which tells the fit from its cause. Lane: core; checked: K334 (4), the test
      `the_dialog_s_title_is_as_high_as_kirigami_s`.
  *Closed 2026-12-23, fixed (9e663a346; probe Q2, K475, K476):* the item's font holds f × body
      unrounded (1.35, 1.2), and its text is laid at px = r(4/3 × r(2 f b) / 2), the nearest half point, for
      both levels (16 of 16 readings at bodies of 7 to 14 pt; unrounded 10, whole point 14). `heading_size`
      lays the title and the headline so, the half point now measured, no longer a fit; the test checks both
      levels' pixel sizes (level 1 13, 15, 16, 18, 20, 21, 24, 25; level 2 11, 13, 15, 16, 17, 19, 21, 23)
      and heights (level 2 15, 18, 21, 22, 24, 26, 29, 32), level 2 at 9 pt 15 px where 1.2 unrounded gave
      14.

### Closed items from KDE: what the ruling on the class (d) items leaves to build (2026-12-23)

- [x] [error 0.8.3] Item 2 of the ruling on the class (d) items: where a KDE font string's weight field asks
      for 700 or more over a lighter named face, or its style field for italic or oblique over an upright
      one, Qt emboldens or slants the named face artificially (K99 to K101; the probe's K480: the Regular
      face's stem 4.312 to 6.277 px at 36 pt, not the Bold face's 7.238), and the reader reports the named
      face's weight and style and drops the request without a word. Core: `with_named_face`
      (`reader/kde.rs`) pushes one diagnostic through the reader's existing channel, naming the role, the
      style name and what Qt would add; two tests, one per case, the three existing ones kept green; and
      limits.md's class U row "Qt's artificial bold or slant on a named face is reported, not drawn", with
      its `[toolkit]` entry. Lane: core; backlog.md 1090 names it.
  *Closed 2026-12-23, fixed (995fcf7d9):* `with_named_face` reports a weight of 700 or more over a lighter
      named face as emboldened artificially, and italic or oblique over an upright one as slanted
      artificially, in the snapshot's diagnostics with the source "font face" (tests
      `an_artificial_bold_is_reported`, `an_artificial_slant_is_reported`, the three earlier ones green);
      limits.md's class U row with its `[toolkit]` entry.
- [x] [error 0.8.3] Item 18 of the ruling on the class (d) items: a full-screen window has no decoration at
      all, no title bar either (K107), and the model answers `title_bar(state)` for it with the maximized
      bar, so an application that draws its own decoration from the model draws a bar KDE does not have.
      Core: `WindowChrome` gets one additive public field (name suggested `fullscreen_title_bar:
      Option<bool>`), kde-breeze `Some(false)` (K107), the other presets `None`; `title_bar` and
      `title_bar_height` keep their signatures and results and point to the field in their documentation;
      one test. No connector changes: none draws a top-level window's decoration. Lane: core; limits L214
      names it.
  *Closed 2026-12-23, fixed (995fcf7d9):* `WindowChrome::fullscreen_title_bar`, kde-breeze `Some(false)`
      (K107), every other bundled preset `None`; `title_bar` and `title_bar_height` keep their signatures and
      results and point to the field (test
      `only_kde_breeze_states_the_busy_bar_s_motion_and_the_full_screen_title_bar`).
- [x] [error 0.8.3] Item 19 of the ruling on the class (d) items: under no animation (`MotionPreference::None`,
      KDE's `AnimationDurationFactor` 0) a busy progress bar's stripes stand still in all three connectors,
      where Breeze's go on: only `ProgressBarAnimated` stops them (K56), and they are among what still moves
      at factor 0 (K110). Core's part is built (995fcf7d9): `ProgressBarWidget::indeterminate_ignores_motion`,
      kde-breeze `Some(true)` cited K56 and K110, every other bundled preset `None`; the KDE specification
      §2.5's sentence replaced (test `only_kde_breeze_states_the_busy_bar_s_motion_and_the_full_screen_title_bar`,
      `a_busy_bar_s_motion_is_read_written_and_checked`). The connectors' part: gpui, egui-widgets and iced
      keep the stripes' period where the field is `Some(true)`, under `None` and under `Reduced`, one test
      each, and their READMEs' sentences on still stripes get the exception. Lanes: gpui, egui and iced;
      limits L218 names it. Built in egui-widgets (egui round X: `progress_bar.rs`, test
      `the_busy_bar_stands_still_under_reduced_motion`, README), in gpui (`widgets/progress.rs`
      `Stripes::ignores_motion`, the stripes run on the clock where gpui's animations stand still; tests
      `kde_breezes_stripes_move_under_reduced_motion`, `the_stripes_are_14_wide_and_still_under_reduced_motion`;
      README's `ProgressBar` row) and in iced (test `kde_breezes_stripes_move_under_every_motion`, README's
      sentence).
  *Closed 2026-12-25, fixed (the audit of the open entries after the merge):* the three connectors' parts are built,
      as the entry lists: egui-widgets (egui round X, test `the_busy_bar_stands_still_under_reduced_motion`), gpui
      (`widgets/progress.rs` `Stripes::ignores_motion`, tests `kde_breezes_stripes_move_under_reduced_motion`,
      `the_stripes_are_14_wide_and_still_under_reduced_motion`) and iced (test
      `kde_breezes_stripes_move_under_every_motion`), with their READMEs.

## Limits and showcase exceptions (sorted 2026-12-13)

### Closed items from Limits: connectors/native-theme-gpui/README.md

- [x] [measure 0.8.3] (limits L43) gpui README, Limits: Scroll bounce is the toolkit's, by build target.
      Whether Windows and GNOME stretch or light up at the end of a scrolled area was never read. Crate: gpui,
      docs; size S; checked: Sources to read: WinUI `ScrollPresenter` overpan, GTK `GtkScrolledWindow`
      overshoot, Qt's `QScroller`; no machine needed. egui's half is backlog.md 2589; release in the sorting:
      0.8.3+0.8.4.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 5):* K79,
      K80: no bounce by wheel or touch pad; `layout.overscroll` `Some(false)` in `presets/kde.rs` (7a066f977),
      followed by gpui's `widgets::scroll_area` and `widgets::WheelChain` (`widgets/scroll_bar.rs`); elsewhere
      gpui-base bounces on macOS, iOS and Android only (the gpui README's *Scroll bounce and the wheel's chain*).
      The row is class D. What is left, Windows' and GNOME's, stands in docs/todo.md as `[measure 0.8.4] (limits
      L43)`.
- [x] [error 0.8.3] (limits L33) gpui README, Limits, Buttons: A selected Button has no hover or press style.
      A toggle that is on does not answer the pointer, though GNOME, Windows, Material and macOS 26 state
      those looks. Crate: gpui; size L; checked: snapshots button.body HOVER, PRESSED with CHECKED. Way round:
      a Button of our own on gpui-base, which also ends the three rows that name it, 5369, 4734, 3148 and
      3108's button part; release in the sorting: 0.8.3.
      *gpui round 26 (2026-12-24):* the row's way round is built: `widgets::Button` draws a checked button's
      hover and press (`button.body(CHECKED | HOVER)`, `CHECKED | PRESSED`; test
      `a_checked_button_answers_the_pointer`, `widgets/tests/button.rs`, f0441a2d4). Left: gpui-component's own
      selected `Button` answers no pointer (README *Limits*, *Buttons*), which no other limits.md row records.
  *Closed 2026-12-25, fixed (gpui round 26, f0441a2d4; the audit of the open entries after the merge):* the row's way
      round is built: `widgets::Button` draws a checked button's hover and press, `button.body(CHECKED | HOVER)` and
      `CHECKED | PRESSED` (test `a_checked_button_answers_the_pointer`, `widgets/tests/button.rs`). gpui-component's
      own selected `Button` answers no pointer, as the README (*Limits*, *Buttons*) says.

### Closed items from Limits: connectors/native-theme-egui/README.md and the crate's mapping document

- [x] [measure 0.8.3] (limits L96) egui mapping document, `[unwritten]`: The fade at a scrolled area's edges.
      egui draws it on every platform; no platform fact records one. Crate: egui, docs; size S; checked:
      mapping.toml: "no platform fact records a scroll-edge fade". Sources to read: libadwaita
      `_scrolling.scss` (undershoot), WinUI, Kirigami; macOS 26 needs a capture (`tools/os-probe`, CI);
      release in the sorting: 0.8.3+0.8.4.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 14):* K91:
      no fade at a scrolled area's edge in Qt Widgets, qqc2 or Kirigami; `layout.scroll_edge_fade` `Some(false)` in
      `presets/kde.rs` (7a066f977), which the egui connector writes as `spacing.scroll.fade.strength` 0 (README;
      mapping.toml `layout.scroll_edge_fade`); gpui-base, gpui-component and iced draw no such fade. The row is
      class D. What is left, the other desktops' fade, stands in docs/todo.md as `[measure 0.8.4] (limits L96)`.

- [x] [measure 0.8.3] (limits L97) egui mapping document, `[unwritten]`: The underline of text being composed
      (input methods). egui's own colour and width; what the platforms draw was never read. Crate: egui, docs;
      size S; checked: mapping.toml; matters for Chinese, Japanese and Korean input. Sources to read: Qt, GTK,
      WinUI; AppKit needs a Mac with an input method in use, which CI cannot give; release in the sorting:
      0.8.3+0.8.4.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 15):* K92 to
      K94: one solid line in the text's colour, the font's underline thickness rounded, at least 1 px;
      `typography.composition_underline` in `presets/kde.rs` (7a066f977), which the egui connector maps to both
      strokes of `visuals.ime_composition` (README; mapping.toml). gpui and iced draw their toolkit's fixed line:
      limits.md's two rows of 2026-12-23, class U, each with its `[toolkit]` entry. The row is class D. What is
      left, the other desktops' line, stands in docs/todo.md as `[measure 0.8.4] (limits L97)`.
- [x] [error 0.8.3] (limits L59) egui README, Limits: A menu's shortcut keeps one colour hovered, pressed and
      disabled; other weak text in the menu takes it too. On a highlighted or disabled row the shortcut has
      the wrong colour. Crate: egui; size M; checked: mapping.toml; backlog.md 2074 holds the missing values
      only. Way round: a menu item of our own, with the pressed look and the paddings below; release in the
      sorting: 0.8.3.
      *2026-12-24 (egui round AF, the stale audit):* the way round is built: egui-widgets `menu::Item` letters
      the shortcut in each state (a50bb3536, test `menu_item_states_take_each_look`). Left: egui's own menu
      role, which maps the shortcut through `weak_text_color` alone, as the README says.
  *Closed 2026-12-24, fixed by its way round (egui round AG, from the audit of round 58):* egui-widgets
      `menu::Item` letters the shortcut in `menu.shortcut(state)`; test `menu_item_states_take_each_look`, run
      green. egui's own menu keeps one weak colour, which the README's Limits and mapping.md's unmappable
      rows say.
- [x] [error 0.8.3] (limits L74) egui README, Limits; egui-widgets README, Limits: A slider draws no tick
      marks. Every preset but none states the marks' length, and no connector draws a mark. Crate:
      egui-widgets, gpui, iced; size M; checked: snapshots slider.tick_length in all seven; no reader of it in
      the three connectors. A setting of our own sliders; release in the sorting: 0.8.3.
      *iced, 2026-12-24 (stale audit; each test named run green):* iced's part is built: `widgets::Slider` draws
      the marks at `slider.tick_length` (8a166eb9d; tests `a_mark_under_each_value_at_the_handles_centre`,
      `marks_on_each_side_and_none_outside_the_range`, `marks_above_alone_take_their_stated_length`). Left:
      egui-widgets' and gpui's parts.
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* egui-widgets draws the marks
      (`Slider::ticks`, `RangeSlider::ticks`, 7b6fe9d63, test `a_mark_stands_at_each_values_handle_centre`),
      and both egui READMEs no longer say so. Left: gpui and iced.
      *gpui round 26 (2026-12-24):* gpui's part is built: `widgets::Slider::ticks` (K129, K130; test
      `ticks_stand_at_the_rail_ends_and_colour_up_to_the_value`, `widgets/tests/sliders.rs`, 9022b4868). Left:
      egui-widgets and iced.
  *Closed 2026-12-25, fixed (the audit of the open entries after the merge):* the three theme-drawn sliders draw the
      marks: iced `widgets::Slider` (8a166eb9d, test `a_mark_under_each_value_at_the_handles_centre`), egui-widgets
      `Slider::ticks` and `RangeSlider::ticks` (7b6fe9d63, test `a_mark_stands_at_each_values_handle_centre`), gpui
      `widgets::Slider::ticks` (9022b4868, tests `ticks_stand_at_the_rail_ends_and_colour_up_to_the_value`,
      `vertical_ticks_stand_left_and_right_of_the_rail`, `widgets/tests/sliders.rs`).

### Closed items from Limits: connectors/native-theme-egui-widgets/README.md

- [x] [measure 0.8.3] (limits, 2026-12-23: Below 1 the names' cells and line are laid in the row as gpui lays
      it) gpui, `widgets::DateField`, the names' row below 1, its height: below 1 the names' cells and line are
      laid in the row as gpui lays it, which may be a device row off KDE's popup. KDE's table height below 1 is
      its hint plus the rounding of the window it sits in (K488): the probes' host window (Wh 291) gives 167 at
      0.2 to 0.4, 169 at 0.5 and 0.6, 168 at 0.7 to 0.9, the picker alone (Wh 237) other heights; the popup's
      own height under KWin (X11, Wayland) was not measured. The connector's rule is checked against the
      probes' readings in rows of their window's table (`below_scale_one_the_names_row_ends_and_lies_where_kdes_does`).
      Crate: gpui; size S; checked: review 20 of the gpui lane (M1), K488; release in the sorting: 0.8.3.
      Entered for 0.8.3, the KDE release: what a measurement must settle is settled before its release (the
      rationale's C14).
  *Closed 2026-12-24, measured:* probe Q29 (KQ-29.16) measured KDE's popup under KWin's Xwayland, Xvfb and
      offscreen: its table keeps rows of 24 (168) at every scale from 0.2 to 1, the host window's rounding
      (K488) not applying to the popup. gpui's calendar lays its rows of 24 on whole device pixels, so they are
      KDE's at 0.25, 0.5, 0.75 and 1 and a part of a device pixel off elsewhere (25 at 0.2): the row
      'gpui, every widget below scale 1''s, whose `[toolkit]` entry now names it; test
      `in_the_popup_the_calendars_rows_are_24_on_whole_device_pixels` (`widgets/tests/date_field.rs`).
      limits.md's row is class U, its `already in` that row. Not measured: native Wayland's popup, a KWin X11
      session.

### Closed items from Limits: README.md, native-theme/README.md, native-theme-build and the crates' first pages

- [x] [measure 0.8.3] (limits L151) native-theme README, Platform readers: KDE's colours apply to the scheme
      in use and to normal contrast only; the other scheme is Breeze's. An application that switches by itself
      gets Breeze's colours in the other scheme. Whether Plasma names the user's scheme for the other time of
      day was not read. Crate: native-theme; size M; checked: Source to read: plasma-workspace's settings for
      the automatic light and dark theme; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (the ruling on the class (d) items, reviews/design-d-items.md, item 16):* K102 to K104,
      decided in the KDE specification §3.3 (L151): where `AutomaticLookAndFeel` is on, the other scheme's colours
      come from the day's or the night's global theme, with the user's accent laid in; with it off the two keys say
      what would be used, not what the user chose, and the other scheme stays Breeze's. 5765d9b99 (`reader/kde.rs`
      `other_look_and_feel`, `look_and_feel_files`; tests
      `with_automatic_switching_the_other_scheme_is_the_other_global_theme_s`,
      `without_it_the_other_scheme_stays_breeze_s`, `the_accent_is_laid_into_the_other_scheme`); native-theme's
      README, *Platform readers*, says so. The row is class D.

### Closed items from Limits: connectors/native-theme-iced/README.md and the connector's contract

- [x] [error 0.8.3] (limits L141) iced README, Quick start; ROADMAP, What remains: A text given no size or
      font is drawn in iced's default, whatever the theme. Every text the application does not set itself is
      in iced's font at 16 px. Crate: iced; size S; checked: README: "iced draws a text given no size at its
      own default"; `iced::Settings` takes both at start, the connector offers no call that fills them;
      release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (1ace056f8):* `native_theme_iced::settings` gives iced's `Settings` the theme's
      body text as the default font and its size as the default text size (test
      `settings_start_in_the_body_text`), and the iced README's *Quick start* starts the application with
      it. iced fixes both when it makes its renderer, so such a text keeps the start's after the theme
      changes (the README's *Fonts*).
- [x] [error 0.8.3] (limits L143) iced contract, `UNREAD_HOMES`: No style function for a flat button. An
      application's flat button has iced's look; the showcase draws the right one in code of its own. Crate:
      iced; size S; checked: contract/homes.rs `FLAT_BUTTON`; showcase `ghost_button`; release in the sorting:
      0.8.3.
  *Closed 2026-12-23, fixed (6951934e1, 3c46513fc):* `styles::button_flat` draws the platform's flat button,
      checked or not (6951934e1); the contract reads the flat variant's homes through it and `FLAT_BUTTON` is
      gone from `UNREAD_HOMES` (3c46513fc, test `every_colour_home_moves_a_row_or_is_named`); tests
      `button_background_is_the_flat_button_on_the_window` and
      `a_flat_button_and_every_state_keep_the_framed_resting_size`. The iced showcase's flat buttons call
      `styles::button_flat`.
- [x] [error 0.8.3] (limits L117) iced README, Limits: iced has no popover and no status bar. The connector
      has style functions for the dialog and the tool bar an application builds, and none for these two, so
      their stated look reaches nobody. Crate: iced; size S; checked: contract/homes.rs (`popover.*`,
      `status_bar.*`: no row reads them); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (5fdc82ab8, 6b800eee2):* `widgets::Popover` and `widgets::status_bar` draw the theme's
      popover and status bar (tests `it_comes_and_goes_under_each_theme`, `a_status_bar_draws_one_line`: kde-breeze's
      line on the top edge alone, B19).
- [x] [error 0.8.3] (limits L118) iced README, Limits: No entrance animation of a dialog. As in egui. Crate:
      iced; size M; checked: snapshots dialog.entrance. Way round: a wrapper of our own that fades and scales
      its content; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (d98c6490a):* `widgets::Dialog` comes in by `dialog.entrance` (test
      `dialog_rises_and_fades_by_its_entrance`: kde-breeze's 36 px rise, its opacity at 50, 100 and 200 ms); a
      `ScaleFade`, whose start size no theme states, is drawn as a fade (`a_scale_fade_is_drawn_as_a_fade`).
- [x] [error 0.8.3] (limits L126) iced README, Limits: Buttons and sliders take no keyboard focus. An iced
      application's buttons cannot be reached or seen focused by the keyboard, though every platform's can.
      Crate: iced; size L; checked: iced_widget 0.14.2 button.rs (no `Focusable`), per contract/homes.rs. Way
      round: a focusable wrapper of our own that draws the theme's ring; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (3c46513fc, 8a166eb9d):* `widgets::Button` and `widgets::Slider` take the keyboard focus
      and draw the theme's ring (tests `a_focus_by_key_draws_the_focused_line_and_the_ring`,
      `the_ring_shows_round_the_handle_for_a_focus_by_key`); iced's own button and slider keep the limit, as the
      README says.
- [x] [error 0.8.3] (limits L127) iced README, Limits: `ComboBox` shows no ring. The ring of a field does not
      appear on it. Crate: iced; size M; checked: README; goes with the field below; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed (ea5014f3f, 6d27978b0):* `widgets::ComboBox` draws the field's focus, fading from the
      hovered line (test `the_focus_fade_starts_from_the_hovered_line`); iced's own `ComboBox` keeps the limit, as the
      README says.
- [x] [error 0.8.3] (limits L128) iced README, Limits: The caret blinks 500 ms on and off and never stops. The
      user's blink time, and macOS's own, have no effect. Crate: iced; size L; checked: iced_widget 0.14.2
      text_input.rs:1693. Way round: a text field of our own; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (79cbb98cb):* `widgets::TextField` and `widgets::TextArea` blink by `caret.blink_on_ms`,
      `blink_off_ms` and `blink_timeout_ms` (test `caret_follows_the_themes_blink_where_iceds_differs`: hidden at 400
      ms under 300/700 where iced shows it, steady after a 1000 ms time-out where iced hides it).
- [x] [error 0.8.3] (limits L129) iced contract, `UNREAD_COLOURS`: The caret has the text's colour, selected
      text keeps it, and no selection shows in a field without the focus. macOS's blue caret and Windows'
      white selected text are missing. Crate: iced; size S; checked: contract/homes.rs (`colors.caret`,
      `colors.text_selection.foreground`, `colors.selection.unfocused_background`); goes with the field above;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (79cbb98cb):* `widgets::TextField` and `widgets::TextArea` draw `colors.caret`, the
      selected text's colour and a background window's selection (tests `caret_follows_blink_at_given_times`,
      `selected_text_in_two_colours`, `selection_stays_readable_after_click_elsewhere`).
- [x] [error 0.8.3] (limits L134) iced README, Limits: `iced_aw` draws a menu's highlight outline only under
      `DrawPath::Backdrop`. Under `iced_aw`'s default path `styles::aw::menu` draws no highlight, under the
      other it outlines the open title too. The showcase goes round it with a row of its own, which the
      connector does not offer to applications. Crate: iced; size S; checked: mapping/styles/aw.rs; the
      showcase's `menu_row` (class corrected 2026-12-14); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (0e11da7dc):* `widgets::menu`'s rows draw the highlight's fill and outline under every
      path and are offered to applications (test `row_states_and_shortcut`: fill and outline per state off the
      pixels); iced_aw's own limit stays as the README's text.
- [x] [error 0.8.3] (limits L136) iced README, Limits: A button does not pass its state to an icon inside.
      Icons keep one colour hovered, pressed and disabled. Crate: iced; size M; checked: contract/homes.rs
      `TOOL_ICON`. Way round: an icon button of our own; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (3c46513fc, b375c30de):* `widgets::Button` colours an SVG icon by its state (tests
      `an_icon_in_text_color_takes_the_states_colour`, `a_disabled_buttons_icon_is_its_grey_at_half`,
      `a_hovered_tool_buttons_icon_of_one_colour_is_lightened`).
- [x] [error 0.8.3] (limits L140) iced README, Fonts: A weight the family has no face of is drawn in another
      family: on macOS bold text in Menlo. Bold titles of an application appear in a monospace font on a Mac
      unless it copies two functions from the showcase. Crate: iced; size M; checked: README *Fonts*; showcase
      `drawable_font`, `register_weight`. They belong in the connector, as the splitter's renderer does in
      gpui. backlog.md 5511 is their removal; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (1ace056f8):* the showcase's `drawable_font` and `register_weight` moved into the
      connector (`font_database`; tests `a_weight_the_family_lacks_stays_in_the_family`,
      `a_variable_face_gains_the_weights_its_axis_covers`); the README no longer names Menlo.
- [x] [error 0.8.3] (limits L142) iced contract, `UNREAD_HOMES`: No disabled look of a radio button, slider
      and drop-down. Disabled, the three look enabled. Crate: iced; size M; checked: iced_widget 0.14.2
      `Status` of each. Our `radio` is a widget of our own and can have it; the slider and the drop-down need
      one; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (eadc091a9, 8a166eb9d, ea5014f3f):* `widgets::Radio`, `widgets::Slider` and
      `widgets::DropDown` draw their disabled looks (tests `disabled_radio_draws_disabled_parts`,
      `a_disabled_slider_fades_over_its_backdrop`, the drop-down's `disabled`: `combo_box.field(DISABLED)`, no
      shadow).
- [x] [error 0.8.3] (limits, 2026-12-24: `[toolkit]`: `iced_aw`'s calendar does not mirror from right to left)
      native-theme-iced README.md, *Limits*, Date, colour and time pickers: `[toolkit]`: `iced_aw`'s calendar does
      not mirror from right to left. KDE's date picker mirrors every part right to left, 7 of 7 at x' = W - x - w,
      the arrow buttons' icons swapped, at 1, 1.25, 1.5 and 2 (K327, K357); `iced_aw` 0.14.1's `DatePicker` lays
      its month and year rows, the weekday names and the days left to right whatever the direction, and takes no
      direction from its style. Crate: iced; size L; checked: iced_aw 0.14.1 `src/widget/overlay/date_picker.rs`
      (no direction read); not built in iced round 43 (review 42, S6); release in the sorting: closed when the
      connector draws its own calendar, or upstream lays it by the direction.
  *Closed 2026-12-24, fixed (9d00515e0; review 43, M1):* `widgets::date_picker` lays `iced_aw`'s `DatePicker` by the
      theme's direction: from right to left its calendar's layout mirrored, every part at x' = W - x - w, drawn
      with the month's and the year's arrows back at their sides, so the ◀ at a row's left end goes to the next
      month or year (K235); the test `from_right_to_left_the_calendar_is_mirrored_as_kdes` compares the logical
      layout, which `window_scale` does not change, so its four scales (1, 1.25, 1.5 and 2) prove nothing of
      K357's device columns (review 44, minor 3). `iced_aw`'s own `DatePicker` keeps the limit, as the README says. limits.md's row is class D.

### Closed items from Limits: ROADMAP.md

- [x] [error 0.8.4] (limits L182) In the 0.8.x releases: The text says errors are work of later releases.
      Untrue with 0.8.3. Crate: docs; size S; checked: ROADMAP *In the 0.8.x releases*, *Model completeness*;
      to be rewritten at the release; release in the sorting: 0.8.4.
  *Closed 2026-12-23, fixed (04b7a6339, a0ce085d4):* 04b7a6339 replaced ROADMAP's *In the 0.8.x releases*
      with *Next: v0.8.3 to v0.8.5 — every known error fixed*, which says the three releases fix every error
      on record; a0ce085d4 wrote v0.8.3 as delivered, the section as *Next: v0.8.4 and v0.8.5*, and
      *Model completeness* with the shadows and motion tokens kde-breeze states since 0.8.3.
- [x] [error 0.8.3] (limits L171) Upstream receivers: `Diff`'s code size is the monospace size times the UI
      font over 16. Code in a Diff is smaller than the theme's monospace size under every preset whose UI font
      is not 16 px (on KDE, 13 px, by a fifth). Crate: gpui; size S; checked: gpui-component 0.13.0
      diff/mod.rs:595. Way round, not tried: the size corrected in the connector for the Diff, or a wrapper
      with another base size; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed:* ce8a1cb9f: `widgets::diff_sized` lays a `Diff`'s code at `typography.monospace`'s
      size (the README's widget table); test `a_sized_diff_letters_its_code_at_the_monospace_size`
      (`widgets/tests/diff_rem.rs`). The row is D.

### Closed items from Limits: several crates (rows of limits.md without an id)

- [x] [error 0.8.3] (limits, 2026-12-23: Below scale 1 a dialog's panel lies at its logical place and size)
      native-theme-iced src/widgets/dialog.rs, the panel: Below scale 1 a dialog's panel lies at its logical
      place and size, not as KDE lays a window. KDE's dialog is a window of its own: by rule WIN its device box
      starts at r(s × X) and is r(s × L) device pixels wide and high, the window's logical size r(r(s L) / s),
      the panel at Math.round((parent − dialog) / 2), its fill from ceil(s (x + 1)), ceil(s (y + 1)) (K269
      (3), P21f's 48 cases). The drop-down's list is laid by WIN (`scale::on_window`). Crate: iced; size M;
      checked: the ruling on scales below 1, part 2, sections 1 and 3 (WIN for overlays: build); K269 (3);
      release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed in 67d8927eb:* below scale 1 the dialog stands in the window's overlay, the
      window's logical size as KDE lays a window, r(r(s v) / s), at Math.round((overlay − panel) / 2), drawn
      at s × that place, its border as Qt Quick draws a rectangle's (the line's area over each pixel), so its
      fill starts on ceil(s (x + 1)), ceil(s (y + 1)) as K412's 48 cases; the test
      `below_one_the_panel_stands_in_the_overlay_as_kirigamis` (0.75, 0.6, 0.5; K269 (3)'s #dadddf, #e7e8ea,
      #f3f4f4). Kirigami's dialog is an item of the overlay, not a window of its own: WIN laid on its box
      would put the fill a device pixel off at 0.5 (x 305: 154 against 153), so WIN is the overlay's alone.
- [x] [measure 0.8.3] (limits, 2026-12-23: A list's, a table's and a drop-down's row taller than the view is
      scrolled to its bottom) iced `Reveal`: probe Q6 read only KDE's page list, which scrolls a row taller
      than its view to the row's top (KQ-6.7, KQ-6.8), as the side bar does; a `QListView`'s, a
      `QTableView`'s and a combo box's popup's taller row was not read, and the connector kept scrolling
      them by the least, a taller row to its bottom. Crate: iced; size S; checked: probe Q6, review 31 S2.
      Run: a list, a table and a combo box's popup each with a row taller than the view, the row made
      current by a key from above and from below, light, scale 1; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured by probe Q10 and fixed in 537d2bf5e:* KDE's list, table and combo box's
      popup show a row taller than the view with its top at the view's top, from above, from below and
      where it covers the view, per item and per pixel (KQ-10.4); the connector does so in every view, the
      test `a_row_taller_than_the_view_is_shown_from_its_top`.

- [x] [error 0.8.3] (limits, 2026-12-23: The spinner appears and vanishes at once) gpui's `widgets::Spinner`:
      core states `spinner.fade`, the opacity's transition as the spinner starts and stops (kde-breeze's 100 ms,
      kde-more.md K68); the connector's spinner does not read it. Crate: gpui; size S; checked:
      `widgets/spinner.rs` `SpinnerLook::of_size`; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (789b1da19):* `widgets::Spinner::running` fades the spinner out as it stops and in
      as it starts over `spinner.fade`, its room kept, one first drawn appearing at once, at once under reduced
      motion (test `the_spinner_fades_as_it_stops_and_starts`); the Widget Info's `spinner.fade` leaf says so.

- [x] [error 0.8.3] (limits, design run 15: A list's page is the rows the view fits whole, and Page Up on
      a cut top row scrolls it whole) gpui's tables and lists, a page from a view scrolled part of a row: KDE's
      table moves floor(viewport / row height) rows, as the connector does, its list its whole rows less one
      (5 of 6.5), then the view scrolls the least that shows the new row whole; Page Up on the cut top row
      moves nothing and leaves it cut (probe Q1, K472). The connector's list pages by the rows the view
      fits whole, and its Page Up on the cut top row scrolls it into view. Crate: gpui; size S; checked:
      probe Q1 (`kde-measure/batch/q1-rows.md`); `widgets/current_item.rs` `CurrentItem`; `table_mirror.rs`
      `TableMirror::key`; release in the sorting: 0.8.3.
  *Closed 2026-12-23, no longer true (f8ae719eb):* the connector already does as KDE: `CurrentItem` pages a
      list by the whole rows the view fits less one (`CurrentItem::key_skipping`'s page), and a page key that
      reaches no other row is `CurrentAct::Nothing`, which scrolls nothing; the tests
      `a_page_from_a_view_scrolled_part_of_a_row_is_k472s` (the table, K472's rows from a view scrolled 7
      px) and `a_lists_page_from_a_cut_top_row_is_k472s` (the showcase's list) show it.

- [x] [error 0.8.3] (limits, design run 15: A press on a row of a table scrolls nothing) gpui's tables, the
      scroll after a press on a row: a press on a row scrolls nothing; the double-click interval
      (`timings.double_click_ms`) and 100 ms after the press (probe Q6, K503: at 250, 400 and 900 ms) the
      view scrolls the least that shows the current item whole, as KDE's views do. Built in the table and the
      showcase's lists; not in `widgets::Sidebar`, whose press scrolls nothing ever, where KDE's page list
      waits as a list (probe Q1, K466: 477 to 530 ms after the press). K348, K303, K362 and K363 measured
      it at the 400 ms default, K464 at 250 and 900: counted from the press, a second press starting it
      anew, every button and Control or Shift with it, not a press on a disabled row or below the rows; a
      key ends it at its press, a modifier pressed alone too, and its release nothing (probe G4, K444), and
      so does a change of the scroll bar's value, while the focus leaving and a press on the handle that
      moves nothing do not; a double click ends it with nothing scrolled (K465, K501). The connector
      does not see a scroll put back before the next frame. A theme that states no interval: no wait. Crate:
      gpui; size S; checked: `table_mirror.rs` `TableMirror::cell_pressed`, `start_wait`; `sidebar.rs`;
      release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (733e688a8, 44cf48575):* a double click ends the wait with nothing scrolled in
      the table and the showcase's lists (733e688a8, tests `a_double_click_ends_the_wait_with_nothing_shown`,
      `a_double_click_on_a_list_row_shows_nothing`); `widgets::Sidebar` waits as KDE's page list does, a key,
      a scroll or a double click ending the wait (44cf48575, test
      `a_pressed_sidebar_item_is_shown_whole_the_interval_and_100_ms_later`); the limits row is class D.

- [x] [error 0.8.3] (limits, design run 15: A cell-selecting table's strip of row headers stays at the left)
      gpui's tables right to left, the row headers: A cell-selecting table's strip of row headers stays at the
      left. K246 has a table's row titles at the right right to left; gpui-component lays its strip of row
      headers first in the header and in every row (`render_table_header`, `render_table_row`,
      `render_row_header_cell`). Reversing the rows by style would step the keys out of order with pinned
      columns. The crate neither themes nor shows the strip today. Crate: gpui; size -; checked:
      gpui-component 1.0.0 table/state.rs `render_table_header`, `render_table_row`;
      reviews/design-gpui-table-rtl.md, What stays; release in the sorting: -.
  *Closed 2026-12-23, fixed (b72ac5d69):* in a `TablePlace` the mirror draws the strip in each row's element
      at the side of the application's first column, at the right right to left, in the header's fill with
      the header separator's line (K221), and keeps gpui-component's own off; `TableSource::row_headers` asks
      whether a table has it (design D, Question 2; tests `the_strip_of_row_headers_stands_beside_the_first_column`,
      `right_to_left_the_strip_stands_beside_a_pinned_column_and_does_not_scroll`); outside a place the
      strip is gpui-component's, at the left, and the limits row is class F. The showcase's cell-selecting
      table with the strip is not built yet.

- [x] [measure 0.8.3] (limits, design run 15: With no current item a table's Tab) gpui's tables and lists, keys with no
      current item, and a right press: With no current item Tab, Control and Tab, and Control with Left or
      Right make the first cell current (Control and Tab in a table that selects cells, and Control with Left
      or Right, without selecting it); a press of the right button on no item does not keep the view from
      making its first item current. Not measured: K271 (6) measured the other moving keys with no current
      item, not these, nor a right press. Crate: gpui; size S; checked: `current_item.rs`
      `CurrentItem::first`; the presses in `table.rs` (`current_keys`) and the showcase's `demo.rs`
      (`list_with_bars`) hold off for the left button alone; release in the sorting: 0.8.3. Measured since:
      kde-more.md K293 (51a324c7c), WRONG where its crate column says; gpui's part decided, not built yet
      (this row to be rewritten from K293).
  *Closed 2026-12-23, fixed (5a91313d1):* measured by kde-more.md K293 and K300; gpui makes the first enabled
      row current and selected for these keys with no current item, and a right or middle press acts as a left
      one (the limits row is class D since 5a91313d1, its text rewritten from K293).

- [x] [error 0.8.3] (limits, design run 4: Hint style medium or full at scale 1 is not followed) the
      connectors' contexts: Hint style medium or full at scale 1 is not followed until a connector tells the
      display's scale. There Qt rounds ascent and descent before it sums them (Hack 13 px 15, not 16; Noto
      Sans 18 px 24 with 1 between two lines, not 25). The core's part is built (core C15:
      `ThemeContext::display_scale`, the hint style read from fontconfig); open until each connector gives its
      context the window's scale and resolves again when it changes (egui: built, its README's *The window's
      scale*). Crate: connectors; size S; checked: K173; design run 15, Q2 (measured: hint style medium and
      full at scale 1, 1.25 and 2, Noto Sans and Hack); X11 not run; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (6b0ba1fc4, 43f1d8107, dbde62f33):* each connector resolves the theme at the
      window's scale (`ThemeContext::with_display_scale`) and again when it changes, and its README says how
      an application does: egui (6b0ba1fc4, test `the_themes_are_resolved_at_the_window_s_scale`), gpui
      (43f1d8107, `the_theme_follows_the_windows_display_scale`), iced (dbde62f33, `window_scale_changes`,
      `the_theme_is_resolved_for_the_windows_scale`).

- [x] [error 0.8.3] (limits, design run 6: Breeze's fades follow state flags and are drawn as one fade to the
      target look) the connectors' state changes (`button.body`, `toolbar.button`, `input.field`,
      `list.container`, `slider.thumb`, `tab`, `combo_box.field`, `checkbox.indicator`, `radio.indicator`;
      also `scrollbar.thumb`, `list.header`): Breeze's fades follow state flags and are drawn as one fade to
      the target look. A button's line and fill come at once and only leave in 100 ms; a field and a slider
      thumb mix from the other flag's look of that moment; a combo box has no fade; the check box's hover line
      comes back from its hidden progress and its pressed fill is at once: up to 148 colour steps for 100 ms
      (design run 8's tables). Crate: native-theme, connectors; size L; checked: design run 8: C7, R13;
      kde-measure/design-run-8/; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (46348d9f5, 525bf9bb5, 188db480f, cc1f2aba7, d5228cacc, b033b17e9, 6d27978b0,
      859470368, f4c894458):* the core's per-flag fades (`FlagFade`, 46348d9f5) are drawn by each connector,
      each fade a part states on its own flag: gpui (525bf9bb5, 188db480f), egui (cc1f2aba7, d5228cacc,
      b033b17e9), iced (6d27978b0, 859470368); each replays design run 8's measured frames: gpui
      `every_line_of_the_file_is_replayed`, egui and iced
      `every_line_of_the_file_is_replayed_or_left_out_by_name` (iced f4c894458; the breadcrumb's lines left
      out, as neither has one), with `what_has_no_fade_changes_at_once_as_measured` in all three.

- [x] [error 0.8.3] (limits, design run 10: The handle's line fades linearly from the idle look)
      presets/kde.rs, `scrollbar.thumb`; the connectors' scroll bar: The handle's line fades linearly from the
      idle look. Breeze's pen is the unpremultiplied mix of the idle colour (WindowText at 0.5) and the opaque
      hover or focus colour, so the opaque end's weight is `2 o / (1 + o)` (0.18, 0.46, 0.67, 0.75 at 0.1,
      0.3, 0.5, 0.6), where the two pens, both at `frame_contrast`, mixed by `o` miss by 6.3 to 8.1 steps as
      measured (K199). The core's part is built (core C9.5: `ScrollbarWidget::idle_line_weight` 0.5 and
      `scrollbar_thumb_line_states`); open until each connector draws the handle's line from that helper.
      Crate: connectors; size S; checked: design run 10, "Found outside the groups"; M2 measured it on the
      pixel the pen covers whole (`kde-measure/run10/` `g9_pen.py`, `out_g9_summary.txt`: `2 o / (1 + o)`
      within 1.4 steps, light, dark and the test scheme at scales 1 and 2); release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (525bf9bb5, b033b17e9, 859470368):* each connector draws the handle's line from
      the core's `scrollbar_thumb_line_states` with `scrollbar.idle_line_weight`: gpui (525bf9bb5, test
      `a_scroll_handle_fades_as_measured`), egui (b033b17e9, `a_scroll_handle_fades_as_measured`), iced
      (859470368, `the_handle_fades_on_its_three_flags`).

- [x] [error 0.8.3] (limits, design run 11: The indicator is drawn as one fill and one line) the connectors'
      check box and radio: The indicator is drawn as one fill and one line. Breeze lays the line twice on a
      checked or partial indicator and the hover line over the line: 43 to 60 steps on the partly covered
      pixels at rest, 62 to 92 hovered, 11 to 13 on a hovered unchecked one (K211). The core's part is built
      (core C10: `indicator_passes`, `hover_line_over`); open until each connector draws the passes. Crate:
      connectors; size S; checked: design run 11 M2 (`kde-measure/run11/` `k211_strokes.py`,
      `out_k211_summary.txt`); release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (aefaacd4e, 22f8c695e, 291934be6):* each connector draws the indicator in the
      core's `indicator_passes`, the hover line over the line: gpui (aefaacd4e, test
      `an_indicators_line_is_laid_in_breezes_passes`), egui (22f8c695e,
      `a_pixel_the_line_covers_partly_shows_two_strokes`), iced (291934be6,
      `a_checked_indicators_line_is_laid_twice`).

- [x] [error 0.8.3] (limits, design run 12: Its rows are drawn as a text combo's) the connectors' colour combo
      box: Its rows are drawn as a text combo's (a 0.3 fill over the whole row; the label in Text on the
      current row), 10 rows for 13, no custom row. KDE draws a list row's highlight as a ring 2 / 1 inside the
      row in four looks, 13 rows, and row 0's text alone or over a custom colour (K213, K214). The core's part
      is built (core C11: `ColorSwatch::highlight_margin`, `text_inset`, `dark_text_above`, `max_rows`,
      `text_on`); open until each connector draws its colour list from them. Crate: connectors; size S;
      checked: design run 12 (`kde-measure/kcolorcombo/`); release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (07ba59dfb, 35b4f89d0, 7388482f5):* each connector draws its colour list from
      `combo_box.swatch` (`highlight_margin`, `text_inset`, `max_rows`, `text_on`), a custom row included:
      gpui `ColorField` (07ba59dfb, tests `a_colours_row_is_a_lists_row`,
      `a_colour_fields_list_shows_thirteen_rows`, `the_custom_row_asks_and_takes_a_colour_of_its_own`), egui
      (35b4f89d0, `a_rows_highlight_has_the_lists_four_looks`, `the_list_is_thirteen_rows_of_24_high`), iced
      `DropDown::swatches` (7388482f5, `colour_rows_take_the_list_s_four_looks`,
      `a_colour_list_shows_thirteen_rows`, `the_custom_row_s_text_is_the_list_s_or_over_its_box`).

- [x] [error 0.8.3] (limits, design run 13: They read `align` as the line's place against the box) the
      connectors' part painters: They read `align` as the line's place against the box. A `Center` or
      `Outside` line is drawn half or wholly outside the part (windows-11 today; kde-breeze from core C12 on);
      closed when each painter draws the line inside the box and the fill to the extent `align` names. Crate:
      connectors; size M (each); checked: design run 13 (read: iced `src/paint.rs`, gpui
      `src/widgets/frame.rs` and `button.rs`, egui `src/mapping.rs`); release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (9f97b0a7a, 94b58183c, 811114ea7):* each connector's own painter lays the line
      inside the box and ends the fill where `align` says (design run 13, step 1): gpui (9f97b0a7a, test
      `a_parts_fill_ends_where_its_line_is_aligned`), egui (94b58183c,
      `every_line_lies_inside_its_part_over_the_fill_its_align_says`), iced (811114ea7,
      `a_parts_fill_ends_where_its_line_is_aligned`).

- [x] [error 0.8.3] (limits, design run 13: A part a toolkit's own widget draws ends its fill where the
      toolkit does) the connectors' toolkit-drawn parts: A part a toolkit's own widget draws ends its fill
      where the toolkit does. Under an opaque line the corner pixels it covers partly differ from Breeze. Fill
      under the whole line (gpui's quad, iced on tiny-skia): a button up to 20 steps on 56 px, a slider's
      handle 37 on 96, a selected row 83 on 64, a pressed menu item 71 on 64, a field 7 on 40, a panel on its
      window 9 on 40, on a contrasting ground 112 on 60. Fill to the line's inner edge (egui's rect, iced on
      wgpu): 19 on 44, 35 on 73, 64 on 52, 56 on 52, 5 on 28, 7 on 18, 69 on 52 (the worst step and the most
      pixels over 2 steps in any of the four runs). Under a translucent line the contract's one colour is
      exact at scale 1 and one tone for Breeze's two at scale 2, about half the first way's figure (a hovered
      scroll bar handle about 40 of 79; computed, not measured). Each connector lists the parts its own
      painters do not reach. Crate: connectors; size by part; checked: design run 13
      (`kde-measure/fill-extent/` `out_summary.txt`, the ways `inside` and `outside`); release in the sorting:
      0.8.3. The connectors' own painters end the fill where `align` says (the row above, closed); the parts a
      toolkit's own widget draws keep the toolkit's end: gpui's and iced's READMEs (*Limits*) list them with
      K215's figures, egui's says egui ends a fill at the stroke's inner edge.
  *Closed 2026-12-23, listed:* each connector's README lists the parts its toolkit's own widgets draw, with
      K215's figures: gpui's and iced's (*Limits*), egui's (*Limits*, *Strokes & borders*: a button, a
      slider's handle, a selected row, a pressed menu item, a text field, a panel). egui's are the toolkit's:
      no egui setting moves where its own widgets end a fill, the `[toolkit]` entry (limits, design run 13:
      Round the parts egui's own widgets draw the fill ends at the line's inner edge).
  *The merge, 2026-12-25:* the open copy that stayed in docs/todo.md, removed, held these later notes:
      iced's `widgets::Button` is
      closed: it ends the fill under an opaque line where the theme's part lays the line (the ruling on the
      fill's end, 2026-12-23, item 2; test `a_buttons_fill_ends_where_its_parts_line_lies`), and so is
      `widgets::TextField`, which paints its box itself (iced round 28, item 3; K215 states `input.field`'s
      fill at the pen's centre line; test `a_fields_fill_ends_where_its_parts_line_lies`); `TextArea` and the
      number field keep iced's end. iced's segments
      of a theme that states `segment_gap` are the crate's own parts and end it where `align` says (a guard:
      `a_segments_fill_ends_at_its_lines_inner_edge`); those of a theme without one, a menu bar's title and
      an expander's header draw no line (review 27, S2).
      *iced, 2026-12-24 (stale audit; each test named run green):* In iced, closed for `widgets::Button`,
      `widgets::TextField` and the segments (test `a_segments_fill_ends_at_its_lines_inner_edge`). Left for iced:
      `TextArea`, the number field and iced's and iced_aw's own widgets, which keep the toolkit's end (README).
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* egui-widgets' own painters end the fill on
      the stated inset (7c24f9fb5: `indicator::fill_end`, `pixels::rounded_box`; tests
      `a_frame_s_corners_are_cut_per_axis`, `an_outline_s_line_lies_on_its_inset_and_its_corners_are_cut_per_axis`).
      Left: the parts egui itself draws keep its end (limits.md's rows on egui's own widgets).

- [x] [error 0.8.3] (limits, design run 15: The selected tab has a line under it) the connectors' tab bars:
      The selected tab has a line under it, or the toolkit's own outline, and an accent line with square ends.
      Breeze's selected tab is open at its bottom: a line on three sides, the upper corners 5, the lower
      square, and an accent line cut from that outline (K249, measured). The core's part is built (core C16: a
      stroke per side whose bottom has no width, corners that differ, on `tab.tab` and `tab.indicator`). gpui
      draws them (`TabLook`: `selected_outline`, `top_radius`): the selected tab a box with the lines of three
      sides and the upper corners round, its fill under the whole line (`PartFrame` cannot draw a line open at
      one side beside round corners), the accent strip rounded as those corners; open in each other connector
      until it draws them (egui: built, `mapping::build::drawn_tab` and the showcase's tab bar, open at the
      bottom; egui's own `Button` in the tab scope closes the outline). Crate: connectors; size M; checked:
      K249; the connectors' `stroke_width_of`, `radius_of` read; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (4da43482f, e75f47a2b, a20c70a86):* each connector draws kde-breeze's selected tab
      open at its bottom with its upper corners round (core C16): gpui (4da43482f, test
      `a_tab_bar_paints_tab_theme`), egui (e75f47a2b, `the_basic_selected_tab_is_open_to_its_page`), iced
      (a20c70a86, `the_selected_tab_is_open_to_its_page`).

- [x] [error 0.8.3] (limits, design run 15: Its width, and an editable one's arrow) the connectors' combo box:
      Its width, and an editable one's arrow. Breeze makes a combo box as wide as its widest item and 30 from
      that text's end to the frame's trailing edge, and centres an editable one's arrow 12 from that edge, a
      plain one's 11 (K250, measured). The core's part is built (core C17: `ComboBoxWidget::text_end_room`,
      `edit_arrow_inset`); until a connector reads them its box sized to its rows has another width than KDE's
      (egui: built, `combo_box::ComboBox` and `show_editable` read both). gpui reads both (`DropDown`,
      `EditableDropDown`, `DropDownState::sized`), counts the placeholder as a row and takes 7 times the
      advance of "x" without rows, as Qt does; its texts' widths are the advance gpui lays them out at, not
      Qt's `QFontMetrics::boundingRect` width (K251: each glyph's control box widened to whole pixels at pens
      of 1/64 px), so a gpui box is up to 2.5 narrower or 2.3 wider than KDE's, text by text: on Linux gpui
      0.3.0 and GPUI Fast 0.1.23 give no glyph's control box (`typographic_bounds` is the advance's box,
      origin 0; `TextSystem::raster_bounds` is the crate's own), and the shaper's kerning only through
      `layout_line`, which the crate denies. Crate: connectors; size S; checked: K250; release in the sorting:
      0.8.3.
  *Closed 2026-12-23, fixed (3cf6ef603, a90f96a09, 635a953da):* each connector reads `combo_box.text_end_room`
      and `edit_arrow_inset` (core C17): gpui (3cf6ef603, tests `a_drop_down_sizes_itself_to_its_rows`,
      `the_editable_fields_arrow_is_in_its_middle`), egui (a90f96a09,
      `a_drop_down_is_as_wide_as_its_widest_row`, `the_editable_arrow_stands_by_its_own_inset`), iced
      (635a953da, `a_drop_down_sized_to_its_rows_ends_its_room_after_the_text`,
      `the_editable_arrow_is_its_inset_from_the_trailing_edge`).

- [x] [error 0.8.3] (limits, design run 6: The year selector is drawn in `menu.panel`'s frame) the connectors'
      month view: The year selector is drawn in `menu.panel`'s frame. KDE's is a square raised box of three
      lines a side, 131 x 28 at 10 pt (K241, measured). The core's part is built (core C15:
      `CalendarWidget::year_popup`, `year_bevel`, `year_field_chars`); open until each connector draws it
      (egui: built). Crate: connectors; size S; checked: K241; design run 15, Q7; release in the sorting:
      0.8.3. Open in iced: built in gpui (a1bd8e00a, test `the_year_field_is_breezes_raised_box`) and egui
      (cdf43b203, `the_year_opens_in_a_raised_box`); iced draws `iced_aw`'s calendar, which has no year field
      (limits.md's `[toolkit]` row of 2026-12-22).
  *Closed 2026-12-23, fixed (a1bd8e00a, cdf43b203):* gpui draws the year in Breeze's raised box (a1bd8e00a,
      test `the_year_field_is_breezes_raised_box`) and egui opens it in one (cdf43b203,
      `the_year_opens_in_a_raised_box`); iced has no month view of its own: it draws `iced_aw` 0.14.1's
      `DatePicker`, whose year has no field to draw, and that stays as limits.md's `[toolkit]` row of
      2026-12-22 (`iced_aw`'s calendar has no year field) with its own open `[toolkit]` entry.

- [x] [error 0.8.3] (KDE K323) The text-width rules (`fonts/text_width.rs`) outside their measured set (M45,
      KA2-20): (1) built: the two Greek misses are Qt's items (Qt boxes a text item by item, each from its own
      start), `fonts::qt_bounding_width_items` (0d6326c3a) takes them, 936 of 936 of
      `tests/fixtures/qt-bounding-width-items.txt` (K323's single-face strings among them); the row's (1);
      (2) a constructor of `TextWidthFace` for a face with
      `fvar` at its default instance; (3) the CFF refusal's doc cites 6 of 15 by 1 px; (4) both rules' docs
      gain the bidi-control bound; the row L-4 the triage words ("no rule is known") is not written: (1)'s
      items give Qt's figures for a text with U+200F too (an item of its own, the text after it another), and
      the connectors' part is their K323 entries (Qt's items). Decided: reviews/design-batch-triage.md §2.13, §3.1 items 3 and 4, §4, §5 (L-4).
      Lane: core; the connectors' parts wait for (2). At the core's head 76ddd2443 `TextWidthFace` refuses
      every face with `fvar`.
  *Closed 2026-12-23, fixed (0d6326c3a, ab861d262, 30e132f00, b363dff55):* (1) `fonts::qt_bounding_width_items`
      (0d6326c3a), 936 of 936 of `tests/fixtures/qt-bounding-width-items.txt`, and `fonts::qt_text_items` the items
      where Qt's split was measured, `None` elsewhere (30e132f00, narrowed by the review of round 24 in b363dff55:
      `a_text_s_items_are_qt_s_where_they_were_measured`, `each_text_k251_measured_is_one_item`); (2)
      `TextWidthFace::at_default_instance`, 30 of 30 of `tests/fixtures/qt-width-adwaita.txt`, only the measured
      face's axes (`wght`, `opsz`) taken (ab861d262, b363dff55:
      `adwaita_sans_at_its_default_instance_is_as_wide_as_qt_measures_it`,
      `a_variable_face_is_read_at_its_default_instance_alone`); (3) the CFF refusal's doc cites 6 of 15 by 1 px; (4)
      both rules' docs bound by the bidi controls (ab861d262). The connectors' parts stay their own K323 entries.
- [x] [toolkit] (limits L239) egui-widgets README, Limits: A table's row pressed is chosen at the release,
      not at the press. KDE's table makes the row current and selected at the press itself (K300); the table
      makes its cell current at the press and reports the click at the release, as egui does: egui reads a
      click and a double click from one flag it sets at the release (`Flags::CLICKED`), so a click reported
      at the press would be reported twice or take the double click away; so with a right press: KDE's view
      sends its context menu event at the press (KP-P20.6), egui's `Response::context_menu` opens at the right
      click, which egui reports at the release. Crate: egui-widgets; size -; checked: K300, KP-P20.6; egui
      0.38.0 `src/response.rs` (read: `Response::clicked_by`, `Response::double_clicked_by`),
      `src/containers/popup.rs` (read: `Popup::context_menu`); release in the sorting: -. `[toolkit]`: class U with no release, what
      was tried and what stopped it being the row's own (the rationale's C13).
  *Closed 2026-12-23, fixed (2e191c057):* `table::Look::chosen_by_press` tells the row a press chose in the
      pass it went down in, for an application that selects at the press as KDE's table (K300), and
      `Look::pressed_row` the row and the button, for a context menu opened at the press as KDE's view sends
      its event (KP-P20.6); the row's click stays at the release, as egui's; test
      `a_press_tells_its_row_at_the_press`; limits.md L239 class D.

- [x] [error 0.8.3] (limits L68) egui README, Limits: An open menu-bar title is filled only where the
      application swaps the colour. A title does not look open while its menu shows. Crate: egui; size S;
      checked: the showcase does it (`menu_bar_modifier`, its own swap); a menu-bar button of our own; release
      in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (a50bb3536):* `native-theme-egui-widgets`' `menu::BarTitle` draws a menu-bar title
      open while its menu shows (test `a_title_is_open_in_the_pass_its_menu_shows`); egui's own `MenuButton`, which
      has no open state, stays as mapping.toml says; limits.md L68 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L69) egui README, Limits: A pressed menu item keeps the hover look. Breeze's
      opaque pressed item does not show. Crate: egui; size M; checked: mapping.toml `menu.item(PRESSED).fill`.
      Way round: an item of our own that paints from the pointer, not from the focus; release in the sorting:
      0.8.3.
  *Closed 2026-12-23, fixed (a50bb3536):* `native-theme-egui-widgets`' `menu::Item` draws the pressed item from
      the pointer, not the focus (tests `menu_item_states_take_each_look`,
      `arrow_keys_never_show_the_pressed_fill`); egui's own entry keeps the hover look, as mapping.toml says;
      limits.md L69 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L70) egui README, Limits: A menu item has one padding for both sides. Shortcuts
      and submenu arrows end at the left side's distance from the right edge. Crate: egui; size S; checked:
      README *Menus*; goes with the item above; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (a50bb3536):* `native-theme-egui-widgets`' `menu::Item` takes the theme's two paddings
      (test `a_row_with_8_and_20_padding_ends_20_from_the_edge`); egui's own entry has one `button_padding.x`, as
      mapping.toml says; limits.md L70 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L72) egui README, Key base-style mappings: Every `Window`, `Modal`, tooltip and
      `ComboBox` list is filled in the menu's colour unless the application frames it. A plain `on_hover_text`
      tooltip has the menu's colour, outline and shadow, not the tooltip's. Crate: egui; size M; checked:
      README table, row `menu.panel(NONE).fill`; style/roles.rs has `Surface::Tooltip`, which an application
      must hand over itself. Way round: a tooltip call of our own in the extension trait; release in the
      sorting: 0.8.3.
  *Closed 2026-12-23, fixed (e814c03f2):* `native_tooltip` and `on_native_hover_text` frame a tooltip as the theme
      states (test `the_tooltip_is_framed_as_stated`); egui's plain `on_hover_text` fills from `window_fill`, as the
      README's table says; limits.md L72 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L73) egui README, Limits: `Window` and `Modal` only fade in. The stated entrance
      (`scale_fade` on GNOME, Windows and Material, `fade_rise` on KDE) is not played. Crate: egui; size M;
      checked: snapshots dialog.entrance; mapping.toml. The speeds are backlog.md 3815. Way round, not tried:
      the area moved or scaled by a transform of its layer; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (e3a8774c6):* `native-theme-egui-widgets`' `dialog::Dialog` and, for a `Window`,
      `ui.native_entrance()` play the stated entrance (test `the_dialog_rises_and_fades_in`); egui's `Area` alone
      only fades in, as the README's *Limits* says; limits.md L73 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L77) egui README, Limits, Tables: Titles' colour and font, a hovered or pressed
      header's fill, the line between two titles, a narrower side padding. A table header is lettered and
      filled in the body's look unless the application draws each title. Crate: egui; size L; checked: README
      *Not drawn from the theme*. A header and a row of our own (the showcase draws both), shared with the row
      below; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (7b4c8ccc2):* `native-theme-egui-widgets`' `table::Table` draws the titles, their
      sections, lines and padding from the theme; a bare `TableBuilder`'s stay as the README's *Tables* lists;
      limits.md L77 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L78) egui README, Limits, Tables: A pressed row, a hovered row's outline, a
      hovered selected row, the highlight's margin and corners, an unfocused view's selection. Breeze's
      outline and the paler selection of a background view do not show, and highlights run square to the edge.
      Crate: egui; size M; checked: the same; kde.md D38, macos.md 110 and gnome.md 1.7 give values that will
      not be seen; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (7b4c8ccc2):* `native-theme-egui-widgets`' `table::Table` draws every row state, the
      highlight's margin and corners and an unfocused view's selection; a bare `TableBuilder`'s stay as the README's
      *Tables* lists; limits.md L78 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L79) egui README, Limits, Tables: The line under the header shows what is behind
      the table; a resize line takes the widgets' stroke. A dragged or hovered column line has a button's
      colour. Crate: egui; size S; checked: README *Drawn differently*; goes with the header above; release in
      the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (7b4c8ccc2):* `native-theme-egui-widgets`' `table::Table` draws the line under the
      header and the column lines from the theme; a bare `TableBuilder`'s stay as the README's *Drawn differently*
      says; limits.md L79 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L81) egui README, Limits: The date picker's calendar keeps egui's look. The
      showcase shows it unthemed. Crate: egui; size M; checked: showcase pages/inputs.rs, `DatePickerButton
      (the base style)`. Way round: the list's style set inside its popup, or a calendar of our own; release
      in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (381b60b75):* `native-theme-egui-widgets`' `date_picker::DatePickerButton` (feature
      `datepicker`) draws the theme's calendar; egui_extras' keeps egui's look, as the README says; limits.md L81
      class D, as gpui's L17.
- [x] [error 0.8.3] (limits L83) egui README, Limits: A selected `Button` has one fill and label in every
      state. A push button that is on does not answer the pointer; for a tool button the application has to
      ask per frame. Crate: egui; size M; checked: README *Buttons*; as gpui's selected Button. Way round: a
      button of our own in the widgets crate; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (151b4f58d):* `native-theme-egui-widgets`' `Button` draws a button that is on, and a
      tool button, in each state's look (test `a_button_that_is_on_takes_each_states_look`); egui's own selected
      `Button` keeps one, as the README's *Buttons* says; limits.md L83 class D, as gpui's L17.
- [x] [error 0.8.3] (limits L93) egui mapping document: A checked tool button's hovered outline. Breeze's blue
      outline does not show on a tool button that is on. Crate: egui; size S; checked: snapshot kde-breeze
      toolbar.button HOVER, CHECKED: #3daee9; goes with the button above; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (151b4f58d):* `native-theme-egui-widgets`' `Button` draws a checked tool button's
      hovered outline (test `a_button_that_is_on_takes_each_states_look`); egui's own does not, as mapping.toml
      says; limits.md L93 class D, as gpui's L17.

- [x] [error 0.8.3] (limits, design run 4: Lines of a paragraph follow at the line height alone) the
      connectors' labels and text areas: Lines of a paragraph follow at the line height alone. In a face with
      a gap Qt takes (five installed families, K175) Qt adds the leading between a paragraph's lines: 3 px a
      line in DejaVu Math TeX Gyre at 13 px. The core's part is built (core C15: `TextStyle::line_gap`); open
      until each connector lays the labels of its own widgets and its text area by it (egui: its widgets'
      labels are built; its text area is egui's own `TextEdit`, the next row). Crate: connectors; size M;
      checked: K175; design run 15, Q3 (measured); release in the sorting: 0.8.3. Open in iced: built in gpui
      (7e2c0d7a0, b4b220cf0) and in egui's widgets (578bfb454); iced lays the gap in a `Tooltip` alone
      (435ad45fe), and its README's *Limits* (Lines of a paragraph) say a button's or a check box's label of
      several lines stands at `line_height`.
  *Closed 2026-12-23, fixed (7e2c0d7a0, b4b220cf0, 578bfb454, 435ad45fe, c12dcf76f):* each connector lays
      the lines of its own widgets' labels `line_gap` apart: gpui (7e2c0d7a0, b4b220cf0), egui (578bfb454,
      its `line_gap` tests), iced in a `Tooltip` (435ad45fe, test `each_line_of_several_stands_on_qt_s_row`)
      and in a `TextLine`, the label of its buttons, check boxes, tabs and titles (c12dcf76f,
      `each_line_of_a_label_of_several_stands_on_qt_s_row`, `a_gap_parts_lines_alone`). A text area's gap
      above 0 is in `text_area.text`'s line (the KDE preset's `text_area_line_px`); one below 0 between the
      wrapped lines of a paragraph is drawn by no toolkit's editor (gpui-base's, egui's `TextEdit`, iced's
      `TextEditor` lay every line at one line height: iced_graphics 0.14.0 `src/text/editor.rs`,
      `Editor::update`, one `cosmic_text::Metrics` for the whole text): the next row of limits.md (class U).

- [x] [error 0.8.3] (limits, 2026-12-22: An outer shadow under a line of alpha 0.8 or more) native-theme-iced
      README.md, *Limits*, Strokes, corners, fills, shadows: An outer shadow under a line of alpha 0.8 or more
      laid inside the box (`StrokeAlign::Inside`), on an edge off the pixel grid. The pixel the edge crosses
      would need more than an opaque shadow for the fill and the line, laid over it by their own
      anti-aliasing, to leave the share of the shadow that lies outside the box; it holds an opaque one, up to
      15 steps of 255 too light with kde-breeze's dark card shadow. No shipped preset draws such a part.
      Crate: iced; size -; checked: `shadow.rs` `Grid::of` (the edge cover: "no cell is more than opaque");
      the edge cover kept by measurement (reviews/iced-44-looks-truth.md); the figures are gate 1's list's,
      not measured again; release in the sorting: -.
  *Closed 2026-12-23, fixed over an opaque fill (the ruling on the fill's end and the shadow under an inside
      line, 2026-12-23, item 1):* over an opaque fill, with an outer shadow and no inner one, `paint_part`
      lays the box in the line over the fill and the fill inside the line, so one opaque shape lies on the
      edge pixel and its shadow cell is the shadow's own (tests `a_shadow_ends_with_the_box_under_a_translucent_line`,
      `an_opaque_fill_under_an_inside_line_takes_the_whole_shadow`). Under a translucent fill it is iced's:
      limits.md's row of 2026-12-22, restated as class U, with its own `[toolkit]` entry.
- [x] [measure 0.8.3] (limits, 2026-12-23: A check box's 1 px line while its check fades)
      presets/kde/tests.rs, `an_indicator_s_whole_line_pixels_while_the_check_fades_are_breeze_s`: at the
      fade's middle the dark 1 px line's red is laid 75 (the halves' 76 and 74.875 meaned, 75.4375) where 76
      is measured (K208, K211); laid in Qt's 8-bit steps it is 75 too and three more pixels move a step off,
      so the model's passes do not carry Breeze's arithmetic of that frame. Crate: native-theme; size S;
      checked: the test; Source to read (clean room): breezestyle.cpp `drawIndicatorCheckBoxPrimitive`,
      breezehelper.cpp `renderCheckBox` at breeze v6.8.4; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (24568e0e9; probe H4 (c), K463):* the frame recorded and replayed shows the
      passes landing in 8 bits one after the other, and Qt's painter opacity 0.5 on an opaque colour is
      bytemul(s, 127) + bytemul(d, 128) (1,681 of 1,681 grey pairs); the test lays the passes so at c 0.5
      (`passes_pixel8`, `opacity_half8`) and all six measured pixels are exact, light and dark, the dark 1 px
      line #4c5257. limits.md's row is class D.
- [x] [toolkit] (limits, 2026-12-23: A tag's checked and pressed fill and line) presets/kde/tests.rs,
      `a_tag_s_states_are_kirigami_s_chip`: the theme holds the QML's alphas over Highlight, which in real
      arithmetic, a tie to the even step, give Kirigami's 8 pixels exactly (K122); a renderer that blends in
      `f32` and rounds half up lays the dark pressed fill's and line's blue 97 and 175 where 96 and 174 are
      measured (ties, 96.5 and 174.5). Crate: gpui, egui, iced; size -; checked: the test.
  *Closed 2026-12-23, no longer true (24568e0e9; the strict review of core round 26, M1):* the probes drew
      the tag on Qt Quick's software scene graph, through QPainter's raster, so the theme states each paint
      as Qt's raster source (`raster_fill`) and the test lays it over Window in Qt's 8-bit steps: the 8
      measured pixels exact. The source's alphas (51, 230, 77, 179) are none of the pairs `raster_fill`'s doc
      lists where a nearest-rounding composite misses Qt's pixel. limits.md's class U row is gone.
- [x] [measure 0.8.3] (limits, 2026-12-23: A disabled dark error message's red) presets/kde/tests.rs,
      `a_disabled_part_is_drawn_in_the_measured_colours`: the disabled dark Error message is laid #2c2327
      where #2b2327 is measured (K223): the model lays the status line at alpha 0.2 as a layer of its own
      through Qt's raster, 7 of the 8 fills exact. The message is an opacity layer of the status colour held
      in 16 bits over the inner rectangle, drawn by Qt Quick's software scene graph through QPainter's raster
      (K462, `disabled-sweep/m3_quick.py`); QPainter at opacity 0.2 with the 16-bit colours lays all 8
      (over 31 the 8-bit 93 gives 44, the 16-bit 23788 gives 43). No closed form of that blend was found:
      the strict review of core round 26 tried 11 arithmetics (best 23 of 24 channels), probe H4 its 8- and
      16-bit forms. Clean room: Qt's compositing, whose description is to settle it. Crate: native-theme;
      size S; checked: the test; K462 (`out_h4_msg_{dark,light}_x1.txt`, `out_h4_msgfit.txt`,
      `out_h4_opacity.txt`); release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (33442b8e2; df5c1d595, the clean room's description of Qt 6.12.1's compositing):*
      the message lays the status colour at the item's opacity 0.2 as Qt's raster lays a colour at a painter
      opacity (`raster_over`): the opacity as floor(256 · 0.2) = 51 folded into the alpha, the 16-bit
      premultiplication, one rounding to 8 bits; the dark Error's red 23788 is the source 18, over 31 the
      measured 43 (#2b2327); all 8 disabled fills exact (`a_disabled_part_is_drawn_in_the_measured_colours`).
      limits.md's row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: Three enabled messages' fills are a step from Kirigami's)
      presets/kde.rs, `status_fill`: the disabled sweep's enabled messages (K223's run,
      `disabled-sweep/out_m3_{light,dark}_x1.txt`) read light Error #eaced2, dark Information #263f4c and
      dark Success #223f31 where the preset lays #ebced1, #263f4d and #213f32; of the 8 fills Qt's raster
      kernel gives 4, the preset 5 (the strict review of core round 26). The message is drawn as the
      disabled one is (K462), its status colour at the item's opacity, through Qt's opacity blend on a
      16-bit source, which has no closed form yet. Clean room: Qt's compositing, whose description is to
      settle it. Crate: native-theme; size S; checked: the readings beside the preset's fills, no test
      asserts them; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (33442b8e2):* the enabled message lays its status colour the same way
      (`message_fill`): light Error #eaced2, dark Information #263f4c and dark Success #223f31, all 8 enabled
      fills as K223's run read them (`a_message_is_a_fifth_of_its_status_colour_inside_its_line`). limits.md's
      row is class D.
- [x] [error 0.8.3] (limits, 2026-12-23: Above scale 1 a header's lines lie half a logical pixel up and left
      at 2 alone) native-theme-iced src/widgets/table.rs, `section_line_at`, `halved_bottom`: K163 (left to
      right) and probe G10 (K454, right to left) read `QHeaderView` at 2: Qt's aliased 1 px line covers
      device [2x − 1, 2x + 1), so each separator lies half a logical pixel left of its column (K163: 197 to 198
      and 397 to 398, the rest's line 599 to 600; K454: 141 to 142 for 71, the inner one cut to 338) and
      the bottom line half a logical pixel up, cut to each section (K163: rows 57 and 58, columns 199 and 399
      bare; K454: rows 97 and 98, columns 143 and 337 bare); the connector draws so in both directions
      where half the line is a whole number of physical pixels, at 4 too, unread. At 1.25, 1.5, 1.75 and 3 no
      reading places the lines.
      Crate: iced; size S; checked: K163; probe G10 (K454); the tests
      `a_headers_separators_from_left_to_right_lie_where_qheaderview_draws_them`,
      `a_headers_separators_from_right_to_left_lie_where_qheaderview_draws_them`,
      `at_two_the_headers_bottom_line_lies_half_a_pixel_up_cut_to_each_section`; release in the sorting:
      0.8.3.
      *iced, 2026-12-24 (probe Q29):* Measured: K721 read F5's
      and G10's header at 1.25, 1.5, 1.75, 2, 3 and 4, both directions, light: rule R, a line at logical column x
      covers the device pixels whose centre lies in (s (x − 1/2), s (x + 1/2)]; left to right x is the inner
      section's `right()` and the last section's end (12 of 12); right to left the outer line at the drawn left
      less 1, the inner at the drawn left, cut to begin at round(s L); the bottom line R(49), the header's last
      logical row (24 of 24), each section's bottom segment covering (s a, s (b + 1/2)]. At 2 and 4 that is the
      connector's half pixel up and left. Left: `section_line_at` and `halved_bottom` drawn by rule R at 1.25,
      1.5, 1.75 and 3, with tests at the six scales read (not built in iced round 43); dark and other fonts not
      read.
  *Closed 2026-12-24, fixed (1854a2927):* above scale 1 `section_line_at`, `bottom_line_at` and
      `above_bottom_line` draw a header's lines by rule R (K721) in both directions, a section's bottom line and
      the inner line right to left cut to the section's device span; the tests
      `above_one_a_headers_lines_cover_the_device_pixels_qheaderview_does` (the 24 readings, separators and bottom
      row column by column) and `above_one_the_headers_bottom_line_is_drawn_on_the_rows_rule_r_gives`. limits.md's
      row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: A press kept by a cell's content leaves the current cell) gpui's
      `widgets::TableMirror`: the mirror takes a cell's press as it bubbles, so content inside the cell that
      keeps its press (a check box, a button) leaves the current cell, the selection and the wait as they
      were; no K row records a press on a widget in a cell of KDE's view (`setIndexWidget`). Crate: gpui;
      size S; checked: `table_mirror.rs` `TableMirror::cell_pressed`, kde-more.md read. Run: a
      `QTableWidget` with a `QCheckBox` set in a cell by `setIndexWidget`, a press on the box: which cell is
      current and selected after it; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed:* probe Q29 measured it (KQ-29.17): a click on a widget set in a cell of KDE's view
      makes its cell current, selects its row and gives the widget the focus, the view seeing no press. gpui
      round 26 builds it: a press on a cell's content chooses the cell, the table leaves the focus to content
      that took or declined it, and a press the content keeps chooses the cell after it with no wait
      (`TableMirror::kept`); test `a_click_on_a_cells_content_makes_its_cell_current`
      (`widgets/tests/tables_mirror.rs`), shown failing without each half. limits.md's row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: A fourth quick press near the third pairs with it; a right press
      after a left press on another row starts its own wait) gpui's `widgets::PressSeen`,
      `widgets::TableMirror`, `widgets::Sidebar` and the showcase's List: a press pairs with the press just
      before it where that one did not pair itself (probe Q11, K549, K550), so after a pair and a
      first press a fourth quick near press makes a double click with the third; a right press after a left
      press pairs with nothing and starts the wait anew; probe Q11 ran neither (its open list). Crate: gpui;
      size S; checked: amendment 7; `current_item.rs` `PressSeen::new`, `PressSeen::doubled`; the test
      `presses_pair_by_qts_two_levels`. Run: Q11's set-up, (1) L on row 3, L on row 4 3 px away, L on row
      4, L on row 4 again, 100 ms apart: which press is a double click; (2) L on row 3, R on the part-shown
      row 5 within the interval: does row 5 scroll whole one wait after the right press; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, measured:* probe Q29 (KQ-29.14, KQ-29.15) ran both: the fourth press pairs with the
      third, a double click on its row (list and table, 5 of 5), and a right press on the part-shown row after a
      left one starts its own wait (row 5 whole 475 to 549 ms after the right press), as the connector does
      it; also another cell of the row 100 px away a press, a left and a right press at one point none, and two
      right or middle presses on two rows a pair with no double click. Tests `presses_pair_by_qts_two_levels`
      (`current_item.rs`) and `presses_pair_by_qts_two_levels_in_a_table` (`widgets/tests/tables_mirror.rs`)
      hold the sequences, gpui round 26. limits.md's row is class F.
- [x] [measure 0.8.3] (limits, 2026-12-23: The tint of the device row holding a selected row's edge below 1
      is known at 0.75 and 0.6 alone) gpui, the selected row's edge below 1, other scales: K508 reads that
      device row lighter than the highlight at 0.75 (#c5e2f5) and 0.6 (#c7e2f5), against #c2e0f5, with no
      rule for another scale; gpui lays the edge on a whole device pixel and paints the whole highlight.
      Crate: gpui; size S; checked: K508 read. Run: KDE's `QTableWidget`, a row selected, at 0.5, 0.7, 0.8
      and 0.9: the device row of the selected row's lower and upper edges; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured:* probe Q29 (KQ-29.1 to 29.3, K715 to K717) and probe Q32 (K747 to K752)
      read the edge's device row at 0.9, 0.8, 0.75, 0.7, 0.6, 1.25 and 1.5: the row holding its centre takes
      it, a selected odd row with alternating colours and no grid a tint per scale, edge and cover, which
      kde-breeze states (`ListWidget::selected_edge_fill`, core round 54), the plain fill without alternating
      colours, the grid's line with the grid. In gpui no device row holds a row's edge (test
      `no_device_row_holds_a_selected_rows_edge`, gpui round 26); what gpui draws for it is the gpui
      `[error 0.8.3] (KDE K715)` entry's. limits.md's row is class E, already in that entry.

### Closed items from Limits: ROADMAP.md

- [x] [error 0.8.3] (limits L163) Full theme geometry in the iced connector: iced's secondary, success,
      warning and danger classes of check box and progress bar, seven container classes and
      `button::background` still paint from the palette. They have iced's corners and lines, beside widgets
      with the platform's. Crate: iced; size M; checked: ROADMAP *What remains*, first point; release in the
      sorting: 0.8.3.
  *Closed 2026-12-23, fixed (6727b861e):* `styles::container_status` draws the success, warning and danger
      classes in `message.container`'s corners and line of their kind and the accent and secondary classes
      in `card.container(NONE)`'s, iced's own container's (square, no line) where unstated, and returns
      `Mapped` (test `status_classes_take_the_role`; the contract's three new homes
      `message.container(NONE; variant=<kind>).stroke.color`); `container_card` stands for `rounded_box`;
      `checkbox_status`, `progress_bar_status` and `button_background` already took `checkbox`'s,
      `progress_bar`'s and the flat button's geometry. `container::dark` stays iced's: a fixed #111111 that
      no platform states (iced_widget 0.14.2 `container.rs`, `dark`), as `bordered_box`.

- [x] [measure 0.8.3] (limits L175) Upstream receivers: One grace time keeps a tooltip visible and shows the
      next at once. What the platforms do between two tooltips was never read; the model has fields for both
      times, no preset was looked up. Crate: gpui, native-theme, docs; size S; checked: gpui-base 0.13.0
      tooltip.rs (`grace_period` 300 ms). Sources to read: Qt `QToolTip`, GTK, WinUI `ToolTipService`; AppKit
      by a recording (`tools/os-probe`). Beside backlog.md 2540; release in the sorting: 0.8.3+0.8.4.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 17):* K82,
      K98: the tooltip stays 300 ms after the pointer leaves, and within 2000 ms the next shows after 20 ms;
      `timings.tooltip_linger_ms` and `tooltip_reshow_delay_ms` in `presets/kde.rs` (7a066f977), read by the three
      connectors (gpui `mapping.rs`, `widgets/tooltip/host.rs`; egui `tooltip.rs`; iced `widgets/tooltip.rs`).
      gpui's row "gpui-component's tooltips and ours do not know of each other" stays as it is. The row is class D.
      What is left, the other desktops' times, stands in docs/todo.md as `[measure 0.8.4] (limits L175)`.

### Closed items from Limits: Comments of the presets

- [x] [measure 0.8.3] (limits L214) All builders, module text: A maximized or full-screen window is drawn as a
      normal one. A window frame of our own would keep round corners and an outline when maximized. Crate:
      native-theme, gpui; size M; checked: Sources to read: libadwaita `_window.scss` (maximized, tiled),
      KWin's Breeze decoration, WinUI. The model asks for the state (`WindowState`), no preset answers;
      release in the sorting: 0.8.3+0.8.4.
  *Closed 2026-12-23, fixed for KDE in part (the ruling on the class (d) items, reviews/design-d-items.md, item
      18):* K105, K106: a maximized window has no corners, line or shadow, a tiled one square corners with its line
      and shadow; `WindowState`, `frame_maximized` and `title_bar_maximized` (180baafd2) and `chrome.tiled`, a
      `TiledFrame` (613575e0f), in `presets/kde.rs`. No connector draws a top-level window's decoration. Left for
      KDE: K107's full-screen window has no title bar, which the model cannot say yet; the ruling gives core a field
      for it (item 18). The row is class D. What is left, the other desktops' frames, stands in docs/todo.md as
      `[measure 0.8.4] (limits L214)`.

- [x] [measure 0.8.3] (limits L218) All builders, module text: Reduced motion changes nothing. What each
      platform does with "reduce" was not read. Crate: native-theme, connectors; size S; checked: Sources to
      read: libadwaita, WinUI, Apple's guideline. Goes with the motion tokens, backlog.md 3815; release in the
      sorting: 0.8.3+0.8.4+0.8.5.
  *Closed 2026-12-23, fixed for KDE (the ruling on the class (d) items, reviews/design-d-items.md, item 19):* K109,
      K110, built as the KDE specification §2.5 says: the reader reads `AnimationDurationFactor` 0 as
      `MotionPreference::None` (test `only_a_zero_animation_factor_means_no_motion`), which sets every stated
      transition to 0, and each connector animates nothing for a user who asked for less motion. One difference §2.5
      decided knowingly: the busy bar's stripes stand still, where Breeze's go on (K56, K110); the ruling makes it a
      known error and gives core and the three connectors its fix (item 19). The row is class D. What is left, the
      other desktops' "reduce", stands in docs/todo.md as `[measure 0.8.4] (limits L218)`.
- [x] [measure 0.8.3] (limits, 2026-12-23: A radio button's line while its dot fades is the check box's)
      presets/kde/tests.rs, `an_indicator_s_whole_line_pixels_while_the_check_fades_are_breeze_s`: the
      test asserts the check box's pixels for the radio too, an equality of the model, whose radio has the
      check box's lines and passes. G2 read the radio otherwise: at scale 1, column x0+0 (fill coverage
      0.5), a 0.5, #c3c9cb light and #4a5155 dark where the check box reads #c1c7ca and #4c5257 (at scale
      2, column x0+1, light #bdc7cb where the check box reads #bcc6cb). What makes the ring's pixel differ
      was not read. Crate: native-theme; size S; checked: G2 (`run10-pre/out_g2_summary.txt`, `rb` rows);
      Run: probe H4's frame replay on a radio button's ring at the readings' columns, the coverage of each
      pass; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured (probe Q7, K509, K510; core round 29):* the radio's layers are the check
      box's; its ring covers G2's column 115 (fill) and 243 (pen) of 255 at scale 1, and at scale 2 0 and 243
      at x0, 243 and 255 at x0 + 1, where the check box's straight side has 128 and 255. The model's passes at
      those coverages, each landing in 8 bits through Qt's kernel, give G2's radio readings exactly: #c3c9cb /
      #4a5155 at scale 1, #c7c9ca / #4b4d50 and #bdc7cb / #4b555c at scale 2
      (`an_indicator_s_whole_line_pixels_while_the_check_fades_are_breeze_s`, `passes_pixel8_at`). The
      model was right; limits.md's row is class D.
- [x] [error 0.8.3] (limits, 2026-12-23: kde-breeze's submenu place is neither session's) kde-breeze
      states `menu.submenu_offset` [-4, -4] (`presets/kde.rs` `MENU_SUBMENU_OFFSET`): Wayland's overlap of 4
      with X11's vertical place. Probe Q3 measured a `QMenu` under Breeze at scale 1: under KWin Wayland
      [-4, 0] (an overlap of 4, the submenu's top level with the item, its first item 4 px lower), on X11
      [-5, -4] (an overlap of 5, its first item level with the item) (K481 to K483; K84, K85). The
      preset states one session's, the KDE reader the running session's (`$XDG_SESSION_TYPE`); the
      connectors take the value as stated (egui: `menu::SubMenu`, test
      `a_submenu_lies_where_each_session_places_kdes`). Crate: core; size S; checked: K481 to K483;
      release in the sorting: 0.8.3.
  *Closed 2026-12-23, built (core round 30):* the KDE reader reads `$XDG_SESSION_TYPE` through
      `detect::session_type`, the GNOME reader's, into `SystemOverrides::kde_x11_session` (`x11` true,
      `wayland` false; another type or none states nothing and is reported, source "session type";
      `reader/kde.rs` `lay_session`, test `the_session_type_tells_where_a_submenu_opens`). kde-breeze states
      X11's [-5, -4] on an X11 session (`MENU_SUBMENU_OFFSET_X11`) and KWin Wayland's [-4, 0] otherwise
      (`MENU_SUBMENU_OFFSET`, `submenu_offset`; test `a_submenu_opens_where_the_session_places_it`): Plasma
      6.8, the version the preset follows, starts no X11 session (docs/issues/0004_kde-hand-overrides-rationale.md
      §4.1), so Wayland's place is the one without a reader. limits.md's row is class D.

- [x] [measure 0.8.3] (limits, 2026-12-23: Qt's artificial bold above weight 700) reader/kde.rs,
      `with_named_face`: K480 and K518 to K520 read weight 700 over faces of 300, 400 and 500,
      weights 500 to 699 (no bold), and the italic field over an upright and an Italic face; the reader
      reports a weight above 700 over a lighter face, and oblique over an upright one, by the design
      ruling's rule, marked not measured. Whether Qt emboldens weight 800 or 900 over a lighter face, and
      slants an upright face for oblique, was not read. Crate: native-theme; size S; checked: K480
      (`kde-measure/batch/q2-rows.md`), K518 to K520 (`kde-measure/batch/q7-rows.md`), the test
      `an_unmeasured_artificial_bold_or_slant_is_marked`; Run: K480's probe at weights 800 and 900 and
      with the oblique field; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured (probe Q9, K533 to K535; core round 30):* weight 800 and 900 over Regular
      draw the same pixels as 700, one fixed emboldening step, and over the Bold face the Bold face plain; 700
      over a SemiBold (600) face is emboldened by the same step; oblique over an upright face is italic's
      slant, the same pixels, and over the Italic face the Italic face plain. The reader reports the bold
      wherever 700 or more is asked of a face below 700, unmarked over faces of 300 to 600, and oblique as
      italic (`with_named_face`, `EMBOLDENED_FACES_READ`; test `an_unmeasured_artificial_bold_or_slant_is_marked`).
      What is left, a face of 601 to 699 or below 300, stands in docs/todo.md as its own entry. limits.md's
      row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: breezerc's `AnimationSteps` on a push button's leaving fade and
      at 0 or below) reader/kde.rs, `animation_steps`; presets/kde.rs, `breeze_steps`: K516 measured the
      key at 5, 10 and 20 on a check box's and a field's fades, and the preset lays it on every digitized
      fade (K49). A push button's leaving fade, which the model steps too, was not measured with the key; a
      value of 0 or below is reported and not read, the model keeping 10 steps, and what Breeze shows then
      was not read. Crate: native-theme; size S; checked: K516, the tests
      `breezerc_s_animation_steps_are_read` and `breeze_s_digitized_animations_take_breezerc_s_steps`; Run:
      K516's probe on a push button's leaving fade at 5 and 20, and on a check box's fade at
      `AnimationSteps` 0 and -5; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured (probe Q9, K524 to K527; core round 30):* a push button's leaving hover and
      focus line are digitized as the check box's, the falling value rounded down to a step (its last change
      at about 97 of 100 ms), as `Timing::Steps` lays it on a falling progress (its doc says so now); 0, -3
      and -5 are not digitized, a linear fade, which the reader reads as 0 (below 0 reported) and the preset
      lays as `Timing::Linear` (`animation_steps`, `breeze_steps`); `abc` is no key; 1 one jump. A slider
      handle's hover is a digitized fade and a combo box's hover has none, as the model states. What is left,
      the digitized fades no probe read, stands in docs/todo.md as its own entry. limits.md's row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: An odd `AnimationDurationFactor`'s reach beyond Breeze's tab
      fade) reader/kde.rs, `breeze_style`, `animation_duration_factor`: K511 measured a factor written
      empty or `abc` as no key and -1, -0.5 and 0.0 as 0, on a tab's hover fade with no breezerc. The reader
      reads `AnimationsDuration` beside a factor written empty or not a number, which was not run, and reads
      a negative factor as 0, `MotionPreference::None`, which collapses Kirigami's animations too, not
      measured for a negative factor. Crate: native-theme; size S; checked: K511, the tests
      `breezerc_s_animations_and_busy_bar_are_read`, `a_negative_animation_factor_is_read_as_zero`; Run:
      K511's probe with `AnimationsDuration=400` beside `AnimationDurationFactor=` and `=abc`, and K512's
      Kirigami transition at the factor -1; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured (probe Q9, K528, K529; core round 30):* a factor of -1 or -0.5 stops
      Kirigami's durations, a transition timed by them and the qqc2 switch and check box as 0 does, so the
      reader's `MotionPreference::None` for it matches Qt Quick too; `AnimationsDuration=400` beside a factor
      written empty or `abc` gives the 400 ms fade, as the reader reads it. Nothing to change; limits.md's row
      is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: Which breezerc wins where the user's and a system folder both
      hold a key) kde/mod.rs, `read_breezerc`: K513 read a breezerc in `XDG_CONFIG_DIRS` alone; the reader
      cascades breezerc as KConfig cascades kwinrc, the user's file over the system's, and
      `kdedefaults/breezerc` beneath it, neither of which was read. Crate: native-theme; size S; checked:
      K489, K513; Run: K513's probe with `AnimationsDuration=400` in the system folder and 50 in the
      user's, and with the key in `kdedefaults/breezerc` alone; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured and built (probe Q9, K530; core round 30):* the user's folder wins over a
      system folder for breezerc and for kdeglobals' factor, a key in a system folder alone is read, and a
      `kdedefaults/` folder no path in `XDG_CONFIG_DIRS` names is not read. The reader added `kdedefaults`
      beside the user's file where `XDG_CONFIG_DIRS` did not name it; it now reads it only where it is named,
      as Plasma's session names it (`kde/mod.rs` `kconfig_files_pure`; tests
      `the_user_s_file_wins_and_an_unnamed_kdedefaults_is_not_read`, `kdeglobals_files_default_to_etc_xdg`).
      limits.md's row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: Qt Quick's busy bar under breezerc) presets/kde.rs, the busy
      bar's period: the model has one busy bar, whose period follows breezerc's
      `ProgressBarBusyStepDuration` and `ProgressBarAnimated`; Q5 and Q7 read Qt Widgets' busy bar alone,
      and whether Qt Quick's (qqc2-desktop-style) reads the two keys was not read (K512 read Qt Quick's
      check box, button, delegate and switch). Crate: native-theme; size S; checked: K490, K492,
      K512; Run: K512's set-up with a `ProgressBar` with `indeterminate: true` at
      `ProgressBarBusyStepDuration=400` and `ProgressBarAnimated=false`; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured (probe Q9, K531; core round 30):* Qt Quick's busy bar draws Qt Widgets'
      stripes and reads breezerc's `ProgressBarBusyStepDuration` and `ProgressBarAnimated` (false: nothing
      drawn moving), and neither `AnimationsEnabled=false` nor the factor changes it, as the model's one busy
      bar has it. Nothing to change; limits.md's row is class D.

- [x] [measure 0.8.3] (limits, 2026-12-23: breezerc's `AnimationSteps` on the digitized fades no probe read)
      presets/kde.rs, `breeze_steps`: K516 and K524 to K527 read the key on a check box's, a field's
      and a slider handle's fades and a push button's leaving hover and focus line; the preset lays it on
      every digitized fade (K49), also a scroll bar's handle, a list's header, a tool button and a spin box's
      arrows, which no probe read with the key. Crate: native-theme; size S; checked: K516, K524 to
      K527, the test `breeze_s_digitized_animations_take_breezerc_s_steps`; Run: K524's probe on a scroll
      bar's handle, a header section, a tool button and a spin box's arrow at `AnimationSteps=5`; release in
      the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (105b76a24):* probe Q29 read it (kde-more.md K722): a scroll bar's handle, a header
      section, a tool button's leaving fade and a spin box's arrow fade in multiples of 1 / breezerc's
      `AnimationSteps` (five levels at 5, about tenths at 10 and with the key absent), as the preset lays it; a tool button's entering hover is no fade at all, as the preset
      has it (K193). The test `breeze_s_digitized_animations_take_breezerc_s_steps` reads those parts at 1, 5, 10, 20
      and 0 steps (`probe_q29_timings`). The row is class D.

- [x] [measure 0.8.3] (limits, 2026-12-23: Qt's artificial bold over a face of 601 to 699, of 701 to 899 or
      below 300) reader/kde.rs, `with_named_face`: K480, K518, K519 and K533 to K535 read the bold over
      faces of 300, 400, 500 and 600 and the Bold face plain at 800 and 900; no installed face lies between
      601 and 699, and none below 300 or of 701 to 899 was run. The reader reports the bold over such a face
      by the same rule, marked not measured, and a weight asked above a face of 701 to 899 as perhaps
      emboldened, marked not measured. Crate: native-theme; size S; checked: K533 to K535, the test
      `an_unmeasured_artificial_bold_or_slant_is_marked`; Run: K535's probe with a face of 601 to 699 (a
      variable font's named instance, or one installed for it), a Thin or ExtraLight face, and an ExtraBold
      face at 900; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed in part (105b76a24):* probe Q29 read it (kde-more.md K723): over a Thin (100) face at 700
      and 900 and an ExtraLight (200) face at 700 Qt draws the artificial bold, as the reader's rule gives, so
      `EMBOLDENED_FACES_READ` is 100 to 600 and those faces are reported unmarked; an ExtraBold face is drawn plain
      at 800 and 900, so the "perhaps emboldened" report over a face heavier than Bold is gone. The test
      `an_unmeasured_artificial_bold_or_slant_is_marked`. Left: a face of 601 to 699, which no run could give (none
      installed), stands in docs/todo.md as `[unknown] (limits, 2026-12-24: Qt's artificial bold over a face of
      601 to 699)`. The row is class D.

- [x] [measure 0.8.3] (limits, 2026-12-23: The double-click distance at its corner and the drag distance at
      scale 2) motion.rs, `UiTimings::double_click_distance_px`, `drag_threshold_px`: K541 read a double
      click at (4, 4), (3, 4), (0, 5) and (5, 0) and none at (0, 6) and (6, 0); (5, 5), (5, 6) and (6, 1)
      were not run, so a limit per axis is the fit, not proved at the corner. K565 and K566 read the drag's
      start off the horizontal at scale 1 (the Manhattan length from the press point, strictly greater), so
      logical or device pixels at scale 2 was not read; K542 read scale 2 for horizontal moves only. Crate:
      native-theme; size S; checked: K541, K542, K544, K565, K566, the docs of both fields; Run: K541's case
      `dist diag` at (5, 5), (5, 6), (6, 1) and (1, 6); K565's `q14_drag.py list` at `QT_SCALE_FACTOR=2`
      with moves (6, 6), (5, 5) and (11, 0) at the default 10; K542's at scale 2 vertically; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (105b76a24):* probe Q29 read it (kde-more.md K724): the double click's limit holds
      per axis at the corner ((5, 5) a double click, (5, 6) and (6, 1) none), and at scale 2 the drag and the
      distance count logical pixels. `UiTimings::double_click_distance_px`'s and `drag_threshold_px`'s docs state
      both as measured. The row is class D.

- [x] [measure 0.8.3] (limits, 2026-12-23: `QT_DBL_CLICK_DIST` below 0 or above 12 is stated as read, its
      effect on input unmeasured) reader/kde.rs, `qt_double_click_distance`: K545 and K561 read Qt's
      distance as -3 for "-3", 1000 for "1000" and the ends of an `i32` as written, and the reader states
      them so; real presses were tried at 0, 1, 2, 5 and 12 alone (K541, K543, K546), so what a negative
      distance or one of 1000 does to a double click was not run; which side reads the variable (Qt or
      Plasma's platform theme) was not settled (K561). Crate: native-theme; size S; checked: K545, K546,
      K561, the test `qt_s_double_click_distance_variable_is_read`; Run: K546's case `dist m5` at
      `QT_DBL_CLICK_DIST` -3 and 1000 with moves 0, 1, 5, 6 and 999; K545's read-back with
      `QT_QPA_PLATFORMTHEME` unset; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (105b76a24):* probe Q29 read it (kde-more.md K725): a negative `QT_DBL_CLICK_DIST`
      acts as 0 (a second press must not move), 1000 lets a move of 999 double-click, and Qt reads the variable
      itself (with no platform theme it reads -3, 1000 and 7 as written), so the reader states a negative value 0 (`qt_double_click_distance`,
      `SystemOverrides::double_click_distance_px`); the test `qt_s_double_click_distance_variable_is_read`. The row
      is class D.

- [x] [measure 0.8.3] (limits, 2026-12-23: An empty `[Icons] Theme` gives the scheme's own icon theme)
      kde/mod.rs, `icon_theme`: K548: an empty `[Icons] Theme` hides a name below it and Qt reports
      `hicolor` (its fallback `breeze`); the reader states no theme and `kde-breeze` lays `breeze` or
      `breeze-dark`; which glyphs Qt draws then was not shown. Crate: native-theme; size S; checked: K548,
      the tests `an_empty_icon_theme_hides_the_files_below` and
      `kde_takes_an_empty_theme_as_a_value_that_hides_the_files_below`; Run: K548's case `icons` with the
      user's `Theme=` empty in the dark scheme, comparing the drawn pixmaps of icons breeze and breeze-dark
      draw apart; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (105b76a24):* probe Q29 refuted it (kde-more.md K726): with an empty `Theme=` in the
      dark scheme Qt draws breeze's own glyphs, dark on the dark window, not breeze-dark's, and the colour icons
      differ too. The KDE reader states the empty value (`SystemOverrides::kde_icon_theme_empty`), kde-breeze then
      lays `breeze` with `IconThemeSpec::follows_scheme` `Some(false)`, and `IconColors::from_theme` gives no class a
      colour, so a connector draws the files' own colours; the tests
      `an_empty_icon_theme_draws_breeze_s_icons_in_their_own_colours`, `an_empty_kde_icon_theme_keeps_the_files_colours`
      and `scalars_as_the_0_7_2_reader_parses_them`. Not measured: the light scheme under an empty `Theme=` (the same
      rule is laid). The row is class D.

### Closed items from Limits: Comments of the readers, watchers and icon code

- [x] [measure 0.8.3] (limits L232) freedesktop.rs: An icon a theme has only as XPM is not found. Whether a
      theme in use has such icons was not counted. Crate: native-theme; size S; checked: Run: count them in
      the icon themes installed here (Breeze, Adwaita, Papirus and others); outside this task's reading
      permission; release in the sorting: 0.8.3.
  *Closed 2026-12-23, nothing wrong for Breeze (the ruling on the class (d) items, reviews/design-d-items.md, item
      20):* K137: breeze-icons 6.33.0 has no XPM file. The KDE specification §3.3 closed it: an icon theme that has
      some gets them reported as not found, as today, and native-theme's README says so. The row is class F. What is
      left, the count over the other installed icon themes, decides whether the loader learns XPM for the other
      desktops' themes, 0.8.4's: it stands in docs/todo.md as `[measure 0.8.4] (limits L232)`.

### Closed items from Limits: connectors/native-theme-gpui/README.md (rows of limits.md without an id)

- [x] [measure 0.8.3] (limits, design run 15: The current cell keeps its row index) gpui's tables, the current
      cell after a sort: The current cell keeps its row index, so after a sort it stands on another item. Not
      measured: whether Qt's current index follows its item through a sort. Crate: gpui; size S; checked:
      `table_mirror.rs`: `TableMirror` keeps the current cell as a row and a column; release in the sorting:
      0.8.3. Measured since: kde-more.md K289 (51a324c7c), Qt's current index and its selection follow the
      item through a sort; WRONG in gpui, decided, not built yet (K289's verdict: gpui's limits row then
      closes, class D).
  *Closed 2026-12-23, fixed (a04a93673):* the application tells the mirror of a sort or a move
      (`TableMirror::rows_reordered`, `CurrentItem::reordered`), which moves the current cell and the selected
      row or cell with their item and scrolls nothing; the showcase's sort tells it (`SampleTableDelegate::
      step_sort`); tests `a_reorder_moves_the_current_item_with_its_item`,
      `a_reorder_moves_the_current_cell_and_its_selection`, `a_sort_keeps_the_current_cell_on_its_row`.

- [x] [measure 0.8.3] (limits, design run 15: Whether a press on them takes the focus as on KDatePicker's
      arrow buttons is not known) gpui's date field, the month's and the year's arrows: Whether a press on
      them takes the focus as on KDatePicker's arrow buttons is not known. K268 and K272 measured the arrows'
      look; whether KDatePicker's auto-raised tool buttons take the focus on a press was not read. Crate:
      gpui; size S; checked: `date_field.rs` `turn`; release in the sorting: 0.8.3. Measured since:
      kde-more.md K330 (51a324c7c), the press gives no widget the focus, which confirms gpui's code; the row's
      "not known" closes by the design triage (§3.2 item 12), decided, not built yet.
  *Closed 2026-12-23, fixed (e67009e1c):* K330 measured it: a press on the
      picker's arrows, month and year gives no widget the focus, the release gives it to the day table. The
      press on the top row gave the calendar's focus trap the focus; `navigation` now leaves it where it was,
      and the release focuses the grid as before. Test:
      `an_arrows_press_keeps_the_focus_and_its_release_gives_it_to_the_grid` (seen failing).

- [x] [measure 0.8.3] (limits, 2026-12-23: What the bar draws on the tab line's row below 0.5) gpui's
      `widgets::TabBar`: K252 below 0.5 draws the line in Highlight at the share s over the pixel already
      there, as the connector does; what the bar has drawn on that row, which decides the colour read, was
      not taken. Crate: gpui; size S; checked: the ruling on scales below 1, its second amendment, item 4.
      Run: probe G1; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured:* probe G1 (K440, K441) took the bar's last row: below 1 it is
      the band of the current tab's antialiased outline, whose bottom lies below the bar; the focus line
      over it is U + s (Highlight − U), as the connector draws it, and none at 0.2, 13.5 pt. What gpui
      lacks is limits.md's class E row "Below 1 no band of the current tab's outline lies on the bar's last
      device row" and its `[error 0.8.3]` entry.

- [x] [measure 0.8.3] (limits, 2026-12-23: Six of K269's 48 title rows at 0.8 lie a device row lower) gpui's
      `widgets::Dialog`: K269 (4)'s title, its first ink row r(s (Y + 5)), lies a row lower in six readings
      at 0.8, by the glyphs' placement. Crate: gpui; size S; checked: the ruling on scales below 1, its second
      amendment, item 6. Run: probe G3; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured:* probe G3 (K443): KDE places the ink continuously, at s × its
      logical place; gpui places each glyph on a whole device row (limits.md's class U row "The title's ink
      lies on whole device rows", its `[toolkit]` entry, the test
      `below_one_gpui_places_a_glyph_on_a_whole_device_row`).

- [x] [measure 0.8.3] (limits, design run 15: A page from a view scrolled part of a row) gpui's tables and
      lists, pages and hovers beyond K217, K275 (1) and K296: A page from a view scrolled part of a row is the
      rows the view fits whole; a selected row of a `TablePlace` table hovers by the cell, as an unselected
      one; in a disabled view a row under the pointer is filled and outlined whole. KDE's default views scroll
      by whole items, so a view scrolled part of a row does not arise there (K296); K354 measured removals in
      a per-pixel view, not pages; K217 and K275 (1) measured the hover of unselected cells in an enabled
      view. The row's other cases are measured since (K285, K287, K290, K291, K354) and follow the crate's
      rules. Crate: gpui; size S; checked: `widgets/current_item.rs` `CurrentItem` docs; `table_mirror.rs`
      `TableMirror::key`; `table_parts.rs` `TableParts::row`; release in the sorting: 0.8.3.
  *Closed 2026-12-23, measured:* the hovers by probe Q2 (K478, K479): the hovered cell alone, on a
      selected row too, opaque #44bfff under kde-breeze in light and dark, and in a disabled view the same
      shapes at `DISABLED`, a selected cell #fafcfe light, #222528 dark; the connector now draws both so
      (`TableParts::row`, `TableCell`; tests `the_hovered_cell_of_a_selected_row_is_lit_alone`,
      `a_disabled_table_is_drawn_in_the_disabled_colours`). The pages by probe Q1 (K472), which differ in
      a list: limits.md's class E row "A list's page is the rows the view fits whole" and its
      `[error 0.8.3]` entry.

### Closed items from Showcase exceptions: the parity groups

- [x] [error 0.8.3] (exceptions 174) `hover@chrome.menu_bar.help.text` and 2 more: gpui draws text with
      colour-fringe (LCD) antialiasing whatever the desktop asks for: nobody reads the user's setting, and
      `App::set_text_rendering_mode` would let the connector obey it. iced and egui cannot draw LCD text at
      all (U for them). Size M; checked: gpui-pre 0.3.16 app.rs:2106; no `text_rendering` read in the
      connectors; todo.md *Font rendering preferences*; release in the sorting: 0.8.3+0.8.4.
  *Closed 2026-12-24, fixed:* bcd2ac0b0: `apply` sets `App::set_text_rendering_mode` from `typography.rendering`
      (lib.rs, `install_text_rendering`); tests `text_rendering_maps_each_answer` and
      `apply_installs_the_themes_text_rendering` (`src/mapping/observer_tests.rs`). The exception still stands
      in docs/showcase-exceptions.toml.
- [x] [error 0.8.3] (exceptions 843) `basic.segmented.control.w` and 13 more: kde-breeze states no padding of
      a segment and material-3 none above and below, so the control is of three widths. KDE's control becomes
      kirigami-addons' `SegmentedButton` whole, with its padding of 6. Size M; checked: reason; kde.md U84;
      the rationale's C12; release in the sorting: 0.8.3+0.8.5.
  *Closed 2026-12-24, fixed for KDE (180baafd2):* kde-breeze's segment is padded 5 inside its 1 px line,
      `mediumSpacing` 6 from the outer edge (`SEGMENT_PADDING`; kde-more.md K27), the control kirigami-addons'
      `SegmentedButton` whole (S §3.1; kde.md U84 settled by the rationale's C12, kde-more.md O2) (tests
      `the_room_the_exceptions_call_unstated_is_kde_s` and the kde-breeze snapshots). The group's keys go, or get the
      reason a capture shows, at the next capture of the showcases. What is left, material-3's padding above and
      below, stands in docs/todo.md as `[error 0.8.5] (exceptions 843)`.
- [x] [error 0.8.3] (exceptions 189) `material-3:chrome.menu.theme.y` and 1 more: the room round a menu
      separator is unstated in all seven presets, and material-3's row padding above and below. Covered for
      adwaita only (gnome.md 3.4: separator margin 6, panel padding 6). Size M; checked: snapshots:
      `separator.margin` and `inset` null everywhere; release in the sorting: 0.8.3+0.8.4+0.8.5.
  *Closed 2026-12-24, fixed for KDE (180baafd2):* kde-breeze states the room round a menu separator: its line
      4 inside the items' width at each end, 2 above and 2 below it, 5 in all with the 1 px line
      (`MENU_SEPARATOR_MARGIN`, `MENU_SEPARATOR_LINE_HEIGHT`; kde-more.md K86, K87), the panel padded 3 inside its
      line (kde.md U62, kde-more.md K88) and a row 4 above and 5 below (K181) (tests
      `the_room_the_exceptions_call_unstated_is_kde_s`, `the_settled_values_are_kde_s`,
      `a_menu_item_is_qt_s_height_and_its_odd_pixel_is_below`). The group's reason, "no preset states the room round a
      menu separator", is no longer true for kde-breeze: its key `kde-breeze:chrome.menu.theme.light.h` and the
      groups that say "as 189" go, or get the reason a capture shows, at the next capture of the showcases. What is
      left stands in docs/todo.md as `[error 0.8.4] (exceptions 189)` and `[error 0.8.5] (exceptions 189)`.
- [x] [error 0.8.3] (exceptions 951) `kde-breeze:basic.expander.details.arrow.x` and 8 more: as 937; for
      kde-breeze the header's padding is kde.md D24. Size S; checked: as 937; release in the sorting:
      0.8.3+0.8.5.
  *Closed 2026-12-24, fixed for KDE (180baafd2, 5e4bd742d):* kde-breeze's expander header is padded 2 above and
      below, at least 20 (kde.md D24, U86), and the preset states the arrow before the title, 9 from it, the content
      20 in and no frame (U87 to U90; stated since 4977bd3be, cited since 180baafd2) (tests
      `an_expander_header_is_22_high_at_the_default_font`, `the_room_the_exceptions_call_unstated_is_kde_s`). The
      group's reason names material-3 alone, so its kde-breeze keys go, or get the reason a capture shows, at the
      next capture of the showcases. What is left, the material-3 keys, stands in docs/todo.md as
      `[error 0.8.5] (exceptions 951)`.
  *Reopened 2026-12-24 (review of core round 48, MUST 1):* the group's reason names kde-breeze too, and its four
      kde-breeze keys are horizontal places that D24's vertical padding does not settle; the header's side padding
      is unstated. The KDE part stands again in docs/todo.md as `[error 0.8.3] (exceptions 951)`.
- [x] [error 0.8.3] (exceptions 530) `rest@kde-breeze/light:basic.table.row_2.text` and 1 more (`menu@`): the
      group's reason in `docs/showcase-exceptions.toml`, "kde-breeze states no outline of a selected row", is no
      longer true: kde-breeze outlines a selected row in its fill's own colour since 180baafd2 (kde.md D38; backlog
      755, closed). The egui lane's: remove the group, or give it the reason a capture of the showcases shows.
  *Closed 2026-12-24, fixed (egui round AF):* 5513a72ef removes the group from
      `docs/showcase-exceptions.toml`: kde-breeze outlines a selected row in its fill's own colour (kde.md D38),
      opaque, so every showcase's sample on the row's outer pixels is the fill. `check_showcase_parity.py
      --check-list` valid (78 groups); the comparison of the three showcases' dumps runs with the next capture.
- [x] [error 0.8.3] (exceptions 148) `kde-breeze:chrome.menu_bar.file.w` and 4 more: the group's reason speaks of
      material-3 alone, so it explains nothing for its five kde-breeze keys (`file.w`, `view.x`, `view.w`, `theme.x`,
      `help.w`). kde-breeze states a menu-bar title's padding, 6 above and below and 10 at the sides (kde.md U63;
      platform-facts.md §2.6; test `the_room_the_exceptions_call_unstated_is_kde_s`), so the preset is not silent
      there. It stated that padding already in 7b427a938, before the keys were recorded, so the padding does not
      explain them and they are unlikely to go by it: the reason a capture of the showcases shows decides them (the
      owner of the `[parity]` part). Size M; checked: reason and keys compared; snapshots; release in the sorting:
      0.8.3?+0.8.5.
  *Closed 2026-12-25, reason corrected:* the group's five kde-breeze keys stand in a group of their own in
      `docs/showcase-exceptions.toml`, whose reason states what kde-breeze states and the three showcases take: a
      title's padding, 6 above and below and 10 at the sides (platform-facts.md §2.6, kde.md U63), the bar's padding 0
      and the titles' gap 0 (kde-more.md K809), read by gpui's `widgets::MenuBar`, iced's `widgets::menu::bar` and the
      egui showcase's menu bar; what the widths and places still differ by was not measured since, and a capture gives
      the reason or ends the keys. material-3's keys keep their own reason (the `[error 0.8.5] (exceptions 148)`
      entry).
- [x] [error 0.8.3] (exceptions 569) `adwaita:basic.column_4.h` and 2 more: no defect of its own: goes when
      560, the list rows (material.md C9) and the expander (937) agree; its reason speaks of material-3 only,
      while two of the three keys are adwaita's and kde-breeze's. Size S; checked: keys read; release in the
      sorting: 0.8.3+0.8.4+0.8.5.
  *Closed 2026-12-25, reason corrected:* the group's reason in `docs/showcase-exceptions.toml` names each preset: the
      column's height is a sum of the groups above it, for the reasons their own groups give, and its theme-silence
      part is material-3's alone (its list and segment paddings above and below, its expander's padding, its switch
      label gap), with the check mark's size, which kde-breeze states (`checkbox.checkmark` 16, kde-more.md K36, K37)
      and adwaita and material-3 do not (their builders' `checkmark` states a colour and a stroke width). What the
      keys still differ by follows 560, the list rows and the expander, at the close-out capture.
- [x] [error 0.8.3] (exceptions 644) `kde-breeze:basic.buttons.disabled.label.x` and 1 more: the reason gives
      no cause and names adwaita and material-3, while one of the two keys is kde-breeze's. Size S; checked:
      keys read; release in the sorting: 0.8.3?+0.8.5.
      *Core round 59 (2026-12-24):* the group split: material-3's key keeps its own reason; kde-breeze's names the button's stated padding
      (kde.md D29, U34) and K223's disabled colours, and that the cause was not looked at. A capture gives the
      reason or ends the key.
  *Closed 2026-12-25, reason corrected:* done in core round 59: the group split, and kde-breeze's key's reason names
      the button's stated padding (kde.md D29, U34) and K223's disabled colours, and that the cause was not looked at;
      nothing in the code gives it, so a capture gives the reason or ends the key.
- [x] [error 0.8.3] (exceptions 670) `kde-breeze:basic.checkboxes.checked.mark.x` and 15 more: no preset
      states a check mark's size, and each toolkit draws its own (iced draws egui's tick); platform-facts §2.5
      says the mark fills the box on three platforms. The values are to be collected; no fact row names them.
      Size M; checked: snapshots checkbox.checkmark: colour and stroke only; platform-facts.md §2.5; release
      in the sorting: 0.8.3+0.8.5.
      *iced, 2026-12-24 (stale audit; each test named run green):* iced's part for KDE is built:
      `widgets::Checkbox` draws kde-breeze's mark at its stated size 16 (K36, K37; test
      `mark_svg_holds_the_points`), so "iced draws egui's tick" no longer holds. Left: egui's tick and
      material-3's part (0.8.5); the group stands until a parity run of the three showcases' dumps.
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* "no preset states a check mark's size" no
      longer holds for KDE: kde-breeze states `checkbox.checkmark` 16 (K36, K37), and egui-widgets draws it
      (c152cdb22, test `the_check_mark_has_k36s_points_at_16_px`). Left: the group's other toolkits and
      presets.
  *Closed 2026-12-25, reason corrected:* the group's eight kde-breeze keys stand in a group of their own in
      `docs/showcase-exceptions.toml`, whose reason states what is now true: kde-breeze states the check mark's size,
      16, and its points (`checkbox.checkmark`, kde-more.md K36, K37), which the three showcases draw (gpui
      `widgets/checkbox.rs`, iced `widgets::Checkbox`, test `mark_svg_holds_the_points`; egui-widgets, test
      `the_check_mark_has_k36s_points_at_16_px`); what the mark's box still differs by was not measured since, and a
      capture gives the reason or ends the keys. material-3's keys keep their reason, which no longer says iced draws
      egui's tick under kde-breeze; material-3's part is 0.8.5's.
- [x] [error 0.8.3] (exceptions 711) `kde-breeze:basic.switches.off.w`: the reason is untrue: it says the
      model has no switch label gap; it has `switch.label_gap`, kde-breeze states 4, and all three showcases
      draw it. What is left is rounding (as 723), or a difference nobody looked at. Size S; checked: snapshots
      switch.label_gap; gpui switch.rs, iced `switch_row`, egui-widgets switch.rs; release in the sorting:
      0.8.3?.
      *Core round 59 (2026-12-24):* the reason corrected: kde-breeze states `switch.label_gap` 4 and the three showcases lay the label
      that far from the track; what the width still differs by is named not measured. The key goes, or gets
      its cause, at the next capture.
  *Closed 2026-12-25, reason corrected:* done in core round 59: the reason states that kde-breeze states
      `switch.label_gap` 4 and the three showcases lay the label that far from the track (gpui's showcase,
      egui-widgets' Switch, iced's switch row); kde-breeze's switch does not stretch (`switch.label_gap_stretches`
      false, kde.rs), so its width is the track, the gap and the label, and what it still differs by was not measured;
      a capture gives the reason or ends the key.
- [x] [error 0.8.3] (exceptions 717) `kde-breeze:basic.switches.on.w`: as 711. Size S; checked: as 711;
      release in the sorting: 0.8.3?.
      *Core round 59 (2026-12-24):* the reason corrected: kde-breeze states `switch.label_gap` 4 and the three showcases lay the label
      that far from the track; what the width still differs by is named not measured. The key goes, or gets
      its cause, at the next capture.
  *Closed 2026-12-25, reason corrected:* done in core round 59: the reason states that kde-breeze states
      `switch.label_gap` 4 and the three showcases lay the label that far from the track (gpui's showcase,
      egui-widgets' Switch, iced's switch row); kde-breeze's switch does not stretch (`switch.label_gap_stretches`
      false, kde.rs), so its width is the track, the gap and the label, and what it still differs by was not measured;
      a capture gives the reason or ends the key.
- [x] [error 0.8.3] (exceptions 738) `kde-breeze:basic.switches.disabled.w`: as 711. Size S; checked: as 711;
      release in the sorting: 0.8.3?.
      *Core round 59 (2026-12-24):* the reason corrected: kde-breeze states `switch.label_gap` 4 and the three showcases lay the label
      that far from the track; what the width still differs by is named not measured. The key goes, or gets
      its cause, at the next capture.
  *Closed 2026-12-25, reason corrected:* done in core round 59: the reason states that kde-breeze states
      `switch.label_gap` 4 and the three showcases lay the label that far from the track (gpui's showcase,
      egui-widgets' Switch, iced's switch row); kde-breeze's switch does not stretch (`switch.label_gap_stretches`
      false, kde.rs), so its width is the track, the gap and the label, and what it still differs by was not measured;
      a capture gives the reason or ends the key.
- [x] [error 0.8.3] (exceptions 843) `kde-breeze:basic.segmented.day.w` and 5 more, and the kde-breeze part of the
      unscoped `basic.segmented.control.w` and `basic.segmented.month.w`: the group's reason in
      `docs/showcase-exceptions.toml`, "kde-breeze states no segmented_control.border.padding_*", is no longer true:
      kde-breeze states a segment's padding, 5 on every side inside its line (`SEGMENT_PADDING`, kde-more.md K27;
      since 180baafd2, the KDE part of the value closed in docs/archive/todo_closed.md). The owner of the
      `[parity]` part: remove the kde-breeze keys, or give them the reason a capture of the showcases shows. Size S;
      checked: the group's reason and keys, test `the_room_the_exceptions_call_unstated_is_kde_s`; release in the
      sorting: 0.8.3.
  *Closed 2026-12-25, reason corrected:* the kde-breeze keys (`day.w`, `divider_1.x`, `week.x`, `week.w`,
      `divider_2.x`, `month.x`) stand in a group of their own in `docs/showcase-exceptions.toml`, whose reason states
      that kde-breeze states a segment's padding, 5 on every side inside its line (`SEGMENT_PADDING`, kde-more.md
      K27), which the three showcases' segmented controls take (gpui `widgets::SegmentedControl`, iced
      `widgets::segmented`, egui-widgets `SegmentedControl`); what they still differ by was not measured since, and a
      capture gives the reason or ends the keys. The unscoped `basic.segmented.control.w` and
      `basic.segmented.month.w` stay in material-3's group, as the `[error 0.8.5] (exceptions 843)` entry has them;
      their kde-breeze part goes with the capture.
- [x] [error 0.8.3] (exceptions 972) `kde-breeze:basic.expander.more.title.y`: the reason speaks of
      material-3, the key is kde-breeze's; kde.md D24 changes the header there. Size S; checked: keys read;
      release in the sorting: 0.8.3.
      *Core round 59 (2026-12-24):* the material-3 reason replaced by what kde-breeze states (kde.md U90, U88, U89, D24) and the three
      showcases draw; the sub-pixel phase kept as the group's other reason until a capture shows the cause.
  *Closed 2026-12-25, reason corrected:* done in core round 59: the material-3 reason replaced by what kde-breeze
      states (kde.md U90, U88, U89, D24) and the three showcases draw, the sub-pixel phase kept as the group's other
      reason; a capture gives the cause or ends the key.

### Closed items from Limits: connectors/native-theme-egui-widgets/README.md
- [x] [error 0.8.3] (limits, 2026-12-23: A table's hovered cell's half pen at scale 1 is the thin drawer's
      laying of the half, lighter than KDE's) core `presets::kde`, `TABLE_CELL_HOVER_LINE_WIDTH`;
      egui-widgets `table::Rows::row`: Breeze draws the hovered cell's 1 px pen centred on the cell's edge,
      clipped to the cell (K217: #8fd0f2 at scale 1); kde-breeze states the half, 0.5 at the inset 0.25, and
      the plugin's thin drawer lays that half as a 0.5 pen, #9bd5f3. The core states the cell's line as Qt
      draws it (the whole pen on the edge, the cell's clip), the connectors hand the plugin that clip.
      Crate: core, egui-widgets; size S; checked: K217; review AD M3; round AE; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 49, egui round AF):* core 8a13e7804 states the cell's line as Qt draws
      it, Breeze's pen of 1 at the inset 0 and `PartStyle::clip` `DevicePixelBox` (`TABLE_CELL_PEN_WIDTH`, K449;
      core test `a_table_cell_laid_under_its_clip_shows_the_measured_edge_pixels`); egui 0fed1199c cuts each
      piece of a body row to its part's box on whole device pixels where the part states it
      (`indicator::clip_box`, `table::Look::row_shapes`). Tests `see_through_lines_show_the_measured_edge_pixels`
      (#8fd0f2 at 1, #58b9ec at 2, #9bd5f3 at 0.75, #a9dbf5 at 0.5, the pixel outside the edge the ground) and
      `a_hovered_cells_highlight_is_cut_to_its_box_on_device_pixels`.
- [x] [error 0.8.3] (limits, 2026-12-24: The egui dialog's panel is centred by Kirigami's rule under every
      theme) native-theme-egui-widgets src/dialog.rs, `Dialog`, `half_up`: (1) the panel stands at half the
      spare room rounded up under every theme, not where `layout.overlay_dialog_placement` is
      `RoundedHalfUp`, which kde-breeze alone states (core round 44); (2) the room is `ctx.content_rect()`'s
      size in points, where Kirigami's overlay is the window's size as the window holds it,
      `r(r(s × L) / s)` (K412, K408): a window 302 device pixels wide at 0.75 (one asked 403) is a room of
      402.67, where a panel 192 wide stands at 105 and Kirigami's overlay of 403 puts it at 106 (computed,
      not drawn); with a whole room the two agree; (3) the fill's first device pixel against
      `ceil(s × (x + 1))` (K412) is not checked. Crate: egui; size S; checked: the code read at 14ac4d341,
      the arithmetic computed; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AF, item 2):* 66283323c places the panel by the rule only where
      `layout.overlay_dialog_placement` is `RoundedHalfUp`, egui's own centring elsewhere; in the window's
      logical size as the window holds it, `r(r(s × L) / s)`; and draws it at Kirigami's place at a fractional
      scale, its fill from `ceil(s × (x + 1))`. Test `the_panel_stands_by_the_overlay_dialog_placement_where_stated`
      (kde-breeze at 0.75: 98, not 97; at 0.5 in a window 301 wide the fill from column 99, not 100; adwaita at
      0.6 egui's 33 device pixels, not the rule's 34), seen failing first.
- [x] [measure 0.8.3] (limits, 2026-12-23: A mnemonic's line under a label whose pieces sum narrower than its
      text is not cut; KDE's is not measured) egui-widgets `menu::mnemonic`, `Marked::underline`: core's
      `fonts::qt_mark_kerns` answers `None` where the pieces sum to less than the unsplit text by more than half a
      font unit (K674), and the crate cuts the line at the label's rect only on `Some(true)` (K670). Crate:
      egui-widgets; size S; checked: core round 41's `qt_mark_kerns`; K670, K674. Sources to read: a probe of a
      label whose mark's pieces sum narrower, its line's columns at scales 1, 1.25 and 2; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, measured (egui round AF, probe Q29, KQ-29.13):* where the pieces sum narrower than the
      unsplit text Qt cuts no line, in every host and at 1, 1.25 and 2; the crate cuts only on core's
      `qt_mark_kerns` `Some(true)`, which core does not answer there, so the line is whole, as KDE's. Core's `None`
      there is its own entry (K674 (7)). No egui test draws such a pair: the faces egui's tests hold are none of
      those measured. limits.md's row class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: A tie's turn taken before the menu bar is hidden or disabled is
      kept through it; KDE's is not measured) egui-widgets `menu::mnemonic`, `lay_in`: K692 and K693 read that
      presses made while the bar is away move no turn; whether a turn taken before survives the hide or the
      disable is not read, and the crate keeps it (test
      `a_hidden_or_disabled_bar_leaves_its_letters_to_the_window`). Crate: egui-widgets; size S; checked:
      K692, K693, core round 43; review AD S1. Sources to read: a probe of Q24's window, Alt+F once, the bar
      hidden and shown, disabled and enabled, then Alt+F; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (egui round AF, probe Q29, KQ-29.19):* Qt keeps the turn taken before a hide or
      a disable through it, both bars, both focuses; the crate keeps it so, the test
      `a_hidden_or_disabled_bar_leaves_its_letters_to_the_window` (`&File` and `&Format`: hidden and back,
      `&Format`). limits.md's row class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: Below scale 1 a label's text row is laid on whole device pixels, its
      height not read from KDE) egui-widgets `check_box::CheckBox`, egui's `Label`: below 1 egui's text row grows
      on whole device pixels (22.66 at 0.75 for 22 at 1), moving the control's last device row and so the
      focus line's (the [error 0.8.3] entry "Below 0.8 a focused check box shows its label's line"); KDE's text
      row below 1 is in no K row. Crate: egui-widgets; size S; checked: K205, K417; the test
      `below_one_a_labels_focus_line_shows_where_its_row_is_the_controls_last`. Sources to read: a probe of a
      `QCheckBox`'s and a `QLineEdit`'s text box (device rows, the control's height) at 0.9 to 0.5, light, at a
      window y as K417's 50; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (egui round AF, probe Q29, KQ-29.4):* Qt keeps a check box 22 and a line edit
      32 logical high at every scale from 1 to 0.5, the focus line on floor(s (y + 22)) where
      frac(s (y + 22)) >= 0.5 alone; the fix is the control's height, built under the [error 0.8.3] entry "Below
      0.8 a focused check box shows its label's line". limits.md's row class D.
- [x] [measure 0.8.3] (limits, 2026-12-23: A hovered cell on a selected row of a view without the focus is
      not measured) egui-widgets `table::Table`: K478 read a selected row's hovered cell (#44bfff, the
      row's other cells #3daee9) in a focused table alone; egui asks that cell `SELECTED`, `HOVER` and
      `UNFOCUSED_VIEW` in a view without the focus and draws what the theme states. Crate: egui-widgets;
      size S; checked: K478 (probe Q2, cases T1, T2); the test
      `on_a_selected_row_the_hover_lights_the_cell_under_the_pointer` (focused). Sources to read: a probe of
      K478's table with the focus elsewhere in an active window, light and dark; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, measured (egui round AF, probe Q29, KQ-29.5):* KDE's unfocused table lights the hovered
      cell of its selected row #d8efff light and #1e485e dark, as K307's list; egui's table draws kde-breeze's
      `SELECTED | HOVER | UNFOCUSED_VIEW` there, those colours: test
      `on_a_selected_row_of_a_view_without_the_focus_the_hover_lights_its_cell`. limits.md's row class D.
- [x] [toolkit] (limits, 2026-12-23: A window's own Alt and letter shortcut does not join a tie with the bar's
      titles) egui-widgets `menu::mnemonic`, `bar_keys`: in KDE's Qt a window's Alt-letter `QShortcut` is a tie
      member after the controls and before the titles, told the key is ambiguous on its turn; two shortcuts on one
      letter take turns; a disabled one leaves the tie (K691, K696 to K700; core's `MnemonicControlKind::Shortcut`);
      egui keeps no list of an application's shortcuts (an application tests its keys itself, `consume_key`,
      `consume_shortcut`), so the crate cannot hand the core a shortcut: one tested before the bar fires on
      every press and the title takes its turn on the same press, one tested after never sees a press the bar
      took. Crate: egui-widgets; size -; checked: kde-more.md K691, K696 to K700, core rounds 42 and 45; egui
      0.38.0 `src/input_state/mod.rs`, read; test `an_applications_alt_shortcut_is_no_member_of_the_bars_tie`;
      release in the sorting: -. `[toolkit]`: class
      U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
  *Closed 2026-12-24, fixed (egui round AG, review AF S2):* the crate's own list of a window's Alt-letter
      shortcuts: `menu::alt_shortcuts` hands them (`menu::AltShortcut`) to the bar each pass, `bar_keys` asks
      core's `fonts::mnemonic_in_window` with them as `MnemonicControlKind::Shortcut`, takes the press it answers
      from the pass's input and `menu::alt_shortcut_press` says what it did (`ShortcutPress::Activated`,
      `Ambiguous`). Tests `an_alt_shortcut_handed_to_the_bar_takes_its_turn_in_the_tie` (K691, K699, K688,
      seen failing first with the list left out: Edit's menu opened on the first press) and
      `an_alt_shortcut_not_handed_in_is_left_to_the_application`. limits.md's row class D.


## Post-1.0 / Deferred

- [x] [error 0.8.3] (exceptions 951) `kde-breeze:basic.expander.details.arrow.x` and 3 more: the group's reason
      holds for kde-breeze: the preset states the expander header's padding above and below, 2 (kde.md D24), and
      not at its sides (`expander()` states `PaddingSides` for the top and the bottom alone), so the arrow's and the
      title's x (`details.arrow.x`, `details.title.x`, `more.arrow.x`, `more.title.x`) are each toolkit's own. No
      kde.md or kde-more.md row states the header's side padding (D24 and U86 are vertical; U88 is the gap from the
      arrow to the title). Reopened 2026-12-24 (review of core round 48, MUST 1): the closing note said the reason
      named material-3 alone, which it does not. Needs: the header's side padding measured (the arrow's first ink
      column against the header's left edge, `KCollapsibleGroupBox`, light, scales 1 and 2), then stated and
      tested. Size S; checked: the group's reason and keys, `expander()`, the snapshots; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed (63b7473ac):* probe Q31 measured the header's sides (kde-more.md K739 to K742): the
      arrow centred on logical 10 in Breeze's 20 px box at the header's edge, the title's origin at 24, nothing after
      the title (at the least width it is cut), right to left the exact mirror. kde-breeze's `expander.header` states
      its leading padding 5, the 10 px arrow's place in that box, so with U88's gap of 9 the title stands at 24, and
      its trailing padding 0, mirrored right to left; D24, U86, U88 and K201 hold. The test
      `an_expander_header_s_sides_are_breeze_s`. The exception's keys go when the asset run shows the three toolkits
      at those places.

### Change notification
Done: the `watch` feature's `on_theme_change()` has a backend on each
platform (`native-theme/src/watch/`).

- [x] Linux portal: `SettingChanged` D-Bus signal, through `zbus::blocking` (`watch/gnome.rs`)
- [x] Linux KDE: `notify` crate watching the directory of `kdeglobals` (`watch/kde.rs`)
- [x] macOS: `AppleInterfaceThemeChangedNotification` observer on the distributed notification center (`watch/macos.rs`)
- [x] Windows: `UISettings.ColorValuesChanged` event (`watch/windows.rs`)

### Live presets
- [x] `windows-11-live.toml` still states fields the Windows reader provides: `focus_ring_width_px` (light :14, dark :216, reader: `SM_CXFOCUSBORDER`) and the scrollbar `groove_width_px` / `min_thumb_length_px` (:80-81, :282-283, reader: `SM_CXVSCROLL` / `SM_CYVTHUMB`). Live presets omit reader-provided fields (`native-theme/src/presets/README.md:34-35`). **Done 2026-10-11 (M1-T4-01):** moot; the `-live` presets are removed, since each stated only its platform preset's values, and the readers merge over the platform preset.

### freedesktop icon lookup falls back to hicolor
- [x] `freedesktop-icons` 0.4.0 looks an icon up in `hicolor` when the theme it is given does not exist (`lookup_in_theme`, `THEMES.get(self.theme).or_else(|| THEMES.get("hicolor"))`, `freedesktop-icons-0.4.0/src/lib.rs:297-299`), and also when the theme and its parents lack the icon (`:328-334`), then in the icon base directories and `/usr/share/pixmaps` (`:335-347`). Every lookup in `native-theme/src/freedesktop.rs` goes through it: the icon lookups (`:44`, `:55`) and the spinner's two passes (`:292-296`, `:318-322`). The freedesktop Icon Theme Specification makes `hicolor` every theme's last parent, while this project never mixes icon sets and returns `None` for an icon the chosen theme lacks. Decide which rule the library follows, and whether a nonexistent theme is an error. The showcases cannot reach this now: they take only an installed theme the icon-theme picker lists. **Decided 2026-09-24, done in v0.5.9:** an icon may come from the chosen theme and the themes its `Inherits=` chain declares, never from `hicolor` (unless it is the theme asked for), a loose file in an icon base directory or `/usr/share/pixmaps`; a theme that is not installed is not an error, every icon of it is `None`. `freedesktop.rs` asks freedesktop-icons for each theme of the chain in the specification's depth-first order and keeps a result only when the file lies in that theme's own directory (`theme_chain`, `first_in_chain`), for every lookup, the spinner's included.

### Icon theme detection falls back to hicolor
- [x] `system_icon_theme()` returns `"hicolor"` when detection fails: every Linux reader ends in it (`native-theme/src/model/icons.rs`: `detect_linux_icon_theme`'s Unknown branch `:621-628`, `detect_kde_icon_theme` `:643`, `:655`, `gsettings_icon_theme` `:669`, `detect_xfce_icon_theme` `:683`, `detect_lxqt_icon_theme` `:693`, `:708`). The freedesktop lookup allows `hicolor` when it is the theme asked for, so a failed detection makes `hicolor` the chosen theme and its application icons count as the UI set; the rule that `hicolor` is never a fallback does not see it, because the fallback happens one step earlier. Question for the maintainer: when detection fails, use the desktop's own default icon theme, or return `None`? The defaults found in the installed files: GNOME's `org.gnome.desktop.interface` `icon-theme` defaults to `'Adwaita'` (`/usr/share/glib-2.0/schemas/org.gnome.desktop.interface.gschema.xml:86-87`). KDE's is `KIconTheme::defaultThemeName()` (kiconthemes 6.30.0 exports it from `/usr/lib/libKF6IconThemes.so.6`); the library holds the string `breeze` (`strings -el`), but that does not show the function returns it, and the kiconthemes source was not checked. The Cinnamon and MATE schemas are not installed here, and XFCE and LXQt were not looked into. **Decided 2026-09-24, done in v0.5.9:** neither; the library reports the failure and the application decides. `system_icon_theme()`, `detect_icon_theme()` and `DetectionContext::icon_theme()` return a `Result` whose error names each source tried and why it gave no name (both attempts on an unrecognised desktop); other platforms than Linux, macOS, iOS and Windows get `Error::PlatformUnsupported`, not `"material"`. The detection cache keeps the failure. `Resolved::icon_theme` and `SystemTheme::icon_theme` are `Option`, `None` where the theme states none and detection fails; `FreedesktopLoader::load` and `load_indicator` without a theme search no theme then, so they return `None`, except that a custom `IconProvider`'s own freedesktop SVG, which depends on no theme, still loads; both showcases show the system icon theme as unavailable, with the reason.

### Closed items from Font DPI
- [x] [v0.7.0] For M4: an unrecognised `XDG_CURRENT_DESKTOP` with a GNOME portal backend gets the GNOME reader (`native-theme/src/pipeline.rs:631-646`), whose font DPI is 96, but `desktop_font_dpi(LinuxDesktop::Unknown)` is `None` (`native-theme/src/detect.rs:409`), so `ResolutionContext::from_system()` still reads `Xft.dpi` (96 × factor × the X11 UI scale under gnome-settings-daemon) while the connectors apply the factor: the preset path scales text twice there. The preset path should follow the reader's choice of desktop. Found in the M2e Step 7 review (2026-10-11).
  Fixed by 62c13acf (M4 T16, 2026-10-12): `desktop_font_dpi` takes the refined desktop the reader is chosen by (`detect::refine_linux_desktop`: `XDG_CURRENT_DESKTOP`, then the portal backend, then `kdeglobals`), so an unrecognised desktop with a GNOME portal backend gives 96 on the preset path. The preset path is synchronous and does not ask the portal: it uses the desktop the last system read (`from_system`, `from_system_async`, `AccessibilityPreferences::from_system`) refined, until `invalidate_caches()`; an application that resolves presets without such a read gets only the `kdeglobals` check.
  Closed 2026-10-13 (M4 Step 8): fixed by 62c13acf and 7553e77d (a portal answer that changes the desktop clears what was read from it). That an application which only resolves presets never gets the portal's answer is the open entry *Linux: an application that only resolves presets never gets the portal's answer* in `docs/todo.md`.
- [x] [v0.7.0] For M4 (connectors): on GNOME and Budgie X11 the connectors apply a text-scaling factor the toolkit already applied. gnome-settings-daemon 51.0 writes XSETTINGS `Xft/DPI` and the `Xft.dpi` resource as 96 × `text-scaling-factor` × the window scale (`plugins/xsettings/gsd-xsettings-manager.c:666-668`, `:742`, `:797-798`), and winit 0.30.13 (`src/platform_impl/linux/x11/util/randr.rs:41-53`, `:146`) and gpui-pre-linux 0.3.8 (`src/linux/x11/client.rs:2672-2677`) take their X11 scale factor from that DPI over 96. On an X11 session, and for any client through Xwayland, the window scale then carries the factor, and `AccessibilityPreferences::scaled` multiplies text by it again: text at factor² × the UI scale, and every other length scaled by the factor, which GTK does not do. Native Wayland clients are right. The connectors should not apply the factor where winit or gpui already did. Found in the M2e Step 7 review (2026-10-11).
  *Closed by M8 T8 (2026-10-17, d6ca9889):* on an `x11` session (`$XDG_SESSION_TYPE`, `detect::session_type`, now also under the `portal` feature) the GNOME reader reports `text_scaling_factor = 1.0` (`toolkit_scale_carries_text_scale` in `native-theme/src/gnome/mod.rs`, injected through `GnomePortalData::session_type` as the KDE DPI chain injects it), so the connectors apply nothing the toolkit's `Xft.dpi` scale factor carried; on a `wayland` session, or where the session type is not set, the factor is reported and applied once, as before. `AccessibilityPreferences::text_scaling_factor`'s doc says it is the factor the toolkit has not applied. The Xwayland half stays, the next entry.
  Archived 2026-10-17 (M8 T21): ticked in 775b26c0; its "above", "below" and "next entry" mean `docs/todo.md` at 6980aa05.
- [x] [1.0] Unverified: do the Linux readers' `font_dpi` sources (`Xft.dpi`, KDE `forceFontDPI`) have the same logical-versus-physical question as Windows under Wayland fractional scaling? The Windows reader now reads its fonts at 96 DPI and reports a `font_dpi` of 96, because the model's sizes are logical pixels (`native-theme/src/windows.rs`, `LOGICAL_DPI`). If a Linux session at, say, 150 % sets `Xft.dpi` to 144 while the toolkit also applies the 1.5 scale factor, a 10pt font would resolve to device pixels and be scaled again. Not checked on a KDE or GNOME Wayland session. M2e (2026-10-11) answered it from source. GNOME: gnome-settings-daemon 51.0 sets `Xft.dpi` to 96 × `text-scaling-factor` × the X11 UI scale (`plugins/xsettings/gsd-xsettings-manager.c:583-595`, `:665-668`, `:797-798`), so it carried the text scale and the display scale; since M2e Step 7 the GNOME reader and `ResolutionContext::from_system()` on GNOME use 96, which applies the factor once on Wayland; X11 and Xwayland clients also get it through the toolkit's `Xft.dpi` scale factor (`docs/archive/todo_closed.md`, *Closed items from Font DPI*, "For M4 (connectors): on GNOME and Budgie X11"; its Xwayland half is the next entry). KDE: Plasma 6.7.5's krdb sets `Xft.dpi` on Wayland to `kwinrc [Xwayland] Scale` × 96 (`kcms/krdb/krdb.cpp:333-337`), and Plasma 6.8 always does (`startkde/plasma-setup-xwayland/main.cpp:47-58` at v6.7.91), so the KDE reader's `Xft.dpi` fallback on Wayland is the display scale: open, for M4, with Plasma 6.8's removal of `forceFontDPI`, which the KDE reader and `detect.rs` read first (ledger M2e-01 to M2e-03).
  M4 (2026-10-12/13): one font-DPI chain in `detect`, cached in `DetectionContext` and shared by the KDE reader (9ed0ca92); `forceFontDPI` is read on X11 only (the plan's ruling) and from `kcmfonts`, the file Plasma opens (49e0067a, b42b1568), so on a Wayland session the chain starts at `Xft.dpi`. The Wayland question above is still unverified; re-check at Plasma 6.8.0 with M2e-01.
  *Closed 2026-11-14 in 06c1716a:* answered from source and measured (issue #4,
  `docs/issues/0004_kde-hand-overrides-rationale.md` §4.1): yes, on every Plasma
  session. On Wayland Plasma writes `Xft.dpi` as the largest output's scale × 96 while
  legacy X11 applications scale themselves, the default (kwin v6.7.5
  `src/workspace.cpp:613-626`, v6.8.2 `src/main.cpp:281-310`; plasma-workspace v6.8.2
  `startkde/plasma-setup-xwayland/main.cpp:47-58`), and on Plasma 6.7's X11
  `forceFontDPI` is what kscreen writes as the global scale × 96 (kscreen v6.7.5
  `kcm/kcm.cpp:421-482`), while gpui and winit already scale by the compositor's scale
  or by `Xft.dpi` ÷ 96 and Qt converts points at 96. The chain made a 10 pt font 30
  physical pixels at scale 1.5 where Qt's is 20; on a private X server the egui
  showcase's body capitals were 22 px high at `Xft.dpi` 144 before the fix
  and 14 after it, against 10 at 96 after it
  (`docs/evidence/breeze-offscreen/2026-11-14/x11/capheight-out.txt`). The font DPI is
  96 on every Linux desktop since 0.7.1, and the chain, its cache and the `kcmfonts`
  read are gone. What 96 does not cover (Qt Widgets' whole-pixel font sizes, a font DPI
  for `SystemTheme::from_system()`) is in *KDE: what a Qt application under Breeze shows
  that native-theme does not (issue #4)*, "Font sizes and the KDE button and dialog
  sizes".

### Icon-theme detection commands have no timeout
- [x] [v0.7.0] The icon-theme detection runs `gsettings get <schema> icon-theme` (`native-theme/src/model/icons.rs` `gsettings_icon_theme`) and `xfconf-query -c xsettings -p /Net/IconThemeName` (`detect_xfce_icon_theme`) with `Command::output()`, which waits as long as the command runs; a hung D-Bus session blocks the caller (pre-existing). `detect.rs`'s `run_gsettings_with_timeout` (`:180-218`) bounds its own gsettings calls by `SUBPROCESS_TIMEOUT` (2 s), but it runs only `gsettings` and returns `Option<String>`, dropping why a call gave nothing (not found, unsuccessful status, stderr, empty output, timed out) — which the icon-theme error now reports. Needed: a general run-with-timeout helper that takes the program and its arguments and returns `io::Result<Output>`, with a timeout reported as its own reason ("timed out after 2 s"), so `command_icon_theme` keeps naming every failure.
  Fixed by 6c2327d4 (M4 T18, 2026-10-13): `detect::run_with_timeout(program, args, timeout)` returns `io::Result<Output>`, a timeout as `ErrorKind::TimedOut` ("timed out after 2s", which `command_icon_theme` reports as its own reason), and reads stdout and stderr while the command runs; the icon-theme detection's `gsettings` and `xfconf-query`, `fc-match`, macOS `defaults` and the diagnostics' `gsettings --version` run through it (`run_gsettings_with_timeout` had become `gsettings_get` over the same runner).
  Closed 2026-10-13 (M4 Step 8): fixed by 6c2327d4. `gsettings_icon_theme` and `detect_xfce_icon_theme` live in `native-theme/src/detect/icon_theme.rs` since 2c9d969b, and `run_gsettings_with_timeout` is gone: its successor is `gsettings_get` over the same runner.

### gpui: the native Switch lacks 0.7.0's focus options

- [x] [1.0] gpui-component 0.7.0's `Switch` gained `tab_stop`, `tab_index` and `focus_ring(bool)`; the connector's `widgets::Switch` offers none of them.
      Done in M6 T11 (M6-27): `widgets::Switch` has `tab_stop`, `tab_index`, `focus_ring`,
      `accessibility_label` and `Styled`, and `Checkbox` and `Radio` the same but `focus_ring`
      (`a_switch_keeps_its_tab_order`, `a_switch_announces_its_accessibility_label`,
      `the_callers_style_reaches_the_row` in `connectors/native-theme-gpui/src/widgets/tests.rs`).
  Archived 2026-10-17 (M8 T21): ticked in 485628c8.

### gpui: the `Loaded` equality test compares the theme by `is_dark()` only

- [x] [v0.7.0] For M6 (M5 T1 review, Minor): gpui's `from_system_matches_system_theme_ext` (`connectors/native-theme-gpui/src/lib.rs:1549-1561`) compares every other `Loaded` field of `from_system()` with `SystemTheme::to_gpui_theme()`'s, but the gpui `Theme` only through `is_dark()` (`:1555`), where iced's sibling test compares the palette (`connectors/native-theme-iced/src/lib.rs:2208-2221`, `:2220`). Compare a `ThemeColor` field too, such as `background`, so the two tests are equally strong.
  *Closed by M8 T21 (2026-10-17, M8-82):* already done in M6, 4c5410e8 (2026-10-15):
      `from_system_matches_system_theme_ext`
      (`connectors/native-theme-gpui/src/lib.rs:1915-1930`) asserts
      `loaded.theme.background == expected.theme.background` (`:1924`) beside
      `is_dark()` (`:1923`), the `ThemeColor` comparison this entry asks for.
  Archived 2026-10-17 (M8 T21): closed and moved here in the same commit.

### Closed items from GPUI Kit 0.7.3 (G1, G2): review minors left for M6 and M7

- [x] [v0.7.0] For M6: `connectors/native-theme-gpui/src/contract.rs:641` cites our own
      `colors.rs:649-656`, which has moved since; own-file citations were outside G1's scope.
      M6 T16a (2026-10-15): already corrected by M6 T9 (0c69f9bd), which moved the lines
      and changed the citation to `colors.rs:684-691`, where `assign_base_colors` assigns
      `red` … `yellow_light`; checked again at T16a's base, 3b696688.
  Archived 2026-10-17 (M8 T21): ticked in e765ae21.
- [x] [v0.7.0] For M6: no test shows an application's own `TooltipDefaults` delay surviving
      an upstream mode switch to a variant that states no delay (the install path is tested,
      this case is not).
      Done in M6 T5: `the_applications_delay_survives_a_mode_switch_to_a_variant_without_one`
      (`connectors/native-theme-gpui/src/lib.rs`) switches to a variant of the same theme that
      states none, and to the unstored mode of a theme applied in one variant after another
      (M6-02).
  Archived 2026-10-17 (M8 T21): ticked in c1208377.
- [x] [v0.7.0] For M8 (iced): the iced Layout table's header rule sits outside
      `list.header_height` (iced puts `separator_y` between rows) where the Basic table's is
      inside; say so beside the Layout table's header height in `examples/showcase-iced.rs`.
      The tooltip delay test covers the Basic tooltip only (all six share `ShowDelay`), and
      the header test re-derives the fallback without `scaled_text_size` (true at the default
      accessibility settings).
  *Closed by M8 T14 (2026-10-17, ba117968, dcfe5c2d):* the Layout table's header
      comment says the rule is iced's `separator_y`, drawn past the padding below the
      header (iced_widget 0.14.2 `src/table.rs:535-557`), outside `list.header_height`;
      `every_tooltip_waits_the_themes_show_delay` rests the pointer on the chrome's
      tooltip and the Display page's four, whose frames under a 60 s delay and under none
      differ; the header test derives an unstated header through `scaled_text_size` at text
      scales 1 and 1.5.
  Archived 2026-10-17 (M8 T21): ticked in 5e353d5a.
- [x] [v0.7.0] For M8: `winicons.rs`'s `bitmap_bgra` returns on
      `checked_neg()?` (`native-theme/src/winicons.rs:223`) without a `note_failure`;
      unreachable after the bound check above it.
  *Closed by M8 T13 (2026-10-17, 69831323):* the negated height is taken in
      the size check, so its failure (none, for a height `u32` accepts) notes
      the bitmap's size as that check's others do.
  Archived 2026-10-17 (M8 T21): ticked in 39106f15.
- [x] [v0.7.0] For M8's api batch (M6-12 ruling, 2026-10-15): ask the maintainer whether
      `native_theme_gpui::icons::freedesktop_name_for_gpui_icon(icon, de)` goes. It picks a
      name by desktop, where the icon theme in use decides which name exists (Adwaita, with
      the AdwaitaLegacy it inherits, lacks the Breeze name for 48 of the 50 icons the
      conventions name apart); M6 T7 added `freedesktop_name_candidates(icon)` beside it and
      core's `FreedesktopLoader::any(names)`, moved the gpui showcase to them, and the old
      function's docs point there. Removing it is an api-break of a released `pub fn`. The
      iced showcase's `panel_left_name` (`examples/showcase-iced.rs`, beside `PanelLeft`'s
      doc) makes the same desktop-keyed choice for `sidebar-show` / `sidebar-expand-left`.
      M7 T12 (2026-10-16): the iced half is done. `panel_left_name` is gone; the iced
      showcase's chrome loads its freedesktop names through `FreedesktopLoader::any` in the
      one theme it chose (`&["sidebar-expand-left", "sidebar-show"]` for `PanelLeft`), and so
      does the egui showcase's `ChromeIcon` (M7-15, its `gtk_desktop` gone). A fixture test in
      each showcase loads the icon from a GTK-names-only and a Breeze-names-only theme on Sway
      and on GNOME. What stays open here is the gpui function's question for M8.
  *Closed by M8 T5 (2026-10-16, 6c82cf19):* the function is not removed but `#[deprecated(since = "0.7.0")]`, its note pointing at `freedesktop_name_candidates` and `FreedesktopLoader::any`, its own tests under `#[allow(deprecated)]`, a CHANGELOG *Deprecated* line. Its removal is a line of the M8 close-out's maintainer question.
  Archived 2026-10-17 (M8 T21): ticked in c522be20.
- [x] [v0.7.0] For M6: no test clicks the DataTable's sort button, so the showcase's
      `perform_sort` (`examples/showcase-gpui/support.rs`) is untested; upstream gives the
      button `.id(("icon-sort", col_ix))` with `test_support()`. The sort button's claims sit
      on the table-level info (`info/data.rs`), not on the header row's own
      (`data_table_header`).
      M8 T21 (2026-10-17): for M9a, not M6: M6's Step 6 ruling deferred the
      three showcase minors to M9a, the gpui showcase's milestone.
  *Closed by M9a T20 (2026-10-18, be7b6392):* `the_tables_sort_button_sorts_its_rows`
      clicks upstream's `("icon-sort", col_ix)` (gpui-component 0.7.3
      `table/state.rs:1643`) through its cycle, descending, ascending and back to the
      rows as given, and reads the delegate's rows after each click.
- [x] [v0.7.0] For M6: the showcase's `SampleTableDelegate` does not override `move_column`
      while its columns are movable, so dragging a header moves the header and not the data,
      and the sortable Role column then sorts the wrong data (pre-existing).
      M8 T21 (2026-10-17): for M9a, not M6: M6's Step 6 ruling deferred the
      three showcase minors to M9a, the gpui showcase's milestone.
  *Closed by M9a T20 (2026-10-18, be7b6392):* `SampleTableDelegate::move_column`
      moves the column with its cells, in `rows` and in `unsorted`, as
      `table/delegate.rs:120-130` asks; `a_moved_column_keeps_its_data` drags the Role
      header before Name and sorts the moved column by its sort button.
- [x] [v0.7.0] For M6: the gpui showcase evaluates `themed_entrance(cx)` more than once per
      dialog (`examples/showcase-gpui/demo.rs`); `info/chrome.rs`'s `panel_toggle` carries a
      `too_many_arguments` allow.
      M8 T21 (2026-10-17): for M9a, not M6: M6's Step 6 ruling deferred the
      three showcase minors to M9a, the gpui showcase's milestone.
  *Closed by M9a T20 (2026-10-18, 2f2debef):* each dialog's build evaluates
      `themed_entrance(cx)` once and hands it to its info and to `dialog_frame`; a
      `#[cfg(test)]` counter reads one per build of each of the four dialogs
      (`a_dialog_reads_the_themes_entrance_once`). `info::chrome::panel_toggle` takes
      the status bar's `demo::PanelToggle`, and its `too_many_arguments` allow is gone.
- [x] [v0.7.0] For M9b (M8 T14 review, 2026-10-17): above a text scale of 1 the iced
      showcase's table headers keep a stated `list.header_height`, where gpui's grow.
      iced: `basic_table` gives the header `native_theme_iced::list_header_height(resolved)`
      where the theme states one (`connectors/native-theme-iced/examples/showcase-iced.rs:8405-8406`),
      an accessor that returns the stated value and takes no accessibility preferences
      (`connectors/native-theme-iced/src/lib.rs:1176-1178`); the header cell's text box is that
      height less the rule, fixed (`:8380`, `:8390`), while its label is drawn at the scaled
      `list.header_font` size. The Layout table's header cells are fixed the same way
      (`:10361`, `:10368-10370`), and the Basic body rows keep a stated `list.row_height`
      (`:8356-8359`). `the_tables_headers_take_the_themes_header_height` asserts the stated
      height at text scale 1.5 for adwaita and material-3. gpui: `geometry::list_header_height`
      grows a stated header above 1 to at least the scaled `list.item_font` line box, the cell
      padding and the row's bottom border (`connectors/native-theme-gpui/src/geometry.rs:1074`,
      through `table_row_height`, `:1091`), as `data_table_size` grows a row. The risk: where
      the scaled label's line box and the padding no longer fit the stated height, iced's label
      runs past its cell, which does not clip unless asked (iced_widget 0.14.2
      `src/container.rs:102`), and over the header's rule, or is clipped where a parent clips.
      M9b grows the iced headers (and the test's expectation) as gpui's do; M8 leaves the
      behaviour as it is.
  *Closed by M9b T11 (2026-10-21, 11c07f3c):* the iced showcase grows a stated height
      above a text scale of 1 by gpui's rule, through the shared crate's
      `rows::scaled_height` (with its unit tests), which the egui showcase's tables take
      in M9c: the stated height at a factor of 1 or less; above it at least the line box
      of the row's font at its scaled size and `defaults.line_height`, rounded up, plus the
      row's padding and any rule inside it. The Basic table's header (`list.header_height`,
      else `list.row_height`; its `separator.line_width` line inside it) and body rows
      (`list.row_height`), and the Layout table's header (its cells' padding, no rule
      inside) take it. `the_tables_headers_take_the_themes_header_height` expects the
      grown heights at 1.5 over adwaita, material-3, macos-tahoe and catppuccin-mocha,
      computed at test time (adwaita's 30 px header is 32).
- [x] [v0.7.0] For M7: the egui showcase's body rows grow past `list.row_height` where an
      auto-sized column wraps (the Data and Theme Map tables; egui_extras `layout.rs:165`);
      `catppuccin-mocha`'s header label (19 px) is taller than its stated header height
      (18 px), pre-existing.
      M8 T21 (2026-10-17): for M9c, not M7: M7's Step 6 ruling sent it to
      M9a as the showcases' milestone; M9's plan gives each showcase its
      own, M9a gpui, M9b iced and M9c egui.
  *Closed by M9c T12 (2026-10-24, 8fdda5db):* the Data and Theme Map tables' rows are
      exactly their height: `list.row_height` where the theme states it, grown above a
      text scale of 1 by the shared crate's `rows::scaled_height`, else egui's own
      `interact_size.y` or the line box rounded up where taller, and the header likewise
      (`list.header_height`, else a row, in the header font). Each cell is one unwrapped
      line in its font's line box at `defaults.line_height`, an auto-sized column as wide
      as its text, and the last column is clipped (egui_extras 0.36.2 `Column::clip`,
      `src/layout.rs:160-168`, `:218-224`), so a text too long for it is cut short with
      egui's ellipsis and shown whole on hover (egui 0.36.2 `src/widgets/label.rs:285-294`);
      the rows lie with no spacing between them. The second sentence does not hold as
      written: catppuccin-mocha states no `list.header_height` (its two
      `header_height_px = 40.0` keys are `[light.expander]` and `[dark.expander]`), so the
      18 px was egui's own `interact_size.y`, under the 19 px line egui laid its label out in
      on the host where it was measured;
      the header is now 18 px with its label in its 16.8 px line box.
      `the_tables_headers_take_the_themes_header_height` lost its `header.max(content)`
      allowance.
      M9c T12 fix round 1 (2026-10-24, bdd5ffa9): the columns that clip are the Data
      table's last (Platform) and the Theme Map's Value and Sinks, which share the room
      the Leaf and Verdict columns leave (egui_extras 0.36.2 `src/sizing.rs:141-166`), so
      the Theme Map stays inside the central panel, where its Value column took its whole
      text and pushed the Verdict and Sinks columns past the panel at a text scale of 1.5;
      the Data table's Theme column and the Theme Map's Leaf and Verdict columns are as
      wide as their text.
      M9c T12 fix round 2 (2026-10-24, fc64f851): the Theme Map's Value and Sinks columns
      are each at least as wide as their header's text as drawn, and the table lies in a
      horizontal `ScrollArea`, so where the Leaf and Verdict columns and those floors are
      wider than the page (at the text scale 2.25 the Preferences offer, on every bundled
      preset) the rest is reached by scrolling across.

### Closed items from M6 close (2026-10-16): items carried to M7, M8, M9a and the presets

- [x] [v0.7.0] For M6's deferrals (ruling, Step 6): the Segoe Fluent SVG-outline item ("Segoe … to weigh in M6", the `For M6` entry above) moves to [1.0]: M4's em-box raster and `.size(u32)` removed the visible defects, M6-13 routes the requested size to the Segoe loader, and a `GGO_NATIVE` outline pipeline is Windows-only code this host cannot run. The public mode-taking theme builder ("Connectors: a public theme builder that takes the mode") and the widget contracts ("Contracts: the connectors' widgets") go to M8's API batch for all three connectors. The three showcase minors in *GPUI Kit 0.7.3 (G1, G2): review minors left for M6 and M7* (the sort-button test, `move_column`, `themed_entrance`/`panel_toggle`) go to M9a. The `TooltipDefaults` survival item there was closed by M6 T5 (c1208377), and the `contract.rs:641` citation was already right (M6 T9, 0c69f9bd).
  *Closed by M8 T21 (2026-10-17, ffd34ba1):* each part is where the ruling sent it. The
      Segoe entry (`docs/todo.md`, *Segoe Fluent icons as SVG outlines*, "For M6
      (M1-T6-07's Segoe item") is [1.0] (ffd34ba1); the mode-taking builder and the
      widget contracts closed in M8's API batch, M8 T4 (8d0e029f) and M8 T7
      (c94f1a1b, c645b2d5, 637f8fef); the three showcase minors carry M9a
      (ffd34ba1).
  Archived 2026-10-17 (M8 T21): closed and moved here in the same commit; its "above", "below" and "next entry" mean `docs/todo.md` at 6980aa05.
- [x] [v0.7.0] For M8 (parity): iced's `AnimatedSvgHandles::frame_duration_ms` is still a `u32`, while gpui's `AnimatedImageSources::frame_duration_ms` is a `NonZeroU32` since M6 T1 (8212bf00).
  *Closed by M8 T4 (2026-10-16, fdc4b24a):* the field is a `NonZeroU32`, in the same commit as M8-08's `spin_rotation_radians(elapsed, duration_ms: NonZeroU32)`, whose zero guard and callers' `.get()`s are gone (the doc example, the README's spin recipe, the `Spinner`, the showcase's Icons page).
  Archived 2026-10-17 (M8 T21): ticked in b1fcb373.
- [x] [v0.7.0] For M8 (parity): gpui lays `slider.thumb_hover_color` over the thumb as a layer (M6 T9, `colors::over`), while iced uses it as given.
  *Closed by M8 T3 (2026-10-16, 97105ccc):* iced's `styles::slider` composites the hover over the thumb with `styles::composite_over`, as gpui's `SliderLook` does, and its contract row follows; both composites are native-theme's `color::composite_over` since 072855bc. No bundled value moves: every stated thumb hover is opaque.
  Archived 2026-10-17 (M8 T21): ticked in 2b1f73ca.
- [x] [v0.7.0] For M8 (parity): on a text-scaling factor whose product is not a normal positive number, gpui and iced keep the theme's unscaled size (core's `AccessibilityPreferences::scaled`, M6 T13), while egui keeps its stock size with a `Note::ValueSanitised`, as its spec prescribes (d05d64f6). Decide whether the connectors should agree.
  *Closed by M8 T6 (2026-10-16, e4972f32):* they do not unify (Step 6 ruling): both are documented clamps of a pathological factor. egui's `scaled_text_size` keeps its plain product by its spec §8.6, and its doc says why the siblings differ; iced's and gpui's docs name egui's contract; the parity gate records nothing, as the three signatures agree.
  Archived 2026-10-17 (M8 T21): ticked in b3ca8c31.
- [x] [v0.7.0] For M8 (parity): iced's `font_family` returns the default family only. gpui's geometry builders carry each font's family and style since M6's final review (35785f1e).
  *Closed by M8 T7 (2026-10-16, 6e9c2121):* `font_family` stays the defaults' family, its leaf's name (Step 6 ruling); the per-widget parity is `font(spec) -> iced_core::Font` (feature `system-fonts`): the family `system_font_family` gives (since 2fcc26fb the platform's substitute where the system lacks the stated one, as gpui and egui draw it, M8-01), the weight through `to_iced_weight`, the style; it leaks one name per distinct family, kept for the process. The showcase's own leak is M9b's to shrink.
  Archived 2026-10-17 (M8 T21): ticked in 80c6cf02.
- [x] [v0.7.0] For M8: the README dependency-version check exists twice, byte for byte (iced's and gpui's `compat.rs`, `the_readme_depends_on_this_release`). Make it one workspace check over every crate's README, rather than adding egui, core and build copies (M6 T3 ruling). The egui widgets README has a `toml` block too since M7 T3 (M7-34), and the check takes it with the egui README's.
  *Closed by M8 T9 (2026-10-17, 9246c7de):* `scripts/check_readme_versions.py` replaces both copies and their parser tests, and reads every README the workspace has, the egui widgets one among them: every `native-theme*` dependency in a `toml` block names the workspace version's `major.minor`, and each crate's README states its own crate's, in its Quick start where it has one. The entry above records the rule.
  Archived 2026-10-17 (M8 T21): ticked in 304544ed; its "above", "below" and "next entry" mean `docs/todo.md` at 6980aa05.
- [x] [v0.7.0] For M8 (test quality): the icon fixture helper (`icon_fixture.rs`) is copied between the iced and gpui connectors (M6 T4). The gpui DataTable row-growth test re-implements `table_row_height`, and the row formula leaves out the row's 1 px bottom border (M6 T6). The text stays inside either way.
  *Fixture half closed by M8 T2 (2026-10-16, 990ab210):* one `publish = false` crate, `native-theme-test-fixtures` (tools/test-fixtures), replaces the copies; the DataTable half stays open.
  *DataTable half closed by M8 T14 (2026-10-17, b788fc94):* `table_row_height` carries the 1 px bottom border upstream draws inside a row and the header row (`border_b_1`, gpui-component `src/table/state.rs:1899`, `:2063`); the geometry tests call it instead of their copy, and `tests/seams.rs` checks the cell text inside the cell's padding and that border at text scales above 1, which the formula without the border failed (kde-breeze at 2: the text half a pixel into the padding).
  *Correction (M8 T14 fix round 1, 2026-10-17):* the header row's border is the main header's `.h(header_row_height).border_b_1()` at gpui-component `src/table/state.rs:1959-1960`; `:1899` is the left-fixed columns' header.
  Archived 2026-10-17 (M8 T21): ticked in 5e353d5a.
- [x] [v0.7.0] For M8's API batch: whether to remove `freedesktop_name_for_gpui_icon(icon, de)`, now that `freedesktop_name_candidates` and core's `FreedesktopLoader::any` choose by the icon theme (M6 T7).
  *Closed by M8 T5 (2026-10-16, 6c82cf19):* deprecated, not removed, as the entry above records.
  Archived 2026-10-17 (M8 T21): ticked in c522be20; its "above", "below" and "next entry" mean `docs/todo.md` at 6980aa05.
- [x] [1.0] (backlog 5610) Presets (windows-11): platform-facts §2.26 states a Fluent card fill (`CardBackgroundFillColorDefault`), and windows-11.toml states no `card.background_color`. Found by M6 T16c's citation check.
      M8 T16 (2026-10-17): the inherited value is the stated token:
      `card.background_color` inherits `defaults.surface_color`
      (`docs/inheritance-rules.toml:274`), which windows-11 states as
      `CardBackgroundFillColorDefault`, #ffffffb3 / #ffffff0d
      (`windows-11.toml` `[light.defaults] surface_color`,
      `[dark.defaults] surface_color`), so the card is filled in the
      platform's colour; what is left is stating it on the card itself.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The card states the platform's
      fill itself now snapshot windows-11 card.container #ffffffb3 / #ffffff0d; facts windows.md D48
- [x] [1.0] (backlog 5618) Presets (windows-11): the checkbox's hover fill cites no source of its own. Laid over the window, it lands within one 8-bit level of WinUI's `ControlAltFillColorTertiary` (M6 T9's note), but whether the preset means a layer or a replacement is open preset-data work.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The hover fill is WinUI's own
      (#0000000f / #ffffff0b) facts windows.md D42 (FIXED ALREADY)
- [x] [error 0.8.3] (backlog 5605) Presets (kde-breeze), found by M6 T16b's preset-validator run (2026-10-16): `segmented_control.hover_background` states the same uncited pair the expander's hover had (`#dee0e2` / `#31363b`, `kde-breeze.toml` `[light.segmented_control] hover_background`, `[dark.segmented_control] hover_background`). `expander.arrow_color` is uncited. The expander's border inherits `defaults.border` while platform-facts §2.27's KDE cells say none (`frame_enabled = false` must be honoured by every connector). platform-facts.md:1676 names `ItemView_ArrowSize` where :1639 says the arrow is Breeze's `renderArrow` with `ArrowSize`.
      M8 T21 fix round 1 (2026-10-17): its
      `segmented_control.hover_background` and `expander.arrow_color` are also
      items of *Presets: values the M8 T15 platform-facts rows disagree with*
      (kde-breeze, §2.25 and §2.27).
  *Closed 2026-12-24, fixed (core round 59; tests `the_value_findings_hold` (kde-more.md K22 at
      `segmented_control.segment(HOVER).fill`), gpui `an_accordion_stroked_as_none_is_built_with_no_line`):* the
      segment's hover follows kirigami-addons' `SegmentedButton`, the line in DecorationFocus and no fill of its own
      (K22, K24, rationale C12); the expander's arrow colour is cited (kde.md D9, U23; K223 disabled); kde-breeze
      states `expander.frame_enabled` false (kde.md U90), which the showcases, egui and iced obey and gpui's
      `mapping::accordion` too (7ba4486c5); and `docs/platform-facts.md` §2.27's KDE `arrow_icon_size` cell names
      `ArrowSize`, the square `renderArrow` draws the arrow in (kde-more.md K42), where it named
      `ItemView_ArrowSize` (core round 59).
  *Closed 2026-12-24, fixed, and no longer true in part:* the TOML presets are gone; `presets/kde.rs` cites the
      segment's hover (K22: no fill under the pointer) and the expander's arrow and line (platform-facts.md
      §2.27; kde.md U1: drawn only where `frame_enabled`); gpui's `geometry::accordion` leaves the line out
      where `frame_enabled` is false (7ba4486c5; test `progress_group_box_accordion_match_theme_values`,
      `src/toolkit/geometry.rs`); platform-facts.md no longer has the `renderArrow` sentence the last part set
      against `ItemView_ArrowSize`.

### Closed items from M7 close (2026-10-16): items carried to M8, M9a and the presets

- [x] [v0.7.0] For M8's API batch: a `Ui` form of `role_modifier` (M7-28, deferred: an `Option` against `NativeThemeUiExt`'s contract, ext.rs:15). The egui showcase keeps its own helper.
  *Closed by M8 T6 (2026-10-16, 915c84b7):* a free function, `native_theme_egui::role_modifier(ui, role, variant) -> Option<StyleModifier>`, not a `NativeThemeUiExt` method (no method of it returns an `Option`, and a `StyleModifier::default()` would drop egui's `menu_style`); the showcase's four sites call it and its own helper is gone.
  Archived 2026-10-17 (M8 T21): ticked in b3ca8c31.
- [x] [v0.7.0] For M8 (parity): egui clamps a custom icon's size only at 1 and gives `None` for a size the SF Symbols or Segoe loader refuses. gpui clamps to 1..=512 and returns an icon (M7 T4, M6 T4).
  *Closed by M8 T3 (2026-10-16, c40de308):* the bound is native-theme's `icons::MAX_ICON_SIZE` (512), clamped once in `load_custom_icon`/`load_custom_icon_in` and in `rasterize_svg`; gpui's copy and clamps and egui's `.max(1)` are gone, and iced takes it with M8-02's `size` (T4). A loader that cannot draw the clamped size still returns `None`.
  Archived 2026-10-17 (M8 T21): ticked in 2b1f73ca.
- [x] [v0.7.0] For M8 (test quality): the icon fixture helper now has three copies (`icon_fixture.rs` in the iced, gpui and egui connectors), and the showcases' child-process fixture runner is copied between the egui and iced showcases (about 70 lines, M7 T12). The core test `a_custom_icon_is_looked_up_in_the_icon_theme_given` proves something only on a host whose system theme has `edit-copy`. The `§` tripwires excuse a whole line on a substring match, and the widgets crate's cuts at the first `#[cfg(test)]` text. `t18_g_to_egui_builder_is_to_egui_atlas_before_build` returns early on a headless run.
  *Fixture half closed by M8 T2 (2026-10-16, 990ab210, 32ac77a6):* the three `icon_fixture.rs`, the two showcase runners and the three theme writers are one dev-only crate (tools/test-fixtures), and `a_custom_icon_is_looked_up_in_the_icon_theme_given` reads fixture themes in a child process; the tripwire and headless-return items stay open.
  *Closed by M8 T14 (2026-10-17, af06ca88, 04eace98, 186e3a00, 96604bcd):* `t18_g_to_egui_builder_is_to_egui_atlas_before_build` never returned early on Linux, where a desktop with no reader falls back to the platform preset (native-theme `pipeline.rs`, `linux_fallback`); it and every other connector and showcase test that read the OS theme now expect it on Linux (M8-16), the skip kept off Linux. The `§` tripwires of the egui and egui widgets crates check each `§` of a line, named by the document right before it or continuing a named list or range, so `spec §1 and §2` fails; the widgets crate's source readers leave out a file's inline test module only, by the egui tripwires' rule.
  Archived 2026-10-17 (M8 T21): ticked in 5e353d5a.
- [x] [v0.7.0] For M8 (docs): the CHANGELOG lines that say a default build "no longer reads the OS theme" (gpui, iced, egui) are loose. Without a reader, Linux still reads the light/dark preference and reduced motion (native-theme pipeline.rs, detect.rs).
  *Closed by M8 T20 (2026-10-17, 0743c84d):* the gpui and egui *Breaking Changes* lines say a default build no longer reads the OS theme through a platform reader, and they and the iced `native` line give the platform preset on Linux in the light or dark mode the OS reports and with its reduced-motion preference (`pipeline.rs`'s `linux_fallback`, `detect_is_dark`, `readerless_accessibility`), an error on macOS and Windows.
  Archived 2026-10-17 (M8 T21): ticked in 6980aa05.
- [x] [v0.7.0] For M8 (scripts): `scripts/check_release.sh` runs `cargo fmt --all`, which formats rather than checks, so only CI's `--check` fails on unformatted code (by design; recorded so the two are known to differ).
  *Closed by M8 T1 (2026-10-16, f59bcdc3):* by design, as the script's header now says: the per-commit gate formats what is about to be committed, and CI's `cargo fmt --all --check` refuses what was committed unformatted.
  Archived 2026-10-17 (M8 T21): ticked in 3e169bd6.
- [x] [v0.7.0] For M7's follow-up in M8: the egui plugin's per-viewport focus entry (connectors/native-theme-egui/src/plugin.rs ~:82-84) stays after its viewport closes, the same leak shape M7 T9 fixed for the widgets' parts store.
  *Closed by M8 T6 (2026-10-16, 66053837):* at each pass's `input_hook` the install plugin drops the focus entry of every viewport whose input it saw and that egui no longer has (`Context::cumulative_pass_nr_for` is 0 for it; egui 0.36.2 has no accessor that lists its viewports), the viewports of the passes in progress excepted, and its `last_sent` window theme (fix round 1); at its first root pass it adds the viewports of the entries written before the install, found through `IdTypeMap::temp_keys`, to those it saw (fix round 1); a test opens an immediate viewport, closes it and holds one `FocusEntry` two passes later, where it held two.
  Archived 2026-10-17 (M8 T21): ticked in b3ca8c31.
- [x] [v0.7.0] For M9a: the egui showcase's `named_image` reads its freedesktop icon from disk in every pass (`role_image` is cached since M7 T12).
      M8 T21 (2026-10-17): `named_image`: M9c; the parity items are the G1/G2 section's (M9a), not repeated here.
  *Closed by M9c T13 (2026-10-24, efb1d47e):* the showcase keeps the icons it loads itself in an `IconCache` beside `DemoState`, keyed as `chrome_key` keys an icon (its name, the set, the icon theme, the size, the tint): `named_image`'s freedesktop icons are read from disk once per key, an icon the theme lacks kept as absent, and the Icons page's loading indicator (ledger M9-104) is loaded once per set and icon theme and each frame's image built once per frame and scheme. `App::adopt` clears it, since `ThemeAtlas::install` forgets the connector's icon URIs a kept image names, and so does a change of the icon choice; a scheme switch under a chosen theme keeps both schemes' icons. `the_chromes_named_icons_load_once_per_key` and `the_icons_page_loads_its_indicator_once` count the loads under a fixture theme: once in the passes of opening and eight steps (14 before, one a pass), once more after an install, only the new text colour's keys after a mode switch.
      This was the section's last item; *M7 close (2026-10-16), its `[v0.7.0]` entries* leaves docs/todo.md.

### gpui showcase: two 1px offsets under adwaita's borderless fields

- [x] [v0.7.0] For M9a (M8 T16 fix round 2, 2026-10-17): under adwaita, whose
      button, text input and drop-down have no line at rest
      (`docs/platform-facts.md` §2.3, §2.4, §2.24 `border.line_width` 0), the
      parity comparison at rest (M8 T16's last after-run, both variants)
      finds two gpui positions a pixel off that no exception covers:
      `basic.text_inputs.focused.text.x` gpui 10, iced 9, egui 9 (the
      focused field's text); `basic.buttons.primary.x` gpui 86, iced 85
      (85.18), egui 85 (85.19). gpui-component's focused Input adds
      `border_1()` in the ring colour (gpui-component 0.7.3
      `src/input/input.rs:758-762`) over the 0 the theme states, which moves
      the text a pixel in; the primary button sits after the default one,
      80 wide in gpui and 79.18 / 79.19 in iced / egui. Find what the gpui
      showcase or connector must change so the two land where iced and egui
      put them, or the forced cause with its source.
      M8 T16 fix round 3 (2026-10-17): the focused text's offset is forced:
      upstream's focused `border_1()` is a focus-state style no `geometry`
      refinement reaches, recorded with its ring as the gpui contract's
      `UPSTREAM_LIMITS` entry (`connectors/native-theme-gpui/src/contract.rs`);
      the primary button's 86 stays open here.
      M8 T16 fix round 4 (2026-10-17): "forced" above overstates it. What
      upstream cannot do is draw the theme's inset ring in a focus state;
      the 1px edge, and the text offset with it, is the price of keeping
      upstream's focus display, as `Input::focus_bordered(false)`
      (gpui-component 0.7.3 `src/input/input.rs:311-314`) would drop both the
      edge and the ring, leaving a focused field with no focus display. The
      contract entry and the exception reason now say so; the entry is a
      documented limit, as no test can observe gpui's painted scene.
  *Closed by M9a T20 (2026-10-18, ca454def):* the primary button's 86 comes from the
      default button's width alone: in M8 T16's last after-run's adwaita dumps the
      primary button sits `layout.widget_gap`, 6px, after the default one in all three,
      which is 80 wide in gpui (its 46px label, a shaped run rounded up) and 79.18 /
      79.19 in iced / egui. `adwaita:basic.buttons.primary.x` joins the whole-pixel
      group of `docs/showcase-exceptions.toml` with `adwaita:basic.buttons.default.w`,
      and the focused text's `rest@adwaita:basic.text_inputs.focused.text.x` the
      focused Input's toolkit-limit group, whose reason now names the offset;
      `scripts/check_showcase_parity.py` over those dumps excepts every difference.

### iced showcase: the toggle's general button Widget Info lines
- [x] [1.0] Latent (M5 T5 review, Minor): the iced showcase's Widget Info lines for `button.background_color`, `button.font.color`, `button.hover_background` and `button.hover_text_color` (`connectors/native-theme-iced/examples/showcase-iced.rs:5561-5577`) describe `{class}`'s fill and text colour at rest and Hovered, which under `class = "styles::button_toggle"` (`:5543-5552`) misdescribe the "On" toggle: a checked toggle is its checked pair at rest and under the pointer, with no hover of its own (`connectors/native-theme-iced/src/styles.rs:245-248`). None shows today, since `basic.buttons.toggle_on` lists none of the four leaves (`docs/showcase-elements.toml:845`). A change that adds one gives it a toggle arm, as `checked_background` has (`showcase-iced.rs:5578-5580`).
  *Closed by M9b T3 (2026-10-21, b3d5a8ca):* the toggle's colour lines are read from the
      iced contract's export (`connectors/native-theme-iced/contract-leaves.toml`):
      `basic.buttons.toggle_on` routes through `styles::button_toggle`'s rows
      (`BUTTON_TOGGLE_ROWS`, which carry the checked pair) under the checked statuses
      alone, so a leaf of the plain button's pair names a row only where it draws the
      On toggle on the installed preset (`button.active_background` and
      `.active_text_color` where the theme states no checked pair), and none of them
      can describe a hover the checked toggle does not have.

### iced showcase: the startup fallback outside Linux
- [x] [1.0] When `SystemTheme::from_system()` fails at startup, the iced showcase installs the adwaita preset and selects it (`showcase-iced.rs` `State::starting_with`, `:950`, fallback `load_adwaita_fallback` `:497`), also on macOS and Windows, where adwaita is `platforms: &["linux"]` (`native-theme/src/presets.rs:149`) and the theme picker does not list it. The gpui showcase instead keeps gpui-component's own theme under `default` and shows the error. Decide what a failed OS read falls back to off Linux (the platform's own preset would match the "only native presets" rule).
  *Closed by M9b T6 (2026-10-21, fb0d3ef5; the preset's rule as fix round 1 sets it, c95b9ff8):* a
      failed OS read at startup installs and selects the platform's own preset
      (`platform_fallback_preset`), the one a system read merges over on every platform
      (`native_theme::pipeline::platform_preset_name`, as the egui showcase falls back to):
      `kde-breeze` on KDE, `adwaita` on another Linux desktop, the running version's
      generation on macOS, `windows-11` on Windows; with the OS's accessibility preferences
      (`detect::accessibility_preferences()`).
      `the_startup_fallback_is_the_platform_preset_in_every_mode` computes the preset from
      `platform_preset_name` itself and holds it to a preset the platform offers.

### Hover fills: a layer or a replacement

- [x] [v0.7.0] The connectors composite `hover_background` and
      `active_background` over the widget's rest fill, by rule C17, which
      says "the platform layers where the toolkits replace"
      (`docs/archive/todo_v0.5.9_theme-contracts-rationale.md:535`; egui
      `connectors/native-theme-egui/src/style/states.rs:125`, gpui
      `connectors/native-theme-gpui/src/colors.rs:354`, iced
      `styles::composite_over`, `connectors/native-theme-iced/src/styles.rs:79`).
      WinUI 3 replaces instead: `ButtonBackgroundPointerOver` =
      `ControlFillColorSecondary` takes the place of `ButtonBackground`
      (`docs/platform-facts.md:1192`), and so do `ButtonBackgroundPressed`
      and `ComboBoxBackgroundPointerOver` (Button_themeresources.xaml:130,
      ComboBox_themeresources.xaml:243, microsoft-ui-xaml 8463f45). M2b
      Step 7b (`docs/todo_code-review-findings.md`, M2b) has windows-11
      state the button's and the segmented control's hover flattened over
      the window colour, `#f6f6f6` (dark `#323232`), which composites to
      itself, and the button's pressed fill too, `#f5f5f5` (dark `#272727`).
      Fix round 2 flattens the combo box's hover the same way,
      `ComboBoxBackgroundPointerOver` = `ControlFillColorSecondary`, `#f6f6f6`
      (dark `#323232`), and the switch's off-track hover,
      `ToggleSwitchFillOffPointerOver` = `ControlAltFillColorTertiary`,
      `#e5e5e5` (dark `#2a2a2a`, ToggleSwitch_themeresources.xaml:136, :16);
      The model's only pressed fill is
      `button.active_background`: `tab.active_background` and
      `segmented_control.active_background` are the selected state
      (docs/property-registry.toml:191, :325, :528), and
      `scrollbar.thumb_active_color` is the dragged thumb, which facts §2.8
      sources for Windows. For M5–M7: decide whether
      the model's
      `hover_background` is a layer (C17 stays, and a preset for a replacing
      platform states the flattened result, as windows-11 now does) or a
      replacement (the connectors write it as given, and the presets for
      layering platforms state composites). For M6 as well: gpui's
      `Hsla::blend` keeps the base's alpha (`colors.rs:347-353`), which is
      not source-over once a preset states a translucent
      `button.background_color` (windows-11 does since Step 7b, WinUI's
      `ControlFillColorDefault`).
      iced (M5 T6, 98b522f7): a layer (C17 stays); an unset soft hover is
      the idle fill.
      gpui (M6 T9, 2026-10-15): a layer (C17 stays), composited
      source-over: one `colors::over` (straight alpha in sRGB) in place of
      `Hsla::blend` for the button states and the widgets' hover states, so
      a translucent layer over a translucent fill covers both (the
      macos-tahoe entry under *For M6: two defects*, defect (1)). Over an
      opaque base or under an opaque layer it is `blend` bit for bit; what
      moved is macos-tahoe's derived pressed fill, material-3's checkbox
      hover (a state layer over a transparent box, which `blend` hid) and
      windows-11's checkbox hover (`#0000000a` over `#00000006`, dark
      `#ffffff0f` over `#00000019`: the preset's "Fluent checkbox hover
      fill", which cites no source, now laid over the translucent fill
      where `blend` showed the fill alone). The switch and the
      slider leave an unset hover at rest; the checkbox's is M6-22 (M6 T11).
      gpui (M6 T11, 2026-10-15): the checkbox's and the radio's unset hover
      is the box at rest too (M6-22).
      Fix round 1 (2026-10-15): over the window that composite lands within
      one 8-bit level of `ControlAltFillColorTertiary`, the brush
      *Checkbox: a checked checkbox's hover appearance* names for
      `CheckBoxCheckBackgroundFillUncheckedPointerOver`, laid over the
      window: light 228.0 against 228.7 (`#0F000000` over
      `#f3f3f3`), dark 42.2 against 41.6 (`#0BFFFFFF` over `#202020`); the
      brush's values as `windows-11.toml`'s comments above
      `[light.switch] hover_unchecked_background` and
      `[dark.switch] hover_unchecked_background` cite them
      (Common_themeresources_any.xaml:235, :31 at microsoft-ui-xaml 8463f45).
      The gpui connector also exports the composite, `layer_over`.
      M8 T3 (2026-10-16): both f32 composites are native-theme's `color::composite_over`, and the iced connector exports it too, as `styles::composite_over`.
      egui (M7, docs/todo_code-review-findings.md:10138, ruled in 467d54e6): a layer (C17 stays),
      settled with nothing to change: ecolor's own `Color32::blend` composites source-over
      (`connectors/native-theme-egui/src/convert.rs:330-340`, `composite_over`), right for a
      translucent layer over a translucent fill, and an unset soft hover copies `inactive`, so M5-07's
      and M6-22's twin does not exist.
  *Closed 2026-10-26:* all three connectors keep the hover and pressed fills a layer (C17), and a preset for a replacing platform states the flattened result, as windows-11 does. iced: 98b522f7 (M5 T6, an unset hover is the widget at rest). gpui: 0c69f9bd (M6 T9, source-over in place of `Hsla::blend`, since M8 T3 core's `color::composite_over`). egui: the M7 ruling (docs/todo_code-review-findings.md:10138, 467d54e6), nothing to change. The windows-11 checkbox hover's unsourced value stays the separate `[1.0]` entry (*Checkbox: a checked checkbox's hover appearance*).

### platform-facts: the Plasma 6.8 rows cite the beta

- [x] [v0.7.0] `docs/platform-facts.md:717`, `:718` and `:1127` state Plasma
      6.8 from its Beta 2 (plasma-workspace `v6.7.91`, `40cde89a`): no
      `forceFontDPI`, no krdb, and `Xft.dpi` from the Xwayland scale; the
      `kde-breeze.toml` header says Breeze's values are unchanged at Breeze
      `v6.7.91`. `v6.8.0` was not tagged on 2026-10-11 (`git ls-remote
      https://invent.kde.org/plasma/plasma-workspace.git refs/tags/v6.8.0`;
      due 2026-10-14). Once it is, re-read the cited lines
      (`c675077b` and `fe367323` in the release,
      `startkde/plasma-setup-xwayland/main.cpp:47-58`) and Breeze's colour
      files and kstyle at `v6.8.0`, then re-pin the three rows and the
      header (found in M2e Step 7, 2026-10-11).
  *Closed 2026-10-26 in cb74515d:* re-pinned to Plasma 6.8.1. The cited lines were re-read at plasma-workspace v6.8.1 (`fb9b679a`): `c675077b` and `fe367323` are in the release (first in v6.7.90), no source reads `forceFontDPI` (only the `plasma6.0-remove-dpi-settings` migration names `forceFontDPIWayland`, to delete it), krdb is gone, and `startkde/plasma-setup-xwayland/main.cpp:47-58` is byte-identical to v6.7.91's. Breeze v6.8.1 (`23c317d0`): no kstyle source changed since v6.7.5 (only `CMakeLists.txt`, `breeze.themerc` and `config/breezestyleconfig.json`), and the colour files gained translation lines only. facts :717, :718, :1127 and the appendix's forceFontDPI row (:1850) cite v6.8.1; the `kde-breeze.toml` header says the kstyle and colour values are unchanged at Plasma 6.8.1.

### Presets: adwaita's list header and slider thumb

- [x] [v0.7.0] Since M2e fix round 2 adwaita leaves `list.header_background`
      and `slider.thumb_color` to inheritance (`defaults.surface_color`,
      `#ffffff` / `#1d1d20`). `list.header_background`: the GNOME cell of
      `docs/platform-facts.md:1429` names "columnview header" but no colour;
      at libadwaita 1.10.0 the header's buttons are transparent
      (`_column-view.scss:12-13`) over the column view's `.view` fill,
      `--view-bg-color` (`_column-view.scss:72-76`, `_views.scss:1-4`).
      State that in the cell, then decide whether the preset states it.
      `slider.thumb_color`: the GNOME cell of `docs/platform-facts.md:1319`
      says ← `defaults.surface_color`, but libadwaita 1.10.0 fills the slider
      with `$slider_color` = `color-mix(in srgb, white 80%,
      var(--view-bg-color))` (`_scale.scss:50`, `_colors.scss:288`), a light
      grey on the dark `#1d1d20` where the preset resolves `#1d1d20`.
      Correct the cell, then the preset follows.
      M8 T21 fix round 1 (2026-10-17): the slider half is closed: §2.9's GNOME
      cell gives `$slider_color` since cbab21c4 (M8 T15), and adwaita states
      it since 859bf526 (M8 T16), `#ffffff` / `#d2d2d2`
      (`adwaita.toml` `[light.slider] thumb_color`, `[dark.slider] thumb_color`); *Presets: values the M8 T15
      platform-facts rows disagree with* records it among the values T16
      stated. The list-header half stays.
  *Closed 2026-10-26 in 48df37e9:* the list-header half. facts :1429's GNOME cell states the colour: the header's buttons are transparent (`_column-view.scss:12-13`) over the column view's `.view` fill, `--view-bg-color` (`_column-view.scss:72-76`, `_views.scss:1-4`), #ffffff / #1d1d20 (`_colors.scss:36`, `:99`, libadwaita 1.10.0). `adwaita.toml` states it (`[light.list] header_background`, `[dark.list] header_background`), as the `list.header_background` wrong safety net requires a preset to (docs/inheritance-rules.toml:488-489, :529-531); kde-breeze and windows-11 already did. The resolved value is unchanged: it equals `surface_color`, which the field inherited. The rule's reason now says GNOME equals surface and KDE is distinct. The slider half closed in M8 (cbab21c4, 859bf526).

### windows-11: accent-derived values stated for the default accent

- [x] [v0.7.0] M4 T35 (2026-10-13) gave windows-11 WinUI 3's brushes where a
      value derives from the accent and no inheritance carries it: the text
      box's focused bottom line `SystemAccentColorDark1` / `Light2` (`#0067c0`
      / `#4cc2ff`, `native-theme/src/presets/windows-11.toml`
      `[light.input] focus_border_color`, `[dark.input] focus_border_color`) and
      the on switch's hover `AccentFillColorSecondary`, those shades at 0.9,
      flattened (`#1875c5` / `#48b2e9`, `[light.switch] hover_checked_background`,
      `[dark.switch] hover_checked_background`), each the UISettings
      shade of the default accent `#0078d4` on the OS probe. On a live system
      with another accent they stay the default accent's: the reader writes
      the shades only into the accent and checked buttons' fills
      (`native-theme/src/windows.rs`, `build_theme`). Decide whether the
      reader writes these two from the same shades (cited as the preset
      cites them). The text selection now inherits the accent
      (`TextControlSelectionHighlightColor` = `SystemAccentColor`), so it
      follows the user's. Still without a source: the dark
      `defaults.selection_text_color` (`#ffffff`, `[dark.defaults] selection_text_color`; `COLOR_HIGHLIGHTTEXT`
      was read in light mode only, and WinUI 3 states no selected-text
      foreground) and the menu's background (`[light.menu]`, `[dark.menu]`): WinUI 3 draws the
      menu on a `DesktopAcrylicBackdrop` whose fallback colour Microsoft does
      not publish; the preset states the fallback of the acrylic brush of the
      same name, `#F9F9F9` / `#2C2C2C` (`docs/platform-facts.md:1253`). Under
      high contrast the preset's stated strokes and fills that the reader
      does not map (`input.hover_border_color`, the check box's and switch's
      off colours, the slider's track and disabled colours) keep
      their light or dark values.
  *Closed 2026-10-26 in c7989e7b (facts 56407e2d):* the reader writes `input.focus_border_color` and the four accent fills (`checkbox.checked_background`, `switch.checked_background`, `slider.fill_color`, `progress_bar.fill_color`) from the UISettings shade the accent and checked buttons take, SystemAccentColorDark1 in light and Light2 in dark, and under high contrast the four from Highlight (CheckBox :145, ToggleSwitch :87, ProgressBar :14; the slider's SystemControlHighlightAccentBrush, generic.xaml:2055) and the switch hover from ButtonFace (ToggleSwitch :88), and the focused text box's line from Highlight (generic.xaml:2658, :2055, the TextBox HighContrast dictionary, TextBox_themeresources.xaml:67-110, having no key of its own; the D2 review). WinUI 3 fills every accent control with `AccentFillColorDefault` (CheckBox_themeresources.xaml:233, :57; RadioButton :146, :30; Slider :128, :24; ProgressBar :22, :6; ToggleSwitch :143, :23 at microsoft-ui-xaml 8463f45), not `SystemAccentColor`; windows-11 states the four as #0067c0 / #4cc2ff. The checked switch's hover is the window at alpha 25/255 laid over the track (#f3f3f319 / #20202019), which composites to WinUI's #1875c5 / #48b2e9 for the default accent and follows any other (`the_windows_11_switch_hover_composites_to_winuis`). The four [uniform] rules are `# see wrong_safety_nets` for Windows and KDE (the controller's ruling: the MUST binds the presets of the platforms an entry's why_wrong names; GNOME, macOS, iOS and Material keep inheriting the accent, but for iOS's on switch, which ios-13 states as systemGreen and the switch's why_wrong names). The notes that have no Microsoft source move to the `[1.0]` entry *windows-11: values WinUI 3 states no source for*.

### Presets: kde-breeze's sidebar colour set

- [x] [v0.7.0] `docs/platform-facts.md` §2.12 gave KDE's sidebar
      `[Colors:Complementary]`, which no sidebar uses at KF 6.31.0; since M2e
      fix round 1 the cells (`:1370`, `:1372`) are ❓. A non-modal Kirigami
      drawer takes the `Window` set (kirigami v6.31.0
      `src/templates/OverlayDrawer.qml:244`), a non-modal `GlobalDrawer` the
      `View` set (`src/controls/GlobalDrawer.qml:337`), and KIO's places
      panel (Dolphin, the file dialog) is transparent over the window with
      `WindowText` (kio v6.31.0 `src/filewidgets/kfileplacesview.cpp:863-866`).
      Decide which the model's sidebar is; then the facts cells, kde-breeze's
      `sidebar.background_color` (`#dee0e2`, `[Colors:Header]
      BackgroundNormal`; dark `#272c31`, `[WM] activeBackground`; both
      marked ❓ "no source"), the KDE reader, which reads `[Colors:Complementary]`
      (`native-theme/src/kde/colors.rs:173-176`, M4),
      `docs/inheritance-rules.toml:549` and the `[Colors:Complementary]`
      description at `docs/platform-facts.md:609` follow. The text colour
      is settled either way: `ForegroundNormal` is the same in both sets.
  *Closed 2026-10-26 in 2caad225 (facts and rules 719680cb):* the model's sidebar is KDE's `View` set, as the KDE HIG's sidebar is the non-modal `GlobalDrawer` (develop-kde-org `cc5482a3` content/hig/layout_and_nav.md:75), which Kirigami docks in `View` (GlobalDrawer.qml:337), and System Settings' sidebar sets `colorSet: View` (systemsettings v6.8.1 app/qml/CategoriesPage.qml:19-20); Dolphin's places panel, transparent over the window, is the exception the cell records. kde-breeze states `[Colors:View] BackgroundNormal`, #ffffff / #141618 (BreezeLight.colors:115, BreezeDark.colors:116 at v6.7.5), and the KDE reader reads `[Colors:View]` in place of `[Colors:Complementary]` (`native-theme/src/kde/colors.rs`, `populate_colors`; the entry's :173-176 having drifted), which on Breeze Light had given a dark #2a2e32 sidebar with #fcfcfc text. The facts cells :1370, :1372 and :609 and docs/inheritance-rules.toml:557-559 (the entry's :549) follow.

### macOS: what the OS probe does not render yet

- [x] [1.0] `macos-tahoe` states its selected segment `#0077f9` / `#077dff`
      (`macos-tahoe.toml` `[light.segmented_control] active_background`,
      `[dark.segmented_control] active_background`), a blue the D round's
      OS probe measured in a key window on macOS 26 and 27
      (`docs/platform-facts.md:1636`). It is accent-coloured, but no NSColor
      the probe reads gives it (`controlAccentColor` #007aff,
      `selectedContentBackgroundColor` #0064e1 / #0059d1), and no reader
      writes it. Whether it follows the user's accent is unmeasured: if it
      does, a live macOS 26 desktop with another accent keeps the default
      blue there. A probe pass with another `AppleAccentColor` set before
      the key-window capture would show it. If the segment follows, find
      what it then matches and have the reader write it; if it does not,
      the stated value stands. (D6/D7 review, M3, 2026-10-26.)
  *Closed 2026-10-26 in cd32a249 (facts ae57aceb, 8973a684):* the segment follows the accent. OS probe run 40348854007's red-accent pass (`AppleAccentColor` 0) draws it #db373c / #ff575b on macOS 26 (#da373d / #ff565b on 27), where `controlAccentColor` reads #e0383e / #ff5257, as the default #0077f9 / #077dff sits by #007aff: within 7 levels each time, as macOS 26's on switch and slider value fill are, which the presets leave to the accent; no NSColor the probe reads matches it exactly. macos-tahoe states no `active_background`, so it inherits `defaults.accent_color`, which the macOS reader writes from `controlAccentColor`; macOS 14 and 15 keep their neutral #ffffff / #666666 under the red accent, and macos-monterey states it (`docs/platform-facts.md:1636`).

### Closed items from 0.8.0's platform units: what has no source yet (2026-11-23)

- [x] [error 0.8.3] (backlog 5858) Motion tokens: no bundled preset states any, so no connector maps them yet (gpui-component's
      `MotionTokens` slots and the model's tokens are not paired; built in the first unit that states them).
  *Closed 2026-12-24, fixed for KDE:* its premise no longer holds: kde-breeze states `motion_tokens.fast` and
      `.standard` (3a94f9c84, 7a066f977), and the connectors map them: gpui installs both durations as
      gpui-component's `duration_fast` and `duration_normal` (6e602f04d), and egui takes `fast` as its animation
      time. See the close of backlog 3815 (*Closed items from native-theme-gpui connector*). What is left, the
      other platforms' tokens, stands in docs/todo.md as `[error 0.8.4] (backlog 5858)` and `[error 0.8.5]
      (backlog 5858)`.

- [x] [0.8.x] **adwaita**'s pressed toggle under a palette (M4 RV-P7, 2026-11-27): a pressed toggle of the toggle group
      (`segmented_control.segment(PRESSED)`) fills with `active_layer`, libadwaita's `$active_color`, the window text
      at 16 % (`_toggle-group.scss:69-70`, `_colors.scss:269` at libadwaita 1.10.0), held as a fixed 8-bit layer of
      adwaita's own text (`#00000621` / `#ffffff29`), so a palette's foreground does not recolour it, while the track
      and the hovered toggle under it follow the palette's foreground since P7. State it as the toolbar's pressed
      layer is, `layer_of(c.row_foreground, TOOLBAR_BUTTON_PRESSED_ALPHA)` (the same 16 %), with the palette test and
      the module documentation's list of fixed layers.
  *Closed 2026-11-27 in d03da5f4a:* the pressed toggle fills with `layer_of(c.row_foreground, TOOLBAR_BUTTON_PRESSED_ALPHA)`, the same 8-bit values unpatched (`#00000621` / `#ffffff29`), and a palette's foreground recolours it; the palette test and the module documentation's list of fixed layers follow.
- [x] [0.8.x] (backlog 5844) **macOS list and table row hover**: `docs/platform-facts.md` §2.15 has no source (AppKit publishes no hover
      colour for a row; the OS probe never hovers one), so the macOS presets leave `list.highlight(HOVER).fill` unstated and
      the gpui connector shows gpui-component's own hovered row (the accent at 0.6) where 0.7.2 showed the list's own
      background. Measure it on macOS 14/15/26 (a probe pass hovering a table row) and state it.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Measured: hover changes
      nothing, and both presets state a transparent hover, so no toolkit look shows snapshots list.highlight
      HOVER #00000000; macos.md 33

### Closed items from the documentation audit of 0.7.1: what needs more than a text edit

- [x] [v0.7.x] `DetectionContext::invalidate_font_dpi` does nothing since 0.7.1
      (the font DPI is a per-platform constant); `#[deprecated]` would tell users
      at compile time (an attribute change, with the workspace's own uses
      checked under `-D warnings`).
  *Closed 2026-11-29 in d159b9f94:* 0.8.0's cut removed `invalidate_font_dpi` (CHANGELOG 0.8.0, *Breaking Changes*).
- [x] [v0.7.x] The `kde` module is public on Linux with the `kde` feature, so
      docs.rs shows a page with only its module doc, and the crate's *Modules*
      list omits it: `#[doc(hidden)]`, or a module doc a user can use.
  *Closed 2026-11-29 in adf82f5f9:* the `kde` module is crate-private in 0.8.0.

### check_showcase_parity.py: the element list's union rule is unchecked

- [x] [1.0] (backlog 5597) `docs/showcase-elements.toml` states "A control's leaves are the union of its parts'" (`:36`), but `scripts/check_showcase_parity.py --check-list` (`load_elements`) does not check it, so a leaf added to a part and not to its control passes. A subset check (every `part = true` element's leaves within its control's) would make the rule mechanical.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* The rule went with the `leaves`
      key at the 0.8.0 cut: docs/showcase-elements.toml no longer states it docs/showcase-elements.toml no
      longer has leaves; git log -S gives ab7d8f9ed as the commit that removed the rule

### Connectors: an unstated `button.active_background` gives egui's and gpui's pressed fill two colours

- [x] [1.0] (backlog 5723) For the maintainer to decide. Where a theme states neither `button.checked_background` nor `button.active_background` (macos-tahoe, `macos-tahoe.toml` `[light.button]` and `[dark.button]`; neither inherits, `docs/inheritance-rules.toml:409`, `:411`), the two connectors give a pressed button different fills, and the showcases' Basic "On" toggle shows it. egui's connector presses in `button.hover_background` (`active_background.unwrap_or(hover_background)`, `connectors/native-theme-egui/src/style/roles.rs:206` and `src/style/base.rs:354` at 5de1f8b1), and the egui showcase draws the toggle in that leaf, naming it under Not themeable (`pages/basic.rs`, the toggle's `fill_instead`). gpui's connector derives a colour no theme states, `secondary_active` = `active_color(secondary, is_dark)` (`connectors/native-theme-gpui/src/colors.rs:315-322`, `src/derive.rs:40`), and lays it over the button fill as `button_active` (`colors.rs:381`); `geometry::button_checked` sets no fill there (`src/geometry.rs:1339-1342`), so the gpui toggle keeps upstream's selected fill in that token. Each showcase draws its toolkit's own pressed look, and the colours differ because the connectors' fallbacks do. Copying gpui's derived colour into the egui showcase would draw a colour the theme does not state, and the egui toggle would then disagree with egui's own pressed button, so the showcase keeps reading theme data (M9c B1 item 13 (e)). macos-tahoe is offered on macOS alone. Settle before 1.0 whether the connectors share one fallback for an unstated `button.active_background`.
  *Closed 2026-12-15, no longer true (backlog.md, the sorting of 2026-12-13):* Not reached any more: all seven
      presets state the pressed fill. button.body PRESSED in all 14 snapshots; gpui colors.rs
      `assign_secondary`. macos-monterey's checked fill is the entry at 5863

- [x] [measure 0.8.3] (limits, 2026-12-22: Below scale 1 the names' ground and the line under them end)
      egui-widgets, `date_picker`, the names' ground and line: Below scale 1 the names' ground and the line
      under them end where the rule for the stroker puts them, which no measurement backs. KDE's ends were
      measured at scales 1, 1.25, 2 and 3 (K242, K265, K269), never below 1. At exactly 1 the calendar follows
      KDE's sum of the cells (`short_at_one`); at every other scale, below 1 too, it ends them half a pen
      inside the table's right edge on the device pixel nearest (design-device-pixel-rules §1), which may be
      one device pixel off KDE's there. Crate: egui; size S; checked: K265, K269 (scales measured); the test
      `the_names_ground_and_line_end_where_kdes_do` at 0.75; release in the sorting: -. Entered for 0.8.3, the
      KDE release: what a measurement must settle is settled before its release (the rationale's C14).
      kde-more.md K334 (51a324c7c) measured the names' ground and line at 1, 1.25, 1.5 and 2, not below 1.
  *Closed 2026-12-23, fixed (the ruling on scales below 1, part 2 §5, and its amendment 3):* 2a65f75fb: at 1 and
      above the end is K334's (column j while j + 0.5 <= s × E), in place of `short_at_one` and the stroker's
      rule; below 1 the row is Qt's layout of KDE's recorded cells (K382 to K387, K400), each cell's fill at
      alpha 1 and its pen and line at alpha s on their device pixels, the table's span cut, and below 0.5 the
      line on ceil(s × (top + 23)) − 1 (K424, K425). Tests `from_one_up_the_names_end_on_kdes_last_column`
      (160 tables at 1 to 2), `below_one_the_names_row_lays_kdes_cells` (638 readings at 0.9 to 0.2, 250,024
      columns), `below_half_the_line_lies_on_kdes_row` (72), `below_one_the_calendar_paints_the_names_layers`.
      What is left: limits.md's rows of 2026-12-23 (the tie columns, class F and M). Since fd166c7f3 the pen
      and the line are laid at the coverage Qt blends them at, c / 255 with c = trunc(255 × trunc(256 s) /
      256), not at s (test `below_one_the_pen_and_line_blend_as_qts`), and since 193e595bb the line below 0.5
      lies on ceil(s × (top + 23)) − 1 by KDE's table 167 high, which the calendar lays its rows at.

- [x] [measure 0.8.3] (limits, 2026-12-23: Below scale 1 a seam column on a tie of Qt's doubles where both builds
      of Qt agree) egui-widgets, `date_picker`, the names' ground and line: Below scale 1 a seam column on a tie
      of Qt's doubles where both builds of Qt agree is not where the fused model puts it. In 23 readings (12
      listed in limits.md's row, at 0.7 and 0.75) both builds give one ground share and the fused model another
      (K422, kde-more.md; the draft row in kde-measure/batch/f1f5-rows.md). A clean-room description of Qt's aliased fill
      is being made; one port in native-theme follows, beside `indicator_passes`, and the calendar then calls
      it. Crate: egui, native-theme; size M; checked: K422; the columns are `?` in the fixture of
      `below_one_the_names_row_lays_kdes_cells`, not compared; release in the sorting: 0.8.3. Entered for
      0.8.3, the KDE release: what a measurement must settle is settled before its release (the rationale's
      C14).
  *Closed 2026-12-23, fixed (the clean room's description of Qt's aliased fill, D10):* cd748f248 adds
      `native_theme::qt_aliased_rect`, the port (all 93 vectors exact, the 16 unfused ones not returned, test
      `every_vector_is_qts`); 8861ea2d4 fills each names' cell through it. Every tie column KDE read is exact
      at KDE's table height, which the calendar lays its rows at below 1 where the probes read it (193e595bb,
      `row_height`; at rows of 24 the review of round 2 found sixteen columns wrong, test
      `the_rows_height_decides_kdes_tie_columns`): the 23 readings where both builds agree, the 26 where the
      fused edge model gave PyPI's build's value, K387's six check cases and P21d's 0.3 296@0 column 88; the
      fixture's 28 `?` tie columns hold the probes' readings, and P10's 108 readings at 0.5 and 0.75 are
      added. Test `below_one_the_names_row_lays_kdes_cells`: 692 readings, 260,326 columns (before 638 and
      250,024); with the edge model 31 columns wrong. What is left: limits.md's class M row of the scales and
      the rows' heights below 1 the probes did not read.
- [x] [error 0.8.3] (limits, 2026-12-23: A mnemonic's line takes Noto Sans 10's baseline fraction under every
      face and size) egui-widgets `menu::mnemonic`, `Marked::underline`: the band is core's
      `fonts::qt_mnemonic_line` for the label's face and size, under Qt's unrounded baseline, which egui does
      not hand on; the crate puts it 0.0469 past the glyphs' row, Noto Sans 10's (K639), where other faces and
      sizes end in other fractions (K671); and draws no line where the core refuses the face or the band
      (K674). Crate: egui-widgets; size S; checked: K639, K667 to K674, the tests `a_titles_line_is_qts`,
      `an_entrys_line_is_qts` and `a_titles_line_from_right_to_left_lies_under_its_letter`; release in the
      sorting: 0.8.3.
  *Closed 2026-12-23, fixed (egui round AD, after core round 40's `fonts::qt_line_ascent`):* 89788e043 lays
      the baseline at the label's face's ascent (`native_theme_egui::fonts::line_ascent`, K672) below the top
      of the row the galley is laid at, unrounded, whatever device row the glyphs stand on (K673), and the band
      in the face the marked character is drawn in (K640). Tests
      `the_line_s_ascent_and_face_are_the_label_s_and_the_mark_s`, `a_titles_line_is_qts`,
      `an_entrys_line_is_qts`, `an_entry_whose_mark_ends_it_is_cut_at_its_whole_pixel_rect`; they prove the
      wiring under egui's own face (the repository holds no Noto Sans), the core's tests the figures.
- [x] [error 0.8.3] (limits, 2026-12-23: Below scale 1 a line thinner than a device pixel round a rounded frame,
      a circle or a path is egui's antialiased line at Qt's whole pass) native-theme-egui `pixels::thin_strokes`:
      Qt's thin drawer lays such a line over two pixels across it, 255 − f and f of its whole pass; the plugin
      hands epaint a curved line one device pixel wide at the whole pass, which epaint feathers by its own rule;
      the straight sides of an antialiased frame too (K162), only an aliased straight line (rule PEN) is exact.
      Run: core's passes (`qt_thin_pen_path`) on the logical path per device pixel, Qt's 8-bit composite where
      the ground is known and opaque (round AB item 2, its rest). Crate: egui; size M; checked: K416, K440, the
      ruling on G1's pen; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AD item 5, review AB S2):* 60f039f89 lays a rectangle's, a circle's and
      a solid path's thin line as core's passes on the line's logical centre line in the viewport
      (`pixels::qt_line`), each device pixel the line's colour at the passes' folded coverage, the core's way
      over a ground the plugin does not know (`QtThinPen::coverage`); a line segment, aliased in Qt, stays one
      device pixel at the whole pass. Tests `a_frame_s_thin_line_is_qt_s_passes_over_two_pixels` (K162's pass
      181 at 0.8), `with_an_atlas_a_line_thinner_than_a_device_pixel_is_one_row`. What is left: limits.md's
      class E row of a path's flattening and the ellipse's and Bézier's lines.

- [x] [error 0.8.3] (limits, 2026-12-23: Below scale 1 a list row's hover box and a list's focus rect are
      cut to the row's span) native-theme-iced src/paint.rs, `pen_ring`: Below scale 1 a list row's hover box
      and a list's focus rect are cut to the row's span, not to the item's rect. Probe G9 recorded what KDE
      draws: each frame at a fixed logical place, its pen and fill cut by the painter's clip snapped to device
      pixels. A row's hover box (KG-9.2, K310) is cut to the item's rect, from the box's left edge to the
      viewport's right, where the connector cuts it to the row's whole width: at 0.9 the pixel left of the box
      shows the pen KDE leaves out. The focus rect (KG-9.1, K267) is cut to the item's rect less 1; its light
      pen is Base, so it shows only dark. K167's side line (KG-9.3) is drawn as KDE does; K316 is Qt Quick's,
      which the connector does not follow (its combo box is K254's). Crate: iced; size S; checked: probe G9,
      `out_g9_fit.txt` (KG-9.1, KG-9.2); P21c's `out_p21c_frames.txt` (K391); release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (f15f8edd4):* a list's and a side bar's row highlight (K310's hover box) and
      focus rect (K267) are cut below scale 1 to the item's rect less 1 on each side, snapped, as KDE's
      `QListView` clips them (KG-9.1, KG-9.2); a table's cells keep the cell's rect (KG-8.1). Test
      `below_one_a_rows_hover_box_is_cut_to_the_row_less_one`.

- [x] [toolkit] (limits, 2026-12-23: Without a `window_scale` round the bar, a key a bar's open menu does not take is used up, not passed on to the window)
      native-theme-iced `widgets::menu`, `scale::pass_by_menu`: `[toolkit]`: KDE's open menu of a menu bar passes a
      key it does not take on to the bar and the window, not to the focused widget (core's `PassOn`: K580, K605,
      K608, K682); iced 0.14 hands an uncaptured overlay event to every widget, a focused `text_input` typing it,
      so the connector passes it on only where a `window_scale` wraps the window's widgets and keeps it from them;
      elsewhere the menu uses it up. Ask iced for a way to send an event past the widgets to the application.
      Crate: iced; size -; checked: the tests `a_key_a_bar_s_open_menu_does_not_take_goes_on_to_the_window`,
      `a_title_s_alt_letter_in_an_open_menu_reaches_not_the_application`; release in the sorting: closed when
      iced can send an event to the application alone.
  *Closed 2026-12-24, no longer a limit (iced round 41):* probe Q25 (KQ-25.2) found that KDE fires no shortcut
      with such a key and the focused field types nothing, so the menu uses it up under every wrapper, as KDE's
      (test `a_key_a_bar_s_open_menu_does_not_take_reaches_nothing`); `scale::pass_by_menu` is gone; a window's
      own key handler, which KDE's would reach, is the new `[toolkit]` (A key a bar's open menu does not take
      reaches no key handler of the application); the row is D.

- [x] [error 0.8.3] (limits, 2026-12-23: A menu of `panel` takes no mnemonic and no key)
      native-theme-iced `widgets::menu::panel`: KDE's context menu takes letters as a bar's menu (K643) and its
      keys move its current row (K573 to K578); a `panel` in an application's own `iced_aw` bar or context menu
      is not wrapped by the connector's bar, so no key reaches its rows. Crate: iced; size M; checked: probe
      Q19 (K643); `Titles` and `Delayed` wrap `bar` and `mnemonic_bar` alone; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 41, d1e671bac):* `panel` stays a bar's menu, its doc saying that its keys
      and letters are led by the connector's bar and that in an application's own `MenuBar` no key reaches its
      rows; a context menu is `widgets::menu::context`, its keys a bar's menu's and its letters
      `fonts::mnemonic_in_context_menu`'s with the window bar's titles (K643), the showcase's context menu on it
      (tests `a_context_menu_takes_its_letters_and_keys_as_kdes`, `a_context_menu_s_click_and_ids_are_a_bar_menu_s`);
      the row is D. A row's submenu in a context menu is the new `[error 0.8.3]` (A row of `context` opens no
      submenu).
- [x] [error 0.8.3] (limits, 2026-12-24: A thumb's corner wider than half its side is drawn as a circle of half
      the side, where KDE's is a quarter ellipse cut on that axis alone) gpui's scroll bar thumb: kde-breeze's
      corners 4.5005 on an 8 px thumb end in FP2's quarter ellipses (core commit 9ddba2321, `CornerRadius`'s
      doc); `widgets/frame.rs` scaled all radii by one factor and its quads and paths took one radius per
      corner.
  *Closed 2026-12-24, fixed:* gpui's f93a6c16d (round 25): `RoundBox` and the shadow mesh's `DeviceBox` take
      two radii per corner, cut per axis, and a frame with a quarter ellipse draws its fill and line as
      paths; tests `the_scroll_bar_thumbs_corners_are_qts_quarter_ellipses` (against core's
      `QtPath::rounded_box` and `rounded_rect`), `an_elliptic_corner_covers_its_area`. gpui-component's own
      scroll bars are limits.md's class U row "gpui-component's scroll bar thumb's corners".
- [x] [error 0.8.3] (limits, 2026-12-24: The gpui dialog's panel is centred on device pixels, not by the overlay
      dialog placement) native-theme-gpui `overlay/centred.rs`, `Centred`: the panel was placed by Kirigami's
      rounding where `dialog.placement` is `Centered`, not where `layout.overlay_dialog_placement` is
      `RoundedHalfUp` (core round 44), the spare room read on device pixels before it was halved (K412, K408).
  *Closed 2026-12-24, fixed:* gpui's c685199e6 (round 25): `overlay_place` takes Kirigami's place in the
      overlay `r(r(s × L) / s)`, `overlay_start` starts the box where its line ends at the fill
      `ceil(s × (x + 1))`; tests `the_overlay_place_is_k412s` (K269 (3) at 0.75 and 0.5),
      `a_centred_panel_stands_on_a_whole_pixel_the_half_rounded_up`. The box's start on a whole device pixel
      is limits.md's class U row "the panel's start at a fractional scale".

### gpui: the splitter renderer into the connector

- [x] [error 0.8.3] (backlog 5573) The gpui showcase paints its splitters with a renderer of its own that follows `splitter.divider_width`, `divider_color` and `hover_color` (`examples/showcase-gpui/demo.rs`, `resize_handles`); gpui-base's own line is 1px. Move it into the connector as a public renderer an application can install.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* the handle API is public: gpui-base 0.8.0's
      crate root exports the `ResizeHandle` type beside `resize_handle`,
      `ResizeHandleContext` and `ResizeHandleRenderer` (`lib.rs:161-165`,
      `resizable/mod.rs:10-13`), where 0.7.3 re-exported the handle module
      `#[doc(hidden)]` and left `ResizeHandle` out of the root, so a
      connector renderer is installed on public API:
      `ResizablePanelGroup::with_handle_appearance` (`resizable/panel.rs:56`)
      or `ResizeHandle::with_appearance` (`resizable/resize_handle.rs:181`).
  *Closed 2026-12-24, fixed:* 8f77c6830: the renderer is the connector's and public: `widgets::h_resizable`,
      `v_resizable` and `splitter_handle` draw `splitter.handle` `divider_width` thick in gpui-base's resize
      handles; test `a_groups_line_has_the_themes_width_and_colour` (`widgets/tests/splitter.rs`). The handles
      gpui-component draws inside its own widgets (`Settings`' divider, a dock's outer edge) are backlog 5523's.

### gpui showcase: the expander header does not grow above text scale 1

- [x] [error 0.8.3] (backlog 5634) The gpui expander header is `expander.header_height` tall at every text scale: `geometry::accordion_title` sets `.h(px(e.header_height))` (`connectors/native-theme-gpui/src/geometry.rs:755` at 5de1f8b1) without `with_height_rule` (`:204-213`), and the gpui showcase lays that refinement on each title row (`connectors/native-theme-gpui/examples/showcase-gpui/demo.rs:6822`, `:6892`), so above a text scale of 1 a scaled title can overrun a header that stays the stated height. The controller's ruling of 2026-10-23 (M9c T6b) gives a stated `expander.header_height` the one rule every stated row height takes (ledger M9-150, `rows::scaled_height`): at a text scale of 1 or less the stated height; above 1 at least the scaled line box at `defaults.line_height`, rounded up, plus the header's own padding. The egui connector, its widgets crate and its showcase follow it since M9c T6b (76330fee, ea152e84, ab6463cd). In gpui it is `with_height_rule` on `accordion_title`, as `list_item` and `menu_item` take it.
  *Closed 2026-12-24, fixed:* 7ba4486c5: `widgets::Expander`'s header is at least its stated height and grows
      with its text (test `the_header_grows_with_the_text`, `widgets/tests/expander.rs`: text scales 1, 1.5 and
      2.25 under kde-breeze), and `geometry::accordion_title` on gpui-component's own `Accordion` lays the
      stated height as a least height (`min_h`, `h_auto`).

### Closed items from 0.8.0's presets: values and their sources (2026-11-24)

- [x] [error 0.8.3] (backlog 6015) kde-breeze states two line boxes for one 10 pt font: `typography.body` states
      `line_height` 18.133 px, 1.36 × 10 pt before whole-pixel rounding (`line_height_px` in
      `native-theme/src/presets/kde.rs`, 0.7.2's text-scale rule), and a widget's label built
      from it (`label()`) drops the line height, so connectors take 1.36 × the rounded 13 px =
      17.68 px (`docs/archive/v0.8.0-spec.md` §4 `Typography`, §5 "A text part's
      `line_height`"). Both follow the spec; the spec gives one font two line boxes. Settle by
      measuring Qt's line box for a 10 pt Noto Sans QML `Label` and a Qt Widgets label under
      `org.kde.desktop` (as `docs/platform-facts.md` §2.1.1's font evidence was taken); if it is
      the rounded size, `line_height_px` multiplies the rounded size and §4 says "after".
  *Closed 2026-12-24, fixed (2adcf160f):* every kde-breeze text style and widget text part states Qt's text
      line, whole logical pixels, 18 for the body and 15 for the caption at their fonts (kde.md D37 corrected,
      kde-more.md K173 to K176, measured), so one font has one line box (test
      `every_text_style_states_qt_s_text_line`). The spec's rule (`docs/archive/v0.8.0-spec.md` §4) gives a line
      height only where the source states none, so it does not reach these.

### Closed items from Model: the part of a check box its focus ring surrounds (2026-11-24)

- [x] [error 0.8.3] (backlog 5875) Breeze draws a keyboard-focused check box's or radio button's band around the
      indicator alone, not around the label (*platform-facts: which part of a control the
      focus ring surrounds*, the issue #4 note, from `breezestyle.cpp` at Breeze f0b1d753), where
      the egui connector rings a check box's, a radio button's and a slider's whole response
      (the same entry); adwaita and windows-11 ring the box of the indicator and its label,
      which `CheckboxParts` has no part for (*0.8.0's platform units: what has no source yet*,
      the **adwaita** focus-ring item and its **windows-11** paragraph). The model has a
      per-part `PartStyle::focus`, which adwaita states on the primary button, the switch, the
      slider thumb, a segment and the expander header (8e78e9d0c) and no preset on a check box
      or a radio button: no field says which part of a check box or a radio button the ring
      goes around, so a connector cannot draw Breeze's indicator ring and its neighbours'
      whole-control ring alike. Whether a stated `checkbox.indicator` focus is that field, or
      the model needs a part for the whole control, is to be settled with the facts question
      above and the platform-units item, and then stated per platform from its source.
  *Closed 2026-12-24, fixed for KDE (kde-breeze 7a066f977; core round 50, the review of round 49, S6):* the
      facts question above is backlog 558, closed for KDE in core round 49: Breeze rings the indicator, the
      circle and the handle alone (kde-more.md K139), and kde-breeze states the ring on `checkbox.indicator`,
      `radio.indicator` and `slider.thumb` (test `the_focus_rings_the_indicator_and_the_handle`): a stated
      part's focus is the field that says which part the ring goes around. What is left stands in docs/todo.md
      as `[error 0.8.3] (backlog 5875)` (the egui connector's whole-response ring) and `[error 0.8.4] (backlog
      5875)` (adwaita's and windows-11's whole-control ring).
- [x] [error 0.8.3] (backlog 5875) The egui connector rings a check box's, a radio button's and a slider's whole
      response (as this entry found it on 2026-11-24, not read again in core round 50), where kde-breeze states
      Breeze's band on `checkbox.indicator`, `radio.indicator` and `slider.thumb` alone (kde-more.md K139; its
      KDE part closed in docs/archive/todo_closed.md). Crate: egui; size S; checked: the test
      `the_focus_rings_the_indicator_and_the_handle` (the KDE preset's tests); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AF, on merging core round 50):* fdf0522a5 (E11) rings the box of a check
      box and the circle of a radio button as egui painted them, and the knob of the crate's `Slider` and
      `RangeSlider`, where the theme states the ring on `checkbox.indicator`, `radio.indicator` and
      `slider.thumb`, and the whole widget where it states none. Tests `the_indicator_is_ringed_and_not_its_label`,
      `a_slider_s_knob_is_ringed`, `a_slider_without_a_knobs_ring_is_ringed_whole`,
      `a_widget_without_a_ringed_indicator_is_ringed_whole` (egui-widgets `tests/focus_ring.rs`).

### Closed items from Markdown: inline code, list markers and blockquotes in the model

- [x] [error 0.8.3] (backlog 5481) gpui-component 0.8.1's `TextView` takes refinements for its
      inline code, its list markers and its blockquotes:
      `TextView::inline_code_style`, `list_style` and `blockquote_style`
      (`text/compat.rs:114`, `:121`, `:127`). The model states none of them,
      so the connector passes none, and the gpui showcase's TextView panel
      names inline code's fill, gpui-component's `accent`, as this gap. What
      exists: the connector already feeds `defaults.mono_font` as
      `mono_font_family` (`connectors/native-theme-gpui/src/config.rs:62` at
      3987442e), which gpui-component projects into gpui-base's mono token
      (`theme/mod.rs:595`), the family inline code falls back to (gpui-base
      0.8.1 `text/node.rs:2760-2766`). What is missing: `docs/platform-facts.md`
      has no rows a value could come from, and these are not platform
      controls.
      *Core round 49 (2026-12-24):* KDE's code in rich text is measured (kde-more.md K192): a fenced block, an
      indented block and inline code are the fixed font on the view's own background, with no fill and no frame.
      KDE's list markers and blockquotes are not measured. Whether the model carries rich text's look at all (a
      widget of its own with code, list-marker and quote parts, or no field and the connector clearing
      gpui-component's code fill) is a model design choice not made yet.
  *Closed 2026-12-24, settled by the maintainer's option (a) and fixed for KDE (63b7473ac):* the model carries rich
      text as a widget, `ResolvedTheme::rich_text` (`RichTextWidget`: `code`, `code_label`, `bullet`, `number`,
      `number_align`, `list_indent`, `bullet_gap`, `quote`, `quote_label`; `RichTextPatch`, the theme-file table
      `widgets.rich_text`). kde-breeze states Qt's Markdown view as probe Q31 measured it (kde-more.md K192, K743 to
      K746): inline code the monospace slot (Hack) in Text with no fill and no frame; a 6 px disc in Text, 3 before
      the text; numbers in the body font aligned at their end; items and quotes 40 in, a quote 40 from the right
      too, with no line and no fill. The tests `rich_text_is_qt_s_markdown_view`, `a_patch_states_rich_text`,
      `a_theme_file_states_rich_text`. Left, in docs/todo.md: the gpui connector's reading of it
      (`[error 0.8.3] (backlog 5481)`), the other desktops' values (`[error 0.8.4]`) and the phones'
      (`[error 0.8.5]`).
      *Core round 51 (2026-12-24), the review of round 50 (M1, S3):* the KDE part was closed with parts left
      unfiled, now filed in docs/todo.md: the egui and the iced connectors' reading of it (`[error 0.8.3] (backlog
      5481)`), and what Q31 did not read as `[measure 0.8.3]` entries with their limits rows: the end of the
      numbers' column, the bullet's size and gap at another font, right to left, nested lists. The bullet's corners
      are `Corners::pill()` and inline code's side padding 0 (K746), the test `rich_text_is_qt_s_markdown_view`.
- [x] [error 0.8.3] (backlog 5481) The iced connector does not read `ResolvedTheme::rich_text`: the iced showcase
      draws Markdown with inline code and lists (`markdown::Settings`, `MARKDOWN_SAMPLE` in
      `connectors/native-theme-iced/examples/showcase-iced.rs`) in iced's own look. Pass `code`/`code_label`, the
      bullet, the numbers and the quote into its Markdown style and settings where iced takes them, iced's own
      where a part is unstated, and name what iced cannot take. Crate: iced; size S; checked: core round 50's
      widget, the test `rich_text_is_qt_s_markdown_view`, the review of core round 50 (M1); release in the
      sorting: 0.8.3.
  *Closed 2026-12-24 (iced round 45, 99fbfaa9e and the showcase's commit):* `widgets::RichText` (feature
      `markdown`) draws the bullets, the numbers and the quotes as `rich_text` states them and `RichText::style`
      lays `code`'s box and `code_label`'s font and colour over a `markdown::Style`, iced's own where a part is
      unstated; the showcase draws its Markdown with it, its sample holding a numbered list and a quote, and its
      Widget Info names the parts; what iced cannot take is named in the README's Limits (inline code's size, the
      paragraph's) and in the viewer's documentation (iced lays a document left to right alone).
- [x] [error 0.8.3] (backlog 5481) The egui connector does not account for `ResolvedTheme::rich_text`: the test
      `roles_are_the_widget_fields_of_resolved_theme` (`connectors/native-theme-egui/src/roles.rs`) compares the
      resolved theme's widget fields with `Role::all()` and `WIDGETS_WITHOUT_A_ROLE`, which holds no `rich_text`, so
      it fails once core's widget is merged. Give `rich_text` a role that reads its parts where egui draws rich
      text, or a reason row in `WIDGETS_WITHOUT_A_ROLE` naming what draws it. Crate: egui; size S; checked: core
      round 50's widget (63b7473ac), the review of core round 50 (M1); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AG, from the audit of round 58):* `WIDGETS_WITHOUT_A_ROLE` holds a
      `rich_text` row with its reason; test `roles_are_the_widget_fields_of_resolved_theme`, run green. What egui
      does draw of rich text, its inline code, is a new entry under the egui connector (`visuals.code`).

### Closed items from 0.8.0's readers: what 0.7.2 did not read (2026-11-24)

- [x] [error 0.8.3] (backlog 5915) The KDE reader guesses the scheme from `[Colors:Window] BackgroundNormal` where
      kdeglobals states none (`window_background_is_dark` in `native-theme/src/kde/mod.rs`):
      BT.601 luma below 128 is dark. The coefficients are ITU-R BT.601's; the threshold of 128
      has no cited source. Find KDE's own rule (KColorScheme, Plasma's dark-scheme test) and
      cite or replace it.
  *Closed 2026-12-24, fixed (e1833da87):* one dark-or-light rule, the KDE reader's: `kde/mod.rs`
      `window_background_is_dark` calls `kde_color_scheme`, `qGray` below 192 (`DARK_BELOW`; kde-more.md K103:
      Plasma's own test), with KConfig's colour forms; the BT.601 luma below 128 is gone (test
      `detect_and_the_reader_agree_at_the_threshold`).

### Closed items from KDE: what 0.8.0's KDE unit left open (2026-11-23)

- [x] [error 0.8.3] (backlog 5727) The `kde-breeze` builder of the 0.8.0 model (`native-theme/src/presets/kde.rs`) states issue #4's
      `L1`–`L5`, `S1`, `S2`, `S4` (in a view without the focus) and `Z1`/`Z2`, with the sources its comments cite.
      Left, each without a source in what was gathered:
      - **L4**, beyond the row padding of 7 / 3 px: Breeze shrinks the inset for long text; the first row has an extra
        top margin; a framed view uses 6 px instead of 7; a table has no vertical padding; an icon's inset in a row is
        not settled (Breeze cites a Qt quirk not found in `qcommonstyle.cpp` v6.11.0).
      - **S3 under another colour scheme**: the focused view's handle is stated for Breeze's own colours only
        (#b1d9ef / #2a546b, measured); `docs/platform-facts.md` §2.8's `focusColor()` rule does not reproduce it.
        *0.8.1 (2026-12-01):* settled, derived (09ccf52db). Measured on Breeze 6.8.3
        (`docs/evidence/breeze-offscreen/2026-12-01/`, `scrollbar_*.txt`, `analysis.txt`), the focused view's handle
        with the pointer off the bar is View's `DecorationFocus` from 1.0, times 0.7 off the bar, overlaid at 0.5 over
        `Window`: #b1d9ef / #2a546b to the byte, and #eaa3a3 on a scheme of its own (`cfg-custom`); with the
        decorations custom in `[Colors:View]` alone the handle is the custom one's, in `[Colors:Window]` alone
        Breeze's blue's. `kde-breeze` derives it (`SCROLLBAR_FOCUSED_HANDLE_ALPHA` 0.35, `derive()`) from the window's
        and the focus colour in force, under a palette, an accent and the system's colours where the system states
        both, and keeps the plain handle where it does not; §2.8's handle cell gives the chain.
      - **S4 in the view that has the focus**: no source states the handle there while the pointer is on the bar.
        *0.8.1 (2026-12-01):* settled, derived (09ccf52db). Measured (the same folder), it is the focus colour's
        chain at the factor 1, overlaid at 0.5 over `Window`: #96cfed / #2f6888, #e88890 on the custom scheme, with
        the focus colour's outline. `kde-breeze` states it as `scrollbar_thumb_focused_bar_hover`, derived as `S3`,
        in a `HOVER_WITHIN` rule outside `UNFOCUSED_VIEW` that keeps the focus pen (`scrollbar()`).
      - **L2's fill**: one 8-bit step from the measurement in both schemes; not explained.
        *0.8.1 (2026-12-01):* explained, not changed (09ccf52db). Qt holds the Inactive `Highlight` in 16 bits (not the
        8-bit #c2e0f5 / #1b4155) and composites it at 0.3 in 16 bits, which gives the measured #ecf5fb / #16232b
        (`docs/evidence/breeze-offscreen/2026-12-01/`, `l2_qt.txt`); through `kcu_overlay` the stored 8-bit colours
        give #edf6fc in light, one step, and #16232b in dark, exact, and the 16-bit Highlight at 0.3 gives both
        exactly (`l2_recompute.txt`). No value changed; `docs/issues/0004_kde-leftovers-rationale.md` notes it.
      - **S1 for a horizontal bar and under right-to-left**: from Breeze's source only, not measured.
        *0.8.1 (2026-12-01):* settled, measured (`docs/evidence/breeze-offscreen/2026-12-01/`, the `S1 …` lines of
        `scrollbar_*.txt`): the 1 px line is a vertical bar's column `x = 0` from left to right and `x = width - 1`
        from right to left, and a horizontal bar's top row in both directions, in `Text` at `frameContrast` over
        what lies behind the bar. `kde-breeze`'s `scrollbar()` cites it (09ccf52db), §2.8's track cell too; no value
        changed.
      - `MotionPreference::Reduced`: no KDE source states a policy; it changes nothing.
      - Plasma's `TintFactor` and `TitlebarIsAccentColored` (`[General]` of kdeglobals) are not read, so an explicit
        accent runs without tint and without an accent-coloured title bar (Plasma's code defaults).
        *0.8.1 (2026-12-01):* stays open, the text above corrected: Plasma's `applyScheme()` reads the two options and
        the colours before tinting from the colour scheme file that `[General] ColorScheme` names; `kdeglobals` holds
        its tinted results, and whether it carries the two keys is not established. Applying an explicit accent as
        Plasma does needs the reader to read the scheme file. Deferred
        (`docs/archive/todo_v0.8.1_gpui-kit-0.12.0-rationale.md`, K14).
      - A palette does not recolour the Button colour set, `BackgroundAlternate`, or the preset colours the system
        path never replaces (the same holds for a non-Breeze system scheme in 0.7.2).
      - Citations in `kde.rs` (`scripts/check_preset_citations.py`, 2026-11-23): 416, of which 284 cite
        `platform-facts.md`, 128 are `0.7.2 kde-breeze.toml (uncited)`, 4 other; the uncited ones are unverified.
  *Closed 2026-12-24, fixed (9ca7a101b, fb8324bee, 47321a02d, b7292aa6e, 84a7cc6e8; the citations 180baafd2):*
      the three parts S §3.3 gives ("Backlog 5727 holds three unlike things") are built. (a) Item views: a framed
      view's row, its text 6 from the cell's side and its highlight's margin 1 (kde.md D42, kde-more.md K150); a
      table's cells padded 2 and 6 in rows of 30 (K152); a row's icon 5 from the side and 7 before the text, its row
      2 px higher (`ListWidget::icon_inset`, `icon_text_gap`, `icon_room`; K153, K154, K309) (tests
      `a_list_row_s_icon_and_a_table_s_cells_are_breeze_s`, `a_framed_list_s_rows_stand_where_breeze_draws_them`,
      `a_row_s_content_is_inset_by_the_margin_breeze_s_padding_and_qt_s_text_margin`). An unframed view's first row
      one pixel taller (K150) and the text inset that gives way for a long text (K151) are not taken, as no field
      holds them (S §2.6; `docs/value-findings.toml`, the `[[not_taken]]` of "KDE K150" and "KDE K151"). (b) An
      explicit accent over a scheme whose file has `TintFactor` or `TitlebarIsAccentColored` is laid into that file
      as Plasma's `applyScheme` lays it (K155 to K158; Breeze's own files have neither key, K159) (tests
      `an_explicit_accent_is_laid_into_the_scheme_s_own_file`, `a_tinted_file_tints_its_own_inactive_title_bar`,
      `the_legacy_title_bars_take_the_accent_as_plasma_writes_them`). (c) A palette's Button set is `surface_bg`
      with `foreground`, the alternate rows their background mixed 4 % towards `foreground` (test
      `a_palette_recolours_the_button_set_and_the_alternate_rows`). `presets/kde.rs` cites every value: no
      `(uncited)` is left (N3, 180baafd2). `MotionPreference::Reduced` changes nothing, as no KDE source states a
      policy (the module text says so).

### iced: a PickList cuts a long label without an ellipsis, and its menu rows run out of the menu

- [x] [error 0.8.3] (backlog 5657) iced 0.14's `PickList` has no ellipsis and no wrapping setter (its public builders, iced_widget 0.14.2 `src/pick_list.rs:191-323`; no text ellipsis in iced_core 0.14.0, whose `text::Wrapping` is `None | Word | Glyph | WordOrGlyph`, `src/text.rs:179-193`). A label longer than the control is cut silently. The selected text is laid out one line tall with `Wrapping::Word` in the control's width less its padding, and only the first wrapped line is drawn. That room runs under the arrow, which is right-aligned at the right padding (`pick_list.rs:636-684`), so a long word or a line that fills the room has its last letters drawn under the arrow. The menu's rows are laid out at unlimited width (`bounds: Size::new(f32::INFINITY, ..)`, `src/overlay/menu.rs:557-575`), and while the menu does not scroll they are clipped only to the window's viewport, so a long row runs out of the menu and across whatever lies beside it; with more rows than fit it, its `Scrollable` clips them to the menu (`src/scrollable.rs:1186-1187`). Found in M9c CI2 (2026-10-24) under `scripts/run_in_runner_env.sh`: the iced showcase's Icon theme menu showed the system row's 335-character text across the content panel. Since then, short labels remove the case in practice: `IconSetChoice::System` reads `system (unavailable)` where the detection fails, and the reason is the drop-down's hover text and the Icons page's note. The case can still happen with an installed icon theme whose name is longer than the drop-down. Settle before 1.0: cut the label in the showcase itself, measured with iced's `Paragraph` at the picker's font, size and shaping in a room that leaves the arrow out and ended with "…", so the menu's rows are cut too; or ask iced upstream for an ellipsis or a wrapping setter on `PickList` and its `Menu`.
  *Closed 2026-12-24, fixed (ea5014f3f):* `widgets::DropDown` cuts a long label with "…" in the room the arrow leaves,
      and the showcase draws its drop-downs with it (test `a_long_label_ends_in_an_ellipsis`); iced's own `PickList`
      keeps the limit, as the README says.

### iced: a drop-down's highlighted first or last row paints over its frame

- [x] [error 0.8.3] (backlog 5661) iced 0.14 draws a `PickList`'s or a `ComboBox`'s drop-down as its
      panel and frame, then its rows over them in the same bounds, the first row at
      the top edge and the last at the bottom (iced_widget 0.14.2
      `src/overlay/menu.rs:312-330`, `:535-540`), and insets a highlighted row by the
      frame's width on the left and the right only (`:546-547`, in the row's quad,
      `:542-553`, which `:550` rounds with the panel's radius): a highlighted first
      or last row covers the frame's top or bottom line. Since 0.7.1 the connector's
      `styles::menu` frames the drop-down in `popover.border`, so the line exists on
      every bundled preset but material-3; `overlay::menu::Style` has no row inset,
      so the connector cannot change it. Read from the code, not rendered.
  *Closed 2026-12-24, fixed (ea5014f3f):* `widgets::DropDown` and `widgets::ComboBox` keep a highlighted first or last
      row inside the list's line (test `first_and_last_row_highlighted_leave_the_frame_whole`); iced's own `PickList`
      and `ComboBox` keep it, as the README says.

- [x] [error 0.8.3] (KDE K269) The iced connector's dialog (`widgets::Dialog`, `dialog_header`) centres the
      title beside the close button by Kirigami's rule under every preset, as the gpui entry above. Crate: iced;
      size S; checked: core round 54's field, the code read; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 45, dd587ccc1):* `dialog_header` and `widgets::Dialog` lay the title beside
      the close button by Kirigami's rule (whole pixels, the odd one above, the header's height rounded up) only
      where the theme states `dialog.title_placement` `RoundedHalfUp`, else at the exact half, as iced centres
      (test `dialog_headers_title_is_kirigamis_only_where_stated`).
  *Reopened by review 45 (M1) and closed again 2026-12-24 (iced round 46):* the title's place took
      `ceil((b − h) / 2)` on a fractional height, which K754 refutes; `title_down` now lays it `r((b − h) / 2)`,
      `r(v)` being `floor(v + 0.5)`, the same as `ceil((b − ceil(h)) / 2)` (tests
      `a_title_of_a_fractional_height_lies_as_k754_read`, the 25.5 case of
      `dialog_headers_title_is_kirigamis_only_where_stated`).

- [x] [error 0.8.3] (KDE K715) The iced connector (`body`, `Fitted::paint`, `paint_cell`) does not read
      `ListWidget::selected_edge_fill`, as the gpui entry above (the query `(query, scale, edge, cover)`): it
      draws the plain fill, right for an even row and up to 23 steps off in one channel for an odd one (K747).
      Crate: iced; size S; checked: core round 54's query; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 45, becc6e13b):* a table's selected cell, with no grid drawn, paints the
      device row holding each of its edges in `selected_edge_fill(query, scale, edge, cover)`'s colour, the cover
      counted from the window's top with the scroll taken off, a tie at 1/2 the upper row's (a top edge's device row
      the neighbour's, a bottom edge's looked up), the highlight's fill where the list gives none; above scale 1,
      where the theme states the fills, the cells lie on whole device rows (K751). Tests
      `a_selected_alternate_row_s_edge_rows_are_q32_s` (K748's and K751's quoted tints at 0.9, 0.75, 0.6, 1.25 and
      1.5) and `a_scrolled_selected_row_s_edge_rows_are_counted_from_the_window`. Left as core's `[measure 0.8.3]`
      entry states: 0.7's tie (K752), the one-step rows beside an exact device edge (K752), the hovered
      neighbour's cell (K750), the grid on.

- [x] [error 0.8.3] (limits, 2026-12-23: Below scale 1 a selected row's edge device row is the selected
      fill) iced README, Limits, Below scale 1: KDE's table at 0.75 and 0.6 fills the device row holding the
      edge between two rows wholly with the row holding its centre (K508), as the connector now does, but
      a selected row's edge device row reads a lighter tint than its fill (#c5e2f5 at 0.75, #c7e2f5 at 0.6,
      against #c2e0f5), no coverage blend, which the connector does not draw: no formula fits two readings.
      Crate: iced; size S; checked: probe Q6 (K508), probe Q29 (K715 to K717), the test
      `two_rows_parts_below_a_pixel_share_no_pixel`. Build: the tint, from a datum core states (none yet);
      release in the sorting: 0.8.3.
      *iced, 2026-12-24 (probe Q29):* Measured: K715 to
      K717, at 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5, light and dark, focused and not: the edge's device row goes to
      the row holding its centre, a centre on the edge to the upper row; with alternating colours a selected odd
      (AlternateBase) row's edge row reads a lighter tint, by the scale alone and not by how much of the row lies
      in it (unfocused light #c5e2f5, #c6e2f5, #c5e2f5, #c7e2f5, #c7e2f5 at 0.9 to 0.6 against #c2e0f5; the dark
      and focused tints in K715), and at 0.5 no edge lies inside a device row; without alternating colours
      always the plain fill (K716); with the grid on the edge row holds the grid's line, and a list insets its
      selection, so its edge rows never hold the fill (K717). Left: no formula gives the tint from the scale,
      so the connector can draw it only from a datum core states; the centre rule and the plain fill without
      alternation are what the connector draws (K508); whether it gives a centre on the edge to the upper
      row is not checked. Not built in iced round 43.
  *Closed 2026-12-24, merged into the `[error 0.8.3] (KDE K715)` iced entry above and fixed with it (iced round 45,
      becc6e13b):* the tint is core round 54's datum `list.selected_edge_fills`, which the connector reads.

### Closed items from Model: a dialog's title beside its close button (2026-12-24)
- [x] [error 0.8.3] (KDE K269) The gpui connector's dialog header centres the title beside the close button by
      Kirigami's rule (`Centred`, the odd pixel above) under every preset, not where `dialog.title_placement` is
      `RoundedHalfUp`, which kde-breeze alone states (core round 54); gate the rule on the field, the toolkit's
      own centring where it is `None`. Crate: gpui; size S; checked: core round 54's field, the code read
      (`widgets/overlay.rs`, the header's `Centred::new(title, column, false, true)`); release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed:* the header's title is put on whole pixels by Kirigami's rule only where
      `dialog.title_placement` is `RoundedHalfUp` (`DialogLook::title_centring`, `widgets/overlay.rs`), gpui's
      half of the spare room where it is `None`; a placement the connector does not know is reported unmapped.
      Tests `the_title_beside_the_close_button_has_the_odd_pixel_above`, `..._stands_at_k334s_place` and
      `without_the_stated_placement_the_title_takes_half_the_spare_room` (`widgets/tests/overlay.rs`), gpui
      round 26.

- [x] [measure 0.8.3] (KDE K269) Kirigami's dialog title beside the close button at scales 1.25 and 1.5 and at a
      fractional title height (`dialog.title_placement`, `DialogTitlePlacement::RoundedHalfUp`). The rule
      `ceil((b − h) / 2)` below the button's box's top was read at whole heights (18 to 35) at scales 1 and 2 and
      below 1 (K269 (4), K334 (4), K405); K334 (3) at 1.25 and 1.5 is the panel's place, not the title's. At a
      fractional `h` the rule's `ceil` and the half rounded up, `floor((b − h) / 2 + 0.5)`, part (`h` 25.4: 5 and
      4), and egui's text heights are fractional. Probe Q33 (`kde-measure/batch/q33-rows.md`) is measuring both;
      its result goes into the variant's doc, which until then names them not measured (review of core round 54,
      S2). Crate: native-theme; size S; checked: kde-more.md K269, K334, K405, the variant's doc; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 56; test `the_dialog_s_title_at_a_fractional_height_as_q33_read`):* probe Q33
      (kde-more.md K753 to K755) read the title at 1, 1.25 and 1.5, light and dark: for a whole height
      `8 + ceil((34 − h) / 2)` holds at 1.25 and 1.5 as at 1 (K753, 216 of 216); at a fractional height Qt lays
      the title out `ceil(h)` high and it stands at `8 + floor((34 − h) / 2 + 0.5)`, the same as
      `8 + ceil((34 − ceil(h)) / 2)` (K754, 432 of 432 each), while `ceil` on the fractional `h` misses 120 of
      432. `DialogTitlePlacement::RoundedHalfUp`'s doc states both forms and the scales read; the name fits the
      rule on the text's height (review of core round 55, minor 3).

### Closed items from Model: a table header's lines on device pixels (2026-12-24)

- [x] [error 0.8.3] (KDE K721) The iced connector's table header (`widgets/table.rs`: `rule_r`, `cut_to`,
      `section_line_at`, `halved_bottom`, `bottom_line_at`, `above_bottom_line`, `MIRRORED_ONE_RIGHT`) draws
      K721's rule R, the cut to a section's device span and K454's one column right wherever the header's bottom
      line is drawn inside or `list.header_separator`'s fill is stated (iced review 44, minor 4), as the gpui
      entry above; gate them on `list.header_line_placement`. Crate: iced; size S; checked: core round 55's
      field, the code read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 45, 077e784bc):* `TableLook::qt_lines` is `list.header_line_placement`
      `AliasedClipped`; rule R, the cuts to a section's device span, the bottom line laid apart above 1 and
      `MIRRORED_ONE_RIGHT` apply only there; elsewhere a separator stands at its section's trailing edge, uncut
      and not moved, and ends where the bottom line begins (test
      `a_header_with_no_placement_stated_has_no_qt_cut_or_shift`; the K721 and K454 tests pass the placement).
      Review 44's minor 4 entry, merged into this one, closes with it.

### Closed items from Model: Qt's other pixel rules, gated by the data's shape (2026-12-24)

- [x] [error 0.8.3] (KDE K251) The iced connector sizes text by Qt's `QFontMetrics` rules by the data's shape:
      `widgets/drop_down.rs` takes K251's bounding width wherever `combo_box.text_end_room` is stated
      (`look.text_end_room`), `widgets/tab_bar.rs` K257's natural width wherever `typography.font_whole_pixels` is
      `true` (`whole_pixels`); gate them on `typography.text_metrics`, as the egui entry above. Crate: iced; size
      S; checked: core round 56's field, the code read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 45, 077e784bc):* `bounding::qt_metrics` (`typography.text_metrics`
      `QtFontMetrics`) gates K251's bounding width and the whole pixels of 7 x in `widgets/drop_down.rs`, and
      `bounding::whole_pixels` (that and `font_whole_pixels`) the whole pixels of `tab_bar` (K257's natural
      width), `segmented`, `drop_down`'s `multiplied` and `marked`'s `TextLook::line`; `button/spaced.rs`
      `Spaced` takes K257 and K258 only there, else the label's own width and the face's own space
      (`space_advance`'s `qt`), the sites the review of core round 56 added. Tests
      `a_tabs_label_is_its_own_width_where_the_theme_measures_not_as_qt`,
      `a_space_not_asked_as_qt_s_is_the_face_s_own` and
      `a_drop_down_measures_each_text_once_while_its_paragraph_stays`'s case with the datum unstated.

### Closed items from Model: the iced painter's raster rule (2026-12-24)

- [x] [error 0.8.3] (KDE K252) The iced connector draws Qt's thin pen (`paint.rs` `thin_pen`) by a stroke's width
      times the scale, and paints a part's brush and pen by Qt's raster engine (`paint.rs` `qt_part`, through
      `native_theme::qt_fill_path` and `qt_pen_path`; K215, K448) wherever the window's scale is stated
      (`scale::stated`), under every preset, as the gpui entry above; gate both on `layout.raster_rule`. Crate:
      iced; size S; checked: core round 56's field, the code read on `v0.8.3-iced` (core round 55); release in
      the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, 1f08c7a46):* `window_scale_ruled(scale, raster_rule, content)` states
      `layout.raster_rule` beside the scale (`scale::qt_raster`); `qt_part`'s three sites, `own_part`, the pen below 1
      (`pen_ring`, the shadow ring, `side_lines`' pens), `band`, `thin_pen` (focus underline, slider marks, table
      header lines, tab line, separators, grid), `qt_polylines` (the arrows), the cut to a widget's device span and,
      review 45 S2, a table's rows on whole device rows above 1 apply only under `RasterRule::QtRaster`;
      `window_scale` and `window_scale_at` state none and iced draws its own (tests
      `a_theme_with_no_raster_rule_gets_iceds_own_pixels`, `above_one_rows_lie_on_device_rows_only_under_qts_rule`,
      `the_focus_line_follows_k252_from_7_to_14_pt` under kde-breeze's rule at 1, 1.25, 1.5 and 2).

### Closed items from Model: the interaction and placement datums of the sweep (2026-12-24)

- [x] [error 0.8.3] (KDE K267) The iced connector's rows do so under every preset (`widgets/rows.rs` `LastPress`,
      `Candidate`, `list.rs`, `table.rs`). Gate it on `list.interaction`, which kde-breeze alone states (core round
      57), the toolkit's own where it is `None`. Crate: iced; size S; checked: core round 57's field, the sites
      `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `RowsLook::qt` (`list.interaction` `QtItemView`) gates the
      current row, the view's keys, Space and the wait after a press in `widgets/rows.rs`, `list.rs` and
      `table.rs` (`TableLook::qt`: `key_cell`, the current cell, `take_chosen`); with it `None` a press chooses a
      row, the current row is the chosen one, no key is bound, and two presses pair as iced's own click
      (`rows::pairing`: 300 ms, under 6 px, iced_core 0.14.0 `mouse::click`). Tests
      `a_list_with_no_interaction_stated_is_press_only`,
      `a_view_with_no_interaction_stated_pairs_as_iceds_click_and_waits_not`.
  *Reopened 2026-12-24 by the review of iced round 46 (M1), closed again (iced round 47):* with
      `list.interaction` `None` the rows still cleared the choice at a Ctrl+click on the chosen row, chose a row at
      a right or a middle press and paired a press outside the view; now `rows::chooses` takes the left button and a
      finger alone (iced_widget 0.14.2 `src/button.rs`), the Ctrl+click toggle (`toggles`, in `rows.rs` and
      `table.rs`) and the table's other-button presses run only under `RowsLook::qt` / `TableLook::qt`, and a press
      is recorded for pairing only over the view (iced_core 0.14.0 `mouse::click`). Test
      `a_list_with_no_interaction_stated_takes_left_presses_over_it_alone`.
- [x] [error 0.8.3] (KDE K278) The iced connector's side bar does so under every preset (`side_bar.rs`). Gate it on
      `sidebar.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`.
      Crate: iced; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on
      `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `side_bar.rs` sets `RowsLook::qt` from
      `sidebar.interaction` `KPageView`, its pairing and wait by `rows::pairing` and `rows::reveal_wait`; with it
      `None` the side bar is press-only. Test `a_side_bar_with_no_interaction_stated_is_press_only`.
  *Reopened 2026-12-24 by the review of iced round 46 (M1), closed again (iced round 47):* the side bar's rows
      took a right or a middle press as a choice under `None`; now as the K267 entry above, and
      `a_side_bar_with_no_interaction_stated_is_press_only` holds the right and middle presses and a Ctrl+click on
      the chosen row.
- [x] [error 0.8.3] (KDE K555) The iced connector's menu does so under every preset (`widgets/menu.rs`). Gate it on
      `menu.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`. Crate:
      iced; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on `v0.8.3-iced`;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `MenuLook::qt_keys` (`menu.interaction` `QMenu`) gates the
      context menu's and a delayed menu's keys, the bar's letters (`Titles::mnemonic`), its Escape keep, the held
      empty title and the bar's spot reported to the window's mnemonics; with it `None` only `iced_aw`'s own
      menu handling stays. Test `a_menu_takes_kdes_keys_only_where_its_interaction_is_stated`.
- [x] [error 0.8.3] (KDE K185) The iced connector's drop-down does so under every preset (`widgets/drop_down.rs`: its
      keys, Down, Up, Page Down, Page Up, Home and End, and its `current` row, the row the pointer was last on;
      checked in core round 57, the sweep had not listed it). Gate it on `combo_box.interaction`, which kde-breeze
      alone states (core round 57), the toolkit's own where it is `None`. Crate: iced; size S; checked: core round
      57's field, the sites `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `DropDownLook::qt_keys` (`combo_box.interaction`
      `QComboBox`) gates the closed drop-down's keys and the open list's (`ListOverlay::qt_keys`), and the
      closed combo box's (`combo_box.rs`); with it `None` the drop-down takes no key and the combo box's list only
      Enter, Up and Down, as iced's `ComboBox` (iced_widget 0.14.2 `src/combo_box.rs`). Test
      `enter_on_a_row_reaches_the_dialog_where_the_theme_says_so`'s Adwaita case.
- [x] [error 0.8.3] (KDE K264) The iced connector's text area and number field do so under every preset
      (`widgets/text_area.rs`, `widgets/mark/number.rs`, which cites K270, `number_field/numbers.rs` and the mirrored
      widgets). The number-field code of the three crates cites no validator or locale row (K243, K270, and K161, K46,
      K203 for sizes and fades). Gate the number field on `input.interaction` and the text area on
      `text_area.interaction`, which kde-breeze alone states (core rounds 57 and 58), the toolkit's own where it is
      `None`. Crate: iced; size S; checked: core round 57's field, the sites
      `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `text_area.rs` binds Escape and Enter as Qt's only under
      `text_area.interaction` `QLineEdit`, `text_field.rs` (`qt_escape`) and `mark/number.rs` (`qt_escape`) leave
      Escape to what is round them only under `input.interaction` `QLineEdit`, and `number_field.rs` (`Look::qt`)
      steps by Up, Down and the page keys and selects the number only there; elsewhere iced's and `iced_aw`'s own.
      Tests `escape_in_a_text_area_with_no_interaction_stated_is_iceds`, `every_preset_has_a_dialog` (the field's
      Escape under the presets that state none), `every_preset_has_a_number_field`. Not built: a number typed
      under `None` is still checked by Qt's spin box rule; the datums decision's "documented Rust parse" needs
      a specification (iced round 46's report).
- [x] [error 0.8.3] (KDE K503) The iced connector's readers of `row_reveal_wait_ms` (`rows.rs`, `table.rs`) get
      `None` there too; check them as the gpui entry above (core round 57, N6; split per crate in core round 58).
      Crate: iced; size S; checked: core round 57's method; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* the one reader, `rows::reveal_wait(r, qt)`, gives none where
      the view runs no Qt item view model; `list.rs`, `side_bar.rs` and `table.rs` pass their `qt` (no other
      reader of `row_reveal_wait_ms`, `row_reveal_extra_ms` or `long_press_clicks` in the crate). Tests
      `a_view_with_no_interaction_stated_pairs_as_iceds_click_and_waits_not`,
      `a_side_bar_with_no_interaction_stated_is_press_only`.
- [x] [error 0.8.3] (KDE K266) The iced connector does so under every preset (`boxes.rs` `tool_item`, `tool_bar`,
      `boxes/tool.rs`). Gate it on `toolbar.item_centring`, which kde-breeze alone states (core round 57), the
      toolkit's own where it is `None`. Crate: iced; size S; checked: core round 57's field, the sites
      `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `boxes.rs` hands `tool::Exact` whether
      `toolbar.item_centring` is `OddPixelBelow`; `boxes/tool.rs` (`WHOLE`, `down`) centres a tool item in whole
      pixels with the odd one below only there, else at the exact half. Test
      `a_tool_item_is_centred_at_the_exact_half_where_no_centring_is_stated`.
- [x] [error 0.8.3] (KDE K181) The iced connector does so under every preset (`widgets/marked.rs` `entry_middle`), the
      same check as the egui-widgets entry above. Gate it on `menu.label_centring`, which kde-breeze alone states
      (core round 57), the toolkit's own where it is `None`. Crate: iced; size S; checked: core round 57's field, the
      sites `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `MenuLook::whole_label` (`menu.label_centring`
      `OddPixelBelow`) passes `entry_middle`'s `whole`; else the label lies at the exact half of its room. Test
      `a_menu_items_label_is_on_k181s_row_only_where_its_centring_is_stated` (8, 9, 10 and 12 pt).
- [x] [error 0.8.3] (KDE K237) The iced connector does so under every preset (`widgets/progress_bar.rs` `WHOLE` and
      the layout). Gate it on `progress_bar.label_layout`, which kde-breeze alone states (core round 57), the
      toolkit's own where it is `None`. Crate: iced; size S; checked: core round 57's field, the sites
      `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `ProgressBarLook::qt_label` (`progress_bar.label_layout`
      `QProgressBar`) gates the "100%" box, its whole pixels and the groove's whole-pixel place; else the text's
      own box and the exact half. Test `a_bar_s_text_has_its_own_box_where_no_label_layout_is_stated`.
- [x] [error 0.8.3] (KDE K178) The iced connector does so wherever a mark shape and a check fade are stated
      (`widgets/checkbox.rs` `draw_indicator`, `widgets/mark.rs` `drawn_along`). Gate it on `checkbox.check_reveal`,
      which kde-breeze alone states (core round 57), the toolkit's own where it is `None`. Crate: iced; size S;
      checked: core round 57's field, the sites `prep/datums-decision.md` names, read on `v0.8.3-iced`; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `ToggleLook::drawn_along` (`checkbox.check_reveal`
      `DrawnAlong`) gates the mark drawn along its line; else the mark is drawn whole at the fade's opacity. Test
      `the_check_mark_is_whole_while_it_fades_in_where_no_reveal_is_stated`.
- [x] [error 0.8.3] (KDE K764) The iced connector cuts a list row's highlight to whole device rows below scale 1 under
      every preset (`widgets/row.rs` `paint_list_row`); gate the cut on the highlight's stated `clip` being
      `PartClip::DevicePixelBox`, which kde-breeze's plain list states since core round 57 (K451, K764, K765), as its
      table did. Crate: iced; size S; checked: core round 57's preset value, the site `prep/datums-decision.md` names
      (W5); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, item 3):* `row.rs` `paint_list_row` cuts the row to its highlight box
      only where the highlight states `PartClip::DevicePixelBox` (`Look::clips`), else to the row. Test
      `below_one_a_highlight_with_no_clip_stated_is_not_cut` (Adwaita with kde-breeze's margin of 1, under Qt's
      raster rule at 0.5, 0.6 and 0.75).
- [x] [error 0.8.3] (KDE K266) The gpui connector centres a tool bar's lower item with the odd pixel below under every
      preset (`toolbar_item.rs` `ToolbarItem`). Gate it on `toolbar.item_centring`, which kde-breeze alone states
      (core round 57), the toolkit's own where it is `None`. Crate: gpui; size S; checked: core round 57's field, the
      sites `prep/datums-decision.md` names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* `ToolbarItem` floors half the spare room only where
      `toolbar.item_centring` is `OddPixelBelow`; elsewhere it centres on the half, as gpui-component's `Toolbar`
      (`items_center`). Test `a_tool_bar_item_is_centred_by_the_toolkit_where_no_centring_is_stated`
      (`widgets/tests/button.rs`: 7 under kde-breeze, 7.5 at scale 2 under adwaita); the K266 tests pass unchanged;
      README Limits line "KDE's placings only where the theme states them".
- [x] [error 0.8.3] (KDE K123) The gpui connector applies KDE's badge's icon-to-text gap under every preset
      (`widgets/badge.rs` `ICON_GAP` (gpui-component's own under `None`)); take it from `badge.icon_text_gap`, the
      toolkit's own where it is `None` (core round 57). Crate: gpui; size S; checked: core round 57's field, the site
      `prep/datums-decision.md` names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* `ICON_GAP` is gone; the themed badge lays `badge.icon_text_gap` between
      its icon and text and none where it is `None`, and the fallback `Tag` keeps gpui-component's own (no gap). Test
      `a_badges_icon_gap_is_the_themes_or_none` (`widgets/tests/status.rs`: 4 and 10 give badges 6 apart, `None`
      4 narrower than the gap of 4); README Limits line as above.
- [x] [error 0.8.3] (KDE K756) The gpui connector applies KDE's closable tag's gap before its remove button under
      every preset (`widgets/tag.rs` `REMOVE_GAP`); take it from `tag.remove_gap`, the toolkit's own where it is
      `None` (core round 57). Crate: gpui; size S; checked: core round 57's field, the site `prep/datums-decision.md`
      names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* `REMOVE_GAP` is gone; a closable tag's text box ends
      `tag.remove_gap` before the remove button, the tag's end padding where it is `None` (gpui-component's `Tag`
      has no remove button). gpui lays a text's box at its advance rounded up to a whole pixel (gpui 0.3.0
      `elements/text.rs`, the measured width's `ceil`), the text centred in the label, which is K756's box. Test
      `a_closable_tags_gap_is_the_themes_or_its_end_padding` (`widgets/tests/status.rs`); README Limits line as
      above.
- [x] [error 0.8.3] (KDE K757) The gpui connector applies KDE's tallest text beside which a message's icon is centred
      under every preset (`widgets/message.rs` `ICON_CENTRED_TO`, which stops applying its 1.7 now); take it from
      `message.icon_centred_up_to`, the toolkit's own where it is `None` (core round 57). Crate: gpui; size S;
      checked: core round 57's field, the site `prep/datums-decision.md` names, read on `v0.8.3-gpui`; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* `ICON_CENTRED_TO` is gone; `IconPlace` (`widgets/message.rs`) places
      the icon in the content row at prepaint: where `message.icon_centred_up_to` is stated, centred while the row,
      rounded up, is at most that high, an odd spare's half pixel down (K758), and `PAST_CENTRED` 4 below the top in
      a higher row (K758); where it is `None`, `KIT_ICON_DOWN` 5 below the top, gpui-component's `Alert`'s
      `mt(px(5.))`. The row stands for the text's height where the text is taller than the icon and the close
      button. Not built: K758's content box of at least 32, which no datum states. Test
      `a_messages_icon_stands_as_the_themes_centring_puts_it` (`widgets/tests/status.rs`: a line and a text over
      37, stated and not); README Limits line as above.
- [x] [error 0.8.3] (KDE K237) The gpui connector lays a bar's value text by QProgressBar's rules under every preset
      (`widgets/progress.rs` `ValueText`, `ProgressBar::show_value`). Gate it on `progress_bar.label_layout`, which
      kde-breeze alone states (core round 57), the toolkit's own where it is `None`. Crate: gpui; size S; checked:
      core round 57's field, the sites `prep/datums-decision.md` names, read on `v0.8.3-gpui`; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* `ProgressBar` lays `ValueText` only where `progress_bar.label_layout`
      is stated; elsewhere `show_value` shows nothing and the groove takes the whole length, as gpui-component's
      `Progress`, which has no value text. Test `a_bar_shows_its_value_in_the_body_text_where_no_label_is_stated`
      (`widgets/tests/progress.rs`: adwaita without and with the layout); README Limits line as above.
- [x] [error 0.8.3] (KDE K178) The gpui connector does so wherever the indicator states a transition
      (`widgets/checkbox.rs` `mark_motion`). Gate it on `checkbox.check_reveal`, which kde-breeze alone states (core
      round 57), the toolkit's own where it is `None`. Crate: gpui; size S; checked: core round 57's field, the sites
      `prep/datums-decision.md` names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* the mark's motion (`Drawn::mark_motion`, `widgets/checkbox.rs`) is
      built only where `checkbox.check_reveal` is stated as well as the indicator's transition; elsewhere the mark
      fades in whole on gpui-component's spring. Test `without_a_stated_reveal_the_mark_is_whole_at_once`
      (`widgets/tests/toggles.rs`, GPUI Fast); README Limits line as above.
- [x] [error 0.8.3] (KDE K278) The gpui connector's sidebar answers the keys by KPageView's rules under every preset
      (`sidebar.rs`). Gate it on `sidebar.interaction`, which kde-breeze alone states (core round 57), the toolkit's
      own where it is `None`. Crate: gpui; size S; checked: core round 57's field, the sites `prep/datums-decision.md`
      names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28, the datums decision §3.3.2):* `Look::page_view` (`widgets/sidebar.rs`,
      `sidebar.interaction` stated) gates the sidebar's key context and keys, the press pairing (`Wait::pressed`), the
      right and middle presses, the wait after a press, the double click's pairing and Control's turn-over; where it
      is `None` a click chooses its item, telling its handler, and the sidebar answers no key. Test
      `without_kpageview_a_click_alone_chooses_a_sidebar_item` (`widgets/tests/status.rs`, kde-breeze's look with the
      interaction cleared: adwaita leaves the sidebar to gpui-component's); README Limits line "Keys and presses only
      where the theme states them".
- [x] [error 0.8.3] (KDE K555) The gpui connector's menu answers the keys and the pointer by QMenu's rules under every
      preset (`menu.rs`). Gate it on `menu.interaction`, which kde-breeze alone states (core round 57), the toolkit's
      own where it is `None`. Crate: gpui; size S; checked: core round 57's field, the sites `prep/datums-decision.md`
      names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28, the datums decision §3.3.2):* the menu's key contexts and `key_pressed`,
      and the menu bar's keys, are laid only where `menu.interaction` is stated (`MenuLook::qmenu`, `qmenu`); a
      button's menu opens at the press only there and at the click elsewhere (`ButtonMenu::pressed`, `clicked`,
      `ButtonState::open_at_press`; D10 entry's item (10)). The hover timings stay the stated `timings`' (none where
      unstated, gpui-component's). Tests `a_menu_opens_with_its_row_over_the_control` (adwaita and no theme: no key
      moves or chooses), `without_qmenu_a_buttons_menu_opens_at_the_click`,
      `gpui_components_button_opens_the_menu_without_a_theme`; README Limits line as above.
- [x] [error 0.8.3] (KDE K185) The gpui connector's drop-down answers the keys and keeps the current row by
      QComboBox's rules under every preset (`drop_down.rs`, the keys; `item_stated`). Gate it on
      `combo_box.interaction`, which kde-breeze alone states (core round 57), the toolkit's own where it is `None`.
      Crate: gpui; size S; checked: core round 57's field, the sites `prep/datums-decision.md` names, read on
      `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28, the datums decision §3.3.2):* `qcombo` (`widgets/drop_down.rs`,
      `combo_box.interaction` stated) gates the closed trigger's key contexts and `DropDownState::key`, the editable
      trigger's steps, the open list's captured keys (`answering`; elsewhere `dismissing`, the list's keys
      gpui-component's `List`'s), the pointer moving the current row and the single choice's missing check (K132);
      where it is `None`, gpui's click on Enter and Space opens the list. `item_stated` keeps the rows' drawing alone.
      Tests `without_qcombobox_the_closed_keys_choose_nothing` (adwaita) and
      `without_a_swatch_the_custom_row_is_the_drop_downs` (windows-11, closed by a press outside); README Limits line
      as above.
- [x] [error 0.8.3] (KDE K264) The gpui connector's number field and text field do so under every preset
      (`number_field.rs`, which cites K243 and K270; `text_field.rs` `own_side`). Gate it on `input.interaction`,
      which kde-breeze alone states (core round 57), the toolkit's own where it is `None`. Crate: gpui; size S;
      checked: core round 57's field, the sites `prep/datums-decision.md` names, read on `v0.8.3-gpui`; release in the
      sorting: 0.8.3. The text field's side is gated (gpui round 27, `line_edit`; test
      `without_qts_line_edit_the_text_keeps_gpui_bases_side`); the number field's keys and Escape are left, as
      `NumberFieldState` is the connector's own widget, not gpui-component's `NumberInput`, so what "the
      toolkit's own" is there waits for a decision (`reviews/report-gpui-27.md`).
  *Closed 2026-12-24, fixed (gpui round 28, the datums decision §3.3.2):* the number field's key context
      (`NativeSpin`), its Page Up, Page Down and step-modifier steps are laid only where `input.interaction` is stated
      (`widgets/text_field.rs` `number_field`, `line_edit`); gpui-base's Up and Down and the edits' guard stay; Escape
      was never the field's (K270). The text field's side was gated in round 27. Test
      `without_qt_the_page_keys_step_by_none` (`widgets/tests/number_field.rs`); README Limits line as above. Left as
      K243's: the held arrow's pointer rules, which the D10 entry's item (6) holds.
- [x] [error 0.8.3] (KDE K199) The gpui connector applies two Qt rules under every preset: it cuts an over-long
      corner radius per axis (the gpui lane's review of round 27, S4: adwaita's progress bar painted as paths), and
      it mixes every fade's and transition's colours by Breeze's premultiplied `KColorUtils::mix` (its minor 4).
      Core states both for Qt alone (core round 63, item 5): `CornerRadius`'s cut where `layout.raster_rule` is
      `QtRaster`, the toolkit's own rounded box under `None`; the premultiplied mix for a part's fades
      (`FlagFade`, kde-breeze's alone, K199), a transition alone mixed as the toolkit animates. Crate: gpui; size
      S; checked: `CornerRadius`'s and `PartStyle::transition`'s docs, K199. Run: none, a code change; release in
      the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28, core round 63's item 5):* an over-long corner radius is cut per axis, a
      quarter ellipse, only where `layout.raster_rule` is `QtRaster` (`widgets/frame.rs` `RoundBox::inside`'s `qt`,
      `qt_corners`, set where a look is painted); elsewhere to half the box's shorter side on both axes, as gpui fits
      a quad's radii (`Corners::clamp_radii_for_quad_size`); test
      `an_over_long_radius_is_cut_per_axis_only_under_qts_painter` (adwaita states no Qt painter). A transition
      alone mixes its colours as gpui-base's value transition does (`frame/motion.rs` `mix`, `animation::Lerp` for
      `Hsla`); a part's fades keep K199's premultiplied mix (`Color::mix_weighted_srgb`, kde-breeze's alone); test
      `half_way_through_a_transition_the_colours_are_half_mixed` (no theme: red half way to blue is green).
- [x] [error 0.8.3] (KDE K777) gpui, `CurrentItem`'s docs: `CurrentItem::key_skipping` and
      `CurrentItem::removed_skipping` call their own rules "not measured" for cases KDE was measured in since,
      each as the crate does it: Control with Page Up and Page Down and a list's Control with Home and End select
      the row they reach alone (K290), Tab past two or more disabled rows side by side steps over them all and
      Shift+Tab with the last row disabled leaves the table (K291), and where every row after a removed current
      row is disabled the nearest enabled row before it becomes current and selected, whether the removed row was
      selected or not (K777, probe Q35: `QListWidget`, `QTableWidget`, `QListView`, `QTableView`). Crate work: the
      docs cite K290, K291 and K777 as measured; several rows removed at once, a page from a view scrolled part of
      a row and the hovers the limits row names stay not measured. Crate: gpui; size S; checked: K290, K291, K777,
      limits.md 'gpui's tables and lists, disabled rows, Control keys, removals, pages and hovers beyond K217 and
      K274 to K277'; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 28):* `CurrentItem::removed_skipping`'s doc states the nearest enabled row
      before the removed ones current and selected, whether the removed current row was selected or not (K287, K777);
      `CurrentItem::key_skipping`'s doc cites K290 for Control with the page keys and a list's Control with Home and
      End, and K291 for Tab past two or more disabled rows and Shift+Tab leaving the table; the type's doc already
      named all three as measured. Several rows removed at once, a page from a view scrolled part of a row and the
      hovers stay as the limits row names them.
- [x] [error 0.8.3] (KDE K705) The gpui connector's context menu does not read `layout.context_menu_dismissal`:
      under kde-breeze (`OutsidePressConsumed`) a right or left press outside the open menu must close it and
      reach no widget, neither the press nor its release (K705, K706); gate the outside press on the field, the
      toolkit's own where it is `None`. Crate: gpui; size S; checked: core round 49's field, the review of round
      49 (M2); release in the sorting: 0.8.3.
  *Closed 2026-12-24, already built (gpui round 28, the gpui audit):* the context menu's outside press is gated on
      `layout.context_menu_dismissal` (`widgets/menu.rs`): under kde-breeze's `OutsidePressConsumed` a right or left
      press outside closes the menu and reaches no widget, under `None` the toolkit's own closes it and passes the
      press on; tests `the_fields_menu_uses_up_the_press_outside_it_where_the_theme_states_it` (kde-breeze and
      adwaita) and `a_context_menu_where_the_theme_states_no_placement_slides_and_passes_the_press_on` (adwaita).
- [x] [error 0.8.3] (KDE K715) The gpui connector does not read `ListWidget::selected_edge_fill`: kde-breeze
      states the colour of the device row holding a selected alternate row's edge of a table at each scale, edge
      and cover probe Q32 read (K747 to K752; core round 54), which gpui paints in the highlight's fill. Where an
      edge cuts a device row, that device row goes to the selected row and no grid line takes it; a device row
      goes to the row holding its centre, and to the upper row where that centre lies exactly on the edge (a tie:
      a cover of 1/2 to the hundredth), so at a tie a top edge's device row is the neighbour's and only a bottom
      edge's is looked up; at 0.7 a tie goes to either row and no entry states it (K752). Fill the selected row's
      device row with `selected_edge_fill(query, scale, edge, cover)`: `edge` the selected row's `RowEdge::Top`
      or `RowEdge::Bottom`, `cover` the selected row's share of that device row on the window's device grid, `y`
      the edge's logical y from the window's top after scrolling (not the view's or the content's), the bottom
      edge's `fract(s × y)`, the top edge's `1 − fract(s × y)`; for a shared edge of two selected rows the row
      holding the centre's; the highlight's fill where it gives none; the gpui lane's own entry of the tint known
      at 0.75 and 0.6 alone (its limits row of 2026-12-23) follows from it. Crate: gpui; size S; checked: core
      round 54's query, the test `a_selected_alternate_row_s_edge_reads_q32_s_tints`; release in the sorting:
      0.8.3.
      *gpui round 26 (2026-12-24), not built:* in gpui no device row holds a row's edge: gpui lays a selected
      odd row's box and its neighbours' on whole device rows at 0.9, 0.8, 0.75, 0.7, 0.6, 1.25 and 1.5, at rest
      and scrolled by part of a device pixel (test `no_device_row_holds_a_selected_rows_edge`,
      `widgets/tests/tables.rs`), so the edge's window y gives a cover of 0 or 1 at every edge, for which the
      query states nothing. Two ways, to be decided: the cover from the row's place unrounded (the table's top
      plus the row's index times the stated height, less the scroll), its tint on gpui's first or last device row
      of the selected row, a correspondence no source states; or the difference filed under the limits row
      'gpui lays each length on a device pixel' (class U), as KDE's tinted row is one gpui has no place for.
      *gpui round 27 (2026-12-24), way (a) tried, not built:* its correspondence check failed. gpui 0.3.0 snaps a
      box's edge by `round_half_toward_zero` (`util.rs`, `taffy.rs` `layout_bounds`, `window.rs`
      `pixel_snap_point`), so at a tie its device row goes to the lower row, where Qt gives it to the upper (K715);
      it also lays a row's height on whole device pixels, so at 0.75 and 1.25 a 30 px row is 22 and 37 device
      rows and its box drifts from the unrounded edge (0.75: rows at 44 to 66 where the edges lie at 44.5 and 67);
      and gpui exposes no unrounded place of the table's top, only its snapped one, with which s × y is whole at
      rest at 0.9, 0.8, 0.7, 0.6 and 1.5 and no edge is cut. Waits for a decision (`reviews/report-gpui-27.md`).
  *Closed 2026-12-24, fixed (gpui round 28, #267 way (a)):* a selected alternate row of a striped `TableMirror` table
      tints the device row its edge cuts by `selected_edge_fill(query, scale, edge, cover)`, its cover read from the
      edge's unrounded logical y in the window (the body's top, the row's index times its stated height, the
      scroll), on its first device row at the top edge and its last at the bottom, only where Qt and gpui both give
      that device row to the selected row (`widgets/table_parts.rs` `EdgeTints`). A tie, which gpui's snap gives
      the lower row, and a row gpui lays off its unrounded place where the rows' height times the scale is no
      whole number of device pixels, are drawn untinted: two class-U limits rows of 2026-12-24 with their
      `[toolkit]` entries. Test `a_selected_rows_edge_device_row_is_tinted_where_gpui_and_qt_give_it_to_the_row`
      (0.75 and 1.25, scrolled by part of a device pixel: a top edge at cover 0.75 tinted, the ties untinted, every
      bottom edge, laid off its cut device row, untinted).

### Closed items from the merge of core round 58 into the iced lane (2026-12-24)

Core round 58 reworded four iced entries that the iced lane had built or was building; the merge
(af483ab9a) kept them out of `docs/todo.md`, and they close here with what built them.

- [x] [error 0.8.3] (KDE K252) The iced connector draws Qt's thin pen (`paint.rs` `thin_pen`) by a stroke's width
      times the scale, and paints a part's brush and pen by Qt's raster engine (`paint.rs` `qt_part`, through
      `native_theme::qt_fill_path` and `qt_pen_path`; K215, K448) wherever the window's scale is stated
      (`scale::stated`), `paint.rs` `body` and its lined-cut branch by `scale::widget()`, `widgets/row.rs`
      `paint_list_row` on whole device rows, and `widgets/mark.rs` its marks through `paint::qt_polylines` by
      `scale::stated()` (core round 57, W1), under every preset, as the gpui entry above; gate them all on
      `layout.raster_rule`. Crate: iced; size S; checked: core round 56's field, the code read on `v0.8.3-iced` (core
      rounds 55 and 57); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 46, 1f08c7a46):* as the K252 entry of "the iced painter's raster rule"
      above: `scale::widget()` is `None` but under `RasterRule::QtRaster` (`scale::qt_raster`), so `body`, its
      lined cut and `paint_list_row`'s cut follow the rule, and `qt_polylines` draws Qt's pen only under it (tests
      `a_theme_with_no_raster_rule_gets_iceds_own_pixels`, `above_one_rows_lie_on_device_rows_only_under_qts_rule`).
- [x] [error 0.8.3] (KDE K251) The iced connector sizes text by Qt's `QFontMetrics` rules by the data's shape:
      `widgets/drop_down.rs` takes K251's bounding width wherever `combo_box.text_end_room` is stated
      (`look.text_end_room`), and its empty width by K762's rule; `widgets/tab_bar.rs` K257's natural width wherever
      `typography.font_whole_pixels` is `true` (`whole_pixels`); gate them on `typography.text_metrics`, as the egui
      entry above. Crate: iced; size S; checked: core round 56's field, the code read on `v0.8.3-iced`; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced rounds 45 and 46: 077e784bc, d78184b96, item 3):* the bounding width and the tab's
      natural width as the K251 entry of "Qt's other pixel rules" above, the tab's on `typography.text_metrics`
      alone since review 45 (S1); the empty drop-down's width by K762's rule (7 x, the leading and the room) only
      under `QtFontMetrics` (`DropDown`'s width, iced round 46), else the placeholder's own width as a row's (test
      `a_kde_drop_down_counts_no_rows_and_its_placeholder_as_k250_says`, its case with the datum unstated).
- [x] [error 0.8.3] (KDE K251) The iced connector sizes a tool button's label and a segment by Qt's font metrics by
      the data's shape (review 56, S3): `widgets/button.rs` builds `label_spaces` from `toolbar.button_label_spaces`
      and `typography.font_whole_pixels`, and `widgets/button/spaced.rs` `Spaced` sizes the button by K257's natural
      width and K258's space; `widgets/segmented.rs` `whole_pixels` lays a label as wide as its advance rounded up to
      a whole pixel (K180) wherever `font_whole_pixels` is `true`; `widgets/drop_down.rs` `multiplied` and
      `widgets/marked.rs` `TextLook::line` lay line boxes on whole pixels "as Qt's font metrics give them".
      `font_whole_pixels` states neither a measure nor a whole-pixel layout (core round 56). Gate them on
      `typography.text_metrics` being `TextMetrics::QtFontMetrics`, the toolkit's own where it is `None`. Crate: iced;
      size S; checked: core round 56's field, the code read on `v0.8.3-iced` and `origin/v0.8.3-iced` (review 56);
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 45, 077e784bc):* as the K251 entry of "Qt's other pixel rules" above, which
      lists these sites (tests `a_space_not_asked_as_qt_s_is_the_face_s_own`,
      `a_tabs_label_is_its_own_width_where_the_theme_measures_not_as_qt`).
- [x] [error 0.8.3] (KDE K667) iced: the connectors draw Qt's mnemonic line (K667 to K673) by the data's shape (core
      round 55's review, S4), gated on `typography.mnemonic_line` being `MnemonicLinePlacement::QtBand`, which
      kde-breeze alone states (core round 56), the toolkit's own underline where it is `None`: `widgets/marked.rs`
      `qt_line_of` draws it wherever a label's `centre_baseline` and the window's scale are stated. Crate: iced; size
      S; checked: core round 56's field, the code read on `v0.8.3-iced`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 45, 077e784bc):* `TextLook::qt_band` (`typography.mnemonic_line` `QtBand`)
      gates `qt_line_of`; else iced's own underline. Test `a_theme_that_states_no_qt_band_draws_its_own_line`.

### Closed items from Model: a press outside an open context menu (2026-12-24)

- [x] [error 0.8.3] (KDE K705) The iced connector's context menu does not read `layout.context_menu_dismissal`,
      as the gpui entry above. Crate: iced; size S; checked: core round 49's field, the review of round 49 (M2);
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (stale audit, audit-open-errors-58; the test run green in iced round 46):*
      `widgets/menu.rs` reads `layout.context_menu_dismissal` (`MenuLook::context_menu_dismissal`): a press outside
      an open context menu is used up only where it is `OutsidePressConsumed`. Test
      `the_outside_press_follows_the_dismissal_datum`.

### Closed items from Model: a part's clip on whole device pixels (2026-12-24)

- [x] [error 0.8.3] (KDE K449) The iced connector does not read `PartStyle::clip`, as the gpui entry above.
      Crate: iced; size S; checked: the review of round 49 (S5); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (stale audit, audit-open-errors-58; the tests run green in iced round 46):* `paint.rs`
      reads `PartStyle::clip`: `PartClip::DevicePixelBox` cuts the fill and the stroke to the part's box on whole
      device pixels, any other clip is `Unmapped`. Tests `a_pen_below_a_pixel_is_cut_to_its_widgets_span` (K217's
      cells, clipped), `with_no_scale_stated_a_cells_pen_is_cut_by_its_clip`.

### Closed items from native-theme-iced connector (iced round 46)

- [x] [error 0.8.3] (KDE K323) iced, after the core's `TextWidthFace` for a variable face at its default
      instance (the core's entry of K323): the drop-down (`drop_down`) and the README's wording take the
      variable face and the bidi-control bound, as gpui's `widgets/bounding.rs`. Decided:
      reviews/design-batch-triage.md §3.4 item 4. Lane: iced.
  *Closed 2026-12-24, fixed (iced round 46):* `drop_down/bounding.rs` takes a face with variation axes through
      `TextWidthFace::at_default_instance` where cosmic-text draws it at its default instance (the weight asked,
      to which cosmic-text 0.15.0 sets `wght` alone, its width class and slant; `Faces` keyed by the face and
      that font), for the bounding width (K251) and the natural width (K257); the space's advance (K258), not
      measured in such a face, keeps `TextWidthFace::new`. A text with a bidi control is boxed only where the
      core's `qt_text_items` splits it (U+200E, U+200F; the entry below), else it takes its advance. README,
      *A text's width*. Test `a_variable_face_at_its_default_instance_is_measured_as_qt_measures_it` (the core's
      `qt-width-adwaita.txt`, 30 of 30 widths, K251 and K257, Adwaita Sans at 12, 13 and 18 px, scales 1 and
      1.25; asked bold, at `wght` 700, none).
- [x] [error 0.8.3] (KDE K323) iced, Qt's items (the row's (1), answered by the core at 0d6326c3a): Qt boxes a
      text item by item, so the drop-down (`drop_down/bounding.rs`) measures its text through
      `fonts::qt_bounding_width_items` (or `TextWidthFace`'s), its items `fonts::qt_text_items`'s (the core, round 24: byte ranges where
      Qt's split was measured, `None` for a text outside it), each item shaped alone (no kerning across a
      cut) and U+200F and U+200E given the space glyph at no advance, as that function's doc requires; as one item a text of Latin and Greek is 1 px off Qt's ("Echo Ελλάδα"
      76 against 77 at 13 px). Lane: iced; at 0d6326c3a its `drop_down/bounding.rs` passes the text as one
      item.
  *Closed 2026-12-24, fixed (iced round 46):* `text_width` (`Items`) splits the line by
      `fonts::qt_text_items`, shapes each item alone in the line's face (no kerning across a cut; harfrust gives
      U+200E and U+200F the space glyph at no advance) and boxes them by
      `TextWidthFace::qt_bounding_width_items`; a span cosmic-text lays right to left that holds U+200F alone is
      taken. Tests `texts_of_several_items_are_as_wide_as_qt_measures_them` (the core's
      `qt-bounding-width-items.txt`: 936 of 936 widths, Noto Sans Regular, Bold and Italic at 12, 13 and 18 px,
      scales 1 and 1.25, "Echo Ελλάδα" 77 at 13 px), `a_line_of_two_scripts_is_boxed_by_its_items`.

### Closed items from Showcase exceptions: the parity groups (iced round 46)

- [x] [error 0.8.3] (exceptions 182) `adwaita:chrome.menu.theme.x` and 1 more: iced's menu panel starts left
      of its title by the popup's padding. Upstream, workaround possible: give the menu no side padding and
      inset each row inside its own element, which iced_aw takes as any element (not tried). Size M; checked:
      iced_aw 0.14.1 menu_tree.rs: setters `max_width, width, spacing, offset, padding`; `Item::new(impl
      Into<Element>)`; release in the sorting: 0.8.3+0.8.4.
      *iced, 2026-12-24 (stale audit; each test named run green):* iced's part is built: `widgets::menu` starts
      its panel at its title's left edge (0e11da7dc; test `panel_starts_under_its_title`), so the group's reason
      (iced_aw's `Aod`) no longer holds for iced. The group in docs/showcase-exceptions.toml stands until a parity
      run of the three showcases' dumps shows whether its keys still differ.
  *Closed 2026-12-24, fixed (iced round 46):* the group is gone from docs/showcase-exceptions.toml: a parity run of
      the three showcases' dumps (iced at this round's head, gpui and egui as built in the integration tree
      `v0.8.3-merge` at 23b6e20e1; adwaita and kde-breeze, light and dark, at rest and with `--open-menu theme`)
      matched no difference to either key: iced's menu panel starts at its title's left edge (0e11da7dc; test
      `panel_starts_under_its_title`), kde-breeze 95.23 against egui's 95 and gpui's 96, adwaita 118.54 against
      egui's 119, within R-snap.
- [x] [error 0.8.3] (exceptions 400) `kde-breeze:basic.page.h` and 3 more: iced's Basic tabs are taller than
      the platform's (about 37 px where Breeze states 30), since iced_aw's TabBar adds 5 px and a line height
      of its own. Upstream, workaround possible: the showcase's page tabs are a row of its own already; use it
      here (as 993). Size M; checked: showcase-iced.rs `aw_tab_height`, `tab_row`; the figures are the
      reason's; release in the sorting: 0.8.3+0.8.4.
      *iced, 2026-12-24 (stale audit; each test named run green):* iced's part is built: the Basic page's tabs are
      `widgets::TabBar`, 30 high under kde-breeze (11f1cd6db; test `the_bar_is_as_tall_as_breeze_states`), so the
      group's reason (iced_aw's `TabBar`, about 37 px) no longer holds for iced. The group stands until a parity
      run of the three showcases' dumps shows whether its keys still differ.
  *Closed 2026-12-24, fixed (iced round 46):* the group is gone from docs/showcase-exceptions.toml: in the same
      parity run as 182's, `kde-breeze:basic.page.h` (474 in all three) and both `basic.expander.heading.y`
      matched no difference; `kde-breeze:basic.column_5.h` still differs (iced 446, egui 441, gpui 426), not by the
      tabs (30 high in all three), but by the expander's details and the table's rows below them, whose
      sub-pixel line boxes their own group gives, so the key joined `adwaita:basic.column_5.h`'s "a sum" group;
      the run's differences not excepted stayed 503 of 842 (no captures, so the text runs' colours) before and
      after.
- [x] [error 0.8.3] (exceptions 993) `adwaita:basic.tabs.bar.h` and 5 more: as 400: iced's Basic tabs are
      taller than stated. Size S; checked: as 400; release in the sorting: 0.8.3+0.8.4.
  *Closed 2026-12-24, fixed (iced round 46):* the group is gone from docs/showcase-exceptions.toml: in the same
      parity run as 182's, the Basic tabs are 30 high in all three showcases under adwaita and kde-breeze, light and
      dark (`widgets::TabBar`, 11f1cd6db; test `the_bar_is_as_tall_as_breeze_states`), and its six keys matched no
      difference.

### Model: a hover's timing (2026-12-03)

- [x] [error 0.8.3] (backlog 2521) Breeze animates a scroll bar's hover
      (`kstyle/animations/breezescrollbarengine.cpp`, KDE/breeze; its duration was not
      read), and no preset states a hover transition. Once one does, egui 0.38's
      `Style::hover_highlight` is the route in the egui connector, which leaves it
      unwritten today (`connectors/native-theme-egui/mapping.toml`, `[unwritten]`).
      Splitters were not checked. Found in the egui 0.38 move (0.8.2).
  *Closed 2026-12-24, fixed (core round 59; test `the_value_findings_hold`, kde-more.md K199 at
      `scrollbar.thumb(NONE).fades`):* kde-breeze states the handle's fades as measured (K199, design run 8): the
      pointer on the handle, the view's focus and the pointer on the bar each fade both ways in 100 ms, the bar's
      layered over the other two (`presets/kde.rs` `scrollbar`); the egui connector writes the transition to
      `animation_time` and `hover_highlight` for the scroll bar (`mapping.toml`, `scrollbar.thumb(NONE).transition`).
      A splitter has nothing to fade: Breeze draws its handle in `separatorColor()` in every state (kde.md D5).
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* the scroll handle's fades are stated (K199,
      K206, K207) and drawn, and egui's own scroll bar reads `scrollbar.thumb(NONE).transition` into
      `hover_highlight` (b033b17e9, tests `a_scroll_handle_fades_as_measured`,
      `eguis_own_scroll_bar_reads_no_transition_where_no_fades_are_stated`); the sentence on `[unwritten]`
      above is out of date. Left: splitters, not checked, and the other toolkits' shares.

### Closed items from Model: a selected row's edge on a device row (2026-12-24)

- [x] [measure 0.8.3] (limits, 2026-12-24: A selected row's edge is read at seven scales, at rest, under
      Breeze's own colours alone) presets/kde.rs, `selected_edge_fills`: K747 to K752 (probe Q32, correcting
      K715 of probe Q29) read the device row holding a selected alternate row's edge at 0.9, 0.8, 0.75, 0.7, 0.6,
      1.25 and 1.5, at every cover whole logical rows give, both edges, beside a selected and a hovered
      neighbour, light and dark, with the focus and without it; kde-breeze states one colour per scale, edge and
      cover (`ListWidget::selected_edge_fills`, core round 54). Not read: other scales (0.95, 0.85, 0.65, 0.55,
      below 0.5, above 1 but 1.25 and 1.5), a cover no whole logical row gives (matched to the hundredth), a
      hovered, pressed or disabled selected row, one showing the keyboard focus, dragged or a drop target, the
      grid with the view focused and at other covers, three or more adjacent selected rows, a custom scheme or
      accent, right to left, another font. Read but not stated: 0.7's cover of 1/2 (either row, K752), the
      one-step rows beside an exact device edge with the focus at 0.7 and 0.6 (K752), the device row inside a
      hovered neighbour's cell whose centre lies in the hovered row (K750). Crate: native-theme; size S; checked:
      K747 to K752, the test `a_selected_alternate_row_s_edge_reads_q32_s_tints`, the review of core round 51
      (S1). Run: Q32's `q32_rows.py` at 0.95, 0.85, 0.65 and 0.55 and at scales above 1 but 1.25 and 1.5, with `focus` and the grid at every
      cover, a selected row hovered, pressed and disabled, three adjacent rows selected, under a custom
      Highlight, right to left; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 60; test `a_selected_alternate_row_s_edge_reads_q32_s_tints`):* probe Q35
      read the selected alternate row's edge at 0.95, 0.85, 0.65, 0.55, 1.1, 1.2, 1.75 and 2.25 (kde-more.md K766):
      one colour per cell at every new scale but 0.95, whose cover 0.75 read two colours one step apart; kde-breeze
      states the cells of one colour (83 more a scheme), leaves 0.95's cover 0.75 and the ties unstated, and 1.2's
      cover 0.6 and every cover at 1.75 and 2.25 are the plain fill. Two and three selected rows (K767, K768), right
      to left (K770) and a hovered neighbour (K771) follow the map, a press changes nothing (K772). What it read
      that kde-breeze does not state (a grid's edge rows, K769; a hovered selected row's cell, K772; a disabled
      view's edges, K773; a custom Highlight's tables, K774) and what it did not read is the limits row 'A selected
      row's edge is stated at fifteen scales', its own entry. The row is class D.

### Closed items from Limits: Comments of the presets

- [x] [measure 0.8.3] (limits, 2026-12-24: An empty icon theme in the light scheme is not read) presets/kde.rs,
      the empty `[Icons] Theme`: K726 read an empty `Theme=` in the dark scheme alone; kde-breeze lays `breeze` with
      `follows_scheme` `Some(false)` in the light scheme by the same rule. Crate: native-theme; size S; checked:
      K726, the tests `an_empty_icon_theme_draws_breeze_s_icons_in_their_own_colours` and
      `an_empty_kde_icon_theme_keeps_the_files_colours`. Run: Q29's icon case under `cfg-light`: an empty `Theme=`
      against `Theme=breeze`, the monochrome and the colour icons' MD5s and colours; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 60; kde-more.md K782):* probe Q35 read an empty `Theme=` under
      `cfg-light`: Qt's theme 'hicolor' with the fallback 'breeze', as K726 in the dark; every monochrome icon
      equals `Theme=breeze`'s, as kde-breeze lays it (`breeze`, `follows_scheme` `Some(false)`); with no Theme line
      all 16 equal. dialog-information and dialog-warning are other files than breeze's under the empty theme in
      both schemes (K726, K782): the limits row 'Under an empty icon theme two colour icons are not breeze's', its
      own entry. The row is class D.

### Closed items from Limits: several crates (rows of limits.md without an id)

- [x] [measure 0.8.3] (limits, design run 6: The calendar is measured at scale 1 only) style.rs,
      `TextStyle::centre_baseline`; widgets/calendar.rs: The calendar is measured at scale 1 only, the
      baseline rule at other scales on one control. K187's sizes and places are not measured at other scales
      (all sizes logical); from right to left its places and keys are (K235). K188's formula is measured at
      scales 1, 1.25 and 2 on a plain combo box (K240). Crate: native-theme, connectors; size S; checked:
      K187, K188: `kde-measure/design-run-6/` holds scale 1 only, left to right; release in the sorting:
      0.8.3. Since: kde-more.md K327 (51a324c7c) confirms K242's sizes and baselines at 1.25, 1.5 and 2 and
      right to left at 1 and 2; right to left at 1.25 and 1.5 is not measured (K327's verdict).
  *Closed 2026-12-24, measured (core round 60; kde-more.md K477):* the open part, right to left at 1.25 and 1.5, was
      read by K477 (and K357 before it): every part of `KDatePicker` mirrors, x' = 284 − x − w, at each scale and
      scheme, the line and the names' ground to device columns 353 and 424 both ways, as K334's rule gives; probe
      Q35 found no new measurement needed. The row is class D.

### Closed items from Markdown: inline code, list markers and blockquotes in the model

- [x] [measure 0.8.3] (limits, 2026-12-24: The end of a rich-text list's number column is not read)
      presets/kde.rs, `rich_text`: K744 reads the numbers right-aligned, their right ink within one device pixel,
      and the item's text at 44, but not the end of the box a number is aligned in, so `number_align` `End` is laid
      against a column a connector chooses. Crate: native-theme; size S; checked: K744, the test
      `rich_text_is_qt_s_markdown_view`. Run: a `QTextBrowser` list of "1." to "10." and of "100.", the markers'
      ink against the item text's cursor and the list's indent, at 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 60; test `rich_text_s_markers_follow_q35_s_rules`):* probe Q35 read the
      column's end (kde-more.md K792): a number is right-aligned one space's whole advance before its item's text,
      x0 = cursor − hA(' ') − hA(number), 284 of 284 exact fits at Noto Sans 8 to 24 pt, light and dark, scales 1
      and 2, a number wider than the room cut by the view's left edge. `RichTextWidget::layout`
      (`RichTextLayout::QTextDocument`, new) states it, `number_start` and `marker_end` give it, kde-breeze states
      it. The row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-24: A rich-text bullet's size and gap at another font are not read)
      presets/kde.rs, `rich_text`: K743 reads the disc 6 x 6 and the gap 3 with Noto Sans 10 alone; kde-breeze
      states them at every font. Crate: native-theme; size S; checked: K743. Run: Q31's bulleted list under a
      kdeglobals font of 8, 14 and 20 pt, the disc's ink and the text's cursor, at 1 and 2; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 60; test `rich_text_s_markers_follow_q35_s_rules`):* probe Q35 read the disc
      at nine fonts (kde-more.md K793): floor(`QFontMetrics::height()` / 3) wide, its last ink one space's whole
      advance before the text, 42 of 42 at Noto Sans 8 to 24 pt and Cantarell 8; `RichTextLayout::bullet_size` and
      `marker_end` give both at any font, kde-breeze's stated 6 and 3 being the rule's at Noto Sans 10. The row is
      class D.
- [x] [measure 0.8.3] (limits, 2026-12-24: Rich text right to left is not read) presets/kde.rs, `rich_text`:
      K743 to K746 read a left-to-right document alone. Crate: native-theme; size S; checked: K743 to K746. Run:
      Q31's document laid right to left (and a Hebrew or Arabic text): the bullet's and the numbers' side, the
      numbers' alignment, a quote's margins; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 60; test `rich_text_s_markers_follow_q35_s_rules`):* probe Q35 read it
      (kde-more.md K794, K795): a block lays in its own text's direction (a Latin document stays left to right under
      a right-to-left application); a right-to-left block's markers stand right of its text, a number starting one
      space after the line's end from its start rounded halves up (24 of 24 at 1, 18 of 18 at 2), a quote's margins
      40 on both sides. `RichTextLayout::QTextDocument` states it, `right_to_left_number_start` gives the number.
      Where a right-to-left bullet stands was read, not fitted, and Arabic was not read: the limits row 'Rich text's
      right-to-left bullet', its own entry. The row is class D.
- [x] [measure 0.8.3] (limits, 2026-12-24: A nested rich-text list is not read) presets/kde.rs, `rich_text`:
      K743 and K744 read lists of one level. Crate: native-theme; size S; checked: K743 to K745. Run: Markdown
      lists of two and three levels, bulleted and numbered, and a quote in a quote: each level's text cursor, its
      marker's glyph and place; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (core round 60; `RichTextLayout::QTextDocument`'s doc):* probe Q35 read three levels of
      each (kde-more.md K796): the text cursor 4 + 40 × level, a disc at every bulleted level, a nested numbered
      list counting from 1, a quote's left margin 40 × level and its right margin 40 at every level. Four levels and
      a quote holding a list were not read: the limits row 'Rich text's right-to-left bullet' names them, its own
      entry. The row is class D.

### Closed items from the entries probe Q35 settled (core round 61, 2026-12-24)

- [x] [measure 0.8.3] (backlog 2600) **egui 0.37's submenu gap, for the facts.** A submenu opens egui's
      2.0 points from its menu's frame (`MenuConfig::submenu_gap`, new in 0.37): a
      field of the menu's configuration, not of the `Style`, so the mapping has no
      row for it, and no theme value reaches it (the connector's README says so). No
      platform fact gives a submenu's offset from its menu, and the model has no
      leaf for it. Gather it, then a model leaf (E4).
  *Closed 2026-12-24, measured (core round 61; kde-more.md K775, K481):* the facts it asked for are read: Breeze's
      submenu overlaps its menu by 5 px left to right and by 4 right to left on X11, its first row level with the
      item (K775, probe Q35), and by 4 under KWin Wayland from left to right, its top level with the item's (K481,
      probe Q3); the model's leaf is `menu.submenu_offset` (core round 60), which kde-breeze states for each, none
      from right to left under KWin Wayland, where no probe measured it (core round 61). What the egui crates do
      with it is the entry `[error 0.8.3] (KDE K775) egui-widgets, verify the submenu's place`.
- [x] [measure 0.8.3] (limits L238) gpui README, Widgets, Disabled views: A disabled `List`, `Tree` or
      `DataTable` still scrolls by the wheel. gpui-component's views have no disabled state; a disabled
      `ViewFrame` takes their presses and the focus, not the wheel. Whether a disabled Qt view lets the wheel
      scroll it was not read. Crate: gpui; size S; checked: Read: qtbase `QWidget::event` and
      `QAbstractScrollArea::wheelEvent` for a disabled widget; then, if Qt ignores it, the `ViewFrame` takes
      the wheel too; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 61; kde-more.md K776):* probe Q35 read it: a disabled Qt view (a list,
      a table, a tree, disabled itself or inside a disabled widget) is never scrolled by the wheel, which goes on
      to the scroll area round it, on X 60 a notch; `ListInteraction::QtItemView`'s doc states it (core round 60).
      The crate work is the entry `[error 0.8.3] (KDE K776) gpui, a disabled view and the wheel`.
- [x] [measure 0.8.3] (limits, design run 15: Control with Page Up and Page Down) gpui's tables and lists,
      disabled rows and Control keys beyond K274 to K277: Control with Page Up and Page Down, and a list's
      Control with Home and End, select the row they reach alone, as the measured Control keys that reach
      another row do (K277); Tab past two or more disabled rows side by side steps over them all, and
      Shift+Tab with the last row disabled leaves the table; where every row after a removed current row is
      disabled the nearest enabled row before it is made current. K274 to K277 measured the rest of the
      disabled rows and the Control keys (the design ruling on disabled rows, its N rules); these cases follow
      the measured rules and are said "not measured" in the crate's docs. Crate: gpui; size S; checked:
      `widgets/current_item.rs`, `CurrentItem`, `CurrentItem::key_skipping` and
      `CurrentItem::removed_skipping` docs; release in the sorting: 0.8.3. Measured since (51a324c7c):
      kde-more.md K290 (Control with the page keys, the list's Control with Home and End) and K291 (Tab and
      Shift+Tab beside several disabled rows) MATCH, the crate's docs to say so (decided, not built yet); the
      case of a removed current row with only disabled rows after it was not looked up here.
  *Closed 2026-12-24, measured (core round 61; kde-more.md K290, K291, K777):* the cases it named are read:
      Control with the page keys and a list's Control with Home and End (K290) and Tab and Shift+Tab beside
      several disabled rows (K291) match the crate's rules, and probe Q35 read the last one (K777): where every
      row after a removed current row is disabled, the nearest enabled row before it becomes current and selected,
      as `CurrentItem::removed_skipping` does. What the crate's docs still say is the entry [error 0.8.3] (KDE
      K777) gpui, `CurrentItem`'s docs.
- [x] [measure 0.8.3] (limits, 2026-12-23: Below scale 1 at a scale the probes did not read, or with rows of
      another height) egui-widgets, `date_picker`, the names' row: Below scale 1 at a scale the probes did not
      read, or with rows of another height, the calendar's rows are laid at egui's row height, not at the height
      of KDE's table. Where the probes read it (167 at 0.2 to 0.4, 169 at 0.5 and 0.6, 168 at 0.7 to 0.9, for
      rows 24 high at 1 as KDE's), the calendar lays its rows at KDE's table height (193e595bb, `row_height`).
      At any other scale below 1, and under a theme whose rows are not 24 high (another font or text scale),
      KDE's table was not measured; the pen's lower row, the line, the fill's last row and the tie columns
      follow the calendar's own height (at the scales read, rows of 24 give 16 tie columns other than KDE's).
      Crate: egui; size S; checked: the reviews of round 1 (minor 4) and round 2 (item 1), test
      `below_one_the_names_row_lays_kdes_cells`; release in the sorting: 0.8.3. Entered for 0.8.3, the KDE
      release: what a measurement must settle is settled before its release (the rationale's C14).
  *Closed 2026-12-24, measured (core round 61; kde-more.md K778):* probe Q35 read KDE's table at sixteen scales
      from 0.2 to 1 and Noto Sans 8, 10, 14 and 20 pt: `KDatePicker` alone lays it at K488's rule, H = 7 (h + 6) +
      round(round(s Wh) / s) − Wh, and `KDateComboBox`'s popup at its hint 7 (h + 6) at every one (48 of 48 each),
      h the font's height rounded; `DateTablePlacement::KDateTable`'s doc states both (core round 60). The crate
      work is the entry `[error 0.8.3] (KDE K778) egui-widgets, the date picker's rows`.
- [x] [measure 0.8.3] (limits, 2026-12-23: A press on a row scrolls the current item whole one double-click
      interval later) egui-widgets README, Limits; showcase-egui, the Basic list: A press on a row scrolls
      the current item whole one double-click interval later, by a rule partly not measured. Measured by
      probes P1b and P17 (KP-16, KP-17) and built: counted from the press; a press of any button on a row
      starting it, with Ctrl or Shift too, on the current row too, a second press anew, one on a disabled
      row, under the rows or on no row not; any key the view receives while it holds the focus (one that
      changes nothing too) or any scroll of the view that moves it ending it with no scroll at its end; the
      focus leaving, a press on the scroll bar's handle that moves nothing and rows inserted or removed not.
      A key ends it as it goes down, its release does not (K444, probe G4). Not measured: a side bar's
      rows (no wait); other intervals than 400 ms; the 57 to 147 ms the scroll came after the interval
      offscreen. Crate: egui-widgets, egui; size S; checked: K303, KP-1, KP-16, KP-17, K444; the tests
      `a_press_shows_its_row_whole_one_double_click_interval_later`,
      `a_key_during_the_wait_ends_it_with_no_scroll`, `a_scroll_during_the_wait_ends_it_with_no_scroll`,
      `any_key_ends_the_wait_and_the_focus_leaving_does_not`, `a_right_press_starts_the_wait`,
      `a_press_on_the_basic_list_shows_its_row_whole_one_double_click_interval_later`,
      `a_wheel_or_a_key_during_the_basic_lists_wait_ends_it`. Sources to read: a probe of the three not
      measured; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 61; kde-more.md K779 to K781):* the three it named are read: KDE's page
      list waits as a list does (K779: a left, right or middle press starts it, a key ends it, the focus leaving
      by Tab does not), at 200 and 1000 ms as at 400, counted from the press (K780), and a key held past the
      wait's end ends it at its press, a Shift held from before the press not (K781);
      `SidebarInteraction::KPageView`'s and `ListInteraction::QtItemView`'s docs state it (core round 60). The
      crate work is the entry `[error 0.8.3] (KDE K779) egui-widgets, the side bar's wait`; the scroll's lag after
      the interval is the entry `[measure 0.8.3] (limits, 2026-12-23: A press on a row scrolls the current item
      whole) the scroll's lag`.
- [x] [measure 0.8.3] (limits, 2026-12-23: A press on a row of a list or a table scrolls nothing) the
      connectors' lists and tables, the scroll after a press: A press on a row scrolls nothing; one
      double-click interval (`timings.double_click_ms`) after it the view shows the current item whole, as
      KDE's views do (K348, K303). Measured since by probes P1b and P17 (K362, K363): counted from the
      press, anew at a second press, started by any press on a row (left with or without Control or Shift,
      right, middle; the current row's too) and by none on a disabled row or under the rows; any key the
      focused view receives, one that changes nothing too, or any change of its scroll ends the wait with
      nothing shown; a change of the rows, the focus leaving the view and a press on the handle that moves
      nothing do not. Not measured: a side bar's rows (no wait), what ends the wait at other intervals than
      400 ms, a key's press against its release. Crate: iced (built: the list's and the table's wait, tests
      `a_press_shows_the_current_row_one_double_click_later`,
      `a_key_or_a_scroll_ends_the_wait_and_the_rows_changing_does_not`); size S; checked: K348, K362,
      K363, the ruling on the probes P1 to P8 (§2.1, §5). Run: K363's set-up on a page list's rows, at
      another interval, and with a key held past the end; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 61; kde-more.md K779 to K781):* the three it named are read: KDE's page
      list waits as a list does (K779), at 200 and 1000 ms as at 400, counted from the press (K780), and a key
      ends it as it goes down, held past the end or not, a Shift held from before the press not (K781). The crate
      work is the entry `[error 0.8.3] (KDE K779) iced, the side bar's wait`.

- [x] [measure 0.8.3] (limits, 2026-12-23: A side bar's right or middle press acts as a list's) iced's
      `SideBar`: A side bar's right or middle press acts as a list's: it chooses the row and gives the focus,
      not kept from what is round the bar (K293, K300, measured on a list); KDE's page list's right and middle
      presses no K row records. Crate: iced; size S; checked: the review of iced round 24, S2; test
      `the_right_and_middle_buttons_press_as_a_lists`. Run: K278's page list, a right and a middle press on an
      item and under the items; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (318cf1084):* measured by probe Q1 (KQ-1.4): KDE's page list's right and middle
      presses act as the left one on a row, and under the rows take the focus and keep the current row; the
      side bar does so (test `the_right_and_middle_buttons_press_as_a_lists`, on a row and under the rows).
  *Closed 2026-12-24, measured (core round 61; kde-more.md K789):* probe Q35 read KDE's page list: a right and a
      middle press on a row choose it, show its page and give the list the focus, as the left; a press under the
      rows gives the focus and keeps the current row and its page. The crate work is the entry `[error 0.8.3] (KDE
      K789) iced, the side bar's right and middle presses`.

- [x] [measure 0.8.3] (limits, 2026-12-23: A list with a row current leaves Left and Right to what is round
      it) iced's `List`: K293 and K349 measured Left and Right, with Control and without, on a list with no
      item current; with an item current no K row records what they do. Crate: iced; size S; checked: test
      `from_no_current_row_left_and_right_choose_the_first`. Run: K293's list with row 1 current, Left, Right,
      Ctrl+Left and Ctrl+Right; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (318cf1084):* measured by probe Q1 (KQ-1.5): with a row current Left, Right and
      their Control forms change nothing and the list keeps the focus; the list now keeps them (test
      `from_no_current_row_left_and_right_choose_the_first`).
  *Closed 2026-12-24, measured (core round 61; kde-more.md K790):* probe Q35 read it: in a `QListWidget` and a
      `QListView` with a row current, Left and Right, with Control or not, change nothing and reach the window,
      light and dark, both directions. The crate work is the entry `[error 0.8.3] (KDE K790) iced, Left and Right
      with a row current`.

- [x] [measure 0.8.3] (limits, 2026-12-23: A side bar leaves Page Up and Page Down to what is round it)
      iced's `SideBar`: K278 measured the page list's focus, Tab, Ctrl+Space and Ctrl+click, not its page
      keys; the side bar answers Up, Down, Home and End alone. Crate: iced; size S; checked: `key_target`.
      Run: K278's page list of more items than it shows, Page Up and Page Down; release in the sorting:
      0.8.3.
  *Closed 2026-12-23, fixed (318cf1084):* measured by probe Q1 (KQ-1.6): KDE's page list moves its page by
      the whole rows it shows less one, Control changing nothing; the side bar now does so (test
      `page_keys_move_by_the_whole_rows_shown_less_one`).
  *Closed 2026-12-24, measured (core round 61; kde-more.md K791):* probe Q35 read KDE's page list's page keys:
      Page Down and Page Up move the current row by the rows wholly shown less one, the page following, Ctrl+Page
      Down acting as Page Down, no page key reaching the window (the FlatList and List faces). The crate work is
      the entry `[error 0.8.3] (KDE K791) iced, the side bar's page keys`.

- [x] [measure 0.8.3] (limits, 2026-12-23: Every theme that states the double-click interval gets Qt's 5 px
      double-click distance and its 100 ms past the interval) iced `rows.rs`: the 5 px (K505) and the
      100 ms (K503) are Qt's, stated by no theme; the wait comes from core's
      `UiTimings::row_reveal_wait_ms` (core round 29), the distance from the connector's constant until core
      round 30's accessor; both apply wherever `timings.double_click_ms` is stated, of the presets kde-breeze
      alone. The 5 px count along each axis, in logical pixels (probe Q10, K541, K542; built
      537d2bf5e). None of the five kdeglobals keys probe Q8 tried changes the 5 px (K522), nor the four
      `kcminputrc` keys probe Q10 tried; `QT_DBL_CLICK_DIST` does (K543). Not measured: other platforms'
      distance and wait. Crate: iced; size S; checked: probe Q6, probe Q8, probe Q10, review 31 S3, review 32
      S2. Run: the double-click distance and the wait on the other platforms; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed:* the distance is the theme's `timings.double_click_distance_px` (core round 30),
      kde-breeze's 5, per axis in logical pixels, iced's own click's where a theme states none; the wait is
      `row_reveal_wait_ms`; the row is D (test `the_double_click_distance_is_the_themes`).

- [x] [error 0.8.3] (limits, 2026-12-23: Under kde-breeze a hovered Primary button's fill is the toolkit's own)
      native-theme src/presets/kde.rs, the Primary button's rule: the rule states the fill at rest and means
      it to stay in every state but the disabled one, but states none on HOVER, so `from_state` reports the
      hovered fill unstated and iced draws its own accent, #008fd2, where the theme's fill is #3daee9.
      Fix in core: kde-breeze rules for `variant=Primary` on HOVER, and on PRESSED where the plain PRESSED
      rule's fill wins (check what `from_state` reports there). Crate: native-theme; size S; checked: iced
      round 32, B4; review 32, S3; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (core rounds 30 to 34, merged at 2dd215ea5):* kde-breeze states the Primary
      fill on HOVER and PRESSED; iced paints it (test `kde_breezes_primary_button_keeps_its_fill_hovered_and_pressed`);
      the row is D.

- [x] [measure 0.8.3] (limits, 2026-12-23: Below scale 1 Qt's antialiased pen covers a pixel as model T's
      band does) native-theme-iced src/paint.rs, `pen_ring`: T is 1 to 1.8 steps from Qt's pen (K388); at
      K162's left edge under kde-breeze dark at 0.8 it gives blue 176.1 where KDE draws 173 and Qt's own pen
      in P21c's emulation 0 off, so that test holds 4 steps there. Clean room: Qt's antialiased pen coverage,
      then that edge's pixel by it. Crate: iced; size S; checked: P21c (K388, K390); the test
      `a_dark_frame_below_a_pixel_is_qts_antialiased_pen`; release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed:* `pen_ring` lays core's `qt_pen_path` passes (the ruling on probe G1's pen, P1);
      K162 dark at 0.8 is 2 steps off, every frame test edge within 3; the row is D.

- [x] [error 0.8.3] (limits, 2026-12-23: A frame's 1 px line lies 0.5 inside its edge where Breeze's frame pen lies 0.5005 inside)
      native-theme-iced src/paint.rs, `qt_line`, and native-theme's kde-breeze preset: Breeze draws a frame's
      outline with `PenWidth::Frame` 1.001, its centre 0.5005 inside the edge; kde-breeze states it 1 px, so
      the connector hands core's thin drawer a centre 0.5 inside, and below 1 a right or bottom edge moves to
      the next 1/64 step (K266's bottom at 0.75: row 26 23 of 255 where KDE's is 26; K328's right 3 steps,
      K162's right 2). With Breeze's pen the connector draws KDE's pixels (test
      `breezes_frame_pen_is_drawn_where_qt_draws_it`). Closed when core states 1.001 for the frames' outlines
      (core round 38 did so for the tab's line, the slider's thumb, the progress border, the grooves and the
      arrows; the outlines wait for a design ruling) and the frame tests run with 1.001, `frame_steps` at T's
      figures or better. Crate: iced, native-theme; size S; checked: P21c (K388, K390); review 36 M1; release
      in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (core round 39, merged at 9ddba2321; iced round 39):* kde-breeze records each
      frame's pen and path (`PartStyle::stroke_inset`, probe FP: `list.container` 1 at 0.5005, `button.body` and
      `toolbar.button` 1.001 at 0.5015) and iced lays the pen there; the frame tests run at the recorded pens,
      every edge within 1 step but D42 dark left at 0.8 (2), K266's row 26 at 0.75 KDE's 17 steps, K328's
      right KDE's red (test `breezes_frame_pen_is_drawn_where_qt_draws_it`); the row is D.

- [x] [error 0.8.3] (limits, 2026-12-23: A mnemonic's line lies where iced's own underline lies, one row)
      native-theme-iced `widgets::menu`, `TextLook::underline`: Qt draws the line with a 1.0 pen at the
      baseline + 2.5 under Noto Sans (+ 1.5 under DejaVu Sans), antialiased under a title (two rows, K612),
      not under an entry (one row, K613) (K639, K640); the model states no place, pen or antialiasing for it,
      so the connector draws one solid row where iced's `Span::underline` lies. Crate: native-theme, iced; size
      S; checked: probe Q19 (K639, K640), K597, K612, K613; the test `the_line_follows_the_mode_and_alt`;
      release in the sorting: 0.8.3 (the underline datum, core's, then the lanes').
  *Closed 2026-12-23, fixed (core round 40, merged at 01e1d67c6; iced round 39):* the connector draws the line
      core's `fonts::qt_mnemonic_line` gives in the marked piece's own face where a `window_scale` states the
      scale and the style its `centre_baseline` (tests `the_line_lies_where_kdes_qt_lays_it`,
      `a_fallback_faces_line_lies_by_its_own_figures`); the row is D; an entry's label a row low against K613
      is a row of its own.

- [x] [error 0.8.3] (limits, 2026-12-23: An entry's letters stand a row lower in the 29 px entry than KDE's)
      native-theme-iced `widgets::menu`, an entry's label: under kde-breeze, Noto Sans 10, scale 1, `&New`'s
      ink starts on row 11 of its entry where K613 records KDE's on row 10, and its mnemonic's line, laid on
      the label's baseline, on row 22 where KDE's is 21 (rows 43 and 44 against 42 and 43 at 2); the line lies
      11 rows under the ink's first as KDE's, so the label's baseline in the entry differs. Trace the entry's
      place of its label (its middle, `menu.item_label`'s `centre_baseline`) against K613's entry rect. Crate:
      iced; size S; checked: the test `the_line_lies_where_kdes_qt_lays_it` (iced round 39) against K613;
      release in the sorting: 0.8.3.
  *Closed 2026-12-23, fixed (iced round 40, 056ce09b3):* an entry's text line is centred between its paddings by
      whole pixels, the odd pixel above it (K181), its baseline the line's top plus half the line plus
      `centre_baseline` cut to 1/64 px (K188, QU's entry baselines); `&New`'s ink from row 10, its line on row 21
      (42 and 43 at 2), as K613's (test `the_line_lies_where_kdes_qt_lays_it`); the row is D.

- [x] [error 0.8.3] (limits, 2026-12-23: Above scale 1 a popup (a drop-down's list, a menu) lies where iced puts it, not on KDE's device pixel)
      native-theme-iced `scale::on_window`: K558 measured KDE's X11 popups at 1.25 too, placed at r(s × g) (g the
      whole-number place on the screen, the window held at r(W / s)) and sized r(s × size); the connector applies
      rule WIN below scale 1 only, so at 1.25 iced lays a popup at s × its logical place, a pixel off KDE's where
      the roundings differ (B127,84 button y 186; B128,83 combo and button x 140, y 185). Decide whether rule WIN
      holds above 1 and apply it (the place where `window_scale_at` states the origin follows from K558). Crate:
      iced; size S; checked: K558 (`out_q13_place_p_light_x1.25.txt`); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 40, c75b99d85):* under a theme whose `layout.popup_placement` is
      `GlobalRounded` (kde-breeze, core round 41) `on_window` places and sizes a popup on KDE's device pixels at
      every scale (K558 at 1.25: B128,83 combo x 140, button y 185); other themes keep iced's place (tests
      `a_popup_lies_where_kdes_does_beside_a_window_at_a_stated_origin`,
      `a_popup_is_iced_s_where_the_theme_states_no_placement`); the row is D.

- [x] [error 0.8.3] (limits, 2026-12-23: Below 1 no band of the current tab's outline lay on the bar's last device
      row) gpui's `widgets::TabBar`: KDE's current tab is one antialiased rounded path whose foot lies below the
      bar, its line's band on the bar's last device row (probe G1, K440); gpui's current tab had no bottom side.
  *Closed 2026-12-23, fixed:* 8236b9aae lays the selected tab below 1 as that path through native-theme's
      `qt_pen_path` and `qt_fill_path`, cut to the bar's device pixels; test
      `below_scale_one_the_current_tabs_foot_is_qts_pen`: G1's 10 pt bars at 0.2 to 0.8, light and dark, 28 of
      30 readings exact, the two at 0.5 a step off by kde-breeze's line stated 1 wide (limits.md's row on
      `TAB_BORDER_WIDTH`). What is left: the focus line at 0.2 (limits.md's class M row).
- [x] [error 0.8.3] (limits, 2026-12-23: kde-breeze stated the selected tab's line 1 wide, Breeze's pen 1.001
      rounded) native-theme's kde-breeze `TAB_BORDER_WIDTH`: Breeze draws the current tab with
      `PenWidth::Frame` 1.001 (platform-facts.md §2.11); below 1 Qt's thin drawer places the line by its path,
      half the pen inside the tab and its foot at the tab's height + s² + 1 less half the pen (K440), so laid by
      a stated 1 it was 0.0005 off: at 0.5 a step of 255 on the bar's last row.
  *Closed 2026-12-23, fixed:* core's dd654d427 (round 38) states `TAB_BORDER_WIDTH` 1.001; tests: gpui's
      `below_scale_one_the_current_tabs_foot_is_qts_pen`, 40 of 40 of G1's readings exact, light and dark
      (ef790ab07), and core's `breeze_s_current_tab_below_scale_1_is_g1_s_recording`.
- [x] [error 0.8.3] (limits, 2026-12-23: Below 1 the names' ground was one block and its line one row of one
      alpha, where KDE paints each cell apart) gpui's `widgets::DateField`: KDE's date table paints each cell of
      the names' row as an aliased rectangle under a transform moved to s × (x0 + X), its fill and its pen of one
      device pixel at Qt's coverage (K366, K368, K383 to K387).
  *Closed 2026-12-23, fixed:* e0273a5c0 lays each cell through `native_theme::qt_aliased_rect` (`names_below_one`,
      the egui calendar's rule), in rows as high as KDE's table where the probes read it (`names_row_height`);
      tests `below_scale_one_the_names_row_ends_and_lies_where_kdes_does` (987 of 987 cases of
      `names_row_below_one.txt`), `below_half_scale_the_names_line_lies_where_kdes_does`,
      `below_scale_one_the_names_row_is_painted_as_its_cells`; the seam columns by the egui calendar's test of the
      same rule. What is left: the calendar's own rows stay 24 high below 1, as gpui lays them.
      *Restated 2026-12-23 (review 20 of the gpui lane, M1):* `names_row_height` took the probe window's table
      heights (K488: the window's rounding, not the picker's) into the product; it is gone, the names' row is
      laid at gpui's own height, and the tests give each reading its window's table by K488's rule (Wh 291,
      `probe_row`). The difference to KDE's popup is limits.md's class M row "the names' row below 1, its
      height".

- [x] [error 0.8.3] (KDE K503) egui-widgets' reader of `row_reveal_wait_ms` (`views.rs` `reveal_wait`) gets `None`
      there too; check it as the gpui entry above (core round 57, N6; split per crate in core round 58). Crate:
      egui-widgets; size S; checked: core round 57's method; release in the sorting: 0.8.3.
  *Closed 2026-12-24, checked (egui round AG, closed in the merge of core round 61):* `views::reveal_wait` passes
      the method's `None` on, and its two callers, the side bar and the table, keep no wait of their own; its doc
      says so.

- [x] [error 0.8.3] (KDE K243) egui-widgets' spin box answers the keys and checks typing by Qt's rules under every
      preset (`spin_box.rs`: Page Up and Page Down ten steps, Ctrl a step of ten, Enter keeping the focus and
      selecting the number, K243; `spin_box::numbers`, `QSpinBox`'s and `QDoubleSpinBox`'s check by the clean-room
      description); the sweep did not list it, egui round AH found it gating the field module (its Escape, K270, is
      gated there). Gate it on `input.interaction`, which kde-breeze alone states (core round 57); where it is `None`
      the number field holds the range and step the application gives and reads text by Rust's documented
      `f64::from_str`, binding no platform key (`prep/datums-decision.md` §3.3 2). Crate: egui-widgets; size S;
      checked: `spin_box.rs` and its module doc, read on `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, review AH M3; test `under_adwaita_the_field_binds_no_qt_key`):*
      `SpinBox` runs K243's keys and Qt's check of typed text only where the theme states `input.interaction`
      `QLineEdit`: Page Up and Page Down by ten steps, Ctrl's step of ten (keys and a held arrow), a key's step
      selecting the number, Enter keeping the focus and selecting it, white space dropped and text refused by the
      clean-room check. Where it states none, Up and Down alone step it, with no modifier, as egui 0.38.0's
      `DragValue` (`src/widgets/drag_value.rs`, `count_and_consume_key(Modifiers::NONE, Key::ArrowUp)`), selecting
      nothing; text counts where `f64::from_str` reads a number of the range, nothing refused or tidied; Enter
      lets go of the focus as egui's `TextEdit`. With the gate taken away the test fails: `["Up selects
      Some(0..2)", "Page Up: 61", "Ctrl+Up: 61", "' 7': 7 [\"7\"]", "'x' refused: [\"7\"]", "Enter keeps the
      focus"]`. The wheel's Ctrl stays on its own datum, `input.wheel_steps`.

- [x] [error 0.8.3] (KDE K267) The egui showcase's Basic list (`examples/showcase-egui/pages/basic.rs`, the list and
      `list_keys`) runs Qt's item view under every preset: its keys, `views::Presses`' pairing, the reveal wait, a
      right or a middle press choosing, a Ctrl+click deselecting and a press giving the focus. Gate it on
      `list.interaction`, which kde-breeze alone states (core round 57); under `None` the list is press-only, as
      egui-widgets' table is (a left press chooses, egui's own double click, no key, no focus at a press). Found in
      egui round AH gating the table. Crate: egui (showcase); size S; checked: `pages/basic.rs`, read on
      `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, review AH S1; test `under_adwaita_the_basic_list_is_press_only`):*
      the Basic list runs Qt's item view only where the theme states `list.interaction` `QtItemView`: its keys,
      the one Tab stop, the pairing of presses, the reveal wait, a right or a middle press choosing, a Ctrl+click
      deselecting, a press giving the focus, the bar's and the disabled row's focus, the Escape lock and the
      first row made current at the focus. Where it states none, a left press on a row chooses it, and nothing
      else of those runs. With the gate taken away the test fails: `["the press's focus: Id::unique(…)", "a
      Ctrl+click: None", "Down: Some(3)"]`; its right and middle presses chose nothing there either, so the run
      does not show that part's gate (not settled why; the kde-breeze test
      `the_lists_left_right_and_other_presses_act_as_measured` holds Qt's side). The kde-breeze-only Down of
      `a_press_on_the_basic_list_shows_its_row_whole_one_double_click_interval_later` no longer runs under
      windows-11.

### Closed items from iced: probe Q35's and Q36's readings (iced round 48)

- [x] [error 0.8.3] (KDE K790) iced's `List` keeps Left and Right with a row current, where KDE's list passes them
      on: probe Q35 (kde-more.md K790, core round 60) reads Left and Right, with Control or not, in a `QListWidget`
      and a `QListView` with a row current changing nothing and reaching the window, light and dark, both
      directions, a table moving its current cell's column first. `widgets::List` keeps them and changes nothing
      (`Panel::update`, K468's reading of the focus kept). Pass them on under `list.interaction` `QtItemView`,
      with no row current as K293 and K349 read it. Crate: iced; size S; checked: limits.md's `side_key` row, the
      test `from_no_current_row_left_and_right_choose_the_first`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 48):* a list with a row current passes Left and Right on, with Control
      or not, changing nothing (`Panel::update` no longer captures them); with no row current they choose the
      first row as before (K293, K349). The doc of `widgets::List`, of `side_key` and the README say so; the test
      `from_no_current_row_left_and_right_choose_the_first` holds what stays.
- [x] [error 0.8.3] (KDE K791) iced's `SideBar` takes Ctrl+Page Up and Ctrl+Page Down as nothing, where KDE's page
      list takes them as Page Up and Page Down: probe Q35 (kde-more.md K791, core round 60) reads Page Down and Page
      Up moving the current row by the rows wholly shown less one, the page following, Ctrl+Page Down acting as
      Page Down, and no page key reaching the window (the FlatList and List faces); `key_target` moves the page
      keys alone, Control changing nothing (K469). Crate: iced; size S; checked: limits.md's `key_target` row,
      the test `page_keys_move_by_the_whole_rows_shown_less_one`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, held already (iced round 48):* `widgets::SideBar` takes Ctrl+Page Up and Ctrl+Page Down as
      Page Up and Page Down and captures every page key: `view_key` hands Control with the key and `key_target`
      reads it for a table's Home and End alone, and `page_keys_move_by_the_whole_rows_shown_less_one` runs both
      with Control and without ("Control changes nothing" there is K791's "Ctrl+Page Down acting as Page Down").
      The entry read the doc's wording as a key taken as nothing.
- [x] [error 0.8.3] (KDE K797) The space between a rich-text document's blocks outside a list is not the theme's in
      iced: kde-breeze states `rich_text.block_spacing` (one block margin, floor(pixel size / 2), K797 to K801), which
      `widgets::RichText` lays inside the lists it lays alone; the space between the document's other blocks
      (paragraphs, headings, quotes, code blocks) is the application's `markdown::Settings::spacing`, and the iced
      showcase passes iced's own (`Settings::with_text_size`). iced reuses that one number as a list's padding where
      `list_indent` is unstated and as the gap before a number's item text, so a `RichText` method that gives the
      document's settings the block spacing moves those too: say which of them follow it. Crate: iced; size S;
      checked: core round 60's `RichTextWidget::block_spacing` doc, the test
      `list_items_stand_one_block_margin_apart`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 48):* `widgets::RichText::settings` gives a document's `markdown::Settings`
      the theme's block spacing (`rich_text.layout`'s rule at the document's text size, else
      `rich_text.block_spacing`; the application's own where unstated) with `RichText::style`'s style, so every
      block stands one block margin apart, a heading's and a code block's too (K834, K835); the iced showcase
      passes its settings through it. Of iced's reuses of the number the doc names the two the viewer does not
      lay itself (a bulleted list's indent with no `list_indent`, a numbered list's gap where it lays no numbers);
      kde-breeze states every list part, so there only the space between blocks moves. Test
      `the_documents_blocks_stand_the_themes_spacing_apart`.

### Closed items from iced: values without a source (iced round 48)

- [x] [error 0.8.3] (KDE K809) The iced connector borrows values probe Q37 states (core round 62): the bar title's
      corners from `menu_bar.item(state).corners` and its text from `menu_bar.item_label(state)`, now stated at rest
      (#232629 / #fcfcfc, K809; hovered and open K171, disabled K222), not the menu's row's (the iced sweep's K1); the
      bar's padding, the titles' gap and the menu's place from `menu_bar.bar(NONE).padding`, `menu_bar.item_gap` and
      `menu_bar.menu_offset` (K809, K810); the label-to-shortcut gap from `menu.shortcut_gap` (K2; K816: 4); the sort
      arrow from `list.sort_arrow`'s size and pen (K3; K817); the grid and section lines from `list.grid_width` and
      `list.header_separator(NONE).min_size[0]` (K4; K818); the title-to-close gap from `dialog.title_close_gap` (K5;
      K833); a drop-down's placeholder from `combo_box.placeholder` (K7; K820); the date picker's panel from
      `calendar.popup` where stated, iced_aw's own otherwise (K9). Crate: iced; size M; checked: the iced sweep's
      findings K1 to K5, K7, K9; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 48):* the titles take `menu_bar.item_label` at rest (the existing read,
      now stated) and `menu_bar.item`'s corners; `widgets::menu::bar` pads the bar by `menu_bar.bar(NONE).padding`,
      stands the titles `menu_bar.item_gap` apart and lowers a title's menu by `menu_bar.menu_offset`'s second
      number, an offset along the bar `Unmapped` (`iced_aw` stands the menu at the title's edge); a row's
      shortcut `menu.shortcut_gap` from its label; a table's sort arrow at `list.sort_arrow`'s size and pen, its
      grid `list.grid_width` and its section lines `list.header_separator(NONE).min_size[0]` wide; a dialog's
      title `dialog.title_close_gap` before the close button; a drop-down's and an editable combo box's
      placeholder in `combo_box.placeholder`; the date picker's panel `calendar.popup` where it states a fill, a
      line or corners. Each where `None`, the connector's earlier value; for the date picker the menu's panel, not
      `iced_aw`'s own as this entry asks: the `[error 0.8.3] (KDE K241)` entry. Tests
      `tab_stops_at_no_title`, `the_bars_padding_gap_and_menu_place_are_the_themes`,
      `the_shortcut_stands_the_themes_gap_from_its_label`, `the_tables_lines_and_sort_arrow_are_the_lists`,
      `dialog_header_keeps_the_gap_and_whole_pixels`, `the_placeholder_is_the_combo_boxs`,
      `the_fields_placeholder_is_the_combo_boxs`, `date_picker_panel_is_the_calendars_popup_where_stated`.
- [x] [error 0.8.4] (sweep O5) A menu panel with no stroke, corners or shadow of its own takes the popover's
      (`popover.panel`): `mapping/styles/aw.rs` `menu_source`, `mapping/styles.rs` `menu_source` and
      `widgets::menu`'s shadow; every preset but kde-breeze. The sweep reads it as borrowed; the code cites the
      0.8.0 spec's §5 (notes to the table, the menu's popup frame) and platform-facts §2.6 (the popup border is
      §2.16's), so round 47 left it. Wants a ruling. Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md
      O5; release in the sorting: 0.8.4.
  *Closed 2026-12-24, not an error (iced round 48, the review of iced round 47, M3, the coordinator's ruling):*
      docs/archive/v0.8.0-spec.md §5, the note on the menu's popup frame and `menu.panel_padding_*`, states it:
      0.7.2 frames a menu's popup with `popover.border` and, where the panel's padding is unset, insets the items
      by the popover's padding, and those values stay at `popover.panel` alone, where a connector reads them for
      a menu as it does in 0.7.2; platform-facts §2.6 gives the menu's border colour, line width and shadow as the
      popup's of §2.16. The code keeps the fallback and cites both.
- [x] [error 0.8.4] (sweep O2) A menu panel's padding falls back to the popover's (`popover.panel`) where
      `menu.panel` states none: `widgets::menu`'s `menu_look`. Built in iced round 47 as "no longer the
      popover's", `iced_aw`'s 5 on every side in its place.
  *Closed 2026-12-24, not an error (iced round 48, the review of iced round 47, M3):* the same clause of the
      0.8.0 spec's §5 states the popover's padding for a menu whose panel states none; adwaita (8), windows-11
      (15, 16, 17, 16) and material-3 (8 above and below, 0 at the sides) state `popover.panel` padding and no
      `menu.panel` padding, so round 47's change moved their menus to `iced_aw`'s 5. Round 48 restores the
      popover's step in `menu_look`'s `side` and the `inset` and `vertical` docs (kde-breeze, which states
      `menu.panel` padding 3, unchanged).
- [x] [error 0.8.3] (KDE, sweep K1) A menu bar title's text at rest has no datum: kde-breeze's
      `menu_bar.item_label` base states no colour, so `widgets::menu::bar` draws the title at rest in iced's flat
      button's text colour (before round 47, `menu.item_label(NONE)`'s, a menu row's). Under the connector's own
      `to_theme` that colour is `background.base.text`, `colors.window.foreground` (#232629 for kde-breeze light,
      as before), so the showcase does not change; under iced's stock `Theme::Light` the titles are black. The datum:
      `menu_bar.item_label(NONE).color` in kde-breeze, light and dark, from probe Q37 (a `QMenuBar`'s title at
      rest). Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md K1; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* the bar's
      titles take `menu_bar.item_label`, which kde-breeze states at rest since core round 62 (K809: #232629 /
      #fcfcfc), and `menu_bar.item`'s corners (test `the_bars_padding_gap_and_menu_place_are_the_themes`); the closed
      `(KDE K809) The iced connector borrows values probe Q37 states` names it.
- [x] [error 0.8.3] (KDE, sweep K2) A menu row's gap between label and shortcut is `layout.widget_gap`, the gap
      between widgets: `widgets::menu`'s `menu_look` measures a menu's width with it, and stands it before the
      submenu arrow where no `menu.arrow_column` is stated. The datum: a menu label-to-shortcut gap, from probe
      Q37 (`QMenu` popups whose rows have shortcuts of several widths, `sizeHint().width()` less the label, the
      shortcut, the paddings and the arrow column). Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md
      K2; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* a menu row's
      shortcut stands `menu.shortcut_gap` from its label (K816; test
      `the_shortcut_stands_the_themes_gap_from_its_label`); the closed `(KDE K809) The iced connector borrows values
      probe Q37 states` names it.
- [x] [error 0.8.3] (KDE, sweep K3) A sorted column's arrow is drawn at the combo box's chevron size and stroke:
      `widgets::table`'s `table_look` writes `marks.arrow` at `combo_box.chevron(NONE)`'s, where kde-breeze's
      `list.sort_arrow` states its colour alone. The datum: `list.sort_arrow` size and stroke width, from probe
      Q37 (a `QHeaderView` with `setSortIndicatorShown(true)` under Breeze, the arrow's pixel box and line at 1
      and 2). Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md K3; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* a sorted
      column's arrow takes `list.sort_arrow`'s size and pen (K817; test
      `the_tables_lines_and_sort_arrow_are_the_lists`); the closed `(KDE K809) The iced connector borrows values probe
      Q37 states` names it.
- [x] [error 0.8.3] (KDE, sweep K4) A table's grid lines and the lines between its header sections take the
      separator widget's width (`separator.thickness`): `widgets::table`'s `table_look`, `grid_width` and
      `section_line`. K152 is cited for their fill only. The datum: the list's grid and header-section line
      width (for example `list.header_separator.min_size`), or the K row that measured the 1 px lines, from probe
      Q37. Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md K4; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* a table's grid
      is `list.grid_width` and its section lines `list.header_separator(NONE).min_size[0]` wide (K818; test
      `the_tables_lines_and_sort_arrow_are_the_lists`); the closed `(KDE K809) The iced connector borrows values probe
      Q37 states` names it.
- [x] [error 0.8.3] (KDE, sweep K5) A dialog's gap between its title and its close button is
      `layout.widget_gap`: `widgets::dialog`'s `Paddings::of` and `title_gap`, read by `boxes.rs`
      `dialog_header`; the title's room ends there, so it decides where a long title is cut. The datum: a dialog
      title-to-close gap, from probe Q37 (the Kirigami dialog of K255 and K269 with a title long enough to
      elide: the title's trailing edge against the button's leading edge). Crate: iced; size S; checked:
      reviews/sweep-unsourced-iced.md K5; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* a dialog's
      title stands `dialog.title_close_gap` before the close button (K833; test
      `dialog_header_keeps_the_gap_and_whole_pixels`); the closed `(KDE K809) The iced connector borrows values probe
      Q37 states` names it.
- [x] [error 0.8.3] (KDE, sweep K7) A drop-down's and a pick list's placeholder takes the text field's colour
      (`input.placeholder(NONE)`, kde-breeze #707d8a): `widgets::drop_down`'s `drop_down_look` and
      `mapping/styles.rs` `pick_list_source`; the model's combo box has no placeholder part. The datum: a combo
      box placeholder colour, from probe Q37 (`QComboBox::setPlaceholderText`'s colour, light and dark, under
      Breeze). Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md K7; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* a drop-down's
      and an editable combo box's placeholder are lettered in `combo_box.placeholder` (K820; tests
      `the_placeholder_is_the_combo_boxs`, `the_fields_placeholder_is_the_combo_boxs`); the closed `(KDE K809) The
      iced connector borrows values probe Q37 states` names it.
- [x] [error 0.8.3] (KDE, sweep K9) The `iced_aw` date picker's panel is the menu's (`menu.panel(NONE)`, else
      `popover.panel`): `mapping/styles/aw.rs` `date_picker`. The datum: a calendar panel's fill, line and
      corners, from K187 and K241's `KPopupFrame` round `KDatePicker` (probe Q37). Crate: iced; size S; checked:
      reviews/sweep-unsourced-iced.md K9; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 48, 4f6307972; the audit of the open entries after the merge):* the date
      picker's panel is `calendar.popup` where it states a fill, a line or corners, the menu's panel elsewhere (test
      `date_picker_panel_is_the_calendars_popup_where_stated`); `iced_aw`'s own panel there is the `[error 0.8.3] (KDE
      K241)` entry's; the closed `(KDE K809) The iced connector borrows values probe Q37 states` names it.

### Closed items from Model: the caret beyond its blink

- [x] [measure 0.8.3] (KDE K806) widgets/input.rs, `input.caret_typing` for the number field: K806 measured a
      `QLineEdit` alone (solid while typed in, the blink restarting at each key's release), and `input` holds the
      text field and the number field in one value, which the model cannot state apart, so kde-breeze's
      `SolidUntilRelease` stands for a `QSpinBox`'s editor unmeasured; the doc of `InputWidget::caret_typing` and
      of `CaretTyping::SolidUntilRelease` says so (core round 61). If the spin box differs, the model needs the
      value per variant (additive). Crate: native-theme; size S; checked: K806, K807. Run: probe Q37 (asked for
      it): Q36's `q36_cursor.py` typing set-up on a `QSpinBox` and a `QDoubleSpinBox`, presses 150 ms apart and a
      key held 450 ms, the caret's frames against the release, light and dark, at 1 and 2; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, measured (core round 62; kde-more.md K828):* probe Q37 typed into a `QSpinBox` and a
      `QDoubleSpinBox` with Q36's set-up: solid while typing as the `QLineEdit` of K806 (no hide between presses 150
      ms apart, 16 of 16; the first hide 478 to 636 ms after a key's release; a key held 450 ms shown all along), so
      kde-breeze's `SolidUntilRelease` holds for the number field and no value per variant is needed; the docs of
      `InputWidget::caret_typing` and `CaretTyping::SolidUntilRelease` say so.
- [x] [error 0.8.3] (KDE K806) The iced connector does not follow KDE's caret beyond its blink in iced's `TextInput`
      and `TextEditor`: kde-breeze states that a read-only field shows no caret (`caret.shown_in_read_only`
      `Some(false)`, K803), that a single-line field keeps it solid while typed in and restarts the blink at each
      key's release (`input.caret_typing` `SolidUntilRelease`, K806) and a multi-line one shows it at each press and
      keeps blinking (`text_area.caret_typing` `ShownAtPress`, K807), and that a line of both directions draws one
      caret with a direction flag (`caret.direction_mark` `QtFlag`, K808). Crate: iced; size S; checked: K803 to
      K808; release in the sorting: 0.8.3.
      *iced, 2026-12-24 (iced round 47):* `caret.shown_in_read_only` `Some(false)` holds already: the
      connector has no read-only field (a `widgets::TextField` or `TextArea` with no `on_input` is disabled and
      takes no focus, so it draws no caret). Not built: `input.caret_typing` and `text_area.caret_typing`
      (`widgets::TextField` and `TextArea` restart the blink at each change of text, cursor or focus, through a
      held key too), size S, and `caret.direction_mark` (`QtFlag`, a flag on the caret the connector paints over
      iced's, from the paragraph's run direction at the cursor), size M; both next round.
  *Closed 2026-12-24, built (iced round 48):* `widgets::TextField` holds the caret shown from a key's press to
      its release and restarts the blink there under `input.caret_typing` `SolidUntilRelease` (K806; the number
      field's editor is a `TextField`, as K828 measured a `QSpinBox`'s); `widgets::TextArea` shows it at a press
      and keeps the blink's phase under `text_area.caret_typing` `ShownAtPress` (K807); `TextArea::read_only`
      takes no edit and draws no caret where `caret.shown_in_read_only` is `false` (K803; iced's `TextInput` has
      no read-only state, so the field has none); a field's line of both directions under
      `caret.direction_mark` `QtFlag` draws one caret where the text before it ends, flagged in K808's device
      pixels at scales 1 and 2 (`widgets::caret_flag`). The text area's flag is left: the `[error 0.8.3] (KDE
      K808)` entry. Tests `a_held_key_keeps_the_fields_caret_until_its_release`,
      `a_key_shows_the_areas_caret_and_its_blink_keeps_its_phase`,
      `a_read_only_area_edits_nothing_and_shows_its_caret_as_stated`,
      `a_line_of_both_directions_flags_its_caret_as_k808_reads`.

- [x] [error 0.8.3] (sweep 1) egui-widgets' table draws the line between two column titles `separator.thickness`
      wide (`table.rs`, `Themed::of` and the header's rest), the separator widget's line, where
      `list.header_separator` states no width. Datum: the header separator's width on `list.header_separator` (its
      stroke or `min_size`), measured on a `QHeaderView` section line (K152, K721 place it); the connectors read it.
      gpui's `table_parts.rs` borrows the same. Crate: native-theme, then egui-widgets and gpui; size S; checked:
      the sweep's site list, `widgets/list.rs`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, from core round 62's datum; test
      `a_title_is_its_sections_state_and_its_line`, which asserts K818's 1):* the line between two column titles
      is `list.header_separator(NONE).min_size[0]` wide (`table.rs`, `title_line`: the title's line, the rest of
      the header's and the header's own share of a column line), no line where it is no length; kde-breeze
      states 1 (kde-more.md K818). The separator widget's `separator.thickness` is no longer read there.

- [x] [error 0.8.3] (sweep 2) egui-widgets' sort arrow takes `combo_box.chevron`'s size, shape and pen (`table.rs`,
      `Themed::of`, `Look::title`, `arrow_room`), with `icon_width` and `fg_stroke` at the end, where
      `list.sort_arrow` (an `IconStyle`) has its own `size` and `stroke_width` and only its colour is stated (K163,
      K222). Datum: kde-breeze states `list.sort_arrow`'s size and pen from K163's measurement; the connector reads
      them. Crate: native-theme, then egui-widgets; size S; checked: the sweep, `presets/kde.rs`'s sort arrow;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, from core round 62's datum; test `the_sort_arrow_takes_its_own_size`:
      patched to 16 the arrow's ink grows by more than 4 against kde-breeze's, which stays under 14):* the sort arrow is drawn in
      `list.sort_arrow`'s size and pen (`table.rs`, `Themed::of`), egui's `icon_width` and the scope's pen where
      unstated; kde-breeze states 10 and, after core round 63's S1, `ARROW_STROKE_WIDTH` 1.001 (kde-more.md K42,
      K817), the chevron's values now read from the arrow's own part.

- [x] [error 0.8.3] (sweep 5, the step icons) egui-widgets' date picker sizes its steps' icons by `button.icon`
      (`date_picker.rs`, `Parts::icon`), a push button's icon, where K272 read `KDatePicker`'s six buttons as
      stand-alone `QToolButton`s, outside any tool bar, their icons 16 by 16: kde-breeze's `button.icon` is 16
      (`ICON_SMALL`), so the value holds, but by a borrowed part; `toolbar.button_icon` is a tool bar's, 22
      (`ICON_TOOLBAR`), and egui round AH's move to it drew 22 (review AH, M1; undone in egui round AI, test
      `navigation_buttons` asserting K272's 16). Datum: a stand-alone tool button's icon size (or a calendar step
      icon), kde-breeze stating K272's 16; the connector reads it. Crate: native-theme, then egui-widgets; size S;
      checked: K272, `presets/kde.rs` `ICON_SMALL`, `ICON_TOOLBAR`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, d44c0305f, from core round 63's datum; test `navigation_buttons`: 16
      under kde-breeze, 20 patched):* the date picker's step icons are `icons.sizes.small` (kde-more.md K272, K812),
      egui's `icon_width` where it is unstated; `button.icon` is no longer read there (the review of round AI, S5).

- [x] [error 0.8.3] (egui sweep 2) native-theme-egui draws a table's header, column, row and resize lines
      `separator.thickness` wide (`style::roles::list`), the separator widget's width, as no datum states a grid
      line's width. egui_extras' own lines are `Stroke::NONE` (egui-0.38.0 `src/style/table_style.rs`,
      `TableStyle::default`), so its own width draws no grid and no header line at all, which K152 and K721 show
      KDE drawing; the borrowed width stays until the datum lands. Datum: `list.grid_width` (probe Q37 measures it
      on a `QTableView` grid and a `QHeaderView` section line); the connector reads it into
      `visuals.table.{header,column,row,resize}_stroke.width`, and egui-widgets' table with it. Crate:
      native-theme, then egui (and gpui's `table_parts.rs`); size S; checked: `style::roles::list`,
      `mapping.toml`'s `separator.thickness` row; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, from core round 62's datums; tests
      `stripes_and_grid_for_some_true_some_false_none`, the contract's T2 and T10):* the table's column, row and
      resize lines take `list.grid_width` (K818: 1) and the line under the header
      `list.header_separator(NONE).min_size[0]` (K818: 1), the part whose fill already gives its colour;
      where a width is unstated, egui_extras' own, `Stroke::NONE` (egui-0.38.0 `src/style/table_style.rs`,
      `TableStyle::default`); the resize line at rest is the column line, so that a resizable column sets aside the gap a fixed one does (egui_extras' `resolve_column_separators`), none where no width is stated. `separator.thickness`
      writes the separator scope alone. The ruling named "the header's stated bottom stroke"; the line under
      the header reads `list.header_separator`'s width, as core round 62's entry names it: `list.header(NONE)`'s
      bottom side (kde.md B22, 1) states the same width, and the contract's splice test cannot state one side of
      a stroke alone.
  *Corrected 2026-12-24 (egui round AJ, the review of round AI, M2 and S1):* the line under the header takes the
      bottom side of `list.header(NONE)`'s stroke (kde.md B22; `mapping::build::bottom_line_width`, T2 splicing the
      whole stroke as a table probe), `list.header_separator(NONE).min_size[0]` staying the line between two titles
      alone; and the resize line at rest is the column line only where `list.grid_width` is stated, egui's own
      `None` elsewhere (`Visuals::table_resize_stroke`).

- [x] [error 0.8.3] (egui sweep 3) native-theme-egui sets a check box's least row, `spacing.interact_size.y`, to
      the indicator's width `checkbox.indicator(NONE).min_size[0]` where stated (`style::roles::checkbox`), a
      width taken for a height; with none stated it keeps the base style's (`button.body(NONE).min_size[1]`).
      Datum: a check box row's least height (probe Q37 measures a `QCheckBox`'s row), read into
      `interact_size.y` in the check box scope, the base style's where unstated. Crate: native-theme, then egui;
      size S; checked: `style::roles::checkbox`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI, from core round 62's K824; tests `a_check_rows_height_is_its_containers`,
      `checkbox_cell_writes_its_rows`, the contract's T2 and T10):* a check box's and a radio button's row,
      `interact_size.y`, is the larger of `checkbox.container(NONE).min_size[1]` (`radio.container` for the radio)
      and the label's line with the container's padding above and below (`style::roles::check_row`; kde-breeze:
      at least 20, the line plus 2 and 2, K824's 22 at Qt's 18); where the theme states neither, egui's own,
      `Spacing::default().interact_size.y` (egui-0.38.0 `src/style/spacing.rs`), never the indicator's width
      nor the base's button height.

- [x] [error 0.8.3] (KDE K818) The egui connector's table lines take `separator.thickness` (the egui sweep's 2): read
      `list.grid_width` for the grid's rows and columns and `list.header_separator(NONE).min_size[0]` for the header's
      lines (K818: 1 logical px), egui_extras' own where `None`. A check box's and a radio button's least row (3) is
      `checkbox.container`'s and `radio.container`'s padding round the text line and their least size (K824: 22 = 2 +
      18 + 2, at least 20), not the indicator's width; a pressed button's line (4) is `button.body(PRESSED)`'s (K825:
      #3daee9 by the mouse, no ring), not the focused one's. Crate: egui; size S; checked: the egui sweep's findings 2
      to 4, K818, K824, K825; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AI):* the lines and the rows as the two entries `(egui sweep 2)` and
      `(egui sweep 3)` above close them; a pressed button's line (4) is `button.body(PRESSED)`'s alone since egui
      round AH (2d6bc2ace, egui's `active` entry), a keyboard focus left to the plugin's ring.

### Closed items from Model: the sweeps' datums and probe Q37's chrome

- [x] [measure 0.8.3] (KDE K241) presets/kde.rs, `calendar.popup`: the panel a `KDateComboBox` opens its `KDatePicker`
      in (fill, line, corners, padding) was not measured; K241 (the year selector's `KPopupFrame`) and K730 (the
      popup's heights) are the nearest rows, so kde-breeze states none. Crate: native-theme; size S; checked: K241,
      K730, `CalendarWidget::popup`. Run: a probe that opens a `KDateComboBox`'s popup (the binding to be checked) and
      grabs it, light and dark, at 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K859, K860):* probe Q38 opened a `KDateComboBox`'s
      popup: a `KDatePickerPopup`, a `QMenu`, drawn as Breeze's menu panel (its corners ARGB-equal to a plain
      `QMenu`'s in 16 of 16 cases, the picker 4 from the outer edge), so kde-breeze's `calendar.popup` takes the
      menu panel's fill, line, corners and padding (`menu_panel_frame`); square without compositing, as a menu's;
      its shadow and fade under KWin were not read. Test `probe_q38_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K132) presets/kde.rs, `combo_box.item`: whether a combo box's popup rows take an item
      view's row look (`list.row`, `list.highlight`) where `combo_box.item` states nothing, which iced's drop-down
      merges (the iced sweep's K8); K132 measured the rows' height, text and highlight, not that they are a view's
      rows. Crate: native-theme; size S; checked: K132, K219. Run: a `QComboBox` popup's row beside a `QListView` row
      of the same text under the pointer, at rest and disabled, their pixels compared, light and dark, at 1 and 2;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K861, K862):* probe Q38 grabbed a `QComboBox`'s popup
      beside a `QListWidget`: the popup's rows are not a view's rows (rows 31 then 30 against 24, the text's ink 4
      from the edge against 7, the highlight over the whole row in a 1 px line against the view's inset of 1), so
      a connector draws `combo_box.item` and `combo_box.row_padding`, not `list.row` and `list.highlight`;
      kde-breeze's values agree with K132. The first row's 31 has no datum: the entry [error 0.8.3] (KDE K861).
- [x] [measure 0.8.3] (KDE K333) presets/kde.rs, `font`: `typography.body.style` and `typography.monospace.style` are
      Normal where kdeglobals states no font, taken from 0.7.2's `require_font` with no row (K333 and K745 saw body
      text upright, indirectly); the model requires a style, so the value stays and the builder's comment says it is
      not measured. Crate: native-theme; size S; checked: K333, K745. Run: probe Q38: `QApplication.font()`'s and
      `QFontDatabase.systemFont(FixedFont)`'s style with no `[General]` font keys, light and dark, at 1; release in
      the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K863, K864):* `QApplication.font()` and the fixed font
      read `StyleNormal`, not italic, "Regular", with and without the `[General]` font keys, light and dark, so
      kde-breeze's Normal is measured; the builder's comment cites the rows. Test `probe_q38_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K249) presets/kde.rs, `tab.active_outward_corner_radius`: whether Breeze's selected tab
      curves out at its feet; no row reads it (K249 is the nearest), so kde-breeze states none. Crate: native-theme;
      size S; checked: K249. Run: probe Q38: a `QTabWidget`'s selected tab of three, North, its two feet against the
      bar's edge, light and dark, at 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K868):* the selected tab's side lines run straight down
      to the bar's bottom row, no blend outside them at 1 or 2: no outward curve, which the field's `None` states
      ("does not curve out"). Test `probe_q38_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K190) presets/kde.rs, `switch.show_state_glyphs`: whether qqc2-desktop-style's `Switch`
      draws a glyph on its track; no row reads it, so kde-breeze states none. Crate: native-theme; size S; checked:
      K190, K830. Run: probe Q38: the `Switch` off and on, any ink besides the track and the handle, light and dark,
      at 1; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K867):* qqc2-desktop-style's `Switch` holds the track,
      its fill and the handle alone, so kde-breeze states `show_state_glyphs` false. Test
      `probe_q38_s_chrome_is_stated`.
- [x] [measure 0.8.3] (kde-breeze, trace 699) presets/kde.rs, `separator.inset` and `separator.margin`: a `QFrame`
      line's inset and the room round it; the builder states neither and no row reads them. Crate: native-theme; size
      S; checked: the work folder's `platform-measure/kde/trace-699.md`. Run: probe Q38: a `QFrame` HLine (Sunken) in
      a `QVBoxLayout` 200 wide, its ink columns against the frame's rect, and between two labels with spacing 0 the
      rows from the labels to the ink, light and dark, at 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K866):* a `QFrame` HLine's line runs over the whole
      width with 1 logical px of the window's ground above and below it inside its 3 px frame, so kde-breeze states
      `separator.inset` 0 and `separator.margin` 1. Test `probe_q38_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K816) presets/kde.rs, `menu`: a menu without any shortcut keeps 15 after its widest label
      (computed from K816's widths: 39 less the frame's 4 a side and the label inset 16), where kde-breeze's
      `menu.item` states the trailing padding 27 (U61) for every menu, the room a shortcut's menu keeps; a menu with a
      submenu row and no shortcut was not read, so which room stands where is open. Crate: native-theme; size S;
      checked: K816, U61. Run: Q37's `q37_chrome.py` menu case with menus of no shortcut and no submenu, a submenu row
      alone, a shortcut alone and both, their `sizeHint` widths and the rows' text ends, light and dark, at 1 and 2;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K873 to K876):* probe Q39 read menus without a key, with a
      key, with a submenu row and with both: the widest label's ink 15 from the row's edge without a key, the key's
      27 in every menu with one, 4 from the key row's label where it is the widest, and a submenu row adds no width
      (its arrow in the trailing room). kde-breeze states `menu.item`'s trailing padding 27 and the new datum
      `menu.trailing_padding_without_shortcuts` 15; `menu.shortcut_gap`'s doc no longer states the width sum, which
      misses two of Q39's menus (the entry [measure 0.8.3] (KDE K874)). Test `probe_q39_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K813) presets/kde.rs, `tab.bar`: the line under a disabled `QTabWidget`'s tabs; K813 read
      it enabled alone, and kde-breeze states the enabled colour in every state. Crate: native-theme; size S; checked:
      K813, K222. Run: Q37's tab case with the widget disabled, light and dark, at 1 and 2; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K879 to K881):* a disabled `QTabWidget`'s line under
      the tabs is #d6d7d9 / #2d3033, the Disabled group's frame line, which kde-breeze's `tab.bar` DISABLED states;
      one disabled tab leaves it as it is (K879), and Qt never selects a disabled tab (K880). The framed widget's
      selected tab (#e8e9ea / #1b1e20 in #d9dbdc / #2a2d2f, K881) is U18's framed fill, which U18's choice (a)
      leaves out. Test `probe_q39_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K820) presets/kde.rs, `combo_box.placeholder` DISABLED: K820 read an editable
      `QComboBox`'s placeholder enabled alone (#707d8a / #a1a9b1, a `QLineEdit`'s PlaceholderText), "a disabled
      one's not read"; kde-breeze states the colour for every state but DISABLED, where it states none (core round
      63, the review of round 62, M3), as the line edit's disabled placeholder (K223's `placeholder_disabled`) is
      not shown to carry over. Crate: native-theme; size S; checked: K820, K223. Run: probe Q39: an editable
      `QComboBox` with `setPlaceholderText` and no item, disabled, beside a disabled `QLineEdit` with the same
      placeholder, the text's ink colour, light and dark, at 1; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K896):* a disabled editable `QComboBox`'s placeholder is
      #c2c8ce / #42464a, a disabled `QLineEdit`'s (K223), which kde-breeze states. Tests
      `probe_q37_s_chrome_is_stated`, `probe_q39_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K171) presets/kde.rs, `menu_bar.item_label` PRESSED: a menu bar title's text with the
      mouse button held on it; K809 read it at rest (#232629 / #fcfcfc), K171 under the pointer and with its menu open
      (#ffffff / #fcfcfc, the two grabs pixel-identical), K222 disabled, and no row reads the press apart from these,
      so PRESSED alone takes the rest colour, which no row measured for it (the review of round 62, S3);
      probe Q38 did not run it. Crate: native-theme; size S; checked: K171, K222, K809. Run: probe
      Q39: a `QMenuBar` title pressed and held by QTest (`mousePress` without the release), grabbed before the
      release, light and dark, at 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 63; kde-more.md K877):* a title with the button held is pixel-identical
      to the hovered and the open one (#3daee9, the text #ffffff / #fcfcfc), so kde-breeze states PRESSED as OPEN for
      `menu_bar.item` and `menu_bar.item_label`. Test `probe_q39_s_chrome_is_stated`.
- [x] [measure 0.8.3] (KDE K246) presets/kde.rs and widgets/combo_box.rs, an editable combo box's text room: K246's
      table reads an editable `QComboBox`'s Latin text 9 columns from the left edge, a line edit's 8 and a plain
      combo box's 8, by ink, the texts not named, so whether the 1 px is room or a glyph's bearing is not known
      (letters start 1 to 2 px inside their box, the table's note); the model states no editable field's text room,
      and iced lays it with `input.field`'s padding (the work folder's `reviews/sweep-unsourced-iced.md`, K6), where
      `combo_box.field` states 4.999 (core round 63, item 4: not built, the 1 px not shown). Crate: native-theme;
      size S; checked: K246, K240, K254. Run: probe Q40: an editable and a plain `QComboBox` and a `QLineEdit` of
      one text, the editor's `lineEdit().geometry()`, `textMargins()` and the start caret's `cursorRect()`, light, at
      1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 64; kde-more.md K912):* the text starts at x 8 in the line edit and in
      the editable combo box (its editor at x 6, frameless, `textMargins` 0, the caret 2 into it), at 7 in the plain
      one, every text, scheme and scale: the editable field's room is the line edit's, so iced's `input.field`
      padding for it is right, and K246's 9 against 8 is not reproduced (its texts not named). Nothing built.
- [x] [measure 0.8.3] (KDE K874) presets/kde.rs, widgets/menu.rs, the menu's width: K816's widest label + widest
      shortcut + 55 fits Q37's three menus but misses Q39's (b) by 2 to 16 and (f) by 1 (K874), so no width rule is
      stated (`MenuWidget::shortcut_gap`'s doc says so); a connector lays its toolkit's own width round the stated
      paddings and gap. Crate: native-theme; size S; checked: K816, K873 to K876. Run: probe Q40: menus of one and
      of several key rows, the key rows' labels and the plain rows' each the widest in turn, `sizeHint` against the
      label and key advances in 1/64 px, light, at 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 64; kde-more.md K897 to K903):* one rule fits 1062 of 1062 menus and
      set2's 216 of 216: 8 + the widest of (B + 30, + 16 with a shortcut, + 22 with icons in the menu, + 22 with
      check marks in it) + the widest shortcut's advance, B the label's bounding width. The new datum
      `MenuWidget::width_columns` (kde-breeze [22, 22]) states the rule in its doc from the datums that hold each
      term: the panel's line and padding (8), `menu.label_inset` 16, `menu.shortcut_gap` 3 and the item's trailing
      padding 27 (46), `menu.trailing_padding_without_shortcuts` 14 (30), the last two now counted from the label's
      box B (they were 4 and 15 by ink, K873, K874). Test `the_menu_width_rule_gives_q40_s_widths`.
- [x] [error 0.8.3] (KDE K905) presets/kde.rs and widgets/combo_box.rs, an editable combo box's focus ring: a
      focused editable `QComboBox` recolours its frame at x 0 and draws a band 1 px wide wholly outside the widget
      (alpha 0.301 / 0.292, its centre line's radius 6 at 1 and 6.5 at 2 by fit, not concentric with the frame's
      4.5), where a plain one's band is 2 px from 1 outside the widget to its frame at x 1 (K904, K905); kde-breeze
      states `combo_box.field`'s ring, the plain box's, and nothing for the editable field, whose line and padding
      are the text field's, and the text field draws no ring (K162), so a connector draws an editable combo box
      without its band or with the plain one's. Crate: native-theme; size S; checked: K162, K904, K905,
      `ComboBoxWidget::edit_height`'s doc. Run: the next probe, a finer fit of the band's radius (between 6 and
      6.5), then the model's change, the editable field's ring stated apart from the plain one's; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, built (core round 65):* the new datum `ComboBoxWidget::edit_focus` states the editable box's
      ring apart from the plain one's; kde-breeze's is a band 1 wide from the widget's edge in the plain ring's
      colour, no inner line, its inner edge rounded by 5.5 (the fit at scale 1). The radius at 2 and the trigger
      went to the new entry `[measure 0.8.3] (KDE K905)`. Test `an_editable_combo_box_s_focus_ring_stands_as_k905_read`.
- [x] [measure 0.8.3] (KDE K481) presets/kde.rs, `submenu_offset`: where a submenu opens from right to left under KWin
      Wayland, Plasma 6.8's only session. Probe Q3 measured it there from left to right alone (K481, K482: 4 px over
      the menu's right edge, its top level with the item's), and on X11 the two directions differ by a pixel (K775: 5
      over the right edge, 4 over the left one), so kde-breeze states none from right to left there
      (`menu.submenu_offset` `None`, core round 61; X11's two places and Wayland's from left to right stand). Crate:
      native-theme; size S; checked: K481, K482, K775, K845, the test `a_submenu_opens_where_the_session_places_it`.
      Probe Q37 tried it under `kwin_wayland --virtual` (KWin 6.8.4): Qt refused the menus ("Failed to create grabbing
      popup"), and no Wayland input tool gives them an input serial (K845). Run: the asset run on the desktop's
      Wayland session (the work folder's `probe-passes.md` P2), the application laid right to left, the submenu opened
      by Left and by the pointer, light and dark, at 1, 1.25, 1.5 and 2: the submenu's window against the menu's left
      edge and the item's top; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 65; kde-more.md K913):* under kwin_wayland 6.8.4 `--virtual` (default
      kwinrc, scale 1, light and dark, by key and by pointer) the submenu overlaps its menu by 4 px right to left as
      left to right, its top level with the item's, Qt and KWin agreeing; kde-breeze states [-4, 0] both ways under
      KWin Wayland. Test `a_submenu_opens_where_the_session_places_it`. The other scales (1.25, 1.5, 2) wait for the
      real session's run.
- [x] [measure 0.8.3] (KDE K848) presets/kde.rs, `window.title_bar`: whether KWin's Breeze decoration draws a line at
      the title bar's bottom, and its colour and width; no probe here draws the decoration (K848), so kde-breeze
      states the fill alone. Crate: native-theme; size S; checked: K848, D33. Run: the asset run on the desktop (the
      work folder's `probe-passes.md` P1); release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 65; kde-more.md K914):* KWin's Breeze decoration draws no line: every
      title bar row is its fill, and the line under it (#b9bbbd / #535659) is the `QMainWindow`'s own first client
      row; kde-breeze states `window.title_bar`'s stroke none. The main window's line went to the new entry
      `[error 0.8.3] (KDE K914)`. Test `the_virtual_kwin_s_chrome_and_header_stand_as_read`.
- [x] [measure 0.8.3] (KDE D33) presets/kde.rs, `window.caption_layout`: the title bar's buttons and their order under
      KWin's Breeze decoration and a default kwinrc; no row reads them, so kde-breeze states none. Crate:
      native-theme; size S; checked: D33. Run: the asset run: a window's title bar grabbed under KWin, light, at 1;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 65; kde-more.md K915):* under a default kwinrc the title bar shows the
      window's icon, the caption, then minimise, maximise and close; kde-breeze states that layout (no leading
      button). The icon and kwinrc's own layout went to the new entry `[error 0.8.3] (KDE K915)`. Test
      `the_virtual_kwin_s_chrome_and_header_stand_as_read`.
- [x] [measure 0.8.3] (KDE K884) presets/kde.rs, `colors.header` in an inactive window: probe Q39 read Kirigami's
      Header set in an active window (K882: text #232629 / #fcfcfc, which kde-breeze states; no muted text
      property, so `foreground_muted` stays `None`) and as `colorGroup: Inactive` (K883), but a second window
      activated left the main window active, offscreen and on Xvfb without a window manager (K884). Crate:
      native-theme; size S; checked: K865, K882 to K884, D35. Run: the asset run (a desktop): the same Kirigami
      `Rectangle` with another window holding the focus, light and dark, at 1; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 65; kde-more.md K916):* with a separate top-level window active the main
      window is inactive for Qt and KWin, and Kirigami's Header set reads its inactive background #eff0f1 / #202326,
      the text as in an active window; kde-breeze's `colors.header.background` follows `window_active`. Test
      `the_virtual_kwin_s_chrome_and_header_stand_as_read`.
- [x] [error 0.8.3] (KDE K177) iced's button family binds Qt's keys and presses under every theme, where no datum
      states them (the iced audit's 1 to 5, `reviews/audit-none-iced.md`): a push button's Space held and clicking at
      the release, Escape letting it go, Enter at the press and a press giving the focus (`button.rs` `button_look`,
      `Button::update`; 1); the expander toggling at the press of any button with no focus (`expander_header`; 2);
      the check box and the radio button toggling at the release, Space and Select at the key's release, Escape
      cancelling (`checkbox.rs` `Toggle::update`; 3); the switch likewise (`lib.rs` switch `update`; 4); the
      segmented control choosing at the release with Space and Select (`segmented.rs`; 5). Under `None` iced's own
      (a left press and its release over the button clicks, no key, no focus; the check box, radio and toggler at the
      press) and, for the expander and the segmented control, which iced lacks, only their API (§3.3 (2)). Waits for
      core's button-family interaction datum (`prep/datums-decision.md` §11); the README claims none of it until then.
      Crate: iced; size M; checked: the iced audit's rows 1 to 5; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 65's `button.interaction`):* `widgets::Button`, the expander's
      header, the check box, the radio button, the switch and the segmented control bind Qt's keys and presses only where
      `button.interaction` is `QAbstractButton` (kde-breeze); elsewhere iced's own (a left press and its release clicks
      a button; the check box, radio and switch toggle at a left press; a segment and the header act at a left press; no
      key, no focus at a press). Tests `without_an_interaction_a_button_is_iceds_own`,
      `without_an_interaction_the_toggles_are_iceds_own`, `without_an_interaction_a_press_chooses_and_no_key_does`.
- [x] [error 0.8.3] (KDE K231) iced's tab bar binds Left and Right to the next tab (swapped right to left), a
      wheel's lines to a tab and a touchpad's pixels to the strip's scroll under every theme (`tab_bar.rs`
      `neighbour`, `update`; the iced audit's 8). Under `None` `iced_aw`'s own: a left press or a finger selects or
      closes at the press, no key, no wheel. Waits for core's tab interaction datum (§11). Crate: iced; size S;
      checked: the iced audit's row 8, the K243 entry's (6); release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 65's `tab.interaction`):* Left and Right and the wheel's lines
      choose a tab only where `tab.interaction` is `QTabBar` (kde-breeze); elsewhere `iced_aw`'s own: a left press
      chooses, no key, no wheel line. A touchpad's pixels still scroll a strip wider than its view, under every theme,
      as the strip's own scroll. Test `without_an_interaction_the_bar_takes_no_arrow_and_no_wheel`.
- [x] [error 0.8.3] iced's tab indicator falls back to the selected tab's corners where `tab.indicator(SELECTED)`
      states none, and draws an indicator rounder than half its line as the tab's outline in whole device rows
      (`tab_indicator.rs` `IndicatorLook::draw`, `mapping.rs` `tab_indicator`; the iced audit's 16): the corner
      fallback is an inheritance rule that belongs to core, the rows want `layout.raster_rule`. Under `None`
      `iced_aw`'s tab bar draws no indicator. Waits for core's inheritance rule (§11). Crate: iced; size S; checked:
      the iced audit's row 16; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 65's `TabWidget` doc):* the indicator takes its corners from
      `tab.indicator(state).corners` alone, square where unstated, never the tab's. The cut-off outline in whole device
      rows stays: it is the model's own rule for an indicator rounder than its thickness, drawn on pixels. Test
      `the_tab_indicators_corners_are_its_own`.
- [x] [error 0.8.3] (KDE K178) iced's check box changes checked and mixed into each other at once (K178) and grows a
      radio dot to `c` of its size at opacity `c` (K179) wherever a check transition is stated (`checkbox.rs`
      `IndicatorFades::frame`, `draw_indicator`; the iced audit's 17): K178 wants `checkbox.check_reveal` (N14), K179
      a datum of its own. Under `None` iced's own: no animation. Waits for core's datums (§11). Crate: iced; size S;
      checked: the iced audit's row 17; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 65's `radio.dot_reveal`, `checkbox.check_reveal`):* the radio
      dot grows and fades only where `radio.dot_reveal` is `BreezeGrow`, else it is whole or gone from the first frame;
      checked and mixed change at once under every theme because the connector draws no fade between them without a
      rule (K178 is the reading of `DrawnAlong`, nothing is added under `None`); `switch.slide_fill` `BreezeTrack`
      likewise gates the slide's fill (K190). Tests `the_dot_grows_only_where_its_reveal_is_stated`,
      `without_a_slide_fill_the_track_is_the_targets_at_once`.
- [x] [measure 0.8.3] (KDE K246) widgets/slider.rs and presets/kde.rs, `slider.interaction`: kde-breeze states
      none, as `SliderInteraction::QSlider` holds only K246's keys from right to left and K206's held thumb; not
      read: the keys' steps from left to right, the wheel and Ctrl with it, whether a press gives the focus, and
      whether a press on the groove jumps or moves a page. Then kde-breeze states it. Crate: native-theme; size S;
      checked: K246, K206. Run: probe Q41 (its item 1); release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 66; kde-more.md K918 to K921, probe Q41):* the keys' steps both ways
      (K918), the wheel with Ctrl and Shift a page step (K919), every press giving the focus, the groove's paging and
      the middle press's jump (K920), and the held handle's pressed look (K921); kde-breeze states
      `slider.interaction` `QSlider`. The groove's repeat times went to the new entry `[measure 0.8.3] (KDE K920)`.
      Tests `a_patch_states_the_slider_interaction`, `a_theme_file_states_the_slider_interaction`.
- [x] [measure 0.8.3] (KDE K345) widgets.rs, `ScrollbarInteraction::QScrollBar`: K299, K345, K212, K206 and K238
      read the groove's jump, the focus a press gives and the held handle; not read: whether the jumped handle
      then follows the pointer while the press is held, a Shift press and a middle press on the groove. Crate:
      native-theme; size S; checked: K299, K345, K212, K206, K238. Run: probe Q41 (its item 2); release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 66; kde-more.md K922, K923, probe Q41):* the jumped handle is held
      for dragging and follows the pointer; Shift, Ctrl, Alt and a middle press do as a plain left press, a right
      press opens the bar's context menu; the held handle keeps its hovered look, with no pressed one, and does not
      snap back. `ScrollbarInteraction::QScrollBar`'s doc states them. Test
      `a_theme_file_states_the_scrollbar_interaction`.
- [x] [measure 0.8.3] (KDE K898) widgets/menu.rs, `MenuWidget::width_columns`' width rule: the label's laid width
      `L` (`boundingRect(QRect(), TextSingleLine | TextShowMnemonic, label)`) is the ceiling of its advance or that
      plus 1, which the advance does not predict (K898); neither `fonts::qt_bounding_width` (`boundingRect(text)`,
      exact in 540 of 1278 Q40 menus) nor the advance's ceiling (930 of 1278) gives it, so a connector has no rule
      for it (the review of round 64, S1). Then a function beside `qt_bounding_width` where the rule gives `L`
      exactly. Crate: native-theme; size S; checked: K897 to K899, the review's recount of the 1278 menus. Run:
      probe Q41 (its item 9); release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 66; kde-more.md K938, probe Q41):* `L` is the ceiling of the float
      advance plus the last shaped glyph's negative right bearing rounded halves up, 50 790 of 50 790 texts in five
      fonts at three scales, which is K257's natural width: `fonts::qt_natural_width` gives it, and
      `width_columns`' doc and `qt_natural_width`'s now say so (no second function: the rule is the same one; the 42
      texts K257's fixture shares with Q41 agree at every size and scale). Test:
      `tests/text_width::every_measured_noto_sans_natural_width_is_qt_s` (K257's replay).
- [x] [error 0.8.3] (KDE K584) iced's dialog binds Qt's keys and focus under every theme (the iced audit's 7 and
      21): Ctrl+Return pressing the default button before any control sees it, Enter and Ctrl+keypad Enter pressing it
      (K584 to K586), the dialog opening on its first control or its accepting push button (where K377 reads
      Kirigami's as opening on none), the focus going back to the control that had it at the close and Tab held
      inside (`dialog.rs` `update`, `dialog/focus.rs` `first`, the doc of `Dialog`). iced 0.14 has no dialog, so under
      `None` §3.3 (2): no platform key. Waits for core's dialog interaction datum (§11). Crate: iced; size M; checked:
      the iced audit's rows 7 and 21; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 66's `dialog.interaction`):* `widgets::Dialog` binds its keys
      and focus by the rule the theme states. `QDialog`: as before (first control or the accepting push button, Enter,
      Ctrl+Return and Ctrl+keypad Enter press the default button, Escape dismisses, Tab held inside, the focus given
      back), but no press outside dismisses (not measured). `KirigamiDialog` (kde-breeze): opens on none of its controls
      and opened again on its first Tab stop, Tab from the footer's buttons to the close button and the content and
      round, Enter presses no button (a focused one neither), Escape and a press and release outside dismiss, the
      focus given back. `None`: no first focus, no key, no press outside, Tab as iced's `focus_next`, no focus given
      back. A key held since before the dialog opened is no longer filtered: neither rule measured it. Tests
      `without_an_interaction_the_dialog_binds_no_key`, `under_kirigamis_rule_enter_presses_no_button`,
      `dialog_keeps_pointer_and_tab_inside`.
- [x] [error 0.8.3] iced's slider binds keys no measured row states under every theme (`slider.rs` `keyed`,
      `update`; the iced audit's 9): a press giving the focus, the four arrows stepping with focus (Left and Right
      swapped right to left), Page Up and Page Down by `shift_step`, Home and End to the ends, no Ctrl+wheel and no
      Command+press. The rule cites no measured row: as kde-breeze's it is invented until probe Q41 measures it; the
      code stays as it is until then. Under `None` iced's own (`slider.rs`: Up and Down only with the pointer over it,
      Ctrl+wheel steps, Command+press sets the default, Shift takes `shift_step`). Waits for Q41 and core's slider
      datum (§11). Crate: iced; size S; checked: the iced audit's row 9; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 66's `slider.interaction`, K918 to K921):* under `QSlider`
      (kde-breeze) a press of any button focuses the slider, a left press on the groove moves it one page step towards
      the pointer (once: the repeat's idle times are not measured), one on the handle holds it where it was taken, a
      middle press puts the handle under the pointer, a wheel notch moves three steps (a page step with Ctrl or
      Shift, parts adding up), the keys as before and Left raising from right to left on a vertical slider too.
      Under `None` iced's own slider (no focus at a press, Ctrl+press changes nothing, Ctrl+wheel and Up and Down with
      the pointer over it step, Shift takes `shift_step`). The wheel's sideways lines and its pixel deltas are left
      unbound under `QSlider`: their sign and routing are not measured. Tests
      `a_press_and_a_drag_move_the_value_on_the_step`, `the_wheel_moves_three_steps_a_notch`,
      `without_an_interaction_the_slider_is_iceds_own`.
- [x] [error 0.8.3] iced's progress bar draws a filled part shorter than the bar is high as the end of one as long
      as it is high, cut at the value, under every theme (`progress_bar.rs` draw; the iced audit's 13). The rule cites
      no measured row: as kde-breeze's it is invented until probe Q41 measures it; the code stays as it is until then,
      its doc saying so. Under `None` iced's own (one quad of the filled length in the style's radius). Waits for Q41
      and core's datum (§11). Crate: iced; size S; checked: the iced audit's row 13; release in the sorting: 0.8.3.
  *Closed 2026-12-24, built (iced round 50; core round 66's `progress_bar.short_fill`, K924):* the cut short fill is
      drawn only under `BreezeCut` (kde-breeze); elsewhere one part of its own length in the fill's corners, as iced's
      own bar. Tests `a_fill_shorter_than_high_is_cut_at_its_value`,
      `without_a_short_fill_a_short_fill_is_one_part`.

- [x] [measure 0.8.3] (KDE K905) presets/kde.rs, an editable combo box's focus ring, what K905 left open: the
      new datum `ComboBoxWidget::edit_focus` (core round 65) states kde-breeze's band 1 wide from the widget's
      edge, the plain ring's colour, no inner line, and its inner edge's radius 5.5 from the fit at scale 1 (the
      centre line 6.0), where the fit at 2 gave 6.5 (an inner edge of 6.0), steps of 0.5 over an 8 x 8 corner;
      and no trigger, the band measured on a Tab focus alone, a click's focus not. Crate: native-theme; size S;
      checked: K904, K905, K162. Run: the next probe, an editable `QComboBox` focused by Tab and by a click,
      light and dark, 1, 1.25, 1.5 and 2, the band's radius fitted in steps of 0.1 over the whole corner; then
      kde-breeze's radius and trigger from it; release in the sorting: 0.8.3.
  *Closed 2026-12-24, measured (core round 67; kde-more.md K948, K949, probe Q42):* the ring is the `QFocusFrame`'s
      even-odd band, Highlight at alpha 0x4d, 2 wide from 1 outside the widget to 1 inside it, its inner edge rounded
      by 5 and its outer by 7 at 1, 1.25, 1.5 and 2, the same path for the editable and the plain combo box and a
      `QLineEdit` (K905's band 1 wide was its outer column, the inner one lying over the frame line); shown for a Tab
      or Shift+Tab focus alone. kde-breeze's `combo_box.edit_focus` and `input.field`'s focus state it (offset -1
      from the field, the whole widget; corners 5; `FocusTrigger::KeyboardOnly`). Tests
      `an_editable_combo_box_s_and_a_line_edit_s_focus_ring_stand_as_k948_read`,
      `a_focused_field_s_line_and_ring_stand_as_k162_and_k948_read`.
- [x] [error 0.8.3] (KDE K806) The iced connector does not follow KDE's caret beyond its blink in iced's `TextInput`
      and `TextEditor`: kde-breeze states that a read-only field shows no caret (`caret.shown_in_read_only`
      `Some(false)`, K803), that a single-line field keeps it solid while typed in and restarts the blink at each
      key's release (`input.caret_typing` `SolidUntilRelease`, K806) and a multi-line one shows it at each press and
      keeps blinking (`text_area.caret_typing` `ShownAtPress`, K807), and that a line of both directions draws one
      caret with a direction flag (`caret.direction_mark` `QtFlag`, K808). Crate: iced; size S; checked: K803 to
      K808, K954, K955; release in the sorting: 0.8.3.
      *Core round 67 (2026-12-24):* the same datum holds a held key (K954, K955, probe Q42): it blinks from its press
      until it repeats and stays shown while it repeats, and a modifier's press leaves the blink's phase, its
      release restarting it.
  *Closed 2026-12-25, built (iced rounds 48 and 50; core round 67's K954, K955):* `widgets::TextArea::read_only`
      draws no caret under `caret.shown_in_read_only` `false` (K803; iced's `TextInput` has no read-only state); under
      `input.caret_typing` `SolidUntilRelease` `widgets::TextField` starts the blink again, shown, at each key's
      press, a repeat's too, and at each release, a modifier's press leaving its phase (K806, K954, K955); under
      `text_area.caret_typing` `ShownAtPress` the area shows it at each press, the blink keeping its phase (K807);
      the field draws K808's direction flag. The area's flag stays its own entry, (KDE K808) above. Under `None`
      iced's own (the blink restarting at each change of text, cursor or focus). Tests
      `a_held_key_blinks_until_it_repeats`, `a_held_key_blinks_the_fields_caret_until_it_repeats`,
      `no_typing_stated_leaves_the_clock_alone`.
- [x] [error 0.8.3] (limits, 2026-12-23: On `tiny-skia` the pixels a box's edge crosses are covered in
      quarters) native-theme-iced README.md, *Limits*, Strokes, corners, fills, shadows: On `tiny-skia` the
      pixels a box's edge crosses are covered in quarters. tiny-skia 0.11.4 anti-aliases a path by 4 samples
      a pixel on each axis (`scan/path_aa.rs`, `SUPERSAMPLE_SHIFT` 2), so an edge's pixel is mixed by its
      cover taken to a quarter, not by its area: a fill's edge covering 7/8 of a pixel over white is drawn
      110 where 85.25 is right, and the hovered Primary button, its edges at eighths of a pixel, misses the
      8x truth by a mean of 19.8 steps of 255 on its edge. A straight side on a whole logical pixel lies on a
      quarter of a physical one at 1.25, 1.5, 1.75 and 2, where the rule is exact (computed, not drawn); a
      round corner's arc is not. The way in the connector's reach, not tried: the edge's pixels drawn as
      cells of their computed cover, as the shadow's cells are (`shadow.rs` `Grid::of`). Crate: iced; size L;
      checked: reviews/iced-44-looks-truth.md; tiny-skia 0.11.4 `src/scan/path_aa.rs`; iced_tiny_skia 0.14.1
      `engine.rs`; not drawn on `wgpu` nor against Breeze; release in the sorting: 0.8.3. Entered for 0.8.3,
      the KDE release: an error is fixed in its release, or shown the toolkit's by a trial that is written
      down (the rationale's C13); the cells are that trial's first candidate.
  *Closed 2026-12-25, built (iced round 50, item 2; the datums decision's section 12):* where the window's scale is
      stated with Qt's raster rule, the quads Qt's raster path still left are cells of their exact cover
      (`paint.rs` `round_cells`: a per-side line round its corners and a line laid as one with its fill, at rest and
      fading alike, the line never through a fading fill; `own_part` with the fill's rounded corners: a per-side line
      that runs round none of them). Left to iced's quads: the parts Qt Quick's scene graph draws (not Qt's raster
      engine; K269 measured its own anti-aliasing), a per-side line that runs round no rounded corner over an inner
      shadow, and, under no raster rule, iced's own drawing (the README's Limits keep the row). Test
      `a_line_round_its_corners_is_laid_as_cells_of_its_exact_cover` (tiny-skia, scale 1.1, an edge pixel 0.9 covered
      within a step, at rest and at half opacity).
- [x] [error 0.8.3] (KDE K914) presets/kde.rs and widgets, the main window's line under the title bar: a
      `QMainWindow` draws a 1 px line, #b9bbbd / #535659 (the tools area's colour, `toolbar_border`), on its own
      first client row, active and inactive, where a plain `QWidget` window draws none (K914, kwin_wayland 6.8.4
      `--virtual`, default kwinrc, scale 1); the model has it only as `toolbar.bar`'s bottom line, which stands
      under a tool bar, so a connector draws a main window without a tool bar with no line under the title bar.
      Probe Q42 (K950, K951, core round 67) read the part: the window's own paint, a `QMainWindow`'s and a
      `QDialog`'s (a plain `QWidget` window none), over its Window fill: with neither bar the line on row 0;
      under a menu bar or top tool bars a Header-coloured block (#dee0e2 / #292c30) from row 0 and the line at
      its foot, row 30 under a 30-high menu bar alone (the first row below it), the tool bar's own last row under
      a tool bar (B21's line, which `toolbar.bar` states); 1 px at 1, 2 device rows at 2; the same in an inactive
      window; a central widget that fills its first row covers it there. No datum states the window's own line
      or its block: the model's change (a datum of the window's client area, or of the menu bar's foot) is the
      coordinator's ruling. Crate: native-theme; size S; checked: K914, K950, K951, B21, `toolbar_border`'s
      comment. Run: none, the model's change; then the block's colour in an inactive window with a bar (not
      read); release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (core round 68; kde-more.md K914, K950, K951; kde.md B17, B21, R9; the work folder's
      `prep/datums-decision.md` §14.4):* the line is the window's: `WindowChrome::tools_area` (the block's fill and
      the line as its bottom side) and `tools_area_placement` `ToolsAreaPlacement::QtMainWindow`, whose `foot_row`
      gives row F (30, 41, 71, none with neither bar); kde-breeze states the block in `bar_background`'s colour
      (inactive #eff0f1 / #202326 from B17's M2, the inactive tool bar painting nothing of its own, K950) and the
      line `toolbar_border`, and no line on `toolbar.bar` and `menu_bar.bar`, the tool bar's padding 6 on every
      side (still 46 high). K848 is answered. The connectors' drawing is the per-crate entries
      `[error 0.8.3] (KDE K950)`. Tests `the_qt_main_window_s_foot_row_stands_as_k950_read`,
      `kde_breeze_states_the_tools_area_and_no_bar_line`, `only_kde_breeze_states_a_tools_area`,
      `a_window_border_size_hides_the_tools_area`.
- [x] [error 0.8.3] (KDE K950) The iced connector draws the window's tools area (core round 68): as the gpui entry
      `[error 0.8.3] (KDE K950)` says, at the shell's column of bars and its content container. Crate: iced; size
      M; checked: the work folder's `prep/datums-decision.md` §14.4, K950, K951; test: as gpui's; release in the
      sorting: 0.8.3.
  *Closed 2026-12-25, built (iced round 50, after core round 68):* `widgets::MainWindow` lays the menu bar and the
      top tool bars over the content and, under `QtMainWindow`, fills the rows 0 to `foot_row`'s F with
      `window.tools_area`'s fill before the bars and draws its stroke's bottom side on row F after them and before the
      content (above scale 1 on rule R's device rows, `table`'s `rule_r`); under `None` the column alone. The
      showcase's shell is one: its menu bar and tool bar over its body and status bar. Test
      `the_tools_area_stands_where_k950_reads_it` (scale 1: the line on rows 30, 41, 71 and 0, the block above it,
      none below; at 2 under the menu bar alone rows 59 and 60 the line and 61 the block; adwaita draws nothing).
  *Since core round 69 (K971, datums decision §16.4), iced round 51:* the bars state no fill, which iced draws as
      none (`styles::toolbar`, `widgets::tool_bar`, the menu's bar), so the tools area shows through them; the
      showcase's menu-bar row takes the bar's none, and its Boxes info lists no colour for a fill stated none. Test
      `a_bottom_tool_bar_shows_the_window_s_fill_as_k971_read` (a bottom tool bar under kde-breeze, light and dark,
      active and inactive: #eff0f1 / #202326 on its padding's rows and above its top edge, the line on row 0).
- [x] [measure 0.8.3] (KDE K948) presets/kde.rs, the keyboard focus ring of a text area and a spin box: K948 read
      the `QFocusFrame`'s band on a `QLineEdit`, an editable and a plain `QComboBox` (2 wide from 1 outside the
      widget to 1 inside, radii 5 and 7, Tab focus alone, K949), which kde-breeze's `input.field` now states, the
      number field with it (`input` holds both); `text_area.field` states none (K162 read the widgets' own grabs,
      which do not hold the `QFocusFrame`, its parent's child). Crate: native-theme; size S; checked: K948, K949,
      K162. Run: the next probe, a `QSpinBox` and a `QTextEdit` focused by Tab, the parent's render read as Q42
      read it, light and dark, 1 and 2; release in the sorting: 0.8.3.
  *Closed 2026-12-25, measured (core round 68; kde-more.md K960, K961, probe Q43):* a `QSpinBox`, a `QDoubleSpinBox`
      and a `QTextEdit` get the `QLineEdit`'s ring exactly (the `QFocusFrame`'s even-odd band, #3daee9 at 0x4d, 1
      outside to 1 inside the widget, radii 7 and 5 at 1, 1.25, 1.5 and 2, light and dark), for a Tab or Shift+Tab
      focus alone; a `QPlainTextEdit` gets none. kde-breeze's `input.field` (the number field with it) keeps the
      ring and `text_area.field` states the same ring (`field_focus_ring`). Test
      `a_focused_field_s_line_and_ring_stand_as_k162_and_k948_read`.
- [x] [measure 0.8.3] (KDE K956) widgets/dialog.rs, both `DialogInteraction` variants: Space held on a focused
      dialog button while the focus moves away (by Tab or a click) before the release: whether the button acts,
      and its look meanwhile; K956 and K957 (probe Q42) read Space's press and release on the button alone.
      Under the datum it is left to the toolkit's own. Crate: native-theme; size S; checked: K956, K957, K234.
      Run: the next probe, a Kirigami `Dialog` and a `QDialog`, Space pressed on OK, Tab, then the release, light,
      at 1; release in the sorting: 0.8.3.
  *Closed 2026-12-25, measured (core round 68; kde-more.md K962, K963, probe Q43):* where the focus moves while
      Space is held, by Tab or by a click on a control that takes the focus, the button is let go at the move and the
      release does nothing (Kirigami) or clicks nothing (`QDialog`); a click on what takes no focus (the title's
      text, a label) keeps the press, and the release acts. Both variants' docs state it.
- [x] [measure 0.8.3] (KDE K958) widgets/dialog.rs, `DialogInteraction::KirigamiDialog`: where Left and Right
      among the footer's buttons start once the Tab key has moved the focus there: K958 measured their sequences
      (by the side on the screen, not going round) and the prober read them as stepping from a current button of
      the footer's own that Tab does not move, an inference, not measured as a rule; the datum leaves the start to
      the toolkit's own. Crate: native-theme; size S; checked: K958, K943. Run: the next probe, the footer's
      current index read directly (the button box's own property) after each Tab and arrow key, both
      directions; release in the sorting: 0.8.3.
  *Closed 2026-12-25, measured (core round 68; kde-more.md K964, probe Q43):* Left and Right step the footer's
      `currentIndex`, 0 (OK) at every opening and never moved by Tab or Shift+Tab, one button towards that side on the
      screen, and focus it; at the row's end nothing happens and the focus stays; on the title's close button and the
      content they do nothing. `KirigamiDialog`'s doc states it.
- [x] [measure 0.8.3] (KDE K377) widgets/dialog.rs, `DialogInteraction::KirigamiDialog`, which kde-breeze states:
      K377 and K234's Kirigami part read the default button (none), Return and Enter (nothing), Escape, the first
      focus on the dialog, Tab's order going round and the focus given back; probe Q42 (K939 to K944, core round
      67) read the focus on a later opening, Return, Enter and Ctrl with either on every control (nothing; a
      field's own), Escape at the press, the scrim's press and release both outside (K189's close, measured), the
      whole Tab order and the focus given back after every way of closing, and K956, K958 Space at the release
      and right to left (mirrored, the Tab order kept, Left and Right among the footer's buttons by their side,
      not going round); not read: an Enter held since before the dialog opened, and the focus of a dialog made
      anew for each opening (the review of round 65, M1); Space held while the focus moves away and where Left
      and Right start are the two entries below. Crate: native-theme; size S; checked: K377, K234, K189, K939 to
      K944, K956, K958. Run: the next probe of Kirigami dialogs, a dialog made anew for each opening and Return
      held since before it opens; release in the sorting: 0.8.3.
  *Closed 2026-12-25, measured (core round 68; kde-more.md K965 to K967, probe Q43):* an Enter held since before the
      dialog opened presses nothing, its release and its repeats going to the dialog itself (K965; a `QDialog`'s
      repeats do press its default button, K966); a dialog made anew for each opening has the focus on itself at
      every opening (K967; a new `QDialog` its first control, one reopened the control that had the focus at the
      close). Both variants' docs state it.
- [x] [measure 0.8.3] (KDE K915) presets/kde.rs, the title bar's icon from right to left: K952 read the icon's
      24 x 24 box at (6, 6) of a left-to-right title bar alone, so kde-breeze's `caption_button(WindowIcon, _)` states
      its margin's top and left sides from left to right and only the top side from right to left (the review of
      core round 68, M1); whether KWin then places the icon at the right end, and its margin from that edge, is not
      read (probe Q43 read none). Crate: native-theme; size S; checked: K915, K952, `WindowIconRule`'s doc. Run: the
      next probe, a `QMainWindow` laid right to left (`setLayoutDirection` or `-reverse`) under the private KWin
      6.8.4, default kwinrc, light, scale 1, the icon box's place; then kde-breeze states the horizontal side for
      `Direction::Rtl` from the row; release in the sorting: 0.8.3.
  *Closed 2026-12-25, measured (core round 68; kde-more.md K972, probe Q43):* the application's direction mirrors
      nothing of KWin's title bar; a KWin started in a right-to-left locale mirrors the whole bar whatever the
      application's direction (the icon box 6 from the right edge, close at the left end, the caption centred, the
      icon not flipped). The context's direction does not tell the two apart, so kde-breeze keeps the margin's top
      side alone from right to left; the model's question went to the entry `[error 0.8.3] (KDE K972)`.
      `WindowIconRule::KWinDecoration`'s doc states it; test `right_to_left_is_left_to_right_mirrored`.
- [x] [error 0.8.3] the bars' frames, iced against gpui and egui: since iced round 48 (the iced audit's 14, datums
      decision §11) iced's status bar and tool bar draw the stroke the theme states on every side it states
      (`widgets::boxes` `barred`), where gpui draws only the status bar's top line and the toolbar's bottom line
      (`mapping.rs` `status_bar_border: side_color(.., 0)`, `geometry::toolbar` `border_b`) and egui its panels'
      separators; so under adwaita, macos-monterey, macos-tahoe, material-3 and windows-11, whose bars state a frame
      all round, the showcases differ, and iced's items stand inside the left line (the parity keys
      `chrome.status_bar.*` and `chrome.toolbar.*`; `docs/showcase-exceptions.toml`'s reason for
      `adwaita:chrome.status_bar.environment.x` does not cover it). The presets' bar strokes are core round 66's
      (the review of iced round 48, M4, decided). Closed when gpui and egui draw what is stated, as §11 has it.
      Crate: gpui, egui; size S; checked: the review of iced round 48, M4; release in the sorting: 0.8.3.
  *Closed 2026-12-25, fixed (the audit of the open entries after the merge):* gpui and egui draw what the bars state,
      as §11 has it: gpui `builders::bar_lines` with `geometry::toolbar_from` and `status_bar_from` lays each stated
      side, upstream's status-bar top line replaced (98f8a8eae, gpui round 28; test
      `a_toolbar_stroked_as_none_is_built_with_no_line`); egui `mapping/build.rs` `bar_frame_draws_stroke` (44d607a08,
      egui round AJ; tests `a_bars_frame_draws_its_stated_stroke_on_every_side`,
      `a_bar_whose_frame_draws_its_stroke_draws_its_line_once`). The parity keys `chrome.status_bar.*` and
      `chrome.toolbar.*` move at the close-out capture.

### Closed items of the iced connector (iced round 47)

- [x] [error 0.8.3] (KDE K743) Rich text list spacing laid by the connector has no source; waits for core r60's
      rich_text spacing datum. Where the theme states a list's `bullet`, `bullet_gap` or `list_indent` (a numbered
      list: `list_indent`), the iced connector's `widgets::RichText` lays the list itself, its items and an item's
      blocks the document's spacing (`markdown::Settings::spacing`) apart, which no theme datum states; iced's own
      lists lay other spacings (iced_widget 0.14.2 `src/markdown.rs`, `unordered_list`, `ordered_list`), and KDE's
      is one block margin, floor(pixel size / 2) (probe Q36; K743 reads Qt's items 6 px apart). So a theme stating
      only `bullet_gap` moves the items apart. Decided (the coordinator, 2026-12-24, after probe Q36): where the
      theme states the spacing (core round 60's `rich_text` datum, kde-breeze's), the connector lays its own list
      with it; where the spacing is `None`, it draws iced's own list unchanged (`self.inner.unordered_list`,
      `ordered_list`), even where the theme states a bullet's look; iced's factors are never written in the
      connector. Crate: iced; size S; checked: the review of iced round 45 (M2), probe Q36; release in the
      sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 47, after core round 60):* `widgets::RichText` lays a list itself only
      where the theme states `rich_text.block_spacing` as well as the list's look, its items and an item's blocks
      that space apart, `rich_text.layout`'s rule (`RichTextLayout::block_spacing`) at the document's text size where
      the layout is stated; where the spacing is `None` the list is iced's own, unchanged, a stated bullet too. No
      factor of iced's is written in the connector. Tests `list_items_stand_one_block_margin_apart` (kde-breeze, the
      body's size and 20 px, an item's two blocks) and `a_list_of_no_stated_spacing_is_the_inner_viewer_s`. The space
      outside the lists: the [error 0.8.3] (KDE K797) entry.

- [x] [error 0.8.3] (KDE K181) The iced connector lays a menu item's label by Qt's rule, not by the formula
      `menu.label_centring` defines: `widgets/marked.rs` `entry_middle` puts the label at the room's top plus the
      ceiling of half the spare room the item's stated paddings leave, the odd pixel above it, where
      `WholePixelCentring::OddPixelBelow` (`layout.rs`) puts it at `floor((H − h) / 2)`, the odd pixel below, and
      `MenuWidget::label_centring`'s doc names a room of `max(L, 20) + 1` inside a padding of 4 above and below.
      kde-breeze states `menu.item`'s padding 4 above and 5 below, under which both give K181's rows, so the values
      are right; a theme file with an even padding that states `OddPixelBelow` gets the odd pixel above. The core
      makes the field's doc and kde-breeze's padding agree in its next round; then lay the label by the datum's own
      formula, in the room the datum names. Crate: iced; size S; checked: the review of iced round 46 (S2), the
      test `a_menu_items_label_is_on_k181s_row_only_where_its_centring_is_stated`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (iced round 47, after core round 60):* the core restated
      `menu.label_centring`'s formula (b22621564): the room is the item less its top padding at each end, the
      line's top `padding.top + floor((H − 2 × padding.top − L) / 2)` below the item's; `MenuLook::text_middle`
      takes that room where the datum is `OddPixelBelow`, and `TextLook::entry_middle` the floor of the half.
      kde-breeze's rows are unchanged (4 above and 5 below give the same pixels); the test
      `a_menu_items_label_is_on_k181s_row_only_where_its_centring_is_stated` adds paddings of 2 and 8, where the
      old rule put the line 2 or 3 pixels higher (computed: 8 to 12 pt, rows 30 to 32 high).

### Closed items from Showcase exceptions: the parity groups (iced round 47)

- [x] [error 0.8.4] (exceptions 1013) `adwaita:basic.tabs.bar.w` and 3 more: as 400: iced's tabs are 66 px
      wide where Adwaita states 64 (gnome.md 2.33 makes it 54). Size S; checked: as 400; the figures are the
      reason's; release in the sorting: 0.8.4.
  *Closed 2026-12-24, fixed (iced round 47, minor 4 of the review of iced round 46):* the group is gone from
      docs/showcase-exceptions.toml: its reason, iced_aw's `TabBar` widening a tab to 66 px, no longer holds, as the
      Basic page's tabs are `widgets::TabBar` (11f1cd6db), and in the parity run of iced round 46 (iced at
      1d7dda1b8, gpui and egui of `v0.8.3-merge` at 23b6e20e1) its four keys matched no difference: under adwaita,
      light and dark, at rest and with the Theme menu open, each tab is 64 wide and the bar 128 in all three
      showcases (the second tab at x 1155.4 in iced, 1155 in gpui and egui). Entry 400, which the reason pointed
      to, closed in iced round 46. The next asset run, with captures, confirms it.

### egui: the font plan reads the light variant's families only
- [x] [error 0.8.3] (backlog 5654) Latent: `from_preset`, `SystemThemeExt::to_egui_atlas` and the builders' documented route build the font plan from the light variant alone, `FontPlan::from_system(&light)` (`connectors/native-theme-egui/src/ext.rs:274`, `:420`), and the atlas draws both schemes in those two faces, so a dark variant whose `defaults.font.family` or `defaults.mono_font.family` is another family is drawn in the light variant's, and no `Note` says so. No bundled preset or OS reader gives the variants other families: every preset states the same two families in both, and the KDE, GNOME, Windows and macOS readers fill both variants from one source (the M9c T10 review, item 3c). The egui showcase names the face drawn in that case (`demo::DrawnFamilies::drawn_at`, M9c T10 fix round 1). Decide before 1.0 whether the plan loads the dark variant's families too, which the never-`Name` invariant (`docs/archive/todo_v0.6.0_egui-connector-spec.md` §8.1) leaves to egui's two families, so their faces would change with the scheme, or records a `Note` for a dark family it does not load.
  *Closed 2026-12-24, fixed (egui round AF, the stale audit of 68894f192):* 5d870e3a5 (E2, "in all four themes")
      builds the font plan from the requests of every variant (`mapping.rs`, `FontPlan::from_system_for`), not
      from the light variant alone. Test `a_dark_variant_with_another_family_is_drawn_in_it`.

- [x] [error 0.8.3] (backlog 5481; core round 50, 2026-12-24: egui's inline code does not read `rich_text`) The egui
      connector drew inline code (`Ui::code`, `RichText::code`) as K192 and K746 read Breeze's, no fill, no line, no
      corner and no side margin, under every preset: `style::base`, `base_style_from`, forced `visuals.code` so
      (its comment said no theme states a box for code), the contract's arms and the "never" sinks of
      `typography.monospace.size_px` in `mapping.toml` held it, where the model holds `rich_text.code` and
      `rich_text.code_label`, which kde-breeze alone states. The two entries, one defect, are closed as one.
  *Closed 2026-12-24, fixed (egui round AH; tests `inline_code_is_boxed_as_rich_text_states_it`,
  `the_base_style_writes_its_rows_and_nothing_else`, showcase `ui_code_draws_its_text_alone`):* the base style
      reads `visuals.code` from `rich_text.code` (`mapping::build::code_source`: its fill, line, corners and
      padding, the sides' margins taking room in the line, the top's and bottom's drawn alone) where stated, and
      keeps egui's own `CodeVisuals` where not; kde-breeze's draws code as its text alone, adwaita's in egui's grey
      box. `visuals.code.text_color` takes `rich_text.code_label`'s colour only where it is not
      `colors.window.foreground`: egui's code colour holds in every `Ui` (egui 0.38.0 `widget_text.rs`,
      `RichText::get_text_color`), over a hovered button's or a selected row's text, so code in the text's own
      colour is left to the `Ui` it stands in, as the text around it is; kde-breeze's is Text, so `None`. The
      code's font is the `Monospace` slot's. `mapping.toml` has a row for each of `rich_text.code`'s parts and
      for `rich_text.code_label.color`, the contract reads them (the margin as an `i8`), `mapping.md` rendered
      again; egui lays no list or quote, so the bullet, number, indent and quote fields have no sink (roles.rs
      `WIDGETS_WITHOUT_A_ROLE`).
- [x] [error 0.8.3] (KDE K721) The gpui connector's table header draws `QHeaderView`'s line rules (right to left
      the sections one column right, `table_parts::rtl_section_line` and `rtl_section_pen`, the empty area's line
      in `TablePlace`, the thin pen below 1, K454, K458) wherever the theme states `list.header_separator`'s
      fill, so a theme file that states a header separator gets Qt's rule; gate the rules on
      `list.header_line_placement` being `AliasedClipped`, which kde-breeze alone states (core round 55), the
      toolkit's own lines where it is `None`. Crate: gpui; size S; checked: core round 55's field, the code read
      on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `TableLook::qt_header_lines` holds where
      `list.header_line_placement` is `AliasedClipped`: the last section's missing line, the right-to-left line
      one column right, the rest's line and the empty area's line are drawn only there, the thin pen below 1
      only where `layout.raster_rule` is `QtRaster`; elsewhere every section draws its line at its own end edge.
      Test `without_the_stated_placement_every_section_draws_its_line_at_its_end`
      (`widgets/tests/tables_mirror.rs`), kde-breeze's own header tests unchanged.

### Closed items from Model: Qt's other pixel rules, gated by the data's shape (2026-12-24)
- [x] [error 0.8.3] (KDE K252) The gpui connector paints with Qt's thin pen under every preset: below scale 1 a
      pen narrower than a device pixel is drawn as one device pixel on `floor(s × centre)` at `width × s` of its
      alpha (`widgets/frame.rs` `thin_pen`: separators, underlines, slider marks, tables; K252, K152, K164, K239,
      K394 to K417) wherever a stroke's width times the scale calls for it, so an Adwaita, Windows or macOS theme
      gets Qt's pixels. Gate it on `layout.raster_rule` being `RasterRule::QtRaster`, which kde-breeze alone
      states (core round 56), the toolkit's own strokes where it is `None`. Crate: gpui; size S; checked: core
      round 56's field, the code read on `v0.8.3-gpui` (core round 55); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `frame::thin_pen` takes the theme's `layout.raster_rule` and gives
      no pen unless it is `QtRaster`; the separators (`SeparatorLook`), the tab underline (`Underline::of`), the
      slider's marks (`mark_pen`) and the table's lines (`thin_share`, `grid_line`) pass it, the pixel code
      itself unchanged. Tests `an_underline_narrower_than_a_device_pixel_above_scale_one_is_drawn_whole`
      (`widgets/tests/tab_underline.rs`), `below_scale_one_a_mark_is_one_device_column_at_the_scale`
      (`widgets/tests/sliders.rs`) and `below_scale_one_the_grids_line_is_one_device_column_at_the_scale`
      (`widgets/tests/tables.rs`), each with Qt's rule and with none.
- [x] [error 0.8.3] (KDE K249) gpui's half, split from the entry that names egui too: a current tab below scale 1
      is laid as Breeze's Qt lays it (K249, K440) by the shape of the data alone: gpui `widgets/tab_bar.rs`
      `laid_as_qt` (an opaque bar and a tab's border sides equal but its bottom 0). Gate it on `layout.raster_rule`
      being `RasterRule::QtRaster` (core round 56). Crate: gpui; size S; checked: core round 56's field, the code
      read; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `laid_as_qt` requires `TabLook::raster_rule` to be `QtRaster`.
      Test `the_current_tab_is_laid_as_qts_where_the_theme_states_its_raster_rule`
      (`widgets/tests/tab_underline.rs`): kde-breeze at 0.5 and not at 1, and not at 0.5 with the rule unstated.
- [x] [error 0.8.3] (KDE K251) The gpui connector sizes text by Qt's `QFontMetrics` rules by the data's shape:
      `widgets/drop_down.rs` `RowsRoom::of` and `RowsRoom::width` take K251's bounding width wherever
      `combo_box.text_end_room` is stated, `DropDown::sized` the empty width by K762's rule (W3), `widgets/button.rs`
      `spaced_label` and `widgets/tab_bar.rs` take K257's natural width and K258's space wherever
      `typography.font_whole_pixels` is `true`, a field that states the size's rounding alone; gate them on
      `typography.text_metrics`, as the egui entry above. Crate: gpui; size S; checked: core round 56's field, the
      code read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* the drop-down's bounding width and its empty width, the button's
      spaced label and the tab's natural width are taken only where `typography.text_metrics` is `QtFontMetrics`
      (`RowsRoom::qt`); no reader of `font_whole_pixels` is left in the crate's code. Tests
      `without_qts_text_metrics_a_drop_down_measures_as_gpui_does` (`widgets/tests/drop_down.rs`) and
      `without_qts_text_metrics_a_tabs_label_is_as_gpui_lays_it` (`widgets/tests/tab_underline.rs`, on Noto
      Sans), kde-breeze's K251, K257 and K762 tests unchanged.
- [x] [error 0.8.3] (KDE K667) gpui: the connectors draw Qt's mnemonic line (K667 to K673) by the data's shape (core
      round 55's review, S4), gated on `typography.mnemonic_line` being `MnemonicLinePlacement::QtBand`, which
      kde-breeze alone states (core round 56), the toolkit's own underline where it is `None`: `widgets/mnemonic.rs`
      `line_under` and `Underlined::paint_line` draw it wherever the theme's mode shows a line (`line_mode`) and the
      core reads the face. Crate: gpui; size S; checked: core round 56's field, the code read on `origin/v0.8.3-gpui`;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `mnemonic::line_mode` gives the theme's mode only where
      `typography.mnemonic_line` is `QtBand`, so `line_under` and `lined` (menus, buttons, check boxes) draw no
      line elsewhere: gpui and gpui-component draw none of their own under a mark. Test
      `without_qts_band_no_line_is_drawn_under_a_mark` (`widgets/tests/mnemonics.rs`, on Noto Sans), K593 to
      K673's tests unchanged.
- [x] [error 0.8.3] (KDE K334) The gpui connector lays a date table's names' ground and the line under it by
      `KDateTable`'s rules under every preset whose calendar states the names' ground: at scale 1 and above on its
      last device column (column j painted where `j + 0.5 <= s × E`, K334 (1), K356, K357; `widgets/date_field.rs`
      `names_end_column`), below 1 by `names_below_one` (K383). Gate them on `calendar.table_placement` being
      `DateTablePlacement::KDateTable`, which kde-breeze alone states (core rounds 56 and 57), the toolkit's own where
      it is `None`. Crate: gpui; size S; checked: core round 57's field, the code read on `v0.8.3-gpui` (core rounds
      55 and 57); release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `CalendarLook::kdate` holds where `calendar.table_placement` is
      `KDateTable`; `names_end` and `names_below_one` are used only there, elsewhere the names' ground and line
      fill the names' row as gpui lays it. Test `without_the_stated_placement_the_names_row_ends_at_its_box`
      (`widgets/tests/date_field.rs`, at 0.5 to 2), K334's tests unchanged. *Later the same day (gpui round 27, the
      unsourced-values sweep's F1 and F2):* the whole of KDE's look is gated so, and where it is `None` the calendar
      is gpui-component's (no names' ground or line); that test is now
      `without_the_stated_placement_the_calendar_is_gpui_components`.
- [x] [error 0.8.3] (KDE K249) A current tab below scale 1 is laid as Breeze's Qt lays it (K249, K440: a line on
      its left, right and top and none on its bottom, one antialiased rounded path by Qt's thin drawer) by the
      shape of the data alone: egui `pixels::qt_current_tab` (an opaque bar and a thin pen). Gate it on
      `layout.raster_rule` being `RasterRule::QtRaster` (core round 56), Qt's thin drawer being that rule's
      below 1. Crate: gpui (egui built 2026-12-24, egui round AG: `qt_current_tab` takes the rule and lays
      nothing where it is not `QtRaster`, the showcase passing the installed theme's; test
      `the_current_tabs_foot_below_one_is_qts_thin_pen`, its `None` case); size S; checked: core round 56's field,
      the code read; release in the sorting: 0.8.3. (The gpui half, `widgets/tab_bar.rs` `laid_as_qt`, split out and
      closed in gpui round 27.)
  *Closed 2026-12-25, fixed (egui round AG, gpui round 27; the audit of the open entries after the merge):* both
      halves built: egui `pixels::qt_current_tab` takes `layout.raster_rule` and lays nothing where it is not
      `QtRaster`, the showcase passing the installed theme's (test `the_current_tabs_foot_below_one_is_qts_thin_pen`,
      its `None` case); gpui's `widgets/tab_bar.rs` reads `layout.raster_rule` (`TabLook`'s `raster_rule`), its half
      closed in gpui round 27.

### Closed items from Model: the interaction and placement datums of the sweep (2026-12-24)
- [x] [error 0.8.3] (KDE K267) The gpui connector moves a list's and a table's current item and pairs a press with its
      release by Qt's item views' rules under every preset (`current_item.rs`, `table_mirror.rs`, `table.rs`,
      `keys.rs`). Gate it on `list.interaction`, which kde-breeze alone states (core round 57), the toolkit's own
      where it is `None`. Crate: gpui; size S; checked: core round 57's field, the sites `prep/datums-decision.md`
      names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `TablePlace::new` runs the mirror's current cell, its keys, the
      ends' and the row's key bindings (`keys.rs`'s table contexts) and the press rules only where
      `TableParts::qt_item_view` holds (`list.interaction` `QtItemView`); elsewhere the room claims no key, the
      mirror is let go (`TableMirror::let_go`) and component's `DataTable` answers keys and presses. The datums
      decision's refuting check (§9) passed first: test `without_qts_item_view_the_tables_own_keys_move_its_selection`
      (`widgets/tests/tables_mirror.rs`: Down, Down, Down, Up select rows 0, 1, 2, 1, no current cell). The list's
      rules are its application's (`CurrentItem` is driven by the delegate): the showcase's Basic list runs them
      only under `support::qt_list`, test `under_adwaita_the_basic_lists_own_keys_move_it`
      (`examples/showcase-gpui/tests.rs`); kde-breeze's table and list tests unchanged; README says what a table
      lacks under `None`.
- [x] [error 0.8.3] (KDE K503) The gpui connector's reader of `row_reveal_wait_ms` (`table_mirror.rs`) gets `None`
      now where `timings.row_reveal_extra_ms` is unstated, which every preset but kde-breeze leaves; check it takes
      `None` as no wait of KDE's, with no +100 of its own (core round 57, N6). Crate: gpui; size S; checked: core
      round 57's method; release in the sorting: 0.8.3.
  *Closed 2026-12-24, checked (gpui round 27):* `TableMirror::reveal_wait` and the showcase's `start_list_wait`
      take the method's `None` as no wait, with no time of their own; their docs name `row_reveal_extra_ms`. Test
      `without_the_stated_extra_a_pressed_row_waits_for_no_reveal` (`widgets/tests/tables_mirror.rs`: kde-breeze
      with the extra unstated, nothing scrolled at 500 ms nor 2 s).
- [x] [error 0.8.3] (KDE K558) The gpui connector's menu places a popup at a point (`menu.rs` `at_point`, `popup_at`)
      by KDE's rules under every preset: it chooses `Positioner::side`, which flips the menu above the pointer where
      it does not fit below (K703) and keeps a 4 px margin, both KDE's; the corner at the pointer and the slide at the
      window's edge are the toolkit's own. Gate that choice on `layout.popup_placement` being
      `PopupPlacement::GlobalRounded`, which kde-breeze alone states, as egui does; where it is `None`, place the menu
      as gpui-component's `ContextMenu` does (`anchored().position(..).snap_to_window_with_margin(px(8.))`, the anchor
      `Anchor::TopLeft` made logical, no flip) (`prep/datums-decision.md` §7, Q1). Crate: gpui; size S; checked: the
      site the decision names, read on `v0.8.3-gpui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed:* the gate on `popup_placement` was built in gpui round 25 (e9e87b1ba); gpui round 27
      gives the `None` path gpui-component's `ContextMenu` margin, `CONTEXT_MENU_MARGIN` 8, in place of
      gpui-base's 4. Test `a_context_menu_where_the_theme_states_no_placement_slides_and_passes_the_press_on`
      (`widgets/tests/menu.rs`, adwaita: the top left corner at the pointer, slid up 8 px from the window's foot,
      not flipped).
- [x] [error 0.8.3] (KDE K225) The gpui connector's menu closes an open submenu after `widgets/menu.rs`
      `SLOPPY_CLOSE`, Breeze's 300 ms, where `timings.menu_hover_close_ms` is unstated too, against that field's doc
      (`None`, the toolkit's own rule) (`prep/datums-decision.md` §6, E4; split from the K555 entry in core round 58).
      Gate the wait on `timings.menu_hover_close_ms`, which kde-breeze states as 300 (K225), and where it is `None`
      use gpui-component's own rule (`menu/popup_menu.rs`; the decision's grep there for `Duration` found no submenu
      timer, not verified further). Crate: gpui; size S; checked: the decision's §6, the site read on `v0.8.3-gpui`;
      release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (gpui round 27):* `SLOPPY_CLOSE` is gone; `Menu::close_submenu_soon` waits the theme's
      `menu_hover_close_ms`, and where it is `None` follows gpui-component 1.0.0's `PopupMenu` (read in
      `render_item`'s hover: pointing at another row, or one that cannot be chosen, selects it and so drops the
      open submenu at once; leaving the menu changes nothing): another row closes the submenu at once, the pointer
      leaving the menus leaves it open. Test `a_submenu_stays_for_the_themes_hover_close_time`
      (`widgets/tests/menu.rs`, its `None` case now that rule), K225's
      `a_submenu_stays_open_while_the_pointer_crosses_a_row_into_it` unchanged.

### Closed items from egui: the platform rules the audit of ungated rules found waiting for a datum (2026-12-24)

- [x] [error 0.8.3] (audit egui row 1) egui-widgets runs Qt's button keys under every theme once an atlas is
      installed: `keys.rs` `add`, `take` and `lay`, called by `Button::ui`, the check box, the radio button, the
      switch and the segments: Space presses and the action runs at its release, Escape cancels the press and keeps
      the focus, the focus or the window leaving cancels it, Enter passes on (K177, K178), and the pressed look
      without the hover. Gate it on a datum core adds (a `button.interaction` stating `QAbstractButton`'s keys);
      under `None`, egui's own: a focused widget that senses clicks is clicked at the press of Space or Enter
      (egui-0.38.0 `src/context.rs`, `Context::get_response`). Crate: egui-widgets; size S; checked:
      `reviews/audit-none-egui.md` row 1, the code at `v0.8.3-egui`; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AK, from core round 66's `button.interaction`):* `keys::add` runs Qt's
      keys only where the theme states `button.interaction` `QAbstractButton` (kde-breeze), egui's own elsewhere and
      with no atlas (test `under_none_space_and_enter_click_a_button_at_their_press`; the segment tests patch the
      datum or assert either rule).
- [x] [error 0.8.3] (audit egui row 7) The egui connector's tooltip runs `QToolTip`'s dismissal wherever the
      theme states any tooltip time (adwaita, material and windows state `tooltip_show_ms`): the window going
      inactive closes it and it waits for a pointer move (K98), a focus change closes it, a key, a click or the
      wheel ends the faster reshow (`tooltip.rs` `open`). Gate it on a datum core adds for the dismissal; under
      `None`, egui's own: a tooltip hidden after a click or a scroll alone (egui-0.38.0
      `src/containers/tooltip.rs`, `should_show_tooltip`). Crate: egui; size S; checked:
      `reviews/audit-none-egui.md` row 7; release in the sorting: 0.8.3.
  *Closed 2026-12-24, fixed (egui round AK, from core round 66's `tooltip.dismissal`):* the window going
      inactive, a change of the focus and the end of the reshow time by a click, a key, the wheel or the focus only
      where `tooltip.dismissal` is `QToolTip` (kde-breeze); elsewhere a click and the wheel close it, as egui's own
      (test `under_none_a_focus_change_keeps_the_tooltip`).
- [x] [error 0.8.3] (audit egui m1) egui-widgets' radio button grows its dot with the indicator's fade, `c` of
      its radius at opacity `c` (K179), wherever the theme states indicator fades (`radio_button.rs`). The check
      box's counterpart, `checkbox.check_reveal` (`MarkReveal::DrawnAlong`, N14), states a mark drawn along its
      lines and stands on `CheckboxWidget` alone, so it does not fit the dot. Gate it on a datum core adds (a
      `radio.dot_reveal` stating Breeze's growth); under `None`, egui's own: the dot drawn at once. Crate:
      egui-widgets; size S; checked: `reviews/audit-none-egui.md` m1, `MarkReveal`'s doc; release in the sorting:
      0.8.3.
  *Closed 2026-12-24, fixed (egui round AK, from core round 66's `radio.dot_reveal`):* the dot grows with the
      fade only where `radio.dot_reveal` is `BreezeGrow`, drawn whole at once elsewhere (test
      `under_none_the_radio_dot_is_there_at_once`).

### Closed items from Model: the egui-widgets values the unsourced-values sweep found (2026-12-24)

- [x] [error 0.8.3] (sweep 9) egui-widgets ends five fallback chains in egui `Spacing` that egui uses for other
      widgets, drawn where the primary datum is unstated (kde-breeze states each): the side bar's padding, icon
      size, icon gap and item gap (`sidebar.rs`, `Metrics::of`: `button_padding`, `icon_width`, `icon_spacing`,
      `item_spacing.y`); the spin box's step column (`spin_box.rs`, `Column::of`: `button_padding.x`,
      `icon_width`); the editable drop-down's arrow inset and area (`combo_box/edit.rs`: `button_padding.x`,
      `icon_width`); the switch's label gap (`switch.rs`: `icon_spacing`); the group box's title padding
      (`group_box.rs`, `titled`: the frame's margins and `item_spacing.y`). Datums: the presets state
      `sidebar` padding and metrics, `input.step_column`, `combo_box.edit_arrow_inset` and `arrow_area_width`,
      `switch.label_gap` and `group_box.title_padding` from a measurement per platform. (The menu heading, the
      sixth, takes egui's own label and separator since egui round AH.) Crate: native-theme (presets), then
      egui-widgets; size M; checked: the sweep's table; release in the sorting: 0.8.3.
  *Closed 2026-12-25, KDE's part built (the audit of the open entries after the merge):* kde-breeze states each datum,
      and egui-widgets reads them, egui's `Spacing` only where one is unstated: `spin_box.rs` `input.step_column`
      (K161), `combo_box/edit.rs` `combo_box.edit_arrow_inset` (K250, K160) and `arrow_area_width` (U81), `switch.rs`
      `switch.label_gap` (4), `group_box.rs` `group_box.title_padding`, `sidebar.rs` the `sidebar` item's padding,
      `item_icon`, `icon_inset`, `icon_text_gap` and `item_gap` (K167). The other presets' part: the entries
      `[measure 0.8.4] (sweep 9)` and `[measure 0.8.5] (sweep 9)`.
- [x] [error 0.8.3] (KDE K971) presets/kde.rs, a tool bar outside the window's top area: kde-breeze's
      `toolbar.bar` fill is the Header set's background (`bar_background`) for every tool bar, but a tool bar at a
      `QMainWindow`'s bottom or left shows the Window colour, #eff0f1 / #202326, active and inactive, a marked
      Header Inactive colour absent, with no line and no Header block (K971, probe Q43); under the top bars the
      Header colour is the window's tools area's block (K950, K968), the bars painting nothing of their own
      (B21: `CE_ToolBar` is `emptyControl`). The model has no query axis for a tool bar's place, so the fix is
      the coordinator's ruling: the bar's fill left to the window (unstated, the tools area's block giving the
      top bars' colour), or an axis for the bar's place. Crate: native-theme; size S; checked: K950, K951, K968,
      K971, B17, B21, `toolbar`'s builder; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (core round 69; kde-more.md K950, K968, K971; kde.md B17, B21, R9; the work folder's
      `prep/datums-decision.md` §16.4):* kde-breeze's `toolbar.bar` and `menu_bar.bar` state their fill as none
      (`Paint::None`, stated): the bar paints nothing and its ground shows, the window's tools area at the top
      (`window.tools_area`, `bar_background` its only reader), the window's fill (`window.frame`, #eff0f1 / #202326
      active and inactive) under a bottom or side tool bar, as K971 read; no placement axis. `toolbar()` and
      `menu_bar()` take no `window_active`. `ToolsAreaPlacement::QtMainWindow`'s and `ToolbarWidget::bar`'s docs
      state it. The connectors' drawing is the per-crate entries `[error 0.8.3] (KDE K950)`. Tests
      `kde_breeze_states_the_tools_area_and_no_bar_line`, `a_window_border_size_hides_the_tools_area`,
      `an_inactive_window_s_tools_area_takes_the_header_set_s_inactive_background`,
      `a_bottom_or_side_tool_bar_shows_the_window_s_fill_as_k971_read`.
- [x] [error 0.8.3] (KDE K972) window.rs and presets/kde.rs, KWin's title bar from right to left: the title bar
      mirrors with KWin's own locale (a KWin started in he_IL or ar_EG: the icon box 6 from the right edge, close
      at the left end, then maximise and minimise, the caption centred, the icon not flipped) and not with the
      application's direction (K972, probe Q43); `ThemeContext::direction` does not tell the two apart, so
      kde-breeze states the icon margin's top side alone from right to left and its caption layout as left to
      right, and a client-side title bar (gpui's) under a right-to-left KWin is drawn unmirrored. The model's
      change (a datum for the window manager's direction, or a ruling that the context's direction stands for the
      session's) is the coordinator's ruling. Crate: native-theme; size S; checked: K915, K952, K972,
      `WindowIconRule`'s doc; release in the sorting: 0.8.3.
  *Closed 2026-12-25, built (core round 69; kde-more.md K952, K972; the work folder's `prep/datums-decision.md`
      §16.7):* `ThemeContext::decoration_direction` (`None` by default: the application's direction, assumed, not
      measured, to be the window manager's) and `ThemeContext::title_bar_direction()`; kde-breeze lays the window's
      chrome out in the title bar's direction: the icon's margin 6 from the top and the left, `TOP | LEFT` stated,
      left to right, and 6 from the top and the right, `TOP | RIGHT`, right to left (K972: x 610..633 of 640);
      `caption_layout` unchanged, read in that direction (`CaptionLayout`'s doc). Round 68's top-side-only exception
      is gone. No reader fills the field (what in KWin's locale turns the direction is not settled, K972). gpui's
      `TitleBar` is the gpui entry `[error 0.8.3] (KDE K952)`. Tests `the_title_bar_direction_is_the_decoration_s_or_else_the_application_s`,
      `a_context_without_a_decoration_direction_is_read`, `the_title_bar_lies_in_its_own_direction_as_k972_read`,
      `right_to_left_is_left_to_right_mirrored`.

### Closed items from Limits: connectors/native-theme-egui-widgets/README.md

- [x] [measure 0.8.3] (limits, 2026-12-23: A press on a row scrolls the current item whole) the scroll's lag: probe
      Q35 saw the scroll come 54 to 339 ms after the double-click interval, offscreen and on xcb alike, the machine
      loaded (kde-more.md K780); whether the lag is Qt's (a second delay) or the load's was not read. Crate:
      egui-widgets, egui; size S; checked: K780, K846. Probe Q37 did not run it: the load average stayed 55 to 66 all
      afternoon (K846). Run: K780's set-up on an idle machine, the load read by `uptime` before and after; release in
      the sorting: 0.8.3.
  *Closed 2026-12-25, measured (core round 74; kde-more.md K1064, K1067):* there is no second delay. The scroll
      never came before a coarse timer of the double-click interval + 100 started at the press, and lay within 1 ms
      of it in 144 of 180 trials, the rest up to 123 ms after it with the loop busy (K1067); a coarse timer fires at
      its deadline moved toward the clock's nearest mark, by at most 5 % of the interval either way (K1064). So
      K780's lag is the wait's interval + 100 on a coarse timer and the loop's lateness under load.
      `UiTimings::row_reveal_wait_ms`' doc states both. The limits row's other open parts keep their own entries.

### Closed items from Model: a selected row over adwaita's alternate row (2026-12-25)

- [x] [measure 0.8.4] (adwaita: a selected alternate row) presets/adwaita.rs, `list.row(alternate)` under
      `list.highlight(SELECTED)`: adwaita states the alternate row's fill (#2a2a2e dark, 0.7.2's value, uncited) and
      the selection as a translucent fill, so the egui showcase draws the stripe under a selected row and the
      highlight over it (the Basic table's second row #494b56 dark, where gpui and iced draw #414356 with no stripe
      under a selected row; the differences fit about a third of the highlight's alpha over the stripe, the parity
      finding E-5 of egui round AM). egui follows the model as written. Not read: whether GTK 4 draws the stripe
      under a selected row (in GTK CSS a `:selected` background on the same row node replaces it), and whether gpui
      and iced leave it out on purpose. gnome.md finds no source for the stripe at all
      (`list.alternate_row_background`, NO SOURCE: GNOME's tables have no stripes); stating none there settles this
      too. Crate: native-theme, the connectors; size S; checked: the egui, gpui and iced showcases' Basic table
      under adwaita dark, read in egui round AM. Run: gnome.md's row on the stripe first; if a stripe stays, a GNOME
      black-box sample of a selected row over it; release in the sorting: 0.8.4.
  *Closed 2026-12-25, settled from the dumps (core round 75; gnome-black-box.md GN-49):* GTK 4 draws no stripe.
      In GN-49's `columnview__rest` and `listbox_plain__rest` (a `GtkColumnView` and a plain `GtkListBox`, the
      first row selected, both runs, light and dark) the only per-row fill is the selected row's
      `rgba(53,132,228,0.25)`, drawn #cce0f8 / #233751 over the view's #ffffff / #1d1d20; no other row, odd or
      even, has a fill node, and the PNGs show none. adwaita's alternate row now states no fill (`Paint::None`;
      0.7.2's #f5f5f5 / #2a2a2e had no source), so a selected row is the selection alone over the view. The test
      `an_alternate_row_has_no_stripe_as_gn_49_reads_it`. egui's extra layer under the selected row goes with it
      (core round 75's items for the lanes).

### Closed items of the iced connector (iced round 59)

- [x] [error 0.8.3] (KDE K1117) Under kde-breeze's `QHeaderView` (`list.header_line_placement` `AliasedClipped`) a
      column of `widgets::Table` sized to its title asks 12 + Wb (+ 14 while the indicator shows), where K1117
      measured the hint as the greater of that and the header's least section size (49 under Breeze, K1085's short
      labels): no theme field states the least section size, so the iced connector lays none, and a short title's
      column (an empty one, "Type") is narrower than Qt's. To fix: core states the size (core round 78, if measured),
      then `Table::layout` lays max(min, …). Crate: native-theme, iced; size S; checked: K1085, K1117; release in the
      sorting: 0.8.3 (iced w3 review, SHOULD 3).
  *Closed 2026-12-26, fixed (iced round 58, d25994974, after core round 78; review 58 S3):* a column sized to its
      title is never narrower than `list.header_min_section_size` wherever the theme states it (K1117, K1146), the
      size validated (`Unmapped("list.header_min_section_size")` for an invalid one). Test
      `a_short_titles_column_is_the_least_section_size_wide`.

- [x] [error 0.8.3] (limits, 2026-12-26: `[toolkit]`: End after iced's triple click goes to the visual line's end, not the paragraph's)
      native-theme-iced `TextArea`, iced's `text_editor`: Qt's third click selects the whole paragraph, its cursor
      at the paragraph's end, and End stays there (K1160); iced's third click performs `Action::SelectLine`, which
      keeps the cursor inside the paragraph, and End from there was iced's own, to that cursor's visual line's end.
      Refiled from `[toolkit]` (review 62 S4): iced's `Action::Move(Motion::Right)` with a selection sets the
      cursor at the selection's end and drops it (iced_graphics 0.14.0 `src/text/editor.rs`, `perform`).
  *Closed 2026-12-26, fixed (iced round 63, a2d6f617e; review 62 S4):* under `caret.direction_mark` `QtFlag`,
      End from a paragraph a triple click chose sends `Move(Right)` in place of iced's End, so the cursor goes to
      the paragraph's end and the selection drops (`TextArea::line_end`). Test
      `end_with_a_selection_goes_from_the_cursor_as_k1162_reads`.
