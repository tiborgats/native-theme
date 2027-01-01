# native-theme: TODO

The backlog of native-theme, its connectors and their showcases: one checkbox per
open item, each with its class after its box (`docs/archive/todo_v0.8.3_kde-spec.md` §5).
`[error 0.8.3]`, `[error 0.8.4]`, `[error 0.8.5]`: an error, fixed in that release (where
its row names several releases, the first; the entry then moves on to the next with its
part done); `[measure …]`, with the same numbers: what a measurement or a source not read
yet settles first, in that release; `[toolkit]`: the toolkit's doing, with what stopped the
attempt; `[unknown]`: what no run could give, with the run that failed; `[wish]`: nothing
shipped is wrong or unseen without it. An entry made from a row of
[`todo_v0.8.3_correct-values-facts/`](todo_v0.8.3_correct-values-facts/) names that row
after its class: `(backlog 604)` (its line in this file at `c8af26f91`), `(limits L59)`,
`(exceptions 182)`. An open `[error]` or `[measure]` of a release or an earlier one, and an
entry without a class, stop that release: `scripts/check_known_errors.py` checks it, with
`--form` the form alone. Find a class's items with
`grep -n '^- \[ \] \[error 0.8.3\]' docs/todo.md`. Sections: Core API, Toolkit Connectors,
Limits and showcase exceptions, Post-1.0, Deferred (pre-1.0); items keep their order inside
a section. Closed items move to [`archive/todo_closed.md`](archive/todo_closed.md) as they
close, under the headings they had, each with how it closed: *fixed*, with the name of a
test, the two pictures, or the commit that corrected a text; *moved*, with its entry in
`docs/value-findings.toml`; or *no longer true*, with the code or the commit that shows it
(the check fails for an entry gone since the last release without its line there). Cite an
entry by its file, its
`###` heading and its opening words, quoted, as many as make it unique under that heading
(`docs/todo.md`, *Font DPI*, "An X11 client through Xwayland"): a `docs/todo.md:N` citation
is valid at the commit that wrote it (`git show <commit>:docs/todo.md`), since entries
move as they close. A 0.7.2 preset value is cited by its TOML key path in 0.7.2's preset
file, read at the tag v0.7.2 (0.8.0 builds its presets in Rust, under
`native-theme/src/presets/`) (`adwaita.toml` `[light.button] active_background`),
and a preset line only with the commit it holds at (`kde-breeze.toml:8` at 2ca74471), as
`scripts/check_todo_citations.py` checks. A bare `:N` continuing a preset's line citation
is never written: the script cannot tell which file a bare number continues, so it does
not look for one.

---

## Core API

### Font rendering preferences — read them from the platform

- [ ] [error 0.8.4] (backlog 31) Research and document the platform font-rendering preferences in
      `docs/platform-facts.md` **first**, cited to authoritative sources, then
      add them to the theme model. Candidates, to be verified rather than
      assumed: fontconfig `hinting` / `hintstyle` / `antialias` / `rgba`
      (`/etc/fonts/`, `~/.config/fontconfig/`), KDE's `XftHintStyle` /
      `XftAntialias` / `XftSubPixel` in `kdeglobals`, GNOME's
      `org.gnome.desktop.interface font-hinting` / `font-antialiasing`,
      Windows ClearType, macOS font smoothing.
      *iced, 2026-12-24 (stale audit; each test named run green):* iced maps none of `typography.rendering`: its
      texts are always hinted, whatever `typography.rendering.hinting` states (README *Limits*). Left for iced: a
      mapping, or a trial and a limits row saying why none.
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* the model's `typography::TextRendering` and
      the KDE reader's `XftAntialias`, `XftHintStyle` and `XftSubPixel` are built; egui maps the hinting
      (`[error 0.8.3] (backlog 2552)`, closed: 3a874cb14) and cannot express antialiasing or subpixel order
      (mapping.md). Left: the other platforms' research and the other toolkits' shares.

      Since 0.7.1 native-theme reads no X resource: its font DPI is 96 on every Linux
      desktop, where it read `Xft.dpi` before
      (`docs/issues/0004_kde-hand-overrides-rationale.md` §4.1); and nothing reads the
      *rendering*
      preferences. A Qt or GTK app obeys the user's hinting and antialiasing
      choice; an app built on our connectors silently ignores it. Reading OS
      appearance settings is exactly this crate's remit, so this is a real gap
      rather than a nice-to-have — it is the same shape as reading colours and
      the icon theme.

      Benefits every connector, not just egui: iced and gpui both rasterize
      their own glyphs too.
      *0.8.3 (2026-12-24):* KDE's part is built: `Typography::rendering` (antialiasing, hinting, subpixel order),
      which `reader/kde.rs` reads from `XftAntialias`, `XftHintStyle` and `XftSubPixel` with fontconfig's hint
      style over them (tests `font_rendering_as_plasma_writes_it`, `the_hint_style_is_fontconfigs`), so "nothing
      reads the rendering preferences" no longer holds; left: GNOME, Windows and macOS.
      *gpui round 26 (2026-12-24):* gpui's part is built: `apply` installs gpui's text rendering from
      `typography.rendering` (bcd2ac0b0; test `apply_installs_the_themes_text_rendering`), which the KDE reader
      fills from the Xft keys (`native-theme/src/reader/kde.rs`). Left: the other platforms' facts and readers,
      and egui's and iced's part.
      *Windows, 2027-01-01 (unit core-t):* settled: windows-11 states greyscale and DirectWrite's correction
      (`typography.rendering`), and its reader reads no ClearType setting, as WinUI's text stays greyscale with
      ClearType on (measured/windows-rows.md W-42: ClearType level 1, RGB, no coloured pixel; W-31: smoothing
      type 2). Not measured: WinUI's text with ClearType switched off.
      *2027-01-01 (0.8.4's close-out):* GNOME's part is built (unit G3: hinting, antialiasing and the pixel order
      from the portal), Windows' is settled above, macOS' coverage is stated. iced has no setting of its own for any
      of the three (its README's *Limits*), egui for two. Left: WinUI's text with ClearType switched off, a Windows
      run.

### Segmented control: the join and the divider

- [ ] [error 0.8.5] (backlog 177) ios-13's segmented divider: `presets/ios.rs` passes an empty `separator` part
      though ios.md 101 measured `UISegmentedControl`'s separator views, 1.0 wide, #78788033 / #7878805c; its join
      researched first, as `[error 0.8.4] (backlog 177)` says.

### Theme watcher: OS changes it does not report

- [ ] [error 0.8.4] (backlog 277) **Windows watcher: the window-only sources.** The reader
      reads the non-client fonts (`SPI_GETNONCLIENTMETRICS`), the
      `GetSysColor` colours and `DwmGetColorizationColor` (the latter two
      until T22 drops them), whose changes Windows announces only to
      top-level windows: `WM_SETTINGCHANGE` with the `SPI_SET*` action in
      `wParam`
      (<https://learn.microsoft.com/en-us/windows/win32/winmsg/wm-settingchange>),
      `WM_SYSCOLORCHANGE`
      (<https://learn.microsoft.com/en-us/windows/win32/gdi/wm-syscolorchange>)
      and `WM_DWMCOLORIZATIONCOLORCHANGED`
      (<https://learn.microsoft.com/en-us/windows/win32/dwm/wm-dwmcolorizationcolorchanged>).
      A message-only window "does not receive broadcast messages"
      (<https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features#message-only-windows>).
      Watching them takes a hidden top-level window (not `HWND_MESSAGE`) on
      the watcher thread, whose window procedure posts `WM_THEME_CHANGED` for
      those messages (the pump already coalesces it), destroyed before
      `CoUninitialize` (`native-theme/src/watch/windows.rs`).
      M4 Step 8 (2026-10-13): since 8c133614 the reader reads the `GetSysColor`
      colours under high contrast only and `DwmGetColorizationColor` not at
      all, so outside high contrast the non-client fonts are the source left
      here. High contrast turning on or off is reported by
      `AccessibilitySettings::HighContrastChanged` since 71db4793; whether a
      colour change inside a contrast theme reaches it is unverified.
      G1 Task 5b (2026-10-14): it is not. Outside UWP the event "never
      fires", as it relies on the `CoreWindow` to handle `WM_THEMECHANGED`
      (<https://github.com/microsoft/WindowsAppSDK/blob/main/specs/themes/ThemeSettings.md>),
      and the CI's `windows-latest` refused the registration with "Element
      not found" (0x80070490, run 38478340750). The watcher now subscribes
      where Windows accepts it and starts without it, and
      `SPI_GETHIGHCONTRAST` is listed among the reader's sources not watched:
      high contrast is one of this entry's window-only sources. The same spec
      implements its Win32 replacement, `ThemeSettings`, with a top-level
      window that receives `WM_THEMECHANGED`.
      Correction (2026-10-14, Task 5b review): `ThemeSettings` does not
      create a window; it listens for `WM_THEMECHANGED` on an existing
      top-level window the application passes as a `WindowId` (the spec's
      "Why does this API require a WindowId?": "An alternative option is for
      the API to create and manage its own top-level window, but we decided
      to use an existing window"). The window-creating design the spec cites
      is .NET's `SystemEvents`, the one this entry's hidden top-level window
      follows.
      Caret blink (0.7.2, 2026-11-19, b64367c7): the reader reads the caret's
      blink time (`docs/archive/todo_v0.7.2_caret-blink-spec.md` C.3), a
      source the watcher hears no change of either; which message Windows
      sends for it was not read.
      *2027-01-01 (0.8.4's close-out):* built: the watcher hears high contrast, the colours and the animations
      through `UISettings` and the reader reads no source it does not watch (unit W4, `UnwatchedSettings`), and the
      showcases use it (unit W5). Left: its step in the Windows CI, never run green; then this entry closes.
- [ ] [measure 0.8.4] (backlog 322) **macOS watcher: check on a Mac which center posts the
      colour and scroller notifications.** The watcher observes
      `NSSystemColorsDidChangeNotification` and
      `NSPreferredScrollerStyleDidChangeNotification` on the default
      `NSNotificationCenter`, an inference: Apple's pages name no center,
      and no test sees a real AppKit post (the tests post their own). Change
      the accent colour and "Show scroll bars" in System Settings with an
      application running its main run loop, and see that the callback
      fires (`native-theme/src/watch/macos.rs` `registrations`).
      *2027-01-01 (0.8.4's close-out):* waits for a Mac run.
- [ ] [measure 0.8.4] (backlog 331) **iced on macOS: the watcher started from iced's executor
      thread.** The iced connector's `theme_changes()` (feature `watch`)
      calls `native_theme::watch::on_theme_change` inside its subscription's
      stream (`connectors/native-theme-iced/src/watch.rs:63-64`), so the
      macOS observer is registered on the executor thread that first runs
      the stream, not on the main thread (M5 T3, 80b9ad13). The watcher's
      notifications are delivered through the process's run loop, usually
      the main thread's, which the application must run
      (`native-theme/src/watch/macos.rs:23-28`; M4 T3), as iced's event loop
      does; the observer has no main-thread requirement of its own (it
      queues the callback on a private `NSOperationQueue`, `:29-33`). So
      delivery is expected but unverified: no test sees a real AppKit post.
      With the check above, run the iced showcase with `--features watch`
      on a Mac in the System colour mode, change the appearance and the
      accent in System Settings, and see the showcase follow (the CI macOS
      leg or the maintainer).
      *2027-01-01 (0.8.4's close-out):* waits for a Mac run, the same one as the entry above.

### platform-facts: macOS vertical padding is measured outside the border

- [ ] [measure 0.8.4] (backlog 351) `docs/platform-facts.md` derives macOS `border.padding_vertical` as the
      outer height less the content height, halved — "3 **(measured)**
      (22−16)/2" for the button (`docs/platform-facts.md:1185`), and the same
      shape for the text input (`:1214`), the menu (`:1262`), the tab
      (`:1353`) and the list (`:1434`). Outer less content is border plus padding, yet the outer-box
      rule counts border, padding and content as separate parts
      (`docs/platform-facts.md:901-906`), and a padding is what lies inside the
      border. So each of those cells includes the border's width on its side:
      `macos-monterey` states the button's `padding_top_px = 1.0` and
      `padding_bottom_px = 3.0` (`native-theme/src/presets/macos-monterey.toml`
      `[light.button.border] padding_top_px, padding_bottom_px`,
      `[dark.button.border] padding_top_px, padding_bottom_px`) with a
      `line_width_px = 0.5` border
      (`[light.defaults.border] line_width_px`, `[dark.defaults.border] line_width_px`). Research first, from
      source or measurement with citations, what the 22 and 16 measure — the
      outer box with its border, and the text's line box or its glyph height —
      then correct platform-facts' derivation of each cell and, from it, the
      preset. Until then a connector that adds the border's width to the
      stated padding, as the egui connector does, counts that border twice,
      one border width too much on each side of those macOS controls.
      M2a Step 7 (2026-10-11) took the button's row from the OS probe:
      AppKit's title rect sits 1 below the top and 3 above the bottom of the
      20-tall bezel, measured from its outer (alignment-rect) edge
      (`docs/platform-facts.md:1185`), and the pop-up button's likewise
      (`:1623`). Those are offsets from the outer edge, so the border's
      share is still open on those two rows, as on the text input, menu, tab
      and list rows.
      M2a Step 8 (2026-10-11) took the text input's row from the probe too:
      the title rect sits 2 below the top and 2 above the bottom of the
      21-tall field on macOS 14.8.9 (`docs/platform-facts.md:1214`), from the
      outer edge again, so its border's share is open as the other two's.
      *2027-01-01 (0.8.4's close-out):* waits for a Mac run that reads the border and the padding of the button, the
      field and the tab apart (docs/platform-facts.md, §2.3, §2.4 and §2.11).

### Presets: a spinner stroke width platform-facts does not give

- [ ] [error 0.8.5] (backlog 385) ios-13's spinner states `min_diameter` 16 and `stroke_width` 2 and material-3's
      `min_diameter` 16, each `0.7.2 <preset>.toml (uncited)`; material-3's stroke 4 is cited (§2.23). Cite each
      or leave it unstated, as `[error 0.8.4] (backlog 385)` says.

### Fonts: find a system face by family, weight and style

- [ ] [wish] (backlog 486) A name-only lookup beside `system_face`: `native_theme_iced::system_font_family` (`connectors/native-theme-iced/src/lib.rs:1504`) keeps only `SystemFace::family`, yet `system_face` copies the chosen face's whole file into an `Arc<[u8]>` (`native-theme/src/fonts.rs:206-208`; for a `.ttc` face, the whole collection). Measured on 2026-09-27 on a KDE Plasma desktop (release build, database already loaded, its first load 0.88 s): kde-breeze's `Noto Sans` copies 621 572 bytes in 0.10 ms per call and `Hack` 309 408 bytes in 0.08 ms; adwaita's `Adwaita Sans` 879 796 bytes in 0.13 ms and `Adwaita Mono` 1 419 152 bytes in 0.18 ms. The workaround in place is the iced showcase's cache, which calls it, through `native_theme_iced::font`, once per family, weight, style and monospace flag (`font_from_database` and its memo `FONTS`, in `connectors/native-theme-iced/examples/showcase-iced.rs`), and the function's own doc, which says to call it when the theme changes, not per frame. The fix is a spec change for a later version: a `native_theme::fonts::system_face_family(family, weight, style) -> Option<Arc<str>>` over the same `select_face` and the same macOS file route without `with_face_data`, `system_face` built on it plus the copy, and iced's `system_font_family` calling it, after which the showcase's cache can go.
  M8 T7 (2026-10-16): iced's `font(spec)` (6e9c2121) is a second caller that pays the copy on every call, twice the face selection on a miss (the stated family's failed lookup, then the substitute's lookup and copy, since 2fcc26fb), so its doc says to build fonts when the theme changes; with `system_face_family` it would be safe to call per frame, as gpui's `font_family` and `geometry` builders are.
  M9b T12 (2026-10-22): the iced showcase's cache is now `FONTS`, filled by `font_from_database` (d91ff927) once per stated family, weight, style and monospace flag, and `resolved_family` is gone; a fill calls `native_theme_iced::font` and, to tell a face of the stated family from the platform's substitute, `system_face` for the stated family, so it pays two face selections and two copies where the system has the family, and three selections and one copy where it has not, which `system_face_family` would make copy-free.
  M9c T10 (2026-10-23): the egui showcase's `Semibold::register` (`connectors/native-theme-egui/examples/showcase-egui/demo.rs`) was a caller that paid the copy only to test `system_face(..).is_some()` for the body's family, on every theme switch and watcher install, before asking the platform for the substitute again; it now takes the family the connector's font plan draws from the atlas's `Note::FontFamilyUnavailable` (74333087), so it calls `system_face` only for the faces it registers, whose bytes it needs (`egui::FontData` takes owned bytes, `epaint/src/text/fonts.rs:112-133`).

### Icons: no role for a caret

- [ ] [error 0.8.5] (backlog 534) A select's caret is a glyph of its own on every platform, and the model has
      no `IconRole` for it. The gpui showcase's selects draw gpui-component's caret,
      which the widget icons serve by the connector's table (`ChevronDown`: Material's
      `expand_more`), while the iced and egui showcases draw theirs by the nearest role,
      `NavDown` (Material's arrow), so the three differ under Material
      (`docs/archive/todo_v0.7.1_gpui-widget-icons-rationale.md` W3). A role for a disclosure
      caret, read from each platform, would let all three draw one icon.

### platform-facts: which part of a control the focus ring surrounds

- [ ] [error 0.8.5] (backlog 558) The same for material-3 and ios-13, as `[error 0.8.4] (backlog 558)` says.
      *2026-12-26:* Material's part read from Compose Material 3 1.5.0: focus shows as the state layer, 40 round for
      the check box, the radio button and the switch (`StateLayerSize = 40.0.dp`), and a slider's handle narrows to
      `FocusHandleWidth = 2.0.dp` (the work folder's `platform-measure/material/rows.md`, MAT-5); ios-13's is open.

### Model: an inactive window's palette

- [ ] [error 0.8.5] (backlog 604) The phones' background window: ios-13 and material-3, where their platforms dim
      one, as `[error 0.8.4] (backlog 604)` asks for the desktops. KDE's part is built and closed.

### Disabled: presets that state both mechanisms

- [ ] [error 0.8.5] (backlog 717) The disabled rule (`docs/platform-facts.md` §2.1.6, 2026-09-28) has
      connectors apply the disabled colours *and* `disabled_opacity`, with
      the data making the one the platform does not use an identity.
      kde-breeze, windows-11, adwaita and material (Material 3 dims by
      colour: `disabled-container-opacity` 0.12 and
      `disabled-label-text-opacity` 0.38 on the parts,
      material-web cbd34a8 `_md-comp-filled-button.scss:42-46`,
      `button/internal/_shared.scss:141-150`) follow it. macos-monterey
      (0.3, and `disabledControlTextColor` colours; PF §2.1.6 says the
      measured ≈0.25–0.3 is the text colour's alpha, "not global opacity",
      and the research found no source for bezel dimming), ios-13 (0.3) and
      the community presets (catppuccin ×4, dracula, gruvbox, nord,
      one-dark, solarized, tokyo-night: 0.5) state both a disabled opacity
      below 1 and disabled colours, so a disabled control is dimmed twice.
      Settle each from its source, then state 1.0 or drop the disabled
      colours.
      M8 T21 (2026-10-17): macos-monterey states `disabled_opacity = 1.0`
      since be69481a (M2a; `macos-monterey.toml` `[light.defaults] disabled_opacity`,
      `[dark.defaults] disabled_opacity`), so of the
      presets above only ios-13 (0.3, `ios-13.toml` `[light.defaults] disabled_opacity`,
      `[dark.defaults] disabled_opacity`) and the ten
      community presets (0.5) still state both.
      0.8.0 (2026-11-29, M5 P3): the community presets are palettes now; adwaita's
      switch label stated its `DISABLED` colour already faded by the switch's
      `disabled_opacity`, which the connectors apply again (fixed: the label's
      `DISABLED` colour is the row's text). ios-13 still states both: a disabled
      button's and combo box's label is `tertiaryLabel` (alpha 0.298, WebKit's
      colour) and their `disabled_opacity` is 0.3, uncited (0.7.2's `ios-13.toml`);
      it needs a source for iOS's disabled opacity.
      *iced, 2026-12-30:* iced dims a part once: a colour the theme states for `DISABLED` other than at rest is
      drawn as stated, and the opacity fades the parts that look as at rest alone (test
      `a_stated_disabled_colour_is_final_beside_a_stated_opacity`). Left: the source, and the data.

### The tab gap, the check mark's line, the expander's structure, the text area (2026-09-28)

`tab.item_gap`, `checkbox.check_mark_stroke_width`, `expander.arrow_side` /
`arrow_gap` / `content_indent` / `frame_enabled` and `[text_area]` are in the
model, the platform presets and the three connectors
(`docs/platform-facts.md` §2.11, §2.5, §2.27, §2.29). Left open:

- [ ] [error 0.8.5] (backlog 829) material-3's and ios-13's group box: both unstated, as `[error 0.8.4] (backlog
      829)` says.

### material-3: the display names "Material 3" and "Material 3 Expressive"

- [ ] [error 0.8.5] (backlog 933) When M2d rewrites the preset
      (`docs/archive/todo_v0.7.0_code-review-plan.md`, M2d Step 15), its line of
      the `bundled_presets!` table (`native-theme/src/presets.rs`) and its TOML
      `name` become "Material 3", with "Material 3 Expressive" for the second
      Material preset; the menus say "Material" until then. The screenshot half of
      the entry this continues closed at the v0.7.0 release asset run
      (`docs/archive/todo_closed.md`, *material-3: the screenshot names and the
      display name*).

### ios-26: 38 required fields have no iOS 26 source

- [ ] [error 0.8.5] (backlog 944) Step 17 of the code-review plan (`docs/archive/todo_v0.7.0_code-review-plan.md`,
      M2c) writes `ios-26.toml`, the Liquid Glass look of iOS 26; it is
      deferred (2026-10-11). The resolver requires 59 leaves per variant
      that no inheritance rule fills (`ResolutionIncomplete` otherwise,
      `native-theme/src/resolve/validate.rs`), Step 17 forbids copying
      `ios-13`'s values into them, and 38 of the 59 have no iOS 26 source:
      `defaults.link_color`, `defaults.border.corner_radius_lg_px`,
      `defaults.border.shadow_enabled`, `defaults.icon_sizes.toolbar_px`,
      `small_px`, `large_px`, `dialog_px`, `panel_px`,
      `button.icon_text_gap_px`, `checkbox.label_gap_px`,
      `menu.icon_text_gap_px`, `tooltip.max_width_px`,
      `scrollbar.groove_width_px`, `min_thumb_length_px`, `thumb_width_px`,
      `slider.thumb_diameter_px`, `progress_bar.min_width_px`,
      `tab.min_width_px`, `min_height_px`, `list.alternate_row_background`,
      `splitter.divider_width_px`, `switch.thumb_diameter_px`,
      `track_radius_px`, `dialog.min_width_px`, `max_width_px`,
      `min_height_px`, `max_height_px`, `button_gap_px`, `icon_size_px`,
      `spinner.diameter_px`, `min_diameter_px`, `stroke_width_px`,
      `combo_box.min_width_px`, `arrow_icon_size_px`,
      `segmented_control.segment_height_px`, `separator_width_px`,
      `expander.header_height_px` and `arrow_icon_size_px`. Three of them
      need only a mapping ruling, since WebKit draws them at de320ba3: the
      slider thumb is a 24 × 16 capsule, the switch thumb a 39.857 × 26.571
      capsule, the select's chevron 0.55 em wide. The other 21 leaves have
      a source (9 confirmed, 12 plausible); their values and citations are
      kept in `docs/archive/todo_v0.7.0_code-review-findings.md`, `## M2c — iOS`,
      *Steps 16–18*. Three of those carry an open choice:
      `defaults.disabled_opacity` 1.0 (the disabled colours are stated,
      `docs/inheritance-rules.toml:364-371`) or WebKit's 0.4 (html.css:945-947,
      RenderThemeCocoa.mm:1585); `defaults.selection_text_color` white on
      the inherited accent or label on UIKit's grey row selection;
      `button.min_width_px` 44 (the HIG's default control size) or 28 (its
      minimum). Also to re-rule before the file is written: WebKit's iOS 26
      controls draw a plain button's and a select's text in `label`, not
      systemBlue (RenderThemeCocoa.mm@de320ba3:3324-3329, :3229-3232,
      :3373-3376; a UA-sheet colour is not "explicitly set"), so the
      systemBlue `button.font.color`, `button.active_text_color` and
      `combo_box.font.color` M2c gave for iOS 26 are the pre-refresh look.
      The route to the missing values: an iOS Simulator probe on a GitHub
      macOS runner (the `macos-26` image), a dev-only app printing UIKit's
      intrinsic sizes and colours, as M2d Step 3's reference app does; the
      CI dispatch is the maintainer's.
      *M2 final review (2026-10-11), an open question kept from the ledger:*
      `ios-13` cites RenderThemeCocoa.mm@de320ba3:763 (`thumbColor =
      Color::white`) for `switch.thumb_background` and
      `switch.disabled_thumb_color`, "white, disabled too". Is that thumb the
      pre-refresh (iOS ≤ 18) path? The code says it is the classic painter:
      `renderThemePaintSwitchThumb` sends the refreshed look to
      `renderThemePaintLiquidGlassSwitchThumb` when
      `formControlRefreshEnabled()` (:737-742), and the classic painter
      changes nothing for a disabled thumb (:744-797). Not checked: that
      the classic path at de320ba3 is what iOS 18's WebKit drew (the
      pre-refresh tag, 31adf9d1, has `RenderThemeIOS.mm` instead), nor what
      UIKit's `UISwitch` draws. Step 17 cites the refreshed path's
      `liquidGlassSwitchThumbColor` (:475-493) for `ios-26`.
      Retagged `[v0.7.x]` at the review's close (2026-10-26, the controller, as told to the
      maintainer): 38 of the 59 leaves still have no iOS 26 source, so `ios-26.toml` waits for
      the route above, after 0.7.0.

### Model: one `*_text_color` field, two meanings

- [ ] [error 0.8.5] (backlog 1005) material-3's and ios-13's status text, by the two meanings as `[error 0.8.4]
      (backlog 1005)` says.

### System icons: `.scale()` after a measurement on macOS and Windows

- [ ] [measure 0.8.4] (backlog 1041) From M1-T6-07 (deferred by M4's plan ruling, 2026-10-12): the
      SF Symbols and Segoe Fluent loaders take a size since 34d6d1f7
      (`.size(u32)`, `SfSymbolsLoader::size` and `SegoeFluentLoader::size`,
      `native-theme/src/icons.rs:437`, `:522`), but no display
      scale. The SF Symbols raster comes from
      `CGImageForProposedRect_context_hints` with a null rect
      (`native-theme/src/sficons.rs:52`), which the code's own comment says
      AppKit answers with the full Retina resolution; unmeasured. The Segoe
      glyph is drawn at its em height in pixels
      (`load_windows_icon_by_name` and its doc,
      `native-theme/src/winicons.rs:641-663`), whatever the display's scale.
      M1's decision makes `.scale()` conditional on a measurement: on the
      macOS leg, the raster's pixel size at 2×; on Windows, what a 150 % and a
      200 % display give. Measure on T1's CI legs or a real machine, then
      adopt `.scale(f32)` on both loaders (and the connectors' window scale)
      or record that it is not needed.
      *2027-01-01 (0.8.4's close-out):* waits for a Mac run (the raster's pixels at scale 2) and a Windows run (a
      glyph at 150 % and 200 %).

### Segoe Fluent icons as SVG outlines

- [ ] [wish] (backlog 1060) For M6 (M1-T6-07's Segoe item, deferred by M4's plan ruling,
      2026-10-12): Segoe Fluent glyphs reach the connectors as an RGBA raster
      (`GetGlyphOutlineW` with `GGO_GRAY8_BITMAP`,
      `native-theme/src/winicons.rs:425-433`), so they cannot be recoloured or
      scaled without a new rasterisation. Their outlines (`GGO_NATIVE`, or
      DirectWrite's `GetGlyphRunOutline`) as SVG paths would make Segoe an SVG
      set like the bundled ones, coloured by `colorize_monochrome_svg`. M4's em-box
      raster (d1469e46, aed8b5f1) and `.size(u32)` (34d6d1f7) fixed the visible
      defects; the outline path is a new pipeline, to weigh in M6 with gpui's
      icon cache. SF Symbols have no public vector export, so they stay rasters.
      M8 T21 (2026-10-17): [1.0], no longer for M6, by M6's Step 6 ruling
      (`docs/archive/todo_v0.7.0_code-review-findings.md`, "## M6", *Step 6 — fix plan
      (2026-10-15)*: "deferred, tag moved to [1.0]"): M4's em-box raster and
      `.size(u32)` removed the visible defects, M6-13 routes the requested
      size to the Segoe loader, and a `GGO_NATIVE` outline pipeline is
      Windows-only code this host cannot run.

### Presets: values the M8 T15 platform-facts rows disagree with

- [ ] [error 0.8.5] (backlog 1243) From M8 T15 (2026-10-17): the 49 rows T15 added to
      `docs/platform-facts.md` (the state colours of §2.3–§2.28, the toolbar's
      and the list's border, the progress bar's and the sidebar's padding)
      and its re-sourced §2.16 edge cells disagree with these preset values.
      Each item names the preset value, then the row (section, field) that
      gives another; no value was changed (M8-76 ruling: D3, M2's domain).
      - adwaita: `button.active_background` `#c8c8c8` / `#2e2e32`
        (`adwaita.toml` `[light.button] active_background`,
        `[dark.button] active_background`; §2.3: `currentColor` at 30 %, a
        translucent replacement); `input.hover_border_color` and
        `input.focus_border_color` `#3584e4`
        (`[light.input] focus_border_color`, `[dark.input] focus_border_color`;
        `hover_border_color` is stated in neither since cff0bc68, M8 T16 fix
        round 1; §2.4: no border line, and focus is the ring, the accent at
        50 %); `checkbox.hover_background` `#d5d5d5` / `#464649`
        (`[light.checkbox] hover_background`, `[dark.checkbox] hover_background`;
        §2.5: no unchecked fill, a 10 % `currentColor` layer when checked),
        `checkbox.unchecked_background` `#ffffff` / `#303034`
        (`[light.checkbox] unchecked_background`,
        `[dark.checkbox] unchecked_background`; §2.5: transparent),
        `checkbox.unchecked_border_color`
        (`[light.checkbox] unchecked_border_color`,
        `[dark.checkbox] unchecked_border_color`; §2.5: `currentColor` at
        15 %); `scrollbar.thumb_active_color` `#4e4e4e` / `#c0c0c0`
        (`[light.scrollbar] thumb_active_color`,
        `[dark.scrollbar] thumb_active_color`; §2.8: `currentColor` at 60 %);
        `slider.thumb_hover_color` `#ebebeb` / `#3a3a3e`
        (`[light.slider] thumb_hover_color`, `[dark.slider] thumb_hover_color`;
        §2.9: white in both modes); `tab.hover_background`
        (`[light.tab] hover_background`, `[dark.tab] hover_background`; §2.11:
        `currentColor` at 7 %); `splitter.hover_color`
        (`[light.splitter] hover_color`, `[dark.splitter] hover_color`; §2.17:
        no hover state, ← `divider_color`); `switch.hover_checked_background`
        `#2e78cc` (`[light.switch] hover_checked_background`,
        `[dark.switch] hover_checked_background`; §2.21: a 10 %
        accent-foreground layer over the accent),
        `switch.hover_unchecked_background`
        (`[light.switch] hover_unchecked_background`,
        `[dark.switch] hover_unchecked_background`; §2.21: `currentColor` at
        20 %); `combo_box.hover_background`
        (`[light.combo_box] hover_background`,
        `[dark.combo_box] hover_background`; §2.24: `currentColor` at 15 %);
        `segmented_control.hover_background`
        (`[light.segmented_control] hover_background`,
        `[dark.segmented_control] hover_background`; §2.25: `currentColor` at
        7 % over the group's fill); `expander.hover_background`
        (`[light.expander] hover_background`,
        `[dark.expander] hover_background`; §2.27: `currentColor` at 3 %, a
        layer), `expander.arrow_color` `#2e3436` / `#ffffff`
        (`[light.expander] arrow_color`, `[dark.expander] arrow_color`; §2.27:
        `currentColor` at 55 %); `link.hover_text_color` and
        `link.disabled_text_color`, both the rest colour
        (`[light.link] hover_text_color, disabled_text_color`,
        `[dark.link] hover_text_color, disabled_text_color`; §2.28: the
        accent 10 % more saturated and lighter, and the link colour at 50 %). Unstated where the rows give a value: the
        toolbar's border (§2.13: none), the list's (§2.15: none for a plain
        list), the progress bar's padding (§2.10: 0) and the sidebar's
        (§2.12: 6, 6 top / 4 bottom).
        *0.8.0 M4 P6, P7 (2026-11-27):* in 0.8.0's adwaita preset
        (`native-theme/src/presets/adwaita.rs`) four of this item's
        entries are settled: `button.active_background` (`#c8c8c8` /
        `#2e2e32`) is `$button_active_color`, the window text at 30 % (§2.3;
        P6); `combo_box.hover_background` is `$button_hover_color`, the window
        text at 15 % (§2.24; P7); `segmented_control.hover_background` is
        `$hover_color`, the window text at 7 %, a layer over the group's fill
        (§2.25; P7 and its review fixes); `checkbox.hover_background` is the
        unchecked box's rest fill under the pointer, its outline
        `$trough_hover_color` (§2.5; M2.FS4, `eb0402c7c`). Still open:
        `checkbox.unchecked_border_color` is the preset's `frame`, `#d5d5d5`
        / `#4a4a4e`, carried as "0.7.2 adwaita.toml (uncited)", where §2.5
        gives `currentColor` at 15 %. The rest of this item was not
        re-checked against the 0.8.0 preset.
      - kde-breeze (its pressed button's fill and text and its scroll bar's
        pressed thumb left this list in D7, 2026-10-26: the reader now writes
        them from the colour scheme, and it cannot be right while the preset
        states another value; and its slider's hover fill in 0.7.2 (E8); the
        rest of this entry stays for 1.0, M8-76): none left.
        *Core round 48 (2026-12-24):* the kde-breeze items left this list, each fixed by its fact row, the
        values of N3 (180baafd2) derived from the user's scheme since 8b4b4ef52 and pinned by the kde-breeze
        snapshots (`each_scheme_s_theme_is_its_snapshot`): the disabled slider, one groove #d9dcdd / #2a2b2e with
        no value part and the handle #f0f0f0 / #272a2e (kde.md D2 to D4; test `a_disabled_slider_has_no_value_part`);
        the splitter's hover and pressed line, `separatorColor()` (D5); the segmented control's hover, which changes
        no fill (kde-more.md K22); the expander's arrow, #424447 / #dbdbdc (D9); the disabled link, #a0a1a3 /
        #686a6c, and the pressed one, `Qt.darker`, #14405c / #0e4d79 (D10, D11; test
        `a_link_s_hover_pressed_and_disabled_colours_win_over_visited`); the list's line, #c6c8c9 / #4c4e51, with
        corners 5 as the outline's radius and no shadow (D1, D12, D13, D14); the popover's line, #c2c5c9 / #474c51, 1
        (the crate's `popover_border`, kde-more.md K23); the progress bar's padding, 0; the switch's hover and
        disabled tracks (`kde-breeze.toml` `[light.switch] hover_checked_background, hover_unchecked_background, disabled_checked_background, disabled_unchecked_background`
        and the same four in `[dark.switch]`), no hover fill (`switch()` keeps `switch_off` under `HOVER`) and
        disabled #e6e7e8 / #26292c checked, #e9e9e9 / #2e3135 unchecked (kde.md D6, FIXED ALREADY; core round 49,
        review of round 48, SHOULD 1).
        *Issue #4 (0.7.1):* kde-breeze's `slider.thumb_hover_color` waits for Breeze's
        hover outline, the step proposed after 0.7.1 (*KDE: what a Qt application under
        Breeze shows that native-theme does not (issue #4)*, "What Breeze draws that the
        model has no field for"): removing a hover fill first would remove the only
        hover feedback.
        *Issue #4's leftovers (0.7.2, 2026-11-20, 38ba86af):* kde-breeze no longer states
        `slider.thumb_hover_color`, #93cee9, which had no source; the hover feedback is
        the handle's outline, `slider.thumb_hover_border_color`, #3daee9, as §2.9 gives it
        (`kde-breeze.toml` `[light.slider] thumb_hover_border_color`,
        `[dark.slider] thumb_hover_border_color`;
        `docs/issues/0004_kde-leftovers-rationale.md` E8).
      - windows-11: `button.disabled_background`, `input.disabled_background`
        and `combo_box.disabled_background` `#f9f9f900` / `#33333300`
        (`windows-11.toml` `[light.button] disabled_background`,
        `[light.input] disabled_background`,
        `[light.combo_box] disabled_background`;
        `[dark.button] disabled_background`,
        `[dark.input] disabled_background`,
        `[dark.combo_box] disabled_background`; §2.3, §2.4, §2.24: `ControlFillColorDisabled`, #4DF9F9F9 /
        #0BFFFFFF; `docs/todo.md`, *native-theme-gpui connector*, *Research*,
        "windows-11 light gives `button.disabled_background`"); dark
        `input.hover_border_color` `#00000019`
        (`[dark.input] hover_border_color`; §2.4:
        the rest gradient, `ControlStrokeColorDefault` #12FFFFFF above the
        bottom edge); `checkbox.hover_background` `#0000000a` / `#ffffff0f`
        (`[light.checkbox] hover_background`, `[dark.checkbox] hover_background`;
        §2.5: `ControlAltFillColorTertiary`, #0F000000 /
        #0BFFFFFF, the entry in *M6 close* below); `list.disabled_text_color`
        (`[light.list] disabled_text_color`, `[dark.list] disabled_text_color`;
        §2.15: the rest colour, the row faded to 0.3);
        `segmented_control.hover_background`
        (`[light.segmented_control] hover_background`,
        `[dark.segmented_control] hover_background`; §2.25: no
        mapped control, `SelectorBar` stays transparent). Inherited where the
        rows give another: the toolbar's border (§2.13: none at rest), the
        list's (§2.15: none), the dark popover edge (`defaults.border.color`
        `#00000019`; §2.16: `SurfaceStrokeColorFlyout` #33000000), and the
        progress bar's and the sidebar's padding (§2.10: 0; §2.12: 3 across).
      - material-3: `scrollbar.thumb_active_color`
        (`material-3.toml` `[light.scrollbar] thumb_active_color`,
        `[dark.scrollbar] thumb_active_color`; §2.8: M3 has no scrollbar);
        `list.disabled_text_color` `#1d1b2061` / `#e6e0e961`
        (`[light.list] disabled_text_color`, `[dark.list] disabled_text_color`;
        §2.15: on-surface at 0.3, #1d1b204d / #e6e0e94d);
        `splitter.hover_color` `#6750a4` / `#d0bcff`
        (`[light.splitter] hover_color`, `[dark.splitter] hover_color`; §2.17:
        none in v0_192, the latest drag handle's state layer);
        `expander.hover_background` and `expander.arrow_color`
        (`[light.expander] hover_background, arrow_color`,
        `[dark.expander] hover_background, arrow_color`; §2.27: no expander);
        the link's hover, active and disabled text
        (`[light.link] hover_text_color, active_text_color, disabled_text_color`,
        `[dark.link] hover_text_color, active_text_color, disabled_text_color`;
        §2.28: no link).
        Inherited where the rows give another: the list's border
        (`defaults.border`, outline, radius 12; §2.15: none, 0) and the
        progress bar's and the sidebar's padding (§2.10: 0; §2.12: 12 across).
      - macos-monterey states these fields where the rows give ❓ (no AppKit
        source, and the OS probe renders no state but rest): the button's
        pressed fill, the input's hover and focus borders and disabled fill,
        the checkbox's hover fill, the scrollbar's pressed thumb, the slider's
        hover colour, the tab's hover, the splitter's hover, the switch's hover
        track, the combo box's hover and disabled fills, the segmented
        control's hover, and the expander's hover and arrow. macos-tahoe
        states none of them. (The button's disabled fill and the slider's and
        the switch's disabled colours left this list in D12, 2026-10-26: OS
        probe run 40348854007 measured them, `docs/platform-facts.md` §2.3,
        §2.9, §2.21; the checkbox's disabled fill left it unset, as one field
        cannot carry macOS's two disabled boxes, §2.5; and the checkbox's
        unchecked fill and border, measured from the same run's renders,
        §2.5 `background_color`, `border.color`, D13.)
      `native-theme/src/presets/documented_sizes.rs` cites §2.10 and §2.12 at
      their headings for the presets whose padding rows give a value they do
      not state yet; T16 states them and cites the rows.
      M8 T15 fix round 1 (2026-10-17, after the independent verification):
      further rows now disagree with presets, for T16. kde-breeze: the
      toolbar's bottom edge, 1 in the Header set's separator colour (#b9bbbd /
      #535659, §2.13, where the preset states `line_width_px = 0`); the
      popover's padding, 12 (§2.16); the slider thumb, `[Colors:Button]`
      #fcfcfc / #292c30 (§2.9); the switch tracks, checked #92cae8 /
      #3e7797 and unchecked #e6e7e7 / #3e4144 (§2.21); the card, Kirigami's
      `Card` (§2.26). windows-11: the tab label, `TextFillColorSecondary`
      (§2.11 `font.color`). adwaita: no border at rest on the button, the
      entry and the dropdown (§2.3, §2.4, §2.24), `$slider_color` for the
      slider thumb (§2.9), `$button_color` behind the toggle group (§2.25).
      The macOS presets: §2.26's cells are ❓ (the box's look is not
      published) with a 5 padding from `NSBox.contentViewMargins`, so the
      inherited card fill is not a wrong safety net; the progress bar's
      padding is 0, and on macOS 26 the unchecked box is `#00000019` /
      `#ffffff19` with no outline (§2.5, §2.10).
      M8 T15 fix round 2 (2026-10-17): two more for T16. kde-breeze
      `button.hover_background` `#93cee9` (`kde-breeze.toml`
      `[light.button] hover_background`, `[dark.button] hover_background`;
      §2.3: no hover fill, ← `background_color`, #fcfcfc / #292c30, hover
      being the `Highlight` outline). adwaita `expander.border`
      (`adwaita.toml` `[light.expander.border] corner_radius_px`,
      `[dark.expander.border] corner_radius_px`, `corner_radius_px = 6.0`, GtkExpander's
      title; §2.27, AdwExpanderRow in a boxed list: 12 at the list's outer
      corners and 0 elsewhere, a 1px `RGB(0 0 6 / 3%)` card outline the
      preset inherits instead, and the card's shadow).
      M8 T15 fix round 3 (2026-10-17): kde-breeze `toolbar.background_color`
      is unstated (`kde-breeze.toml` `[light.toolbar]`, `[dark.toolbar]`),
      so it inherits the window's #eff0f1 / #202326; §2.13 now
      gives the Header set's #dee0e2 / #292c30, the tools area's fill where
      the scheme has Header colours and the decoration's border size is
      automatic, None or NoSides (breezestyle.cpp:1322, :1341-1347).
      M8 T16 (2026-10-17, ac70ed0d..b1423ef6): stated, each checked against its row
      (preset-validator method): kde-breeze's toolbar edge (1, #b9bbbd /
      #535659, no shadow) and fill (#dee0e2 / #292c30: both Breeze schemes
      have Header colours, and `BorderSizeAuto` reads true where kwinrc sets
      nothing, breezehelper.cpp:1913, so the default configuration draws the
      tools area), popover (edge #c2c5c9 / #474c51, padding 12), slider
      thumb, switch rest tracks, button hover and card (Kirigami's `Card`:
      edge #ced1d4 / #3c4146, 1, radius 5, shadow, padding 8; the fill
      inherited); windows-11's tab label and popover edge; adwaita's rest
      borders (0 on the button, the entry and the dropdown), slider thumb,
      toggle-group fill (#e6e6e7 / #38383c, `$button_color` over the window)
      and expander (radius 12, the card's 1px #00000608 outline, the shadow
      kept, as the corrected §2.27 gives it, so M8-77's fifth widget keeps
      `true`); the macOS card padding 5 and macos-tahoe's unchecked box; and
      the toolbar edges of adwaita and windows-11. The progress bar's
      padding, 0, is stated in kde-breeze, adwaita, windows-11 and the macOS
      presets. Still open here: the sidebar padding (adwaita 6, 6 top / 4
      bottom; windows-11 3 across), which moves the gpui showcase's side
      panel and fails its `the_side_panel_holds_the_theme_settings_and_the_inspector`
      and `the_tab_bars_are_inset_by_the_container_margin`, a showcase
      layout question; material-3's progress and sidebar padding (M2d's
      preset); and the state colours above, among them kde-breeze's switch
      hover tracks, which now differ from its rest tracks where §2.21 gives
      them equal.
      M8 T16 fix round 1 (2026-10-17): the KDE reader
      (`native-theme/src/kde/colors.rs`) derives none of kde-breeze's new
      colour values, so under another colour scheme or accent they keep
      Breeze's. Three of them followed the reader before T16 and are frozen
      now: `slider.thumb_color` (it inherited the surface colour),
      `toolbar.background_color` (the window colour) and
      `switch.checked_background` (the accent): M8 T16b's (the T16 review's
      finding 6). Also in fix round 1: the card's padding is 7, not 8, inside
      its border line (Kirigami's 8 is from the outer edge; §2.26 corrected,
      b7f16c0d, 60841b4f); adwaita's text input and drop-down fill with
      `$button_color`, #e6e6e7 / #38383c (§2.4, §2.24 corrected), its input
      states no hover edge and focuses in `$focus_border_color`, #0461be80 /
      #81d0ff80. Still open: the switch track's and handle's outline, which
      qqc2's `SwitchIndicator.qml` strokes (`handleBorderColor`, the
      checked track's `highlightColor`), has no model field (`[switch]`,
      `docs/property-registry.toml`), so #e6e7e7 shows on the window with no
      edge; and adwaita `button.background_color` #e8e8e8 / #3a3a3e is
      uncited, where the same `$button_color` composites to #e6e6e7 /
      #38383c.
      M8 T16b (2026-10-17): the KDE reader derives the eight colour leaves
      from the colour scheme as Breeze, Kirigami and qqc2-desktop-style
      compute them (`button.hover_background`, `slider.thumb_color`, both
      switch tracks, the toolbar's fill and edge, the popover's and the
      card's edges), in Qt's arithmetic, checked against Qt 6.11.2 test
      vectors (`scripts/generate_qt_color_vectors.py`); the toolbar fill's
      kwinrc condition is the next entry.
      M8 T16c (2026-10-17): the switch's outlines are in the model
      (`switch.*_track_border_color`, `track_border_line_width`,
      `thumb_border_color`, `thumb_border_line_width`, soft options), stated
      in kde-breeze, windows-11 and material-3 from §2.21 and drawn by the
      three connectors; the KDE reader derives the rest outlines, the thumb's
      fill and `button.hover_text_color`. kde-breeze's switch hover tracks are
      its rest tracks now, and its track 12 tall with radius 6 (§2.21). Still
      open: its disabled tracks, `#3daee980` / `#bcc0bf80` / `#4d545b80`
      (`kde-breeze.toml`, `[light.switch]`, `[dark.switch]`), where §2.21
      gives #e6e7e8 / #26292c checked and #e9e9e9 / #2e3135 unchecked.
      M8 T16c fix round 1 (2026-10-17): kde-breeze states those four now,
      `disabled_checked_background` #e6e7e8 / #26292c and
      `disabled_unchecked_background` #e9e9e9 / #2e3135
      (`docs/platform-facts.md:1529-1530`); the switch's disabled tracks close.
      M8 final fix (2026-10-17): adwaita `button.hover_background` `#d5d5d5` /
      `#464649` (`adwaita.toml` `[light.button] hover_background`,
      `[dark.button] hover_background`; §2.3 `hover_background`, whose GNOME
      cell this fix gives its value: `$button_hover_color`, `currentColor` at
      15 %, a translucent replacement of the rest fill, #dcdcde / #434347 over
      the window).
      M9a T17 (2026-10-18): the sidebar padding is stated from §2.12's rows
      (`docs/platform-facts.md:1380-1381`): adwaita 6 across, 6 top and 4
      bottom (`adwaita.toml`
      `[light.sidebar.border] padding_horizontal_px, padding_top_px, padding_bottom_px`,
      the same in `[dark.sidebar.border]`); windows-11 3 across
      (`windows-11.toml` `[light.sidebar.border] padding_horizontal_px`,
      `[dark.sidebar.border] padding_horizontal_px`), its vertical ❓ and
      unstated; material-3 12 across, Compose's
      `NavigationDrawerItemDefaults.ItemPadding` (`material-3.toml`
      `[light.sidebar.border] padding_horizontal_px`,
      `[dark.sidebar.border] padding_horizontal_px`), its vertical
      app-defined and unstated. The three sidebar-padding clauses above are
      fixed, and the gpui showcase's two side-panel tests take the panel's
      padding from the theme. The rest of this item stays open.
      *Class changed 2027-01-01 ([measure 0.8.4] before; 0.8.4's close-out):* the desktops' items are done: the
      values named here, read again in the light snapshots, are the rows' (adwaita's layers of the text colour,
      windows-11's disabled fills and borders, and on macOS what the runs read in the place of the values without
      a source). Left is material-3's item.

### Material: a toolbar button's states

- [ ] [error 0.8.5] (backlog 1583) To be read: which button Material's
      toolbars hold (a top app bar's action items, a docked toolbar's) and its hover,
      pressed and selected fills and outline; the parked facts give no `tool` variant
      and a toolbar context only for the floating toolbar's FAB
      (`docs/facts/material/button.toml:13267` at `78ee0efd`). material-3 states none of
      `toolbar.button_*` until then.

### iOS: a toolbar button's states

- [ ] [measure 0.8.5] (backlog 1592) To be read or measured: a `UIBarButtonItem`'s
      pressed and selected looks in `toolbar.bar`, whose fills the parked facts leave
      pending: pressed `docs/facts/ios/button.toml:17467` at `78ee0efd` (U123),
      checked for a `toggle` item `:17491` (U123), disabled and checked or pressed
      `:15175`, `:15705` (U115); no fill at rest, `:14089`. ios-13 states none of
      `toolbar.button_*` until then.

### Dependencies: zbus 6 and the three unmaintained-crate advisories

- [ ] [wish] (backlog 1751) From M8 Step 8 (2026-10-17, f0f17b95): zbus 6.0.0 merged
      zvariant, zvariant_derive and zbus_names into itself, so the zbus 5
      line's copies, zvariant 5.15.0, zvariant_derive 5.15.0 and zbus_names
      4.3.4, are unmaintained (RUSTSEC-2026-0370, -0371, -0372), and
      `.cargo/audit.toml` passes the three with that reason. native-theme's
      `portal` and `watch` features need zbus 5 for ashpd 0.13.13, the latest
      ashpd, which requires zbus ^5.13 (`native-theme/Cargo.toml`, `ashpd`,
      `zbus`); accesskit_unix, atspi and oo7, in the connectors' winit and
      GPUI stacks, also require zbus ^5 as of 2026-10-17. Move native-theme's
      `zbus` to 6 once ashpd releases on zbus 6, and remove the three
      `.cargo/audit.toml` entries once no dependency in `Cargo.lock` pulls
      zvariant 5, zvariant_derive 5 or zbus_names 4.
      2026-10-17 (M8 Step 8, the full check_release on 3148f231): the
      "Outdated dependencies" check runs no more. `cargo outdated --workspace
      --depth 1` resolves every dependency at its latest release and fails on
      zbus 6.0.0, which has no `blocking-api` feature (native-theme's `watch`
      enables `zbus?/blocking-api`), and with `--exclude zbus` fails next on
      gpui-kit 0.7.3's own graph: gpui-fast-web 0.1.8 pins
      `unicode-properties = "=0.1.3"` while gpui-pre-web 0.3.9 selects 0.1.4.
      check_release.sh reports the failure as a warning, "dependencies not
      checked", and lists nothing. Settle it with the zbus move, or replace the
      check with one that compares each direct dependency's requirement with
      crates.io's newest stable release without resolving the graph.
      2026-11-14 (crates.io read that day): the condition above is met in
      part. ashpd 0.14.0 (2026-11-05) requires zbus ^6.0.0, so native-theme's
      own `portal` and `watch` can move (`native-theme/Cargo.toml:128`, `:136`;
      `watch` then drops `zbus?/blocking-api`, `:43`, which zbus 6 does not
      have: zbus 6 removed the blocking API, "Remove the blocking API" and
      "Stop generating blocking proxies" in zbus 6.3.0's `CHANGELOG.md`, so
      `native-theme/src/watch/gnome.rs`, which is written on
      `zbus::blocking`'s `Connection` and `Proxy`, is ported to the async
      API). Three costs keep it out of 0.7.1 and make it a maintainer's
      decision, that port being the first: ashpd
      0.14.0 and zbus 6.0.0 and 6.3.0 declare Rust 1.89, above the workspace's
      1.88.0 (`Cargo.toml:20`); and accesskit_unix 0.24.1 (zbus ^5.19) and
      atspi 0.30.0 (zbus ^5.5), the newest of each, are still on zbus 5, as is
      the oo7 0.6.0 that GPUI Kit 0.9.1's graph locks, and 0.10.0's still does,
      through gpui-pre-linux 0.3.12 and gpui-fast-linux 0.1.16 (`Cargo.lock`, 2026-11-20;
      oo7 0.7.1 is on zbus ^6.0), so every application that uses a connector would build zbus 5
      and zbus 6 side by side, and the three `.cargo/audit.toml` entries would
      stay. The check itself runs again: `--exclude zbus` no longer fails on
      the GPUI graph, so `scripts/check_release.sh` passes it and prints that
      zbus is not compared; what the check then listed is the next entry.
      *GPUI Fast 0.1.16 (2026-11-18):* the exact pin is gone: gpui-fast-web 0.1.16
      requires `unicode-properties = "0.1.3"`, a caret requirement
      (`Cargo.toml:53-54`, the same in 0.1.15; 0.1.10 still has `"=0.1.3"`), and
      `Cargo.lock` holds unicode-properties 0.1.5. gpui-fast-web 0.1.8 is not on
      disk, so its pin was not read again.
- [x] RUSTSEC-2026-0724 (2026-12-26) and RUSTSEC-2026-0740, -0741 (2026-12-29), zbus and zvariant,
      medium: `Cargo.lock` holds zbus 5.19.2, zvariant 5.15.2 and zbus 6.10.0 since 2026-12-30, each
      patched; zbus 6 is in GPUI Kit's Linux platform alone, whose crates need a newer Rust than its
      1.89. No `.cargo/audit.toml` entry.

### Dependencies: the newer releases the outdated check did not show (2026-11-14)

- [ ] [wish] (backlog 1802) The "Outdated dependencies" check of `scripts/check_release.sh`
      listed nothing from 2026-10-17 to 2026-11-14 (the entry above). Run with
      `--exclude zbus` on 2026-11-14 it lists 20 direct dependencies. Ten need
      only `Cargo.lock` to move, their requirements already take the newest
      release, which the nightly dependency canary
      (`.github/workflows/dependency-canary.yml`) builds and tests against, as
      every application's own resolution does: arc-swap 1.9.5, inventory
      0.3.25, jiff 0.2.43, notify 8.2.2, objc2 0.6.5, serde_json 1.0.154, syn
      3.0.10, toml 1.2.1, unicase 2.10.0, xcap 0.9.10. The others need their
      requirement changed, each a change of its own:
      - egui, eframe, egui_extras and egui_kittest 0.37.0 (egui 0.37.0 is of
        2026-10-15; the egui connector and its widgets crate are on 0.36.2,
        and the requirement `egui = "0.36.2"` does not take 0.37). skrifa
        (0.44.0, newest 0.50.0) stays at epaint's own requirement, 0.44.0, as
        the connector's manifest asks one skrifa for both
        (`connectors/native-theme-egui/Cargo.toml`, the comment above it).
        muda (0.20.0, newest 0.21.2) is not eframe's dependency, in 0.36.2 or
        0.37.0: it is the egui showcase's own on macOS, whose version the iced
        connector shares, and egui 0.37 does not move it
        (`docs/archive/todo_v0.7.2_egui-0.37-rationale.md`, §1.7 and E2).
        An egui 0.37 application cannot use native-theme-egui until this is
        done; it is a connector upgrade of the GPUI Kit kind, with its own
        rationale.
        *Done in 0.7.2 (2026-11-18):* native-theme-egui and
        native-theme-egui-widgets require egui 0.37.0, their showcase and tests
        eframe, egui_extras and egui_kittest 0.37.0; skrifa stays at 0.44.0 and
        muda at 0.20.0.
      - ashpd 0.14.0 with zbus 6: the entry above.
      - resvg 0.50.0 (2026-11-11; `native-theme/Cargo.toml:74` has 0.48.1) and
        fontdb 0.24.0 (2026-07-29; `:70` has 0.23). Before either moves, read
        which resvg and fontdb the connectors' toolkits resolve, so the move
        does not add a second copy to an application's build (`Cargo.lock`
        already holds resvg 0.45.1, 0.46.0 and 0.48.1).
      - windows-version 0.100.0 (2026-09-03; `native-theme/Cargo.toml:151` has
        0.1.7). It declares Rust 1.95, above the workspace's 1.88.0, so it
        waits for an MSRV decision.

      *At 0.7.2's release (2026-11-21):* `Cargo.lock` took the ten above
      (jiff at 0.2.46) and xcap 0.9.10; resvg moved to 0.50.0 (it is
      native-theme's own copy: the toolkits hold 0.45.1 and 0.46.0) and muda
      to 0.21.2. Five stay listed: fontdb 0.24.0 (fontdb 0.23.0 is the one copy
      iced's cosmic-text 0.15 and gpui-pre-wgpu's cosmic-text 0.19 share with
      native-theme, so 0.24 would add a second to every iced and gpui
      application), jiff 1.0 (egui_extras 0.37.0 takes jiff 0.2, the copy the
      egui connector's tests share), skrifa (epaint's 0.44.0), ashpd 0.14 (zbus
      6, the entry above) and windows-version 0.100 (the MSRV). xcap 0.9.10
      brings ashpd 0.14 and zbus 6 into `Cargo.lock` for Linux alone, where
      `tools/showcase-support` does not take xcap, so neither is built.

      *At 0.8.0's release (2026-11-29):* `Cargo.lock` took toml 1.2.3 and
      xcap 0.9.11, and both showcases' muda moved to 0.22.0 (2026-11-25; its
      `MenuEvent::set_event_handler` takes the handler in an `Arc`; a
      macOS-only dev-dependency, so its Rust 1.92 is outside the MSRV job).
      Three more stay listed, new since 0.7.2: notify 9.0.0 (2026-11-21; it
      requires Rust 1.91, above the MSRV 1.88, so it waits for the MSRV
      decision with windows-version), GPUI Kit 0.11.0 (gpui-base,
      gpui-component, gpui-kit; the entry below) and gpui-pre 0.3.14 (GPUI Kit
      0.10.0 requires `=0.3.12`). The other five stay for the reasons above.

      *0.8.1 (2026-12-01, 83681e20f):* GPUI Kit 0.12.0 (gpui-base, gpui-component,
      gpui-kit) and gpui-pre 0.3.15 are taken. notify 9.0.0 is in `Cargo.lock` through
      gpui-component 0.12.0, while native-theme stays on `notify = "8.2"` (8.2.2 in the
      lock; 9.0.0 declares Rust 1.91, above native-theme's 1.88), so a gpui application
      with `watch` builds both; the `notify-types` 2.3.1 they share (Rust 1.91) is the
      one exception of `scripts/check_msrv_floor.sh`. A workspace minimum of Rust 1.91
      would let native-theme take notify 9.0, empty that exception list and remove the
      second notify. fontdb 0.24.0 and resvg 0.49.0 are in the GPUI graph (gpui-pre
      0.3.15's and gpui-fast 0.1.20's usvg 0.49.0 takes fontdb 0.24.0), beside fontdb
      0.23.0 (cosmic-text 0.19.0, through gpui-pre-wgpu and gpui-fast-wgpu, and
      native-theme) and native-theme's resvg 0.50.0. Seven stay listed (the full
      `check_release.sh`, 2026-12-01): ashpd 0.14.3, fontdb 0.24.0, jiff 1.0.3,
      notify 9.0.0 and skrifa 0.50.0 for the reasons above, and windows-version
      0.101.0 and windows 0.101.0 (native-theme's own `windows = "0.62.2"`, which no
      line above named): both 0.101.0 releases declare Rust 1.85 (`cargo info`,
      2026-12-02), so the MSRV no longer holds windows-version back as it held
      0.100.0 (Rust 1.95); each is an API move of its own, not yet read. The 0.8.0
      line's GPUI Kit 0.11.0 entry is closed (`docs/archive/todo_closed.md`).
      The full check of 2026-12-02 (at 9f4e17727) lists twelve: jiff's newest is
      1.1.0 (2026-12-02), and egui 0.38.0 (2026-12-01, Rust 1.95) adds egui,
      eframe, egui_extras, egui_kittest and epaint_default_fonts, which the egui
      connector, its widgets crate and its showcase require at 0.37.0. A move to
      egui 0.38 is a connector upgrade with its own rationale, as 0.37's was (the
      first sub-entry above), and is not part of 0.8.1.

      *0.8.2 (2026-12-03, d548f188c):* egui, eframe, egui_extras, egui_kittest and
      epaint_default_fonts 0.38.0 are taken, and jiff 1.0 with them (1.0.3 in
      `Cargo.lock`; egui_extras 0.38.0 takes jiff 1.0, the copy the egui connector's
      tests share). skrifa moved to 0.49.0, epaint 0.38.0's own requirement, and stays
      listed, 0.50.0 its newest. windows, windows-version, notify, ashpd and fontdb
      are as they were.

      *GPUI Kit 0.13.0 (2026-12-09):* `taffy` 0.16.1 (was 0.15.1) and `tree-sitter`
      0.27.2 (was 0.26.13) came with GPUI Kit 0.13.0: gpui-pre 0.3.16 and gpui-fast
      0.1.22 take taffy, gpui-component 0.13.0 takes tree-sitter. jiff 0.2 (0.2.46 in
      `Cargo.lock`) beside 1.0 is gpui-pre 0.3.16's; gpui-base, gpui-component and
      gpui-fast take jiff 1.0.

      *0.8.2 K (2026-12-09, the full check at e9abab44a):* seven listed: ashpd 0.14.3,
      fontdb 0.24.0, notify 9.0.0, skrifa 0.50.0, windows 0.101.0 and windows-version
      0.101.0 as above, and resvg 0.51.0, new: a release outside native-theme's `0.50`
      requirement that also declares Rust 1.89, above the workspace's 1.88
      (`cargo update --dry-run --verbose`), so it waits for a raised floor, as notify 9
      does. jiff is no longer listed: the release's refresh took 1.1.1.

      *0.8.2's release (2026-12-13, the full check at 0eab8d21f):* eight listed, the
      seven above and xcap 0.10.1 (0.9.11 in `Cargo.lock`), new and not looked into.

      *0.8.3 (2026-12-30, at 254d4f3aa):* the vendored `gpui_platform_web`'s relative
      `[patch]` path had failed the check, so it listed nothing; `check_release.sh` now
      runs it in a copy of HEAD with that path absolute. Eighteen listed: the eight above
      (notify's newest is 9.0.1, xcap's 0.11.0); GPUI Kit 1.2.0 (gpui-kit, gpui-base,
      gpui-component, gpui-kit-assets) and GPUI Fast 0.1.25 (gpui-fast, gpui-fast-macros,
      gpui-fast-scheduler), which 0.8.4 takes, 0.8.3 pinning 1.1.0 and 0.1.24 exactly;
      harfrust 0.16.2 (0.15.0 is epaint 0.38.0's own requirement; the gpui connector's is
      0.5.2); and muda 0.22.3 (0.22.2 in `Cargo.lock`, which its requirement takes).

### detect: `refined_linux_desktop_sync` stats `kdeglobals` on every call before a system read

- [ ] [wish] (backlog 1934) From M4's final review (P7-1, 2026-10-13): on an unrecognised
      desktop with nothing cached yet, `refined_linux_desktop_sync`
      (`native-theme/src/detect.rs:1150-1155`) checks that `kdeglobals` exists
      (a `stat`) on every call and caches nothing, and the `icon_name` that
      native-theme-build generates calls it per lookup (64a58f9f), an icon per
      widget per frame in egui. Low impact: a themed application has usually
      made a system read. Cache the portal-less answer in its own slot
      (cleared with the desktop), or document it.

### KDE: Union, the Application Style that is data (issue #4)

- [ ] [wish] (backlog 1980) **Read the user's Union style.** KDE's Union styles are folders
      of CSS, so native-theme could follow a KDE Application Style other than
      Breeze (today the KDE reader states Breeze's sizes under every style,
      `src/kde/metrics.rs`). Rationale, and the reply posted on the issue:
      `docs/issues/0004_kde-union-rationale.md`. Start when both hold, checked
      at each Plasma feature release (6.9, 6.10, …): KDE enables Union by
      default (Plasma 6.8 ships it as an opt-in beta, "not quite ready to be
      used by default"), and at least one non-Breeze Union style is published
      (on 2026-10-22 the Union repository's `breeze`, `breeze-rtl` and
      `breeze-mobile` were the only ones, and store.kde.org had none). Then
      write the spec; the rationale's §5 sketches the reader.

### Values the v0.7.1 gap map found against their sources

v0.7.1's platform research (2026-10-27, `docs/archive/todo_v0.8.0_model-completeness-gap-map.md`)
read sources that disagree with values the model already carries. Each is to be checked
at the source and fixed in `docs/platform-facts.md`, the preset and the reader, or
recorded as checked and right. The KDE citations are at Breeze `master` 75561b7f and
KColorScheme 8bb948c4, to be re-pinned to the release tags `platform-facts.md` uses.

- [ ] [error 0.8.5] (backlog 2318) **Material.** Compose Material 3 states a text selection colour, `primary`
      at `TextSelectionBackgroundOpacity` (`compose/material3/material3/src/commonMain/kotlin/androidx/compose/material3/MaterialTheme.kt:276-287`
      at androidx 1e677685), where `platform-facts.md` §2.1.3 and §2.4 say "(none)".

The gap map's cross-check (pass 2, 2026-10-28) found more; `platform-facts.md` lines are at
caeddd6b, each platform file's *Cross-check* section has the detail.

- [ ] [error 0.8.5] (backlog 2363) **Material has a scrollbar.** Compose Material 3 draws one
      (`Scrollbar.kt`, `NonInteractiveScrollbarDefaults` at `:119-148`, androidx
      1e677685), against `platform-facts.md:1304-1311` and the gap map's "M3 has no
      scrollbar component" (MAT-SC3†). Its `Text` also styles the links of rich text,
      `colorScheme.primary` and an underline (`Text.kt:673-695`), where
      `platform-facts.md` §2.28 states no Material link value.
- [ ] [measure 0.8.5] (backlog 2369) **ios-13 states values for things iOS does not draw**: the tooltip's
      (`UIToolTipInteraction`: "Tooltips appear when your app runs in macOS or visionOS";
      gap map TT-1 to TT-3†, withdrawn), hover colours,
      `tab.active_background` (13–18 mark the selected tab by colour and symbol only; to
      confirm on a render), `dialog.icon_size_px` (alerts draw no icon) and
      `scrollbar.groove_width_px` (the indicator has no groove); the 18 lines are in the
      iOS gap map's *Cross-check*, table C. Its 61 other unsourced values each point to a
      row there, values to measure.

### Checkbox: the check box's own corner radius

egui 0.37 caps a check box's corner radius at `round(0.3 × icon_width)`
(`egui-0.37.0/src/theme/default_style.rs:194-197`), which no `Style` value lifts, so
from 0.7.2 the egui connector draws the check box with a smaller radius than the
theme's on 13 presets: the ten community presets 8 → 5, ios-13 10 → 7,
macos-monterey 5 → 4, macos-tahoe 6 → 5 (`docs/archive/todo_v0.7.2_egui-0.37-rationale.md`,
§1.5 C and E7). None of the 13 has a source for its uncapped value: each inherits
`defaults.border.corner_radius`. What would decide whether the connector draws the
theme's radius past egui's cap, with a check box of its own in the widgets crate:

- [ ] [error 0.8.5] (backlog 2424) The check-box radius rule in `docs/inheritance-rules.toml`: a check
      box without a radius of its own inherits `defaults.border.corner_radius`
      (`"corner_radius.inherits_from"`), while the desktops' sources give the box a
      radius of its own: GNOME's `$check_radius` 6 against the button's 9 (libadwaita
      1.10.0 `src/stylesheet/widgets/_checks.scss:1`; adwaita states it since
      0.7.2), KDE's `CheckBox_Radius = Frame_FrameRadius - 1`, 4, against
      kde-breeze's inherited 5 (Breeze v6.7.5 `kstyle/breezemetrics.h:87-90`; *KDE:
      what a Qt application under Breeze shows that native-theme does not (issue
      #4)*, "The check box's 4"), and Windows' `CheckBox` style the control
      radius itself, 4 (microsoft-ui-xaml `8463f451`,
      `CheckBox_themeresources.xaml:294`). Decide what a preset without a check-box
      radius of its own gives its check box: the ten community presets and ios-13
      inherit 8 on a box of 18 and 10 on one of 22, which the gpui and iced
      showcases draw nearly round. If this and the item above leave a preset whose
      established radius is above egui's cap, a check box in
      `native-theme-egui-widgets` that draws the theme's radius is built then (E7
      (c)); see also the `[upstream]` draft under *native-theme-egui connector*,
      "egui's check-box radius cap".
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* every desktop preset states
      `checkbox.indicator.corners` with its row, and a palette changes colours alone, so the question is left for
      ios-13.

### platform-facts: a search match's emphasis

- [ ] [toolkit] (backlog 2461) gpui-component 0.10.0 draws the matched part of a searchable row's
      title (`highlight_matches` on `Select`, `Combobox` and `Command`) in one
      colour, `list_highlight_foreground`, on a row at rest, hovered and selected
      (`src/label.rs:264-275`). The gpui connector gives it the resting text colour,
      so with a native theme a match is not marked at rest
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T2). Which emphasis each
      desktop gives a search match, a weight, an underline, a colour or a
      background, is a platform fact nobody has gathered: macOS has
      `NSColor.findHighlightColor`, a background (`docs/platform-facts.md`, the
      system colours table), and the other desktops have no row. Gather it, with its
      sources, then add a model field for it, which the connector maps once
      upstream's highlight can take it (the `[upstream]` draft under
      *native-theme-gpui connector*, "A search match that keeps the row's text
      colour").
      *0.8.3 (2026-12-24):* KDE's part is built: `colors.find_highlight` (kde-breeze, K71), which gpui's
      `widgets::match_highlighted` and `DropDown::highlight_matches` read (gpui README, Limits, Match
      highlight); left: the other desktops' emphasis.
      *gpui round 26 (2026-12-24):* gpui's part is built: `widgets::DropDown` marks a match on
      `colors.find_highlight` (K71; test `search_filters_and_highlights`, `widgets/tests/drop_down.rs`,
      52fa28240). Left: the other desktops' emphasis in the facts, and gpui-component's own `Select`, `Combobox`
      and `Command`.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the connector's drop-down has no search,
      and iced's `widgets::match_highlighted` and egui-widgets' `highlight_matches` draw the match on
      `colors.find_highlight`. Left is the kit's own searchable `Select` and `Combobox`, which hand out no colour
      for the matched part.

---

### Model: a popup's device position (2026-12-24)

- [ ] [wish] (KDE K558) The other desktops' popup placement at a fractional scale
      (`layout.popup_placement`, `PopupPlacement`). KDE's is built: Qt lays a popup at its global logical position
      times the scale, rounded halves up (K558 on X11, K559 on Wayland under KWin), `GlobalRounded` in
      `presets/kde.rs` (core round 41); that position is the window's logical position as the platform holds it
      plus the popup's whole-pixel offset: on X11 Qt's, the window's device position over the scale rounded to
      whole pixels (a connector that takes the exact quotient gets the rule K558 refutes in 12 of 12: at 0.75
      with the window at device x 76, a combo box's list at 84 where Qt's lands at 83); on Wayland KWin's,
      fractional and not told to the client, so a popup a connector draws inside its window may lie one device
      pixel off, a limit the connector records (core round 42). Left: how GTK 4 (X11 and Wayland), WinUI and AppKit turn a popup's
      position into device pixels beside a window at a fractional device position, as probe Q13 placed them;
      their presets' `layout.popup_placement` follows, `None` until then. Crate: native-theme; size S; checked:
      kde-more.md K558, K559, the test `a_patch_states_the_popup_placement`; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* at
      most one device pixel. GTK snaps nothing (GN-70), which is what the connectors do where the field is `None`.
- [ ] [measure 0.8.5] (KDE K558) iOS's and Material's popup placement at a fractional scale, as the 0.8.4 entry
      above for the desktops: UIKit's and Compose's popups beside a window or view at a fractional device
      position; `ios-13`'s and `material`'s `layout.popup_placement` follows, `None` until then. Crate:
      native-theme; size S; checked: kde-more.md K558, K559; release in the sorting: 0.8.5.

### Model: a dialog's place in its window's overlay (2026-12-24)

- [ ] [wish] (KDE K412) The other desktops' placement of a dialog drawn in its window (not a window of
      its own) on whole pixels (`layout.overlay_dialog_placement`, `OverlayDialogPlacement`). KDE's is built:
      Kirigami's `Dialog` stands in its window's overlay, the overlay the window's logical size as the window holds
      it (`r(r(s × L) / s)`, K408's rule), the dialog at `r((overlay − dialog) / 2)` on whole logical pixels, the
      half up, its panel's fill from the device pixel `ceil(s × (x + 1))` (K412, 48 of 48 each at scales 2 to 0.5;
      K269 (3)), `RoundedHalfUp` in `presets/kde.rs` (core round 44). Left: how libadwaita's `AdwDialog`, WinUI's
      `ContentDialog` and AppKit's sheet put an in-window dialog on whole pixels at an odd spare room and at a
      fractional scale, by a capture per platform; their presets' `layout.overlay_dialog_placement` follows,
      `None` until then. Crate: native-theme; size S; checked: kde-more.md K412, K269, the test
      `a_patch_states_the_overlay_dialog_placement`; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* at
      most one pixel. Every platform read centres the dialog (GN-14, GN-83.13, W-16, MAC-18.1, MAC-18.6), as the
      connectors do.
- [ ] [measure 0.8.5] (KDE K412) iOS's and Material's placement of a dialog drawn in its window on whole pixels, as
      the 0.8.4 entry above for the desktops: UIKit's alert and Compose's `AlertDialog` at an odd spare room and a
      fractional scale; `ios-13`'s and `material`'s `layout.overlay_dialog_placement` follows, `None` until then.
      Crate: native-theme; size S; checked: kde-more.md K412, K269; release in the sorting: 0.8.5.

### Model: a table header's lines on device pixels (2026-12-24)

- [ ] [measure 0.8.5] (KDE K721) iOS's and Material's table header lines on device pixels, as the 0.8.4 entry
      above for the desktops, where their tables have a header with lines; `ios-13`'s and `material`'s
      `list.header_line_placement` follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md
      K721; release in the sorting: 0.8.5.

### Model: Qt's other pixel rules, gated by the data's shape (2026-12-24)

Found in core round 55 by reading the lanes' connector code (`v0.8.3-gpui`, `v0.8.3-egui`, `v0.8.3-iced`; the
connectors not changed) for a Qt or KDE pixel rule a connector applies by the shape of the theme's data and not by a
datum that names it, as the header lines were (above). The rules gated by a datum already (`popup_placement`,
`context_menu_dismissal`, `overlay_dialog_placement` through iced's `look.kirigami`) are not listed;
`title_placement`'s datum exists and egui does not gate on it yet, which its own `(KDE K269)` entry holds.

- [ ] [wish] (KDE K252) The other desktops' raster rule, how their painter lays a part's fill and its lines
      on device pixels at every scale (`layout.raster_rule`, `RasterRule`). KDE's is built: Qt's raster paint engine,
      the brush filled to the pen's centre line (K215, K448), an aliased rectangle's fill on the device columns
      `floor(l + 0.5)` to `floor(r − 0.5)`, its pens on `floor(l)` and `floor(r)` (K386, K508), marks stroked with
      square ends and a mitre cut at twice the width (K36, K42), below 1 the thin pen, an aliased pen of 1 one device
      pixel on `floor(s × c)` at alpha `s` (K389, K393 to K398, K404) and an antialiased one a box one device pixel
      wide at alpha `s` (K388), every part inside the widget's device span (K409, K413), at 1 and above an aliased pen
      of 1 on the logical row `Y` from column `x0` to `x1` on the device pixels whose centre lies in the half-open box
      `(s (x0 − 1/2), s (x1 + 1/2)] × (s (Y − 1/2), s (Y + 1/2)]`, at 1 the row `Y` and the columns `x0` to `x1` alone
      (K252, K164), `QtRaster` in `presets/kde.rs` (core round 56; review 56's M1 and S1 and W1 in core round 57).
      Left: how GTK's renderer (GSK), Direct2D under WinUI and Core Graphics lay a hairline and a framed part's fill
      at fractional scales and below 1, by a capture per platform; their presets' `layout.raster_rule` follows, `None`
      until then. Crate: native-theme; size M; checked: kde-more.md K215, K252, K164, K386, K388, K389, the tests
      `a_patch_states_the_raster_rule` and `the_raster_rule_s_aliased_pen_paints_k252_s_and_k164_s_pixels`; release in
      the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* GTK
      covers areas and snaps nothing (GN-70), as the connectors draw where the field is `None`; no new variant is
      needed.
- [ ] [measure 0.8.5] (KDE K252) iOS's and Material's raster rule, as the 0.8.4 entry above for the desktops: Core
      Animation's and Compose's (Skia's) hairlines and fills at the phones' scales; `ios-13`'s and `material`'s
      `layout.raster_rule` follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md K252;
      release in the sorting: 0.8.5.
- [ ] [wish] (KDE K251) The other desktops' measure of a text's width for a control's size
      (`typography.text_metrics`, `TextMetrics`). KDE's is built: Qt's `QFontMetrics` over FreeType and HarfBuzz,
      the bounding width a combo box is sized by (K251), the natural width a tab and a text tool button are sized
      by (K257) and the space's advance a tool button adds twice (K258), at scales 1, 1.25 and 2,
      `QtFontMetrics` in `presets/kde.rs` (core round 56). Left: how GTK (Pango), WinUI (DirectWrite) and AppKit
      (Core Text) measure a combo box's widest row, a tab's label and a tool button's label, by a capture per
      platform; their presets' `typography.text_metrics` follows, `None` until then. Crate: native-theme; size M;
      checked: kde-more.md K251, K257, K258, the test `a_patch_states_the_text_metrics`; release in the sorting:
      0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* less
      than a pixel, and each toolkit draws its text with its own shaper.
- [ ] [measure 0.8.5] (KDE K251) iOS's and Material's measure of a text's width for a control's size, as the 0.8.4
      entry above for the desktops; `ios-13`'s and `material`'s `typography.text_metrics` follows, `None` until
      then. Crate: native-theme; size S; checked: kde-more.md K251; release in the sorting: 0.8.5.
- [ ] [wish] (KDE K334) The other desktops' date table on device pixels (`calendar.table_placement`,
      `DateTablePlacement`; core round 56's `calendar.names_end`, renamed and widened in core round 57, W2). KDE's is
      built: `KDatePicker`'s `KDateTable`, seven rows of `H / 7` (K484 to K487), at 1 and above the names' device
      column j painted where `j + 0.5 <= s × E` (K269 (1), K334 (1), K356, K357), below 1 each names' cell an aliased
      `drawRect` under the scale's transform, the last column `floor(fma(s, c − 1, s × (x0 + S)))` (K383 to K387), the
      line under the names on `floor(s × (top + H / 7 − 1))` (K424, K425), `KDateTable` in `presets/kde.rs`. Left: how
      GTK's `GtkCalendar`, WinUI's `CalendarView` and AppKit's `NSDatePicker` lay their rows and end a row's ground at
      a fractional scale, where their calendars have such a row, by a capture per platform; their presets'
      `calendar.table_placement` follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md K269,
      K334, K383, K484 to K487, the test `a_patch_states_the_calendar_table_placement`; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* at
      most one device pixel in the date table.
- [ ] [measure 0.8.5] (KDE K334) iOS's and Material's date table on device pixels, as the 0.8.4 entry above for the
      desktops, where their date pickers have such rows; `ios-13`'s and `material`'s `calendar.table_placement`
      follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md K334; release in the sorting:
      0.8.5.

### Model: a dialog's title beside its close button (2026-12-24)

- [ ] [wish] (KDE K269) The other desktops' centring of a dialog's title beside its close button on whole
      pixels (`dialog.title_placement`, `DialogTitlePlacement`). KDE's is built: Kirigami's title `h` high beside
      the close button's box `b` high stands `r((b − h) / 2)` below the box's top, `ceil((b − ceil(h)) / 2)` alike,
      a whole logical pixel, the odd spare pixel above (K269 (4), K334 (4) at seven title sizes, K753, K754 at
      1.25 and 1.5 and fractional heights, K405 below 1), `RoundedHalfUp` in
      `presets/kde.rs` (core round 54). Left: how libadwaita's `AdwDialog` header, WinUI's `ContentDialog` and
      AppKit's sheet or panel centre a title beside a close button at an odd spare height and a fractional scale,
      or whether they have one, by a capture per platform; their presets' `dialog.title_placement` follows, `None`
      until then. Crate: native-theme; size S; checked: kde-more.md K269, K334, the test
      `a_patch_states_the_dialog_title_placement`; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* at
      most one device pixel in the title's place.
- [ ] [measure 0.8.5] (KDE K269) iOS's and Material's centring of a dialog's title beside a close button on whole
      pixels, as the 0.8.4 entry above for the desktops: UIKit's and Compose's dialogs, where they have such a
      button; `ios-13`'s and `material`'s `dialog.title_placement` follows, `None` until then. Crate:
      native-theme; size S; checked: kde-more.md K269, K334; release in the sorting: 0.8.5.

### Model: the interaction and placement datums of the sweep (2026-12-24)

Built in core round 57 (`prep/datums-decision.md` §4, N1 to N14, §5, W1 to W5, §7, Q1); probe Q34 (kde-more.md K756 to K765)
stated N4's, N7's, N11's, N12's and N13's open values. Each connector entry gates a rule it applies today by the
data's shape, or under every preset, on the datum.

- [ ] [measure 0.8.5] (KDE K267) iOS's and Material's current item, keys and pointer pairing of a list and a table, as
      the 0.8.4 entry above for the desktops: UIKit's `UITableView` and Compose's lazy lists, where they have a
      current item; `ios-13`'s and `material`'s `list.interaction` follows, `None` until then. Crate: native-theme;
      size S; checked: kde-more.md K267; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K278) iOS's and Material's sidebar's keys, as the 0.8.4 entry above for the desktops:
      UIKit's and Compose's navigation lists; `ios-13`'s and `material`'s `sidebar.interaction` follows, `None` until
      then. Crate: native-theme; size S; checked: kde-more.md K278; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K555) iOS's and Material's menu's keys and pointer, as the 0.8.4 entry above for the
      desktops: UIKit's `UIMenu` and Compose's `DropdownMenu`; `ios-13`'s and `material`'s `menu.interaction` follows,
      `None` until then. Crate: native-theme; size S; checked: kde-more.md K555; release in the sorting: 0.8.5.
      release in the sorting: 0.8.3.
- [ ] [measure 0.8.5] (KDE K185) iOS's and Material's combo box's keys and open list, as the 0.8.4 entry above for the
      desktops: UIKit's pop-up button menus and Compose's `ExposedDropdownMenu`; `ios-13`'s and `material`'s
      `combo_box.interaction` follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md K185;
      release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K264) iOS's and Material's text field's and number field's keys, as the 0.8.4 entry above
      for the desktops: UIKit's `UITextField` and Compose's `TextField`; `ios-13`'s and `material`'s
      `input.interaction` and `text_area.interaction` follow, `None` until then. Crate: native-theme; size S;
      checked: kde-more.md K264; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K503) iOS's and Material's, as the 0.8.4 entry above; `ios-13`'s and `material`'s
      `timings.row_reveal_extra_ms` follows. Crate: native-theme; size S; checked: kde-more.md K503; release in the
      sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K759) iOS's and Material's long press, as the 0.8.4 entry above, where a long press does
      something else on a phone; `ios-13`'s and `material`'s `timings.long_press_clicks` follows. Crate: native-theme;
      size S; checked: kde-more.md K759; release in the sorting: 0.8.5.
- [ ] [wish] (KDE K266) The other desktops' centring of a tool bar's lower item (`toolbar.item_centring`).
      KDE's is built: `WholePixelCentring::OddPixelBelow`, a lower item in a higher row at the top plus `floor((H − h)
      / 2)` (K266) (core round 57). Left: how GTK's header bar, WinUI's `CommandBar` and AppKit's `NSToolbar` place a
      lower item at an odd spare height, by a capture or a recording per platform; their presets'
      `toolbar.item_centring` follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md K266, the
      tests `a_patch_states_the_toolbar_item_centring` and `a_theme_file_states_the_toolbar_item_centring`; release in
      the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* an odd
      pixel above or below a tool button.
- [ ] [measure 0.8.5] (KDE K266) iOS's and Material's centring of a tool bar's lower item, as the 0.8.4 entry above
      for the desktops: UIKit's and Compose's tool bars; `ios-13`'s and `material`'s `toolbar.item_centring` follows,
      `None` until then. Crate: native-theme; size S; checked: kde-more.md K266; release in the sorting: 0.8.5.
- [ ] [wish] (KDE K181) The other desktops' centring of a menu item's label (`menu.label_centring`). KDE's is
      built: `WholePixelCentring::OddPixelBelow`, a menu item's label at `4 + floor((max(L, 20) + 1 − L) / 2)` (K181,
      twelve fonts) (core round 57). Left: how GTK's, WinUI's and AppKit's menus place a label at an odd spare height,
      by a capture or a recording per platform; their presets' `menu.label_centring` follows, `None` until then.
      Crate: native-theme; size S; checked: kde-more.md K181, the tests `a_patch_states_the_menu_label_centring` and
      `a_theme_file_states_the_menu_label_centring`; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* an odd
      pixel above or below a menu's label; the rows' heights are read (MENUS-2.4, W-1).
- [ ] [measure 0.8.5] (KDE K181) iOS's and Material's centring of a menu item's label, as the 0.8.4 entry above for
      the desktops: UIKit's and Compose's menus; `ios-13`'s and `material`'s `menu.label_centring` follows, `None`
      until then. Crate: native-theme; size S; checked: kde-more.md K181; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K123) iOS's and Material's badge's icon-to-text gap, as the 0.8.4 entry above, where they
      have the widget; `ios-13`'s and `material`'s `badge.icon_text_gap` follows. Crate: native-theme; size S;
      checked: kde-more.md K123; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K756) iOS's and Material's closable tag's gap before its remove button, as the 0.8.4 entry
      above, where they have the widget; `ios-13`'s and `material`'s `tag.remove_gap` follows. Crate: native-theme;
      size S; checked: kde-more.md K756; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K757) iOS's and Material's tallest text beside which a message's icon is centred, as the
      0.8.4 entry above, where they have the widget; `ios-13`'s and `material`'s `message.icon_centred_up_to` follows.
      Crate: native-theme; size S; checked: kde-more.md K757; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (KDE K237) iOS's and Material's progress bar's label, as the 0.8.4 entry above for the desktops:
      UIKit's `UIProgressView` and Compose's `LinearProgressIndicator`, where they show a value; `ios-13`'s and
      `material`'s `progress_bar.label_layout` follows, `None` until then. Crate: native-theme; size S; checked:
      kde-more.md K237; release in the sorting: 0.8.5.
- [ ] [wish] (KDE K178) The other desktops' check mark's reveal (`checkbox.check_reveal`). KDE's is built:
      `MarkReveal::DrawnAlong`, the check mark drawn along its lines as it fades in (K178, K52) (core round 57). Left:
      how GTK's, WinUI's and AppKit's check boxes bring the mark in, by a capture or a recording per platform; their
      presets' `checkbox.check_reveal` follows, `None` until then. Crate: native-theme; size S; checked: kde-more.md
      K178, K52, the tests `a_patch_states_the_check_reveal` and `a_theme_file_states_the_check_reveal`; release in
      the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* a few
      frames. GTK shows no fade of the mark (GN-41); WinUI's animated mark and AppKit's are not read, and the
      toolkits' own stands.
- [ ] [measure 0.8.5] (KDE K178) iOS's and Material's check mark's reveal, as the 0.8.4 entry above for the desktops:
      UIKit's and Compose's check marks; `ios-13`'s and `material`'s `checkbox.check_reveal` follows, `None` until
      then. Crate: native-theme; size S; checked: kde-more.md K178; release in the sorting: 0.8.5.

### Model: the egui-widgets values the unsourced-values sweep found (2026-12-24)

The sweep `reviews/sweep-unsourced-egui-widgets.md` (egui-widgets at `b8919b5a4`) found thirteen values with no
source. Egui round AH fixed three in the crate (the drop-down rows' text read from `combo_box.item_label`, an
unstated menu heading handed to egui's own label and separator, the spinner arc's sweep egui's `240° × sin(t)`; its
fourth, the date picker's step icons, was undone in round AI and is filed below); each entry below needs a datum core does not have or a KDE
measurement (probe Q37 measures them). No connector draws a stand-in for them beyond what it draws now.

- [ ] [measure 0.8.5] (sweep 9) iOS's and Material's side bar metrics, spin box step column, editable drop-down arrow,
      switch label gap and group box title padding, as the 0.8.4 entry above for the desktops: `ios-13`'s and
      `material`'s fields follow, egui's `Spacing` in egui-widgets until then. Crate: native-theme (presets), then
      egui-widgets; size M; checked: the sweep's table; release in the sorting: 0.8.5.

The same sweep of native-theme-egui (`reviews/sweep-unsourced-egui.md`): egui round AH reads the slider rail's radius
from `slider.track(NONE).corners` (egui's own where unstated, never the base's button corners), gives egui's `active`
entry a button's `PRESSED` outline alone (a keyboard focus is the install plugin's ring). Two need a datum:

### Model: the sweeps' datums and probe Q37's chrome (2026-12-24)

Built in core round 62 from probe Q37 (kde-more.md K809 to K848) for the unsourced-value sweeps (the work folder's
`reviews/sweep-unsourced-{gpui,egui,egui-widgets,iced,showcases,showcase-gpui-inline}.md`): kde-breeze states each
datum from its row, every other preset `None`. A table's footer has no datum: Qt's views have none (K847).

- [ ] [measure 0.8.4] (KDE K241) iced's date picker stands on the menu's panel where `calendar.popup` states none
      (`styles::aw::date_picker`, the iced sweep's K9), not on `iced_aw`'s own as core round 62's entry for iced
      asked. kde-breeze states the popup since core round 63 (the menu panel's fill, line, corners and padding,
      K859, K860), which iced round 48 reads, so the fallback stands only for the presets that state no popup:
      `iced_aw`'s own there also moves the days' rest fill (`date_picker_days_as_list_rows`),
      `widgets::date_picker`'s mirrored panel (`a_shown_date_picker_stands_on_the_menu_s_panel`) and the showcase's
      contract homes. Crate: iced; size S; checked: the iced sweep's K9, K859, `CalendarWidget::popup`; release in
      the sorting: 0.8.4.
      *2027-01-01 (unit F1):* the popup's panel is windows.md E88 on Windows; GNOME has no date field, a calendar in a
      popover stands on the popover's panel (gnome.md E60); macOS's panel was not read (macos.md E38). Left: the
      presets, units W1 and G2, and iced, unit I1.
      *2027-01-01 (0.8.4's close-out):* the presets of GNOME and Windows state the calendar's popup or the panel it
      stands on. Left: AppKit's calendar overlay, which no capture shows (macos.md E38), a Mac run; and then iced's
      fallback.
      *Class changed 2027-01-01 ([error 0.8.4] before), decided:* `calendar.popup` stays unstated on macOS until the Mac
      run has read the panel, and until then the three connectors fall back to `menu.panel`, as iced and egui do; gpui
      follows them.
- [ ] [wish] (KDE K823) presets/kde.rs, `timings.key_repeat_delay_ms` and `key_repeat_interval_ms`: the delay before a held key repeats is
      KWin's, not a Qt hint (K823), so kde-breeze states none; nor the interval (core round 63, the review of round 62, S2): offscreen Qt
      reads its own rate, 30 a second, not the rate a KWin session sends its clients. A virtual KWin (kwin_wayland 6.8.4
      `--virtual`, default kwinrc, on a loaded machine, so not release values, K917) sent the first repeat after 561 to 626 ms
      and then 25 a second, against Qt's hint of 30. Crate: native-theme; size S; checked: K823, K917. Run: the
      asset run (the work folder's `probe-passes.md` P4): a held key in a `QLineEdit` under KWin, the time to the
      first repeat and between repeats; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). kde.rs states both `None`,
      as at v0.8.2.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* no
      connector and no showcase reads either field: the system sends the repeats.
- [ ] [wish] (KDE K913) presets/kde.rs, `menu.submenu_offset` under KWin Wayland at the other scales:
      K913 read the submenu's place right to left at scale 1 alone (kwin_wayland 6.8.4 `--virtual`, default kwinrc:
      4 px over the menu, as left to right), and kde-breeze states [-4, 0] both ways; at 1.25, 1.5 and 2 neither
      direction's place under KWin Wayland was read (the review of round 65, S5: the closed entry for K481 left them
      to the real session's run). Crate: native-theme; size S; checked: K481, K482, K775, K845, K913. Run: the real
      session's run (the work folder's `probe-passes.md` P2), the application laid right to left and left to right,
      the submenu opened by key and by pointer, light, at 1.25, 1.5 and 2; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). `MENU_SUBMENU_OFFSET` [-4,
      0] is measured at 1 (K481, K913; K1044 to K1046 on the real KWin) and stated in logical pixels at every scale;
      1.25, 1.5 and 2 are not read.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* the
      offset is stated in logical pixels at every scale; a fault would be one device pixel at 1.25 and 1.5.
- [ ] [wish] (kde-breeze, trace 699) presets/kde.rs, `motion_tokens.theme_change`: how a KDE application
      shows a colour scheme change (at once or a fade); no row reads it, so kde-breeze states none; probe Q38 did not run it (K872: the load). Crate:
      native-theme; size S; checked: the work folder's `platform-measure/kde/trace-699.md`. Run: the asset run, or a probe on an idle machine: a
      `QMainWindow` with a push button and a line edit, kdeglobals' ColorScheme rewritten light to dark while frames
      are grabbed every 16 ms, at 1; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). kde.rs states `theme_change:
      None`; K895 did not run.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* no
      connector reads `motion_tokens.theme_change`; all three change the scheme at once.

### Model: the None-path audits' datums (2026-12-24)

- [ ] [wish] (KDE K973) A press Space holds, interrupted, under Plasma's own window manager: Escape, a Tab
      away, the window deactivated or a press elsewhere let a held `QPushButton` or `QCheckBox` go without acting
      (K973, probe Q44, offscreen and Xvfb; K1059, K1060, probe Q47, offscreen and xcb), which
      `ButtonInteraction::QAbstractButton`'s doc (`widgets.rs`) states; not read under KWin in a Plasma session,
      where the deactivation comes from the window manager. Run: K973's case of the deactivation (and the others)
      under KWin in a Plasma session or a private KWin. Crate: native-theme; size S; checked: the closed entry
      `(KDE K177) widgets.rs, ButtonInteraction::QAbstractButton` (docs/archive/todo_closed.md, its "later ask");
      release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* read
      twice without a window manager (K973, K1059, K1060); no reason was seen for KWin to change it, and nothing
      visible rests on it.
- [ ] [wish] (KDE K984) The close's timing in a Plasma session: K984 read the opener's window active again
      2.7 to 41.0 ms after a `QDialog` closed, under a private KWin, which `widgets/dialog.rs`'s doc states; not read
      in a Plasma session. Run: K984's closes (`accept()`, `reject()`, Escape, a click on OK) in a Plasma session,
      the opener's activation timed. Crate: native-theme; size S; checked: the closed entry `(KDE K234)
      widgets/dialog.rs, DialogInteraction::QDialog` (docs/archive/todo_closed.md, its "later ask"); release in the
      sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* 3 to
      41 ms after a close, and no connector uses the figure.

### Model: a press outside an open context menu (2026-12-24)

- [ ] [measure 0.8.5] (KDE K705) iOS's and Material's dismissal of a context menu by a touch outside it, as the
      0.8.4 entry above for the desktops: UIKit's context menu and Compose's `DropdownMenu`; `ios-13`'s and
      `material`'s `layout.context_menu_dismissal` follows, `None` until then. Crate: native-theme; size S;
      checked: kde-more.md K705, K706; release in the sorting: 0.8.5.
      release in the sorting: 0.8.3.

### Model: a selected row's edge on a device row (2026-12-24)

- [ ] [wish] (limits, 2026-12-24: A selected row's edge is stated at twenty-two scales) presets/kde.rs,
      `selected_edge_fills`: kde-breeze states the device row holding a selected alternate row's edge at 0.9, 0.8,
      0.75, 0.7, 0.6, 1.25 and 1.5 (K747 to K752), at 0.95, 0.85, 0.65, 0.55, 1.1, 1.2, 1.75 and 2.25 (K766), and
      at 0.45, 0.4, 0.35, 0.3, 0.25, 1.3 and 1.4 (K849, K850; core round 63), at rest, under Breeze's own Highlight;
      1.6 and 1.8 need no entry (the fill or the neighbour's, K850), 2.5 is all ties, 3 has no inner edge (K851).
      Read but not stated: the grid's edge rows (K769), a hovered selected row's lighter cell and its edges (K772), a
      disabled view's edges (K773), the tables under a custom Highlight (K774), 0.95's and 0.35's cover 0.75, the
      ties at an odd row's bottom and 0.3's odd top tie, 1.4's even rows in the light unfocused table (K850: the
      model states alternate rows alone), the rows a step off the fill (K752, K855), a drop target's outline over the shared edge (K888), the grid line's
      device rows (K890), a hovered selected row's table (K891) and a disabled view's (K892). Probe Q39 confirmed
      the map under a focus by Tab (K886), during a drag (K887) and at 8 and 14 pt (K889). Not read: the scales
      between those read, a drag started by the pointer. Crate: native-theme; size S; checked: K747 to K752, K766 to K774, K849 to K855, K869, K886 to K892, the test
      `a_selected_alternate_row_s_edge_reads_q32_s_tints`. Run: Q35's `rows/q35_rows.py` at the scales not read and a
      drag by the pointer; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). At a scale no entry names,
      `ListWidget::selected_edge_fill`'s doc gives `None`, so the highlight's fill is drawn: the specified default.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* one
      device row's tint at scales nobody listed; the fill there is the specified default.

### iced: claims read in Qt's and KDE's code, not measured (2026-12-24)

- [ ] [unknown] (KDE K243) native-theme-iced: under rule D10 the connector cites no Qt, KDE or Kirigami source. These
      claims of its code were read there, no row of kde-more.md states them, and no probe ran for them. The numbers
      are those its comments name. (1) `NumberField`: a touchpad's scroll counts 12 of a notch's 120 parts for each
      logical pixel (`NOTCH_PIXELS`; K1081: the angle delta alone steps, and what a real touchpad gives was not
      settled); the room of 4 beside the widest number is 2 for the caret and 2 a line edit keeps (`TEXT_ROOM`; K161
      reads the 60 it makes at 0 to 100, not the split); the width is made for at most 18 characters of a range's ends
      (`WIDEST`); typed text beyond K336's "4x": the signs, an unfinished text and an exponent (`decimal`: `e` or `E`,
      a sign, a digit at least; `1e2` pasted is 100); a number set by code rounded to the decimals
      (`NumberField::decimals`). (2) `fade::mix`: `KColorUtils::mix` clamps each channel to 0 to 1 and gives a
      transparent colour where the mixed alpha is not above 0 (K199 reads the mix premultiplied). (3) Qt's
      `QEasingCurve` follows Penner's `easeInOutSine` and `easeInOutQuad`, and its `easeOutExpo` is 1.001 (1 -
      2^(-10t)). (4) A table's Page Up and Page Down measure from the selected row's rectangle less its grid line
      (`key_target`; K296 and K472 read the pages, not a case where the line decides the row: rows 30 high in a view
      299 high, Page Up from row 20, row 10 with the grid, 11 without), from the row's last pixel row one above its
      foot (`QT_RECT_BOTTOM`). (5) A bar's menus (`widgets::menu`): one current row, drawn pressed while the button is
      down whichever row the press went down on; a release over another row that acts acts and closes the menus, over
      a separator or a disabled row nothing, over no row closes them without acting, from a submenu to its parent
      closes them, into an open submenu nothing; a press of any button or a finger outside every open menu and the bar
      closes them up to the bar and goes no further (K705 and K706 read a context menu's, not a bar's). (6) `TabBar`:
      the wheel kept by the strip at an end where turned up or down, and passed on where turned sideways. (7) `Table`:
      a click on a header sorts only where the release falls on the section pressed. Crate: native-theme (facts),
      iced; size M; checked: the coordinator's D10 grep at origin/v0.8.3-iced and the egui review's `Class::method`
      grep (iced rounds 45 and 46). Run: a probe of `QSpinBox` under a touchpad on Wayland and at range ends of 19 and
      more characters, typed text with signs and exponents; `KColorUtils::mix` at alpha 0 and with channels out of
      range; the three curves sampled; K296's table at 299 high from row 20 with the grid on and off; a bar's menu
      pressed and released over each kind of row and pressed outside; the wheel over a tab bar at its ends; a header
      pressed on one section and released on another; release in the sorting: none.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md, and unit
      S5):* measured since, so no longer listed, and cited in the code by its row: group separators (K827, K1082,
      K1083), the decimals typed and pasted (K1078), the wheel's remainder (K1081), a held arrow on a tab bar (K975),
      its press (K976), its wheel and a touchpad over it (K937), the expander header's keys, presses and focus (K928).

### KDE: the batch measurement's rows the core still builds (2026-12-23)

Rows of `docs/todo_v0.8.3_correct-values-facts/kde-more.md` whose verdict says "decided, not built yet", each
named `(KDE Kn)` after its class, as `docs/value-findings.toml` names a value row. The decision stands in the
work folder's reviews/design-batch-triage.md or reviews/design-probes-p1p8.md at the section and item named;
the row holds the figures. The connectors' parts of the same rows stand under their crates (*Toolkit
Connectors*). None is open (2026-12-23).

### KDE: what the ruling on the class (d) items leaves to build (2026-12-23)

The three builds the work folder's reviews/design-d-items.md gives core (its *Order*, step 1), the first with
a part in each connector after core's commit reaches the lanes. Each entry names the ruling's item; the ruling
holds the options weighed and the tests asked for. Core built all three in 995fcf7d9; items 2 and 18 are closed
(docs/archive/todo_closed.md), and item 19's part is built in all three connectors (checked 2026-12-30).

## Toolkit Connectors

### native-theme-egui connector

- [ ] [toolkit] (CI run 52315536292, 2026-12-28) **egui labels take no stated line height.** The connector
      states a body's line box as `spacing.extra_text_line_spacing`, the stated line less the face's own row (as in
      v0.8.2), but egui 0.38.1's `Label` lays a plain text out with no line height (`WidgetText::into_layout_job`;
      only `into_galley_impl` and `TextEdit` add the spacing), so an application's `ui.label` lines stand at the
      face's row. Under kde-breeze with Noto Sans the row is the stated 18 and nothing shows; with another body face
      (CI's runner draws DejaVu Sans: row 15.125, three lines 45 for 54) the lines are short. The test
      `install_tests::a_kde_body_label_is_three_stated_lines_high` checks only where the face's row is the line, and
      `check_release.sh` fails where it skips. Find a route that reaches a label (a style egui reads for
      `into_layout_job`, or an upstream ask), or state it a limit with its row in limits.md.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* egui's
      `WidgetText::into_layout_job` builds a plain text with `TextFormat`'s default line height. Looked for a way and
      found none: the style, the plugin, a font tweak.

- [ ] [toolkit] (backlog 2650) **egui_extras' table outline leaves the scroll bar outside.**
      egui_extras 0.38 draws a table's outline round the cells and leaves the table's own
      scroll bar outside it (the `visuals.table.outer_stroke.width` line of
      `connectors/native-theme-egui/mapping.toml`), so the list's frame stays the
      application's. Read it again at the next egui.
      *2026-12-24 (egui round AF, the stale audit):* the way round is built: egui-widgets `table::Table` draws
      `list.container`'s frame round the table and its scroll bar. Left: egui_extras' own outline, which
      still leaves the bar outside (README, mapping.toml); read it again at the next egui.
      *2026-12-27 (the 0.8.3 triage):* in v0.8.2 already (the mapping.toml note); egui_extras 0.38's own outline still
      leaves the table's scroll bar outside, and the way round is built (egui-widgets' `table::Table`). limits.md's
      row "egui_extras' own table outline leaves the table's scroll bar outside" (2026-12-27) records it. Read it
      again at the next egui. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's
      own (the rationale's C13).
- [ ] [toolkit] (backlog 2655) **A scrolled table in a rounded frame needs a band below it.**
      egui_extras 0.38's `TableBuilder` has no `scroll_bar_rect`, and egui rounds the
      header's and the last row's fills alone (egui-0.38.0 `src/style/table_style.rs`,
      `corner_radius`), so a row the view cuts is square. The showcase's Theme Map
      therefore ends its view where the frame's bottom arcs begin
      (`pages/theme_map.rs`, `show`). The row needs the rounding and the bar the
      `scroll_bar_rect`, so the band goes when both have landed. Read it again at the next
      egui.
      *2026-12-27 (the 0.8.3 triage):* in v0.8.2 already (`pages/theme_map.rs`, the band); egui_extras 0.38 has no
      `scroll_bar_rect`. limits.md L80 is class U now. Read it again at the next egui. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).

#### The batch measurement's rows decided, not built yet (kde-more.md, 2026-12-23)

As under *KDE: the batch measurement's rows the core still builds* (Core API): each entry names its row of
kde-more.md `(KDE Kn)`; the decision is in the work folder's reviews/design-batch-triage.md or
reviews/design-probes-p1p8.md, the figures in the row. Read at the egui lane's head dbdcee5bf.

### native-theme-gpui connector

- [ ] [measure 0.8.4] (gpui sweep F10) A spinner asked at another size than Medium is `spinner.diameter` times
      gpui-component's icon ladder (`widgets/spinner.rs`, `XSMALL_RATIO` 0.75, `SMALL_RATIO` 0.875, `LARGE_RATIO` 1.5),
      a product of two sources that no source states as a platform's small or large spinner. Left: a model datum for
      the platform's spinner sizes, or the toolkit's own size at a size class the theme does not state. Every preset,
      kde-breeze too. Crates: native-theme, gpui; size S; checked: the sweep; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). `XSMALL_RATIO`,
      `SMALL_RATIO` and `LARGE_RATIO` stand in `widgets/spinner.rs` at v0.8.2.
      *2027-01-01 (0.8.4's close-out):* still so: `widgets/spinner.rs` multiplies the diameter by the three ratios,
      where the presets now state a least and a greatest size (`spinner.min_diameter`, `spinner.max_diameter`). To
      decide: a small and a large spinner take those, or the toolkit's own sizes.
      *Class changed 2027-01-01 ([error 0.8.4] before), decided:* no platform names a large spinner, and GNOME's and
      WinUI's are drawn at any side asked, GNOME's from 16 to 64, WinUI's from 16 (GN-83.8). So the ladder stays, as the
      toolkit's own size for the class the application asked, held between the theme's least and greatest. Left: AppKit's
      spinner at `small` and `large`, which the Mac run reads.
- [ ] [error 0.8.4] (gpui sweep F13) The showcase's toolbar row pads by `layout.container_margin`, else 8, and spaces
      its items by `layout.widget_gap`, else 4, where `toolbar.bar` states no padding side and `toolbar.item_gap` is
      unstated (`examples/showcase-gpui/demo.rs` `toolbar`, `TOOLBAR_PADDING`, `TOOLBAR_GAP`; the Basic page's
      tool-button row likewise, `pages/basic.rs`); `ToolbarWidget`'s fields name no layout fallback. Left: the datums
      per platform, or gpui-component's own toolbar spacing where unstated. Reaches macos-tahoe, ios-13 and
      material-3. Crate: gpui (the showcase); size S; checked: the sweep; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). showcase-gpui `demo.rs`
      has `TOOLBAR_PADDING` 8 and `TOOLBAR_GAP` 4 at v0.8.2, used as now.
      *2027-01-01 (0.8.4's close-out):* GNOME, Windows and KDE state the bar's padding and the gap. Left: macOS'
      padding of `toolbar.bar`, which a Mac run reads; until then the showcase's 8 stands there. The phones' part is
      0.8.5's.

- [ ] [wish] (backlog 2666) Key the icon tables by `gpui_kit_assets::IconName` (gpui-kit 0.6.1:
      `ALL`, `PartialEq`, `Debug`, `Hash`) so the hand audit and the
      101-count tripwire in `icons.rs` become a compile-time check over
      `ALL`; the floor is gpui-component 0.6.6 since v0.5.9, so nothing blocks
      this. Verified 2026-09-09 that the released 0.5.8 connector builds and
      passes its tests unchanged on gpui-kit 0.6.1 with gpui-pre 0.3.3 and
      0.3.4.
      *GPUI Kit 1.0.0 (0.8.3, read 2026-12-15):* `IconName` is `#[non_exhaustive]` (gpui-component 1.0.0 `src/icon.rs`)
      and has 107 names: 1.0.0 adds `WholeWord` (`icons/whole-word.svg`, the editor's search), which the move maps
      (rationale M5); a table keyed by `ALL` would still need the wildcard arm a non-exhaustive enum asks.

- [ ] [toolkit] (backlog 2704) **File the gpui-fast issue: `Window::painted_quads()` omits
      what a rounded clip and a scroll layer paint.** For the maintainer to
      file on longbridge/gpui-fast (an agent files nothing). Under
      `test-support`, gpui-fast 0.1.10's `painted_quads()` (`src/window.rs:2925`)
      returns the rendered scene's own `quads` only. Since 0.1.10 the children
      of a rounded overflow clip are painted into a clip-group `LayerFrame`
      (`tile_size == 0`, `src/fast/rounded_clip_scene.rs:1-10`, `:60-75`), so
      their quads are not among them, and neither are the primitives of a
      composited scroll layer (a tiled `LayerFrame`, in 0.1.7's `Scene` too);
      `painted_underlines()` likewise. Our repro: on GPUI Fast,
      `a_loading_progress_bar_stands_still_under_reduced_motion` read no fill
      (the bar clips its fill to its rounded track). Our tests read
      `painted_scene()` instead (`scene_quads`, and the showcase's
      `scene_underlines`, in `connectors/native-theme-gpui/src/widgets/tests.rs`
      and `connectors/native-theme-gpui/examples/showcase-gpui/tests.rs`),
      descending into the clip-group frames, not the tiled ones (each clip
      group's scene holds a copy of those), so a test that asserts nothing is
      painted over a composited scroll layer still sees none of its content.
      Once `painted_quads()` and `painted_underlines()` include what the clip
      groups and the scroll layers paint, the descent can go. Found
      2026-10-21 (G3 Task 1).
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: gpui-fast 0.1.12's
      `painted_quads()` (`src/window.rs:2925-2927`) and `painted_underlines()`
      (`:2931-2933`) return the rendered scene's own primitives only, and
      `src/fast/rounded_clip_scene.rs` is unchanged from 0.1.10.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-fast 0.1.15's `painted_quads()`
      (`src/window.rs:3139-3141`) and `painted_underlines()` (`:3145-3147`) return the
      rendered scene's own primitives only, and `src/fast/rounded_clip_scene.rs` is
      unchanged (`:1-10`, `:60-75`).
      *GPUI Fast 0.1.16 (2026-11-18):* still so, at gpui-fast 0.1.16's `painted_quads()`
      (`src/window.rs:3229-3231`) and `painted_underlines()` (`:3235-3237`), which
      return the rendered scene's own primitives only; `src/fast/rounded_clip_scene.rs`
      is unchanged (`:1-10`, `:60-75`).
      *GPUI Kit 0.12.0 (2026-12-01):* still so: gpui-fast 0.1.20's `painted_quads()`
      (`src/window.rs:3314-3316`) and `painted_underlines()` (`:3320-3322`) return the
      rendered scene's own primitives only, and `src/fast/rounded_clip_scene.rs` still
      paints a rounded clip's children into a clip-group `LayerFrame` (`:1-10`, the
      groups opened and closed at `:58-80`). The tests' descent is
      `connectors/native-theme-gpui/src/widgets/scene_read.rs` (`scene_quads`,
      `scene_underlines`), which both test modules include.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* our side is done: the tests read a
      scroll layer as the frame without it (unit S6, test `a_scroll_layer_is_read_as_the_frame_without_it`). Left:
      the issue, the maintainer's to file.

- [ ] [wish] (backlog 2779) **The gpui showcase keeps little of GPUI Fast's reuse.** Every
      Widget Info record is an update of the `InfoRegistry` entity made
      while the window draws (`elements.rs`, `record`'s and the recorders'
      `ui.update(..)`; `info/registry.rs`, the target's `record_layout` and
      bounds updates), which GPUI Fast counts as a write: a retained subtree
      that read the registry, or recorded into it before a view nested in it
      did, is built again in the next frame (gpui-fast 0.1.10
      `src/fast/dependencies.rs:757-797`, `note_update`; `:646-653`,
      `written_since`). Counted on 2026-10-22 at `98e1e954`, in a test
      window on GPUI Fast (`Window::layout_stats`, `src/fast/stats.rs`,
      with render counters on the showcase's views), with the pointer
      moved to, settled on and nudged within 40 targets of the Basic page
      and 40 of the chrome over the Layout page: 91 frames built 1127 views
      and drew 91 views from the last frame (7.5 %). `Showcase` was built in 89 of
      them, `Inspector` in 90, `MenuBar` in all 91, and on the Basic page
      the 8 `ListRow`s in every frame; gpui-pre drew the same 91 frames and
      built everything in each. Widget Info stays right (rationale K19's
      cost, not a defect). A way back to the reuse: the records kept
      outside the entity, in cells the registry shares with its recorders,
      so that drawing writes nothing gpui tracks, and the frame's end
      notifying only where the frame changed what the registry decides, as
      it does now. Found 2026-10-22 (G3 Task 9).
      G3 T9 review (2026-10-22): two views depend on the entity for their
      rebuilds: `Showcase` records into it while it draws (`app.rs`,
      `elements::record(&self.info_ui, ..)`), and `Inspector` observes it
      and reads what it shows (`inspector.rs`, `cx.observe(&ui, ..)`,
      `InfoRegistry::shown`). With the records outside the entity, the
      `Inspector` still needs the frame's-end notification, through its
      observation, and the `Showcase` is no longer built again for its own
      records.
      *GPUI Fast 0.1.16 (2026-11-18):* still so, at gpui-fast 0.1.16: `note_update`
      (`src/fast/dependencies.rs:774-814`, 0.1.10 `:757-797`) still stamps an update
      made while the window draws as a write, and `written_since` (`:651-658`, 0.1.10
      `:646-653`) still rebuilds a subtree that read an entity another wrote, both
      bodies as in 0.1.10; `Window::layout_stats` is `src/fast/stats.rs:241`. The
      counts above were not taken again.

- [ ] [toolkit] (backlog 2816) **File the gpui-kit issue: gpui-pre clips a rounded box's
      children to a rectangle.** For the maintainer to file on
      longbridge/gpui-kit (an agent files nothing). gpui-pre 0.3.9's content
      mask is a rectangle (`ContentMask`, `src/window.rs:2226-2234`: "only
      rectangular content masks are supported"), so in a box with rounded
      corners that clips both axes a child's square corner shows past the
      curve. gpui-fast 0.1.10 clips such a box's children to its curved
      padding edge (`src/fast/rounded_clip.rs`, from `src/style.rs:743`; only
      where both axes clip, `:68-70`, as CSS does; zed#37480), which 0.1.7
      and 0.1.8 did not. Our repro: on the gpui showcase's Basic page on
      gpui-pre, the selected Table row's fill is square over the Table
      frame's rounded bottom corners (adwaita dark: up to 190 levels at a
      pixel), and so are the Progress fill's start in its track, the List
      frame's right corners, the segmented control's bottom-left under a
      divider and the Expander's bottom-left under its body's text; on GPUI
      Fast each follows the curve (G3 Task 9's captures). The screenshot
      scripts build on gpui-pre, so the README screenshots show the square
      corners. Found 2026-10-22 (G3 Task 9). The issue, ready to paste:

      > **Title:** gpui-pre: a rounded `overflow_hidden` box does not clip
      > its children to its corners
      >
      > gpui-component 0.8.0 on its default core, gpui-pre 0.3.9, Linux.
      >
      > A box with `rounded(..)` and `overflow_hidden()` clips its children
      > to its bounds' rectangle, so a child that fills to the box's edge
      > (a `Table`'s selected last row, a `Progress` fill) shows its square
      > corners past the box's rounded ones. gpui-pre's content mask is a
      > rectangle (`src/window.rs:2226-2234`, "only rectangular content
      > masks are supported").
      >
      > gpui-fast 0.1.10 clips such a box's children to its curved padding
      > edge where both axes clip (`src/fast/rounded_clip.rs`, called from
      > `src/style.rs:743`; zed#37480), so the same tree on the `gpui-fast`
      > feature draws the corners round. Could gpui-pre take the same clip,
      > so both cores draw a rounded box alike?
      M9c T18 (2026-10-24): since 69af5209 (M9c B1 item 11, ledger M9-159) the
      gpui showcase rounds the fills of the Basic table's header and last row
      and of a List's first and last rows by the list frame's inner radius on
      both cores (`demo::files_table`, `ListRow::at_edges`), so the selected
      Table row of "Our repro" no longer shows square corners on gpui-pre. The
      Progress fill, the List frame's right corners, the segmented control and
      the Expander still do, and the issue text above, which describes
      gpui-pre's clip, stands.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still holds. gpui-pre 0.3.10's `ContentMask`
      still says "only rectangular content masks are supported"
      (`src/window.rs:2238-2246`, the words at `:2239`; 0.3.9 `:2226-2234`). gpui-fast
      0.1.12's `src/fast/rounded_clip.rs` and `src/style.rs` are unchanged from
      0.1.10, so its lines hold (`src/style.rs:743`,
      `src/fast/rounded_clip.rs:68-70`). The issue text's numbers are 0.3.9's.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-pre 0.3.12's `ContentMask` still
      says "only rectangular content masks are supported" (`src/window.rs:2453-2461`,
      the words at `:2454`), and gpui-fast 0.1.15's lines hold (`src/style.rs:743`,
      `src/fast/rounded_clip.rs:68-70`, that file unchanged).
      *GPUI Fast 0.1.16 (2026-11-18):* still so for the gpui-fast half: gpui-fast
      0.1.16's `src/style.rs` and `src/fast/rounded_clip.rs` are unchanged from
      0.1.15, so its lines hold (`src/style.rs:743`, `src/fast/rounded_clip.rs:68-70`).
      gpui-pre was not read again here.
      *GPUI Kit 0.12.0 (2026-12-01):* still so; gpui-pre 0.3.15's `ContentMask` still
      says "only rectangular content masks are supported" (`src/window.rs:2544-2552`, the
      words at `:2545`), and gpui-fast 0.1.20's lines hold (`src/style.rs:743`, the file
      unchanged from 0.1.16; `src/fast/rounded_clip.rs:68-70`).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* with `widgets` the connector cuts a
      list's rows itself (test `on_official_gpui_no_scrolled_list_row_shows_past_the_frames_curve`). Left: the
      issue, the maintainer's to file.
- [ ] [wish] (backlog 2878) **File the gpui-kit issue: a non-panicking
      `TextSystem::try_resolve_font`.** For the maintainer to file on
      longbridge/gpui-kit (an agent files nothing); gpui-pre is a snapshot of
      zed-industries/zed (its Cargo.toml), gpui-fast is longbridge/gpui-fast.
      The use case: the gpui showcase names the family gpui draws a theme
      font in (`inspector::DrawnFamilies`, M9c T10b), and the only public way
      to ask gpui which face a family resolves to is
      `TextSystem::resolve_font`, which panics where its text system finds no
      face of the family nor of any family of its fallback stack (gpui-pre
      0.3.9 `src/text_system.rs:370-388`, the `panic!` at `:380-387`;
      gpui-fast 0.1.10 `src/text_system.rs:372-374`, `src/fast/text.rs:1029-1058`,
      the `panic!` at `:1048-1057`). `TextSystem::font_id` is private in
      gpui-pre (`:329`) and `pub(crate)` in gpui-fast (`:331`), and so is the
      stack field (`:237`, `:238`). So the showcase keeps a copy
      of the stack's ten names (`inspector::GPUI_FALLBACK_STACK`, held against
      both cores' lines by `tests::the_fallback_stack_copy_is_gpuis`) and
      asks only where the text system lists one of them; it still panics
      where every listed stack family has no face gpui loads, where gpui's own
      layout panics too. Once both cores have a non-panicking call, the
      showcase asks it, and the copy and the guard go. Found 2026-10-24
      (M9c T10b review, fix round 1). The issue, ready to paste:

      > **Title:** A non-panicking `TextSystem::try_resolve_font`
      >
      > gpui-component 0.8.0 on gpui-pre 0.3.9, and on gpui-fast 0.1.10.
      >
      > An application that wants to say which family its text is drawn in
      > (a theme inspector, a font picker that marks a missing family) can
      > ask `TextSystem::resolve_font(&font)` and read the face back with
      > `get_font_for_id`. But `resolve_font` panics where the text system
      > finds no face of the font nor of any family of the fallback stack
      > (gpui-pre `src/text_system.rs:380-387`, gpui-fast
      > `src/fast/text.rs:1048-1057`), `TextSystem::font_id` is not public,
      > and neither is the fallback stack field, so a caller cannot ask
      > without risking the panic, nor check the condition first.
      >
      > Could `TextSystem` offer `try_resolve_font(&self, font: &Font) ->
      > Option<FontId>`, the same resolution returning `None` where nothing
      > resolves, or a public `font_id(&self, font: &Font) -> Result<FontId>`
      > and the fallback stack as a read-only accessor? `resolve_font` could
      > then be written over it.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still holds. gpui-pre 0.3.10's
      `TextSystem::resolve_font` (`src/text_system.rs:352-359`) now reads a cache
      first and otherwise calls the private `resolve_font_uncached` (`:570`), which
      panics where nothing resolves (`:621-628`). gpui-fast 0.1.12's
      (`src/text_system.rs:354-356`) goes through `src/fast/text.rs:1086-1113` and
      `:1125-1155` to its `pub(crate)` `resolve_font_uncached`
      (`src/text_system.rs:567`), the `panic!` at `:618-625`. Neither has
      `TextSystem::font_id` any more, and the fallback stack stays private (gpui-pre
      `:237`) and `pub(crate)` (gpui-fast `:238`). The issue text's numbers are
      0.3.9's and 0.1.10's.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-pre 0.3.12's
      `TextSystem::resolve_font` (`src/text_system.rs:351-358`) reads its cache and
      otherwise calls the private `resolve_font_uncached` (`:569`), the `panic!` at
      `:620-627`; gpui-fast 0.1.15's (`src/text_system.rs:353-355`) goes through
      `src/fast/text.rs:1085-1112` and `:1124-1154` to its `pub(crate)`
      `resolve_font_uncached` (`src/text_system.rs:566`), the `panic!` at `:617-624`;
      the fallback stack stays private (gpui-pre `:237`) and `pub(crate)` (gpui-fast
      `:238`).
      *GPUI Fast 0.1.16 (2026-11-18):* still so, at the same lines: gpui-fast 0.1.16's
      `TextSystem::resolve_font` (`src/text_system.rs:353-355`) goes through
      `src/fast/text.rs` (unchanged from 0.1.15) to the `pub(crate)`
      `resolve_font_uncached` (`src/text_system.rs:566`), the `panic!` at `:617-624`;
      the fallback stack stays `pub(crate)` (`:238`), and there is no `font_id` and no
      non-panicking resolve. `src/text_system.rs` changed only in `layout_line`.
      *GPUI Kit 0.12.0 (2026-12-01):* still so; neither core has a `try_resolve_font` or
      a `font_id`. gpui-pre 0.3.15's `TextSystem::resolve_font`
      (`src/text_system.rs:352-359`) reads its cache and otherwise calls the private
      `resolve_font_uncached` (`:570`), the `panic!` at `:621-628`; the fallback stack
      stays private (`:238`). gpui-fast 0.1.20's (`src/text_system.rs:354-356`) goes
      through `src/fast/text.rs:1091` and `:1130-1186`, which since 0.1.20 returns,
      with an error logged, the first font the text system resolved
      (`first_resolved_font`, `:1190-1200`) where no family of the stack resolves, and
      reaches the `pub(crate)` `resolve_font_uncached` (`src/text_system.rs:567`), the
      `panic!` at `:618-625`, only where no font has resolved yet; its fallback stack
      stays `pub(crate)` (`:239`).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer). gpui's `resolve_font` still
      panics.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* a
      request upstream only: `resolve_font` still panics in gpui 0.3.0 and GPUI Fast 0.1.25, and the showcase copes
      with a copy of the font stack's names, so nothing shipped is wrong.
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so. gpui 0.3.0 (`src/text_system.rs`): `resolve_font` calls
      the private `resolve_font_uncached`, which panics where nothing resolves, and the fallback stack is a private
      field. GPUI Fast 0.1.25 (`src/fast/text.rs`) gives the first font it ever resolved, with an error in the log,
      and panics only where there is none. Neither has a `try_resolve_font` or a public `font_id`.

#### The batch measurement's rows decided, not built yet (kde-more.md, 2026-12-23)

As under *KDE: the batch measurement's rows the core still builds* (Core API): each entry names its row of
kde-more.md `(KDE Kn)`; the decision is in the work folder's reviews/design-batch-triage.md or
reviews/design-probes-p1p8.md, the figures in the row. Read at the gpui lane's head 5c65addd4. The part of
K330 that design run 15's limits row holds is in that row's entry under *Limits:
connectors/native-theme-gpui/README.md*.

#### Upstream PR candidates from v0.5.8 (Tier U)

- [ ] [toolkit] (backlog 2990) a `ghost_hover` / `ghost_hover_foreground` token pair separate from
      `accent` / `accent_foreground` (0.6.4 hovers ghost buttons with the
      accent pair, which native themes map to the platform's selection
      colours, so a hovered ghost button becomes a selection-coloured pill;
      `button/button.rs:1125-1132, 1141`)
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: a hovered Ghost button is filled
      with `tokens.accent` (at half alpha in a dark theme) and labelled
      `accent_foreground`, gpui-component 0.8.1 `button/button.rs:1205-1212`, `:1221`
      (0.8.0 `:1191-1198`, `:1207`).
      *Issue #4 (0.7.1):* on KDE `accent` is now the menu's 30 % tint under window text
      (#3daee94d), so a hovered ghost button is that tint, not a selection-coloured
      pill; Breeze draws a flat button's hover as an outline
      (`breezehelper.cpp:665-712`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; a hovered Ghost button is filled with
      `tokens.accent` (at half alpha in a dark theme) and labelled `accent_foreground`,
      gpui-component 0.9.1 `src/button/button.rs:1210-1217`, `:1226`.
      *0.7.2 (2026-11-18):* the connector's `variants::toolbar_button` paints a toolbar
      button's states from the model.
      *gpui round 26 (2026-12-24):* `widgets::Button` draws a flat button's states from the theme
      (`toolbar.button`, `button.body` per state; test `every_button_state_draws_its_body`,
      `widgets/tests/button.rs`, f0441a2d4). Left: the flat buttons gpui-component builds inside its own widgets
      (a dialog's, a sheet's and a notification's close button, the date picker's, pagination) still hover in
      `accent` (README *Limits*); limits.md's L20 names this entry for it.
      *gpui writer 9 (2026-12-26), ruled `[toolkit]` (the rationale's C13):* the dock's small buttons (zoom, the
      panel's menu, a tab's close button, the fold buttons) cannot be drawn by a `TabGroupRenderer` of the
      connector's in `DockSkin`: gpui-component's tab bar `TabGroupSkin` is `pub(crate)` and builds them
      `.xsmall().ghost()` with no hook, and a bar of one's own would lose the dock-toggle event (`DockToggleEvent`,
      made only by the `pub(crate)` `toggle_dock_by_user` and `report_user_toggle`), the skin's settings
      (`SkinShared`, no getter), the drag preview (`DragPanelPreview`'s private `panel`) and gpui-component's
      translated strings (gpui-component 1.0.0 and 1.1.0 `src/dock/tab_panel.rs`, `src/dock/mod.rs`). A per-frame
      swap of the global `Theme` wakes every observer; `accent` set to the flat hover recolours every widget that
      reads it. limits.md, *gpui's dock buttons and Markdown lists and quotes*, holds the row; the request to
      GPUI Kit, not sent without the maintainer's approval, is
      `docs/issues/upstream-gpui-kit_dock-small-buttons-rationale.md`.
- [ ] [toolkit] (backlog 3008) a menu-surface token. `PopupMenu` renders with `.popover_style(cx)`, i.e.
      `bg(theme.popover)` (`menu/popup_menu.rs:1476`, `styled.rs:193-199`), and
      there is no seam to override it. native-theme records
      `menu.background_color` separately from `popover.background_color`, and
      the two differ on 30 of the 32 preset/mode combinations (kde-breeze light:
      `#eff0f1` against `#ffffff`), so every menu is painted on the popover's
      surface. Found 2026-09-21 by running the contrast rule.
      *Re-measured 2026-10-11 (17 presets):* 25 of the 34 differ;
      kde-breeze, macos-monterey, macos-tahoe and material-3 in both modes
      and ios-13 light state one colour for both, so the kde-breeze example
      above is out of date.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `PopupMenu` renders with
      `.popover_style(cx)` (gpui-component 0.9.1 `src/menu/popup_menu.rs:1610`), i.e.
      `bg(theme.popover)` (`src/styled.rs:186-190`).
      *Issue #4 (0.7.1, 2026-11-17, 096079e2):* at 0fa28027 23 of the 34 combinations differ
      (`windows-11` now states one colour for both); kde-breeze now states Breeze's
      menu panel, #f4f5f5 / #1c1f22, apart from its popover, so 25 do. The gpui
      contract's "hovered menu row" pair excepts both kde-breeze modes for it
      (`connectors/native-theme-gpui/src/contract.rs`, `MENU_PANEL_SURFACE`).
      *gpui round 26 (2026-12-24):* `widgets::Menu` draws its panel in `menu.panel` (test
      `the_panel_draws_menu_panel_over_popover_panel`, `widgets/tests/menu.rs`, fdbf71f72). Left:
      gpui-component's own `PopupMenu`, which its other widgets open, is still painted on the popover's surface
      (README *Limits*); limits.md's L22 names this entry for it.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. `PopupMenu` takes one surface style, `popover_style`, and has no setter; what is left
      is the kit's own menu, and `widgets::Menu` draws the theme's.
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so: `Render for PopupMenu` (`src/menu/popup_menu.rs`) draws
      its panel by `.popover_style(cx)`, which takes the popover's fill and letters, a shadow of its own and the
      theme's `radius` (`src/styled.rs`). Asked together with backlog 3370. limits.md: L22.
- [ ] [toolkit] (backlog 3040) foreground tokens for a selected list row and for selected text:
      `ThemeColor` has `list_active` and `selection` fills and no label colour
      for either, so a selected row keeps `foreground` where the platform pairs
      `list.selection_background` with `list.selection_text_color`. Worse than
      the platform on 24 of 34 for the row and 25 of 34 for selected text
      (measured 2026-10-11); reported by the gpui contract, not
      asserted. The title bar is the same shape (no `title_bar_foreground`),
      worse on 13 of 34 (measured 2026-10-11) against the darker end of
      upstream's title-bar gradient (`title_bar.rs:21-35`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so for a selected list row while
      `list.active_highlight` is on, gpui-component's default (gpui-component 0.9.1
      `src/list/list_item.rs:257-259`), and for selected text. With it off, the row is
      `accent` under `accent_foreground` (`:260-263`); a `Select`'s or `Combobox`'s
      dropdown row is lettered `accent_foreground` when hovered or selected, after the
      caller's style (`src/searchable_list/item.rs:112-123`).
      *gpui round 26 (2026-12-24):* a selected row's label takes its state's colour in the connector's lists
      (test `a_rows_text_takes_the_label_colour_of_its_state`, `widgets/tests/lists.rs`, 5b2692b37) and a
      field's selected text `colors.text_selection.foreground` (`field_glyphs_take_the_themes_colours`, GPUI
      Fast only, 72ec4abd0). Left: the title bar's foreground, and gpui-component's own `ListItem` and `Input`
      without `widgets`.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's selected row sets no letter colour for the selection's fill and takes none
      from a theme token this part alone reads; the connector's list and table letter theirs.
      *2027-01-01 (unit P10 of 0.8.4):* part of it is in reach. A `ListItem` lays the caller's style before its
      selected fill and sets no letter colour there while `list.active_highlight` is on (`src/list/list_item.rs`), so
      the caller's stands: `geometry::list_item_selected` letters it, and `geometry::title_bar` the title bar. Left
      for the kit: the rows of its `Select` and `Combobox`, which set `accent` and `accent_foreground` after the
      caller's style (`src/searchable_list/item.rs`), and the letters of selected text, for which gpui-base's
      `InputEditorStyle` has no field. `widgets::DropDown` and `widgets::TextField` draw the theme's. limits.md: "The
      kit's own widgets (unit P10, 2027-01-01)".
- [ ] [toolkit] (backlog 3055) `Checkbox::label` sets `text_color(foreground)` on the label wrapper
      unconditionally (`checkbox.rs:334-341`), so a platform
      `checkbox.font.color` has no route; and both `Checkbox` and `Combobox`
      apply the caller's refinement *after* their disabled colour
      (`checkbox.rs:251-257`, `combobox.rs:990-997` with
      `input/input.rs:99-103`), so a carried colour would displace it. For
      that reason `geometry::checkbox` and `geometry::combobox` carry no text
      colour; a guard test fails, saying so, the day a preset states one.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still so; in gpui-component 0.8.0 the label
      wrapper is `checkbox.rs:336-343` and the disabled colour before the
      caller's refinement `:253-259` (the refinement at `:265`);
      `combobox.rs:990-997` and `input/input.rs:99-103` are unchanged.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so. `checkbox.rs` changed in its tests
      only (the label wrapper `:336-343`, the disabled colour `:253-259`, the
      refinement `:265`), `combobox.rs:990-997` is unchanged, and `input/input.rs`'s
      `input_style` gives the disabled colours at `:97-101` (0.8.0 `:99-103`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so by another mechanism: the disabled colour
      is now a state style that re-applies the caller's refinement (gpui-component
      0.9.1 `src/checkbox.rs:262-268`), so a carried colour would still displace it;
      the label wrapper still sets `text_color(foreground)` at `src/checkbox.rs:337-344`,
      and a `Combobox` applies the caller's refinement after its disabled colour at
      `src/combobox.rs:1008-1015`, with `input_style` at `src/input/input.rs:120-124`.
      *gpui round 26 (2026-12-24):* `widgets::Checkbox` letters its label from the theme with a disabled rule
      (`disabled_label`, `widgets/checkbox.rs`). Left: no test asserts a stated `checkbox` label colour;
      gpui-component's own `Checkbox` and `Combobox` are unchanged.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's `Checkbox` letters its label in `foreground`, with no setter;
      `widgets::Checkbox` takes the theme's.
      *2027-01-01 (unit P10 of 0.8.4):* the label's colour is in `RenderOnce for Checkbox` (`src/checkbox.rs`). A
      label given as a child, not through `label`, takes the caller's colour; its name for a screen reader then comes
      from `accessibility_label`. The `Combobox`'s half is done: `geometry::combobox` carries the text's colour. Test,
      written and not compiled: `a_check_boxs_label_is_in_the_stated_colour` (`widgets/tests/toggles.rs`). limits.md:
      "The kit's own widgets (unit P10, 2027-01-01)".
- [ ] [toolkit] (backlog 3077) `WindowBorder`'s shadow is a literal: no theme value reaches the
      two-layer black shadow it draws below the frame in its `render`.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so. gpui-component 0.8.1's `render`
      picks the frame colour from two literals by `is_dark()` at
      `window_border.rs:172-186` and draws the two-layer black shadow at `:244-276`
      (0.8.0 `:158-172`, `:230-262`; the `:152-166` above named other lines at 0.8.0);
      the file's only change is the new `window_safe_insets`.
      *GPUI Kit 0.9.1 (2026-11-17):* the frame reads `window_border` (gpui-component
      0.9.1 `src/window_border.rs:201`), which the connector writes from
      `window.border.color` (`connectors/native-theme-gpui/src/colors.rs`,
      `to_theme_color` and `assign_tab_sidebar`); the shadow is still the literal two
      black layers (`src/window_border.rs:253-286`).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* read at gpui-component 1.2.0; what is left
      is a run. The shadow is a literal still: two black layers (`src/window_border.rs`, `frame_shadow`), times 0.7 in
      an inactive window, in an inset of 20 px on Linux (`SHADOW_SIZE`). `Root` puts that border round every window
      itself (`src/root.rs`, `WindowStateHost::decorate`), so `WindowBorder::shadow_size` does not reach it. KDE's
      shadow (blur 48) has no room in 20 px; GNOME's has (blur 14, spread 5). One way of our own is left: a plugin of
      `gpui_base::Root` outside the kit's border that paints it only inside the frame and the theme's shadow round it.
      By reading it leaves a sliver of the kit's shadow at each round corner, as a mask is a rectangle. The trial is
      written, not compiled and not run: `cut_at_the_frame_the_toolkits_shadow_stays_at_round_corners` and
      `the_windows_shadow_is_the_toolkits_under_every_theme` (`widgets/tests/window_shadow.rs`, GPUI Fast on Linux).
      Where both pass as written, this entry becomes `[toolkit]`; where the sliver is gone, the plugin is ours to
      build.
      *Class changed 2027-01-01 ([measure 0.8.4] before; 0.8.4's close-out):* both trials of the entry passed as
      written on GPUI Fast: the frame can be cut, and the kit's shadow stays at the round corners.
- [ ] [toolkit] (backlog 3089) a placeholder colour for `Input`. `Input::render` rebuilds the editor
      style from the theme on every frame and hands it `muted_foreground`
      (`input/input.rs:496-499`), which gpui-base paints the placeholder with
      (`input/base/element.rs:1825`); there is no setter. native-theme states
      `input.placeholder_color` from each platform's own placeholder colour
      (`placeholderTextColor`, `[Colors:View] ForegroundInactive`, ...), and
      `docs/inheritance-rules.toml` lists falling back to `muted_color` as a
      wrong safety net -- macOS's placeholder is about half the alpha of its
      secondary label. A `placeholder` token, or a setter on `Input`. Found
      2026-09-22 from a panel that said the placeholder read no theme field.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: `Input::render` hands the editor
      style `muted_foreground` (gpui-component 0.8.1 `input/input.rs:541`, 0.8.0
      `:564`), gpui-base 0.8.1 paints an empty field's placeholder in it
      (`input/base/element.rs:2718-2722`, 0.8.0 `:2634-2638`), and neither crate has a
      setter.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `Input::render` hands the editor style
      `muted_foreground` (gpui-component 0.9.1 `src/input/input.rs:565`), gpui-base
      0.9.1 paints an empty field's placeholder in it
      (`src/input/base/element.rs:3186-3190`), and neither crate has a setter.
      *gpui round 26 (2026-12-24):* `widgets::TextField` hands the editor `input.placeholder` (test
      `field_glyphs_take_the_themes_colours`, `widgets/tests/text_fields.rs`, GPUI Fast only, 72ec4abd0). Left:
      gpui-component's own `Input` without `widgets` letters its placeholder in `muted_foreground`; no limits.md
      row records it apart from this entry.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's `Input` letters its placeholder in the muted colour, with no setter;
      `widgets::TextField` draws the theme's.
      *2027-01-01 (unit P10 of 0.8.4):* limits.md has the placeholder's row in "The kit's own widgets (unit P10,
      2027-01-01)"; the S5 section on the kit's text field holds a disabled field's alone. `Input::render`
      (`src/input/input.rs`) hands `muted_foreground` to gpui-base through `set_editor_style`, which is `pub(crate)`.
- [ ] [toolkit] (backlog 3108) the focus ring's width. `focus_ring_style` draws the ring 3px wide at
      half the `ring` colour's alpha from two module consts
      (`styled.rs:11-12`), so the platform's `focus_ring_width` -- modelled,
      and used by the connector only to switch the ring on or off
      (`lib.rs:362`) -- has no receiver. A `Theme::focus_ring_width`.
      M8 T21 fix round 1 (2026-10-17): the connector's own widgets draw the
      same ring: *gpui: the theme-drawn widgets' focus ring*, "The connector's
      `Checkbox`, `Radio`, `Slider` and `Switch`".
      *Issue #4 (2026-11-13):* see *GPUI Kit, from issue #4* below, request (4),
      keyboard-only bands; KDE's band is 2 px (`docs/platform-facts.md:1109`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so, at the same lines; the ring's 3 px width
      and half alpha are the two module consts of gpui-component 0.9.1
      `src/styled.rs:11-12`, and `Theme` has no focus-ring width.
      *GPUI Kit 0.10.0 (2026-11-18):* still so, at the same lines; read again, the
      alpha is not halved: `theme.ring.alpha(FOCUS_RING_OPACITY)` (`src/styled.rs:261`)
      sets the ring colour's alpha to 0.5 (gpui-pre 0.3.12 `Hsla::alpha` sets it), so
      the two readings agree only for an opaque `ring`. The `Tab` now draws a ring
      of its own, 2 px inset at the full colour, on keyboard focus only
      (`src/tab/tab.rs:933`, `:962-973`).
      *0.7.2:* where the theme says keyboard only the band is off (`colors.rs`,
      `focus_band_on`) but for a focus that followed a key (`lib.rs`, `FocusBand`).
      *gpui round 26 (2026-12-24):* the connector's widgets draw the theme's ring, its width and colour (test
      `the_focus_ring_is_the_themes`, `src/widgets/tests.rs`, 753cda70f; `widgets::TextField`'s
      `the_field_ring_after_a_click_and_a_key`). Left: gpui-component's own `Button`, `Input`, `Select` and
      `Combobox` keep upstream's 3 px ring at half alpha (README *Focus look*); limits.md's L38 names this entry
      for it.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's ring is two constants, 3 px at opacity 0.5 (`FOCUS_RING_WIDTH`,
      `FOCUS_RING_OPACITY`), with no setter; the connector's widgets draw the theme's ring.
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so. The ring of most controls can be switched off
      (`focus_ring(false)`) and `Input`'s border (`focus_bordered(false)`); none takes a width. Asked together with
      backlog 5369. limits.md: L38.
- [ ] [toolkit] (backlog 3139) the segmented `TabBar` has receivers for the track only
      (`tab/tab_bar.rs:391`): the selected segment is filled with
      `tokens.background` and labelled `tab_active_foreground`
      (`tab/tab.rs:247-249`), so `segmented_control.active_background`,
      `.active_text_color`, `.font.color` and `.border.color` reach nothing.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; the segmented track reads
      `tokens.tab_bar_segmented` (gpui-component 0.9.1 `src/tab/tab_bar.rs:410`), and
      the selected segment is filled with `tokens.background` and labelled
      `tab_active_foreground` (`src/tab/tab.rs:243-247`).
      *gpui round 26 (2026-12-24):* `widgets::SegmentedControl` draws `segmented_control.segment` per state
      (tests `highlighted_segments_are_painted_last`, official GPUI only, and `kde_draws_no_track_and_no_ring`,
      `widgets/tests/segmented.rs`, bf0065da2). Left: gpui-component's segmented `TabBar` still fills its
      selected segment with `background`; no limits.md row records it apart from this entry.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's segmented tab bar fills the chosen segment with the window's colour, with no
      setter; `widgets::SegmentedControl` draws the theme's. The same fault, one entry: `ColorSelect`'s Palette and
      HSLA switch, which is this tab bar (pending (576) ColorSelect's Palette and HSLA).
      *2027-01-01 (unit P10 of 0.8.4):* the fill and the letters are in `TabVariant::selected` (`src/tab/tab.rs`), and
      the colour picker builds such a bar itself (`src/color_picker.rs`). limits.md: "The kit's own widgets (unit P10,
      2027-01-01)".
- [ ] [toolkit] (backlog 3148) `Button::icon` discards an `Icon`'s own size
      (`button/button_icon.rs:116-131`); a nested `TitleBar`'s window controls
      are hit-tested by the OS on Windows (`title_bar.rs:220-222`) and
      `on_close_window` is Linux-only (`:99-101`), so a title bar shown inside
      a window closes that window there.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `ButtonIcon`'s render gives the icon the
      button's size (gpui-component 0.9.1 `src/button/button_icon.rs:116-131`), a
      `TitleBar`'s window controls are hit-tested by the OS on Windows
      (`src/title_bar.rs:222-224`) and `on_close_window` is Linux-only (`:100-102`).
      *GPUI Kit 0.13.0 (2026-12-09):* the `Button::icon` part is still so (gpui-component
      0.13.0 `src/button/button_icon.rs`, `ButtonIcon`'s render, `:116-131`, the file
      unchanged). The `TitleBar` part changed: the new `TitleBar::window_controls(false)`
      hides the built-in minimize, maximize and close buttons on Windows and Linux
      (`src/title_bar.rs:64-75`), so a title bar shown inside a window can leave them
      out; the controls it does draw are still hit-tested by the OS on Windows
      (`:288-290`), and `on_close_window` is still Linux-only (`:112-123`). The gpui
      showcase's `TitleBar` info names `window_controls(false)`.
      *gpui round 26 (2026-12-24):* `widgets::Button` draws its icon at `button.icon`'s size, else 1 rem (test
      `icon_and_label_gap_and_icon_size`, `widgets/tests/button.rs`, f0441a2d4), and the showcase's TitleBar
      sample leaves the window alone (test `the_title_bar_sample_is_drawn_and_leaves_the_window_alone`,
      5158e23bf). Left: gpui-component's own `Button::icon` gives the icon the button's size class; no limits.md
      row records it apart from this entry.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's `Button` drops an icon's own size (`button_icon.rs`, unchanged in 1.2.0);
      `widgets::Button` draws the theme's.
      *2027-01-01 (unit P10 of 0.8.4):* an `Icon` given to a `Button` as a child keeps its own size; `Button::icon` is
      what drops it. limits.md: "The kit's own widgets (unit P10, 2027-01-01)".
- [ ] [toolkit] (backlog 3222) `TabVariant::Outline` hovers with `tokens.secondary_hover`, the *button*
      hover (`tab/tab.rs:233` in gpui-component 0.8.0, `:187` in 0.7.3); every
      preset has a different
      `tab.hover_background` (Breeze: `#dee0e2` against the button's
      `#93cee9`). The default `Tab` variant has no hover fill and is unaffected.
      G3 T6 (2026-10-22): GPUI Kit 0.8.0's `TabVariant::Folder` hovers with a
      button token the same way, an inset fill in `tokens.secondary`
      (gpui-component 0.8.0 `tab/tab.rs:1012`), which the connector maps from
      `button.background_color` (native-theme-gpui `src/colors.rs:205`), so
      `tab.hover_background` reaches neither; the gpui showcase's Layout page
      shows the Folder bar, its Widget Info noting the hover so.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `TabVariant::Outline` hovers with
      `tokens.secondary_hover` (gpui-component 0.9.1 `src/tab/tab.rs:233`), and
      `TabVariant::Folder`'s hover is the inset fill in `tokens.secondary` (`:1015`).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* a `TabBar` takes no hover of the
      caller's; `widgets::TabBar` draws the theme's own.
- [ ] [wish] (backlog 3260) a styled `Theme` scrollbar-style override honoured by `base_theme()`
      (would make the connector's re-apply observer unnecessary)
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `base_theme()` builds the Base layer's
      scrollbar styles anew from the theme's colours and radius (gpui-component 0.9.1
      `src/theme/mod.rs:412-465`, the styles at `:420-459`), and `sync_base` replaces
      any style written onto the Base global (`:479-481`).
- [ ] [toolkit] (backlog 3290) `Theme.shadow` honoured beyond `Button`; `tokens.shadow` consumed
      M8 T21 fix round 1 (2026-10-17), the duplicate rule: the lines of the entry
      "**`Theme::shadow` has one reader.**" (*native-theme-gpui connector*,
      *Follow-ups from the v0.5.9 showcase and contract work*; 6faef5b2):
      **`Theme::shadow` has one reader.** The connector sets it from
      `border.shadow_enabled` (`lib.rs:358`); gpui-component reads it only at
      `button/button.rs:612`, for a `ButtonVariant::Custom` built with
      `.shadow(true)`. The semantic shadow tokens it feeds have no reader
      outside `theme/`. So the platform's shadow preference reaches nothing
      an application builds by default. Found 2026-09-22 from eleven panels
      that listed it as theme config.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: `Theme::shadow`'s one reader
      outside `theme/` is gpui-component 0.8.1 `button/button.rs:680` (0.8.0 `:666`),
      and neither gpui-component nor gpui-base reads `tokens.shadow` outside `theme/`.
      *GPUI Kit 0.9.1 (2026-11-17):* still so, at the same lines; `Theme::shadow`'s one
      reader outside `theme/` is gpui-component 0.9.1 `src/button/button.rs:680`, and
      neither gpui-component nor gpui-base reads `tokens.shadow` outside `theme/`.
      *GPUI Kit 1.0.0 (0.8.3, read 2026-12-15):* the dialog part is settled: `Dialog` sets `.shadow(dialog_shadow(..))`
      before `.refine_style(&self.style)` (gpui-component 1.0.0 `src/dialog/dialog.rs`), so a caller's shadow, an
      empty one too, wins, and the connector's `geometry::dialog` sets the stated one (rationale M6, D16);
      `popover_style` is unchanged, so the rest stays.
      *gpui round 26 (2026-12-24):* the connector's `PartFrame` draws a part's stated shadow layers (tests
      `every_preset_maps_with_two_shadow_layers_on_every_panel_and_the_tooltip`,
      `kde_shadows_within_one_step_of_the_formula`). Left: `Theme::shadow` still has its one reader in
      gpui-component, for gpui-component's own widgets.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The shadow switch has one reader, `button.rs`; the connector's own widgets draw the
      theme's shadows.
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so: `Theme::shadow` is read in `src/button/button.rs` alone,
      and `tokens.shadow` nowhere outside `src/theme/`, in gpui-component and in gpui-base. limits.md: L168.
- [ ] [toolkit] (backlog 3311) a disabled `Button` should read the platform's disabled colours.
      `ButtonVariant::disabled` (`button/button.rs:1273-1284`) derives the
      whole state by multiplying: the variant's own token at 0.15 for the
      fill, `muted_foreground` at 0.5 for the text. native-theme models
      `button.disabled_background`, `button.disabled_text_color` and
      `button.disabled_opacity` (the last inheriting
      `defaults.disabled_opacity`), every platform states them, and upstream
      reads none of the three. Found 2026-09-22 while auditing the showcase's
      "Not themeable" notes, which had said "hardcoded 0.5" -- the wrong
      number for the fill and the wrong story for the text. Since the
      disabled rule of 2026-09-28 (`docs/platform-facts.md` §2.1.6: the
      disabled colours and `disabled_opacity`, one of them an identity in the
      data) the same holds for `Input`, `Select` and every other
      gpui-component control with a disabled state: nothing reaches its
      opacity, so on adwaita (0.5) a disabled gpui-component control is not
      faded as libadwaita fades it. The connector's `widgets::Checkbox`,
      `Radio`, `Switch` and `Slider` apply both.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: `ButtonVariant::disabled` is
      gpui-component 0.8.1 `button/button.rs:1353-1364` (0.8.0 `:1339-1350`), the fill
      the variant's own token at 0.15 and the text `muted_foreground` at 0.5.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `ButtonVariant::disabled` is
      gpui-component 0.9.1 `src/button/button.rs:1358-1369`, the fill the variant's own
      token at 0.15 and the text `muted_foreground` at 0.5.
      *gpui round 26 (2026-12-24):* `widgets::Button` fades a disabled button by `button.disabled_opacity` over
      its disabled colours (test `a_disabled_button_fades_by_its_opacity`, `widgets/tests/button.rs`,
      f0441a2d4), and `widgets::TextField` fades a disabled field once as a whole
      (`a_disabled_field_is_faded_once_as_a_whole`, GPUI Fast only). Left: gpui-component's own `Button`,
      `Input`, `Select` and its other controls keep upstream's disabled rule; no limits.md row records it apart
      from this entry.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* at GPUI Kit 1.2.0 gpui-component draws its
      disabled controls at one strength, `DISABLED_OPACITY` 0.5 (`src/styled.rs`; the button's fill was at 0.15,
      `ButtonVariant::disabled`). It is a constant still, not the theme's `disabled_opacity` or its `DISABLED`
      colours. A `Button` lays the caller's style over it, which `geometry::button_disabled` uses, and a `Select` and
      a `Combobox` take a caller's opacity. The connector's own `Button`, `Checkbox`, `Radio`, `Switch`, `Slider` and
      `TextField` read the theme's. limits.md: "The kit's own widgets (unit P10, 2027-01-01)".
- [ ] [toolkit] (backlog 3370) a `PopupMenu` item style hook; a `Button::tooltip` style hook
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1's `PopupMenu` builds
      each item in its private `render_item` (`src/menu/popup_menu.rs:1310-1317`), and
      `Button::tooltip` takes text only (`src/button/button.rs:407-410`), from which the
      button builds its `Tooltip` (`:906`).
      *gpui round 26 (2026-12-24):* `widgets::Menu` lays its rows from the theme (`widgets/tests/menu.rs`), and
      `widgets::Tooltip` and `hosted_tooltip` draw a tooltip's frame and its delays (test
      `the_second_tooltip_comes_after_20_ms_within_2000_and_after_700_beyond`, `widgets/tests/tooltips.rs`).
      Left: gpui-component's own `PopupMenu` items and `Button::tooltip` have no style hook; limits.md's L22 and
      L170 name this entry for it.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* still so in gpui-component 1.2.0.
      `PopupMenu::render_item` is private, its rows are 1.25 and 1.625 rem high by constants (`src/menu/`), and
      `Button::tooltip` takes a text with a place and a delay, no style. `widgets::Menu`, `widgets::Tooltip` and
      `hosted_tooltip` draw the theme's. limits.md: L22, L170.
- [ ] [wish] (backlog 3383) public base-palette fields on `ThemeConfigColors` (`red` … `cyan_light`, `schema.rs:657-668`)
      *GPUI Kit 0.9.1 (2026-11-17):* still so; the base-palette fields of gpui-component
      0.9.1's `ThemeConfigColors` are private, `src/theme/schema.rs:657-691` (`blue` …
      `yellow_light`; `cyan_light` at `:668`, `red` at `:682`).
- [ ] [toolkit] (backlog 3387) internal scrollbars reserve no gutter where the platform's scrollbars
      are not overlays. Each of these attaches `.vertical_scrollbar` or
      `.overflow_y_scrollbar`, which lays a `ScrollbarLayer` over the scroll
      area's right edge (`scroll/scrollable.rs:19-29`): the Settings page body
      (`setting/page.rs:248`, which reserves only its own `px_4`), `Dialog`
      (`dialog/dialog.rs:669`), `Sheet` (`sheet.rs:215`), `PopupMenu`
      (`menu/popup_menu.rs:1504`), `MessageScroller`
      (`message_scroller.rs:394`), `Sidebar` (`sidebar/mod.rs:470`) and `Tree`
      (`tree.rs:111`). kde-breeze's always-visible groove is 21px, so it covers
      content there. The showcase pads each `SettingGroup` by the groove width
      (`geometry::scrollbar_gutter`), which works only because a group applies
      the caller's refinement last (`setting/group.rs:112`); the page body
      takes no refinement.
      *GPUI Kit 0.7.3 (2026-10-14):* the Settings page body no longer pads the
      list: each group's row is wrapped in a div carrying that `px_4`, inside
      the list's clip, so focus rings can reach past the group's edges
      (`setting/page.rs:239-243`; the scrollbar at `:255`). The 21px groove
      still covers the row's right edge, so the gutter is still needed.
      M9a T20 (2026-10-18): the showcase's `Tree` rows keep clear of it as
      its List rows do since ee836dc1: each row's `ListItem` takes a right
      margin of the groove's width where the theme's scrollbar is no overlay
      (`demo::list_row_item`, `list_gutter`), a workaround of the
      showcase's, which the rows' Widget Info names; gpui-component 0.7.3
      still lays the Tree's bar over its rows (`tree.rs:119`,
      `vertical_scrollbar`).
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still so. The Settings page body's padded
      row is `setting/page.rs:241-245`, its scrollbar `:257`; the `Tree` lays
      its bar over its rows at `tree.rs:132`, the rows now in a `ScrollBounce`.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so. `scroll/scrollable.rs:19-29` is
      unchanged, the `Dialog` attaches its bar at `dialog/dialog.rs:830` and the
      `Sheet` at `sheet.rs:222` (0.8.0 `:773`, `:215`), and 0.8.1's `Scrollable`, now
      a flex column (`scroll/scrollable.rs:203-207`), still lays the bar over the area
      (`:221`).
      *Issue #4 (0.7.1):* kde-breeze's track is transparent (#00000000, Breeze paints
      none), so the content under the 21 px bar shows through; the thumb and the bar's
      hit area still lie over it, so the gutter is still needed.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1's
      `src/scroll/scrollable.rs` is unchanged (`:19-29`; the flex column `:203-207`, the
      bar laid over the area `:221`), and the bar is attached by the Settings page body
      (`src/setting/page.rs:315`, its padded row `:301-303`), `Dialog`
      (`src/dialog/dialog.rs:830`), `Sheet` (`src/sheet.rs:224`), `PopupMenu`
      (`src/menu/popup_menu.rs:1655`), `MessageScroller`
      (`src/message_scroller.rs:442`), `Sidebar` (`src/sidebar/mod.rs:481`) and `Tree`
      (`src/tree.rs:132`); a group applies the caller's refinement last
      (`src/setting/group.rs:148`).
      *gpui round 26 (2026-12-24):* the connector's `widgets::ScrollBars` stand beside the content where the
      theme's bar is no overlay (test `the_bar_stands_beside_or_over_the_content`, d110bf59c), and the dialog,
      the menu and the side bar are the connector's own. Left: `MessageScroller`, `Tree`, `Command` and
      `Settings` keep gpui-base's bar over their content (README *Limits*).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The tree, the settings page and the message scroller lay the bar over their content,
      and no setting for it was found; the connector's own views stand the bar beside it.
      *2027-01-01 (unit P10 of 0.8.4):* a way round was there for three of the four. The rows of a `Tree` (a margin of
      their `ListItem`), the groups of `Settings` (a padding) and the rows of a `MessageScroller` (`with_row_style`,
      `with_list_style`) can be kept clear of the bar with `geometry::scrollbar_gutter`, as the showcase does. Left is
      `Command`: its list takes no style (`src/command/state.rs`). None of the four gives the bar a place beside its
      content. limits.md: "The kit's own widgets (unit P10, 2027-01-01)".
- [ ] [toolkit] (backlog 3432) a right-clicked `Tree` row shows the hover text colour without the
      hover fill: gpui-component 0.7.3 marks the row right-clicked after the
      application's `render_item` closure built it
      (`.secondary_selected(entry_state.is_right_clicked())`, `tree.rs:90-92`),
      and hands the closure the selection alone (`tree.rs:89`); `TreeState`
      keeps the right-clicked row in a private field (gpui-base 0.7.3
      `tree.rs:196`, `right_clicked_ix`) with no public reader. A right-clicked
      `ListItem` draws no hover fill (`list/list_item.rs:190`, `:227-233`),
      while the showcase's label, which cannot know, still takes
      `list.hover_text_color` under the pointer (`demo::tree_row`). Upstream: the
      closure given `TreeEntryState`, or a public reader on `TreeState`. Found by
      M9a T18's review (2026-10-18).
      M9a final fix (2026-10-18): the showcase's label cannot know only
      through gpui-component's `Tree`. gpui-base 0.7.3's own `Tree` hands its
      `item` closure the whole `TreeEntryState` (`tree.rs:188`, `RenderItem`,
      built at `:458`), whose `is_right_clicked` is public (`:183`);
      gpui-component's wrapper forwards `is_selected()` alone (`tree.rs:89`),
      so the upstream fix is that one argument. The showcase, which names
      `gpui_base` already (`demo.rs`, `host.rs`), could build its Tree on
      `gpui_base::Tree` instead, at the cost of re-adding what the wrapper
      adds: the disabled, selected and right-clicked marks (gpui-component
      `tree.rs:90-92`), the context menu (`:96`) and the scrollbar (`:119`).
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still so. gpui-component's wrapper hands
      `render_item` the selection alone (`tree.rs:98`) and marks the row after
      it (`:99-101`); its context menu is `:105` and its scrollbar `:132`.
      gpui-base's `Tree` is unchanged at `tree.rs:183`, `:188`, `:196` and
      `:458`, and `list/list_item.rs:190`, `:227-233` are unchanged.
      *GPUI Kit 0.9.1 (2026-11-17):* still so, at the same lines; gpui-component 0.9.1's
      wrapper hands `render_item` the selection alone (`src/tree.rs:98`) and marks the
      row after it (`:99-101`), its context menu is `:105`, its scrollbar `:132`, and
      its `src/list/list_item.rs:190`, `:227-233` hold; gpui-base 0.9.1's `Tree` keeps
      `src/tree.rs:183`, `:188`, `:196` and `:458`.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* with `widgets` the connector's own row
      shows the right press (unit S2). Without them `TreeState` does not tell which row was right-clicked.
- [ ] [wish] (backlog 3464) element hooks on the surfaces upstream builds itself, so an
      application can attach an id, a hover handler or a debug selector to
      them (found 2026-09-23 by v0.5.9 Task 12). A `SettingGroup` is not an
      element: it is rendered inside the page's `list` (`setting/page.rs:230-248`),
      its `render` is `pub(crate)` (`setting/group.rs:79`), and its `Styled`
      reaches only the `GroupBox` style (`group_box.rs:143`). A `Dialog`'s
      surface, padding and close button are built around the caller's title
      and content (`dialog/dialog.rs:608-725`), and so are a `Sheet`'s title
      row, padding and close button (`sheet.rs:167-245`). The showcase can
      therefore report a SettingGroup only through its enclosing `Settings`,
      and a Dialog or Sheet only on the title and content it passes in; the
      rest of each surface shows no info, which their notes say.
      *GPUI Kit 0.7.3 (2026-10-14):* a `SettingGroup` now renders inside a
      padded div the page's `list` builds for it (`setting/page.rs:237-251`),
      and a `Dialog`'s surface is built at `dialog/dialog.rs:716-802` and then
      wrapped for its entrance animation (`:803-841`); neither offers a hook.
      `sheet.rs` is unchanged.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still no hook. The padded div round a
      `SettingGroup` is `setting/page.rs:239-253`; a `Dialog`'s surface is
      built at `dialog/dialog.rs:718-804` and wrapped for its entrance at
      `:805-843`; `sheet.rs` and `setting/group.rs` are unchanged.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still no hook. A `Dialog`'s surface is built
      at gpui-component 0.8.1 `dialog/dialog.rs:775-861` and then given the closing
      shield (`:862-891`), its opacity and shadow (`:892-893`) and the FadeSlide
      wrapper (`:895-907`), no longer a gpui animation; a `Sheet`'s title row, padding
      and close button are `sheet.rs:174-252` (0.8.0 `:167-245`); `setting/page.rs`
      and `setting/group.rs` are unchanged.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; no hook. A `Dialog`'s surface is built at
      gpui-component 0.9.1 `src/dialog/dialog.rs:775-862` and then given the closing
      shield (`:863-892`), its opacity and shadow (`:893-894`) and the FadeSlide wrapper
      (`:896-908`); a `Sheet`'s title row, padding and close button are
      `src/sheet.rs:175-254`; the padded div round a `SettingGroup` is
      `src/setting/page.rs:297-311`, its `render` is `pub(crate)`
      (`src/setting/group.rs:114`), and its `Styled` reaches only the `GroupBox` style
      (`src/group_box.rs:154`).
- [ ] [wish] (backlog 3499) **GPUI Kit, from issue #4**
      (`docs/issues/0004_kde-hand-overrides-rationale.md` §4.6, §4.7, §5.1; 2026-11-13).
      Four requests, drafted for GPUI Kit's tracker in
      `docs/issues/0004_kde-hand-overrides-upstream-requests.md`, with their sources;
      none is posted without the maintainer's approval. (1) A table's scroll bar box
      takes the themed track width, as every other scroll host does: gpui-component
      0.9.1 sizes it with the fixed 16 px `Scrollbar::width()`, so under a theme with a
      wider track (Breeze's is 21 px) the bar in a table is clipped, its thumb off
      centre; gpui-base would have to make the themed width readable. The gpui README's
      limits give the workaround, an overlay with `scrollbar.groove_width` 16. (2) A
      selected cell's overlay is painted behind the cell's content, or gets a token of
      its own: in cell-selection mode `table_active` is laid over a selected cell, so
      the opaque native selection the connector restores hides the cell's text. (3) A
      colour a `ThemeConfig` states is not capped, or the cap can be turned off:
      applying a config caps `selection` at alpha 0.3 and `list_active` and
      `table_active` at 0.2; the connector writes the native colours back after every
      rebuild meanwhile. (4) The band outside a focused element is drawn only for a
      focus from the keyboard, which GPUI can tell (`Window::last_input_was_keyboard`);
      a text input keeps its tinted border on any focus, and a button's and a check
      box's border tint is keyboard-only too, as Breeze draws them
      (`docs/platform-facts.md:1108-1110`). Until then the connector switches the band
      per focus where the theme says keyboard only (`defaults.focus_ring_keyboard_only`,
      0.7.2), on for a focus that followed a key (a plugin of `Root`: `lib.rs`,
      `FocusBand`); a `Tab`'s and a `Slider`'s own rings stay (gpui-component 0.10.0).
      See also *the focus ring's width* above, and
      *KDE: what a Qt application under Breeze shows that native-theme does not
      (issue #4)*, "KDE values that wait for a connector design", (1).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; written at 0.9.1 (2026-11-13), its lines
      unchanged.
      *2026-11-17:* none sent yet; the maintainer sends them when he has the time. The
      reply to issue #4 for 0.7.1 does not promise them: it says the table's bar is
      gpui-component's to fix and that its ring cannot yet tell keyboard focus.
      *GPUI Kit 0.10.0 (2026-11-18):* request (4) is met for one element: the `Tab`
      now draws its ring, `ring` as a 2 px inset, on keyboard focus only
      (`focus_visible`, gpui-component 0.10.0 `src/tab/tab.rs:962-973`), and so does
      the connector's `widgets::TabBar`, in the theme's ring colour and width.
      `focus_ring_style`, the 3 px band of `ring` at alpha 0.5 the other widgets
      draw, does not: it still shows on any focus, and the request stands for it
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, §1.5 and T4).
      *2026-11-20, the maintainer:* not sent for now. GPUI Kit is in active development,
      and these can wait; they are sent later, with his approval. Re-checked against
      gpui-component and gpui-base 0.10.0 the same day: all four still hold, each 0.9.1
      citation says what the draft claims, and 0.10.0 adds nothing that would replace
      the connector's colour write-back (request 3) or its `FocusBand` plugin (request
      4). The drafts cite 0.10.0's lines since that day.
      *Issue #4's leftovers (0.7.2, 2026-11-20, e7bc44b8):* unsent, beside the four:
      gpui-component's own widgets have no receiver for what 0.7.2 adds
      (`docs/issues/0004_kde-leftovers-rationale.md` E14): `PopupMenu` (the item's
      outline, the pressed item, the geometry), `AppMenuBar` (the bar's and the titles'
      fills, the titles' padding), `ListItem` and `DataTable` (the row's outline, the
      header's separators), `Slider` (the handle's outline) and `Select` (the open
      fill). Drafted when the maintainer sends them.
      *GPUI Kit 0.13.0 (2026-12-09):* request (3) is met for `selection` and open for
      `list_active` and `table_active`: a stated `selection.background` is used as
      given, only the fallback derived from `primary` is capped at 0.3, and
      `list_active` and `table_active` are still capped at 0.2 (gpui-component 0.13.0
      `src/theme/schema.rs`, `:1056-1067` and `:1068-1078`). The connector writes back
      only those two since 0.8.2 (`connectors/native-theme-gpui/src/colors.rs`,
      `CappedNatives`). Request (4) is met for five controls: `Button`, `Toggle`,
      `Checkbox`, `Radio` and `Switch` draw their focus look only while the focus is
      theirs and the last input was the keyboard (`is_focus_visible`, `pub(crate)`,
      `src/styled.rs:248-257`); text fields, `Select` and `Combobox` still ring on any
      focus (`src/select.rs:600-603`, `src/combobox.rs:1048-1051`), so `FocusBand`
      stays. For those five it is replaced by the request in *gpui: the focus look of
      upstream's five controls* below.
      *gpui round 26 (2026-12-24):* (4), the keyboard-only band, is the connector's `FocusBand` plugin and its
      widgets' rings; (1) to (3) stand worked round in the connector (the table's bar, the cell overlay, the
      colour write-back), not verified in this round. Left: the four requests, unsent.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* read at gpui-component 1.2.0. (1) still
      so: the table's bar stands in a box of `Scrollbar::width()`, 16 px (`src/table/state.rs`,
      `render_vertical_scrollbar`). (2) still so: the fill of a selected cell is a child after the cell's content
      (`render_cell_selection`). (3) still so for `list_active` and `table_active` (`src/theme/schema.rs`,
      `clamp_alpha` at 0.2); a stated `selection` is kept. (4) met for `Button`, `Toggle`, `Checkbox`, `Radio` and
      `Switch`; `Input`, `Select`, `Combobox`, the number field, the date picker and `DataTable` still show the ring
      on any focus. Each is worked round in the connector, so nothing shipped is wrong without them. limits.md: L22 to
      L25.
- [ ] [toolkit] (backlog 3564) gpui-component: a hover style, fill and border, for the
      trigger of `Select` and `Combobox` (0.10.0 `select.rs:578-597`,
      `combobox.rs:1025-1042`); until then `combo_box.hover_background` and
      `combo_box.hover_border_color` reach no gpui widget and the showcase lays them over
      its triggers (`demo::combo_surface`).
      *gpui round 26 (2026-12-24):* `widgets::DropDown` draws its trigger as `combo_box.field` per state, the
      hover included (`widgets/drop_down.rs`; test `the_trigger_is_the_field_part_with_its_arrow_column`,
      `widgets/tests/drop_down.rs`, 52fa28240, at rest, disabled and open). Left: no test asserts the trigger's
      hovered fill and line; gpui-component's own `Select` and `Combobox` triggers have no hover style
      (limits.md's L24 names this entry for it).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. Neither `select.rs` nor `combobox.rs` has a hover style; `widgets::DropDown` has one.
      *2027-01-01 (unit P10 of 0.8.4):* the test is written, not compiled:
      `the_field_under_the_pointer_is_the_hovered_one` (`widgets/tests/drop_down.rs`), its fill and its line in both
      schemes. limits.md: L24.

#### native-theme-iced: the same audit (found 2026-09-20, fixed in v0.5.9)

The gpui connector's state tokens were audited against the native field of the
widget that reads them, and `accent` was wrong. The iced connector's output was
then read the same way — every reader of every slot `to_theme` writes, found by
grepping the `iced_widget-0.14.2` catalogs — and the same defect class was
there. The last two items below are the ones the repository's own
`connector-parity-checker` reports, because they are public-surface and
feature-table differences rather than slot semantics. All of it is scheduled
into v0.5.9 by the standing rule that a
pre-1.0 release fixes the bugs found during it; the design is in
`docs/archive/todo_v0.5.9_theme-contracts-{rationale,spec}.md` and the citations stay
here so the work is not re-derived.

All nine are closed in v0.5.9. iced's palette has six colours, so most of them
could not be fixed *in* the palette: the fix is `native_theme_iced::styles`, one
function per widget, and the palette default stays what iced derives. An
application that wants the platform's value for these roles passes the style
function; the showcase does so for every widget it renders, and a source-level
test (`styles_cover_every_widget_shown`) keeps it that way.

What is still open on the iced side:

- [ ] [toolkit] (backlog 3622) iced_aw 0.14.1 defects found by the showcase self-tests, worth filing:
      `ContextMenu::operate` hands the open popup the underlay's layout
      (`context_menu.rs:176-200`), which panics any `iced_test` selector
      while a menu is open; `SelectionList::operate` reports its rows in
      list-local coordinates (`selection_list/list.rs:280-310`);
      `Tabs::operate` never visits its own tab bar (`tabs.rs:601-621`).
      `Spinner` has no `Style`, `Catalog` or setter — `styles::aw::spinner`
      styles a wrapping container instead.
      `TabBar` and `Sidebar` test the pointer before the selection
      (`tab_bar.rs:589-595`, `sidebar/sidebar.rs:980-986`) and `Status::Hovered`
      carries no selected flag, so a hovered *selected* tab loses its selected
      look and no style function can prevent it (`SelectionList` tests the
      selection first and is fine).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):*
      `iced_aw`'s own code; the ways round are in the showcase. The same fault, one entry: pending (584) iced_aw's
      operate. `ContextMenu::operate`'s panic is upstream's issue 424 (https://github.com/iced-rs/iced_aw/issues/424,
      closed 2026-05-22), fixed in no release this workspace uses (0.14.1).
- [ ] [toolkit] (backlog 3635) File upstream iced_aw issue: Card close button ignores the caller's
      class. `Card::on_close` styles its button with a closure that reads
      `<Theme as Catalog>::default()` rather than the card's `class`
      (iced_aw 0.14.1 `widget/card.rs:193-206`), and an iced button draws its
      content in its own style's `text_color`, ignoring the `close_color` the
      card hands it at `widget/card.rs:942-948` (iced_widget 0.14.2
      `button.rs:368`, `:401-407`). The default class is `primary`, white
      (`style/card.rs:78-80`, `:141-149`), so `card::Style::close_color` never
      reaches the icon. The connector lists it as `UNREACHABLE` and the iced
      showcase dismisses its card with its own button; both go once upstream
      reads the card's class. Tried (iced round 62, 2026-12-26): the
      connector's style is the card's class, which the button's closure does
      not read, and a card of our own would copy an `iced_aw` widget for one
      glyph's colour; the README's advice (`widgets::close_button` in the
      card's head) gives the themed look. The options and the decision:
      docs/issues/iced-aw-upstream_card-close-button-class-rationale.md; the
      upstream draft beside it, not posted. Closed when iced_aw's close
      button reads the card's class.

#### Research

- [ ] [measure 0.8.5] (backlog 3649) `ios-13`'s and `material-3`'s pairs, as the 0.8.4 entry above; material-3's
      `tab.active_text_color` on `tab.active_background` named there. Crate: native-theme; size S; checked: as the
      0.8.4 entry; release in the sorting: 0.8.5.

- [ ] [error 0.8.5] (backlog 3737) ios-13's segmented track: the window's colour where iOS draws
      `tertiarySystemFill`, #7676801f / #7676803d, with no outline and radius 8 (ios.md 108).

- [ ] [wish] (backlog 3851) Widen the captured screenshot tabs: every capture passes `--tab buttons`
      (`scripts/generate_screenshots_gpui.sh:70`, `screenshots.yml`), so the
      InputGroup, Empty, Carousel, code-editor and Markdown sections never
      appear in an artefact. Since 2026-09-28 every capture passes
      `--tab basic`, the Basic page all three showcases draw alike, so
      that the captures compare; those sections still appear in none.
      Since M8 T12 (7e450822) the tab is passed in one place,
      `capture_showcases` in `scripts/capture_window.sh`.
- [ ] [wish] (backlog 3859) Re-verify the upstream `file:line` citations in this file,
      `docs/todo_gpui-full-theme.md` and `ROADMAP.md`, which are still
      0.6.0-era; four are known stale at 0.6.4 (`popup_menu.rs:749` — fixed in
      the gap analysis, `button.rs:360`, `switch.rs:136-146`,
      `checkbox.rs:195-199`).
      M8 T21 fix round 1 (2026-10-17): a mechanical check of such citations is
      *gpui: a citation gate for the connector's doc comments*, "The
      showcase's citations are checked by gates".
      *2026-10-27 (G4, the v0.7.0 doc audit):* ROADMAP.md's upstream list is
      re-cited at gpui-component 0.8.1 (G4 Task 6); the citations of this file
      and `docs/todo_gpui-full-theme.md` older than that stay to re-verify.

#### Follow-ups from the v0.5.9 showcase and contract work

- [ ] [wish] (backlog 3873) **Open question for the maintainer, carried out of the archived Widget
      Info rationale (§6, question 2):** the panel displays the citation
      beside the swatch — `text: link #2a7ab0 (button.rs:993)`. It is what
      makes a claim checkable by a reader and not only by a test, but it is
      also four widgets' worth of line numbers in a hover panel. Keep it, or
      keep the citation in the source and show only `text: link #2a7ab0`?
      The other three questions in that section answered themselves: the
      work landed on the v0.5.9 branch, the six Button variants' field names
      were corrected by the citation pass, and `Command` has a real demo.
##### What the audit turned up that is ours to fix

Each of these is a real route the connector or the model does not take. They
are listed separately from the notes because correcting a note only records
the gap — closing it is a change, and each wants its own decision.

- [ ] [error 0.8.5] (backlog 4220) material-3's and ios-13's sidebar width: both unstated, as `[error 0.8.4]
      (backlog 4220)` says.
- [ ] [wish] (backlog 4321) **Reference — how a theme colour reaches a gpui-component widget.**
      Eight routes, seven of which defeat a search for the field's own name,
      and the thing the next audit of this kind will need first:
      `cx.theme().field`; `self.tokens.field` inside the `Theme` impl
      (`theme/mod.rs`, the scrollbars); `cx.theme().tokens.<group>` — a
      *token group*, not a colour, so `tokens.button_hover.into()` and
      `tokens.primary_hover.background` both carry `button_hover` and
      `primary_hover` past a search for a flat field;
      `cx.theme().semantic_tokens().colors.field` (`bubble.rs`); a rename in
      the semantic layer (`danger` → `destructive`, `theme/mod.rs:428`); a
      value written across to gpui-base as data (the scrollbar and resizable
      settings); a mode-switching accessor (`input_background()`, which is
      what `input_style` returns and why a "trigger bg" claim cites
      `theme/mod.rs:383` and not `input/input.rs:105`); and plain
      inheritance, where the widget sets nothing and takes `Root`'s.
      Two corollaries, both paid for: several widgets read **nothing** and
      delegate entirely (`clipboard.rs`, `hover_card.rs`,
      `menu/context_menu.rs`, `popover.rs`, `text/text_view.rs`,
      `menu/app_menu_bar.rs`, `dialog/alert_dialog.rs`, `pagination.rs`), so
      the file that names the widget is not the file that paints it; and a
      citation proposed from a crate-wide search was plausible-but-wrong five
      times out of five — it is a lead to read, never an answer to accept.
- [ ] [wish] (backlog 4343) Port `scripts/check_widget_coverage.py` to a `#[test]`, as the Widget
      Info citation check was. A gate that has to be invoked can be skipped;
      one that runs under `cargo test` cannot, and the objection that a test
      cannot reach `cargo metadata` turned out to be false — a test runs
      after the build and can call cargo itself (1007 packages resolved in
      under a second, `src/showcase.rs`). Not a straight copy of that port:
      this one reads **three** toolkits and needs the iced manifest with
      `--features iced_aw`, so it does not belong in the gpui connector's
      tests — it wants splitting per connector or a shared home. It also
      parses TOML, so it needs a `toml` dev-dependency, which the citation
      check did not. It works today, so this is tidying, not a fix.
      `scripts/generate_gifs_spinners.py` is deliberately **not** included: it is
      release tooling a human runs, not a gate, and nothing can silently
      skip it because its output is the screenshots the asset stamp checks.
- [ ] [wish] (backlog 4357) Split the showcases into modules: `showcase-gpui.rs` and
      `showcase-iced.rs` are several thousand lines each after gaining every
      widget and their self-tests. The gpui half is done: the example is
      `examples/showcase-gpui/`, a module tree (ab3f7d6). `showcase-iced.rs`
      remains one file.
- [ ] [wish] (backlog 4375) The repository's PreToolUse hook refuses `panic!` in files under
      `examples/`, although the project's rule exempts examples and tests by
      path; align the hook with the rule.
- [ ] [wish] (backlog 4378) Run each showcase once with `XDG_CONFIG_HOME` pointing at an empty
      directory before a release. Both defects the gpui self-tests found (the
      overlay layers never mounted; the mode selector dead when no theme can
      be read) sat on paths a configured desktop never takes.
- [ ] [wish] (backlog 4392) **The iced showcase: per-instance Widget Info.** The gpui showcase now
      builds every widget through a helper that attaches a `WidgetInfo` and
      shows the innermost hovered instance's info in an inspector (the v0.5.9
      showcase-app work, [spec](archive/todo_v0.5.9_showcase-app-spec.md)
      §3–§5); the iced showcase still builds one info string per demo block
      (`widget_tooltip`, `showcase-iced.rs`), with three of the four sections
      `WidgetInfo::to_text` writes and no citation per colour. Rationale D13
      put it out of scope and filed it for later. iced has no chrome widgets
      to promote, so this is the info half only: decide how an iced
      showcase can tell which instance is innermost under the pointer, and
      whether the citation gates in `src/showcase.rs` can be shared or need
      an iced twin. The egui showcase generates its info from its connector's
      manifest (`connectors/native-theme-egui/mapping.toml`, its spec's
      §10.4), which is the question this entry leaves to decide: whether an
      iced info can be generated the same way from the iced contract's rows.
      M9b T3 (2026-10-21, 9f8f89e2, b3d5a8ca): the generation question is
      answered, yes: the iced contract's colour-leaf walk was exported as
      `contract-leaves.toml`, and on the 0.8.0 model its colour-home walk is
      exported as `connectors/native-theme-iced/contract-homes.toml` (per
      colour home the rows it moves, under which statuses and in which
      platform combinations, and the 0.7.2 leaves it holds), which replaced
      it; the showcase's Widget Info reads a listed element's colour routes
      from it; the colours the showcase draws itself keep routes by hand, each
      naming the function and the homes a test states. The innermost-instance half stays
      open: iced's widget tree offers no hover walk (`iced_selector` sees only
      `operate` implementors), so the half an iced showcase can give is the
      hovered element's identity (M9b T7), not the innermost instance under
      the pointer.

- [ ] [wish] (backlog 4540) **A machine-readable platform-facts.** The documented-sizes gate
      (`native-theme/src/presets/documented_sizes.rs`) copies each value it
      checks by hand from `docs/platform-facts.md` and cites the line; a
      companion test checks that each row's section has the rows it names,
      but not that the number is the one written there. With the facts in a
      structured form (per platform, per field, the value, its context and
      its source), every native value — not only padding and the toolbar —
      could be gated, and the Markdown tables generated from it.
      *OS-version axis (2026-10-11, M1-T5-01 in
      `docs/archive/todo_v0.7.0_code-review-findings.md`):* a fact is keyed by platform and
      OS version, since a platform's next generation (`macos-tahoe` beside
      `macos-monterey`, two Material presets) differs from the last by version,
      not by cell. Until then a version-tagged cell gives each value to its
      version's preset (platform-facts.md, Conventions) and the gate keys its
      rows by preset; the ruling settles the conflict between a Tahoe value
      in Sonoma's cell and the one-number cell rule. The gate's hand tables
      hold 95 padding rows (19 widgets × 5 presets, 90 of them `row()`
      calls) and 90 field rows; on 2026-10-11, after the `-live` presets
      went, 602 `platform-facts.md:N` citations sit outside `docs/archive/`
      (the review counted 776). The migration (a schema for the seven kinds
      of cell, section by section as M2 verifies them) gets its own
      rationale, spec and plan after M2.
- [ ] [wish] (backlog 4572) **Loose ends of the v0.5.9 unstated-sizes plan** (from its reviews):
      - The seams test `input_select_and_combobox_draw_the_stated_padding`
        measures the left side only: top and bottom are invisible under
        `items_center` at a fixed height, and the right side is the suffix
        and caret exception. No test measures the Textarea's drawn inset.
        *Since the final review:* `an_input_without_a_suffix_draws_the_stated_right_padding`
        measures an Input's right side, and `a_textarea_draws_no_padding`
        the Textarea's inset, each as the size the padding adds, since
        neither side has a child to measure it by.
      - The NavItem's icon expression could not be extracted whole into a
        `pub(crate)` helper: `every_widget_reports_itself` has no exemption
        for a part whose caller reports it. The test checks the helper
        NavItem calls (`nav_icon_sized`), and the rail check measures the
        result, so a NavItem that bypassed the helper would be caught by the
        rail check alone.
      - Under the `default` theme, the Icon Sizes cells carry no per-cell
        caveat for unsourced sizes: the showcase keeps `default_label`, not
        the system preset's key. The section's general line still applies.
        *Fixed since the final review:* the showcase keeps the key too
        (`default_preset`), and the cells take the caveat of the preset
        `default` is built on.
      - The status bar carries two debug-selector probes, an
        environment-text wrapper and an empty middle box, so the tests can
        measure its content. Task 6's new status-bar tests allow one device
        pixel, half a logical pixel at the test window's scale factor of 2
        (gpui-pre platform/test/window.rs:129).

#### Upstream PR to gpui

- [ ] [wish] (backlog 4601) PR: add `Window::screenshot()` API to gpui — gpui has no public way to
      capture the rendered framebuffer. The underlying blade-graphics backend
      has `copy_texture_to_buffer()` but gpui doesn't expose it. A public
      `screenshot()` method would enable headless CI screenshot capture on all
      platforms (like iced's `--screenshot` flag). Without this, the gpui
      showcase captures itself through OS tools on macOS (`screencapture -l`)
      and Windows (`BitBlt` on its own window), which the screenshots
      workflow runs, and Linux screenshots need external spectacle capture.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* at gpui-pre 0.3.9 and gpui-fast 0.1.10 a window
      renders to an image only through the test-support `render_to_image`
      (gpui-pre `src/window.rs:2871`, gpui-fast `src/window.rs:2915`, both
      `#[cfg(any(test, feature = "test-support"))]`). The showcases capture
      through `tools/showcase-support`'s `capture::FrameCapture` on macOS and
      Windows and through `scripts/capture_window.sh` (spectacle) on Linux,
      so the blade-graphics and `BitBlt` wording above is history. The ask
      stands (handed to G3 by M9b T2).
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: the test-support `render_to_image`
      is gpui-pre 0.3.10 `src/window.rs:2888` and gpui-fast 0.1.12
      `src/window.rs:2915`, and neither has a public screenshot call.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; the test-support `render_to_image` is
      gpui-pre 0.3.12 `src/window.rs:3095` and gpui-fast 0.1.15 `src/window.rs:3122`,
      and neither has a public screenshot call.
      *GPUI Fast 0.1.16 (2026-11-18):* still so for gpui-fast: its test-support
      `render_to_image` is gpui-fast 0.1.16 `src/window.rs:3212` (the `cfg` at `:3211`),
      and it has no public screenshot call. gpui-pre was not read again here.
- [ ] [wish] (backlog 4626) PR: let an application drop the SVGs a window has drawn, so a path a
      window has drawn can show what the application's asset source answers for it
      now; gpui-component 0.9's icon resolver lets the widgets' own icons follow a
      theme switch without it, through paths of their own per icon set. Measured in
      the v0.5.9 pre-merge fixes (Task 6's spike, 2026-09-24, gpui-pre 0.3.6,
      gpui-component 0.6.6): gpui-component names those icons as asset paths
      (`icon.rs:30-33`, `:189`;
      `checkbox.rs:211` sets the path on an `svg()` directly), so an
      application's `AssetSource` could answer `icons/<name>.svg` from the
      chosen icon theme. It cannot make a switch show: `Window::paint_svg`
      keys the window's sprite atlas by `RenderSvgParams { path, size }`
      (`window.rs:4823-4833`, `svg_renderer.rs:85-88`), and the atlas
      returns an occupied key without calling the build closure
      (`platform.rs:1483-1490`, `AtlasState::get_or_insert_with`), which is
      the only place `SvgRenderer::render_alpha_mask` asks the asset source
      (`svg_renderer.rs:257`). The atlas is a private field of `Window`
      (`window.rs:1165`); `Window::drop_image` removes only image keys
      (`window.rs:4996-5007`), and only gpui itself clears an atlas, as its
      renderers recover from GPU errors and a lost device (gpui-pre-wgpu
      `wgpu_renderer.rs:1300`, `:2120`; gpui-pre-windows
      `directx_atlas.rs:61`). A test against the `HeadlessAtlas` the test
      platform uses built a path at a size once for two paints. So after a
      switch every path and size already drawn keeps
      the old theme's icon while any new size gets the new one -- two icon
      themes in one window. What would do it: a public
      `Window::drop_svg(path)` (or a generation in `RenderSvgParams`) that
      removes the path's tiles at every size, which an application calls
      for `icons/*` after it changes what its asset source answers. The
      rendering side is not the obstacle: an SVG is drawn as an alpha mask
      in the element's text colour (`svg_renderer.rs:231-261`), and
      Breeze's and Adwaita's symbolic icons rasterise to non-empty masks
      through `SvgRenderer` (measured: 318 and 678 covered pixels of 4096).
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so at gpui-pre 0.3.10 (the numbers
      above are 0.3.6's): `Window::paint_svg` (`src/window.rs:5001`) keys the atlas by
      `RenderSvgParams { path, size }` (`:5015-5020`),
      `AtlasState::get_or_insert_with` returns an occupied key without calling the
      build closure (`src/platform.rs:1832-1838`), the atlas is a private field of
      `Window` (`src/window.rs:1233`), and `Window::drop_image` removes image keys
      only (`:5193-5204`); no call drops an SVG.
      *GPUI Kit 0.9.1 (2026-11-17):* gpui-component 0.9.0's `set_icon_resolver` lets
      an application answer each icon path with another, so a path can vary per icon
      set (0.9.1 `src/icon.rs:77-106`); what stays is gpui-pre's half: a drawn SVG
      cannot be dropped, so a set reused under the same paths would keep the old
      drawing; at gpui-pre 0.3.12 `Window::paint_svg` (`src/window.rs:5233`) keys the
      atlas by `RenderSvgParams { path, size }` (`:5247-5252`),
      `AtlasState::get_or_insert_with` returns an occupied key without calling the
      build closure (`src/platform.rs:1855-1861`), the atlas is a private field of
      `Window` (`src/window.rs:1229`), and `Window::drop_image` removes image keys
      only (`:5425-5436`).
      *Widget icons (0.7.2, 2026-11-19, dce5a987):* the gpui connector's
      `icons::WidgetIcons` answers each icon set with paths of its own, so the widgets'
      own icons follow a switch without this. It would not fix the staleness the
      handle has: the handle keeps serving the drawings it loaded until the set
      changes, so a theme whose files change while the application runs is loaded
      again only after another set was chosen and the theme again, and the new
      drawing then reaches only sizes a window has not drawn yet and windows opened
      afterwards; a drawing a window already holds stays for the run, since the
      theme's paths are the same (`docs/archive/todo_v0.7.1_gpui-widget-icons-rationale.md`
      W5). Dropping a window's drawn SVGs would let such a window redraw from the
      handle's reloaded bytes after that second choice, and before it would redraw
      the same old bytes. What it would give an application besides: a path it
      serves itself, redrawn from what its asset source answers now.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* still so in gpui 0.3.0 and GPUI Fast
      0.1.25. `Window::drop_image` drops images alone, the atlas is keyed by `RenderSvgParams`, a path and a size, and
      no public call removes such a key. Nothing drawn is wrong: the connector serves its icons under new paths when
      it loads them again, and the README says that the drawings of earlier loads stay in gpui's atlas. A request
      only. limits.md: L50.

#### Upstream PRs to gpui-component

Where the connector needs customization hooks that gpui-component doesn't
expose, submit PRs to gpui-component upstream. Guidelines for acceptance:

- **Frame as "more theming flexibility"** — not "native platform look."
  The maintainers follow shadcn/ui + Apple HIG + Fluent design philosophy;
  they'll accept exposing knobs, not changing defaults.
- **No API breaking changes.** Add new builder methods, new optional theme
  tokens, or new style parameters — never change existing signatures or
  defaults.
- **One concern per PR.** Each PR should expose one category of
  customization (e.g., "allow custom checkbox indicator size via theme
  token" or "expose button padding as configurable").
- **Provide concrete benefit.** Show how the change enables theming use
  cases (screenshots of before/after with different themes help).
- **Follow their CONTRIBUTING.md.** AI-generated code must be disclosed
  and human-reviewed. Default cursor for buttons (not pointer). Medium
  sizes as default.

Checklist of likely needed PRs (discover exact gaps during connector work):

- [ ] [wish] (backlog 4711) Audit gpui-component widgets for hardcoded values that should be
      theme tokens (padding, icon sizes, corner radii, spacing)
- [ ] [wish] (backlog 4713) PR: expose per-widget padding/margin as theme-configurable
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1's `ThemeConfig`
      (`src/theme/schema.rs:40-87`) states no padding or margin; its semantic spacing is
      a scale only (`SemanticSpacingConfig`, `:149-157`), which the theme has no storage
      for, so the components keep their own (`src/theme/mod.rs:617-619`).
- [ ] [toolkit] (backlog 4718) PR: expose checkbox/radio indicator size as theme token
      M8 T21 fix round 1 (2026-10-17), the duplicate rule: the lines of the entry
      "inner geometry exposed" (*Upstream PR candidates from v0.5.8 (Tier U)*;
      5ec4f175), which holds this one whole:
      inner geometry exposed: checkbox/radio indicator, switch track and thumb,
      slider track and thumb, separator thickness, resize-handle width, button
      icon gap, popup-menu items, select arrow, accordion arrow
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-component 0.9.1's widgets keep their
      own inner geometry: the check box's and the radio's indicator by `Size`
      (`src/checkbox.rs:230-235`, `src/radio.rs:176-181`), the switch's track and thumb
      (`src/switch.rs:194-203`), the slider's track and thumb (`src/slider.rs:299-300`,
      `:226`), the separator's 1 px (`src/separator.rs:81-82`), the button's icon gap
      (`src/button/button.rs:783-787`), a popup-menu item's height
      (`src/menu/popup_menu.rs:1332-1335`), the select's arrow (`src/select.rs:59-65`)
      and the accordion's (`src/accordion.rs:327-328`); gpui-base 0.9.1's resize handle
      is 1 px with 4 px padding (`src/resizable/resize_handle.rs:12-13`).
      *GPUI Kit 1.0.0 (0.8.3, read 2026-12-15):* component's own inner geometry moved, still with no setter: the check
      box and the radio place the indicator from the label's line (`indicator_offset`, `(label_rem * 1.25 -
      indicator_rem) * 0.5`, `src/checkbox.rs`, `src/radio.rs`; 0.13.0 used `indicator_size * 0.125`); the
      accordion's header draws its ring inside.
      *gpui round 26 (2026-12-24):* each inner part named here is drawn from the theme by a widget of the
      connector: the check box's and the radio's indicator and mark (test
      `the_kde_mark_lies_where_breeze_draws_it`, `widgets/tests/toggles.rs`, 9022b4868), the splitter's line
      (`a_groups_line_has_the_themes_width_and_colour`, 8f77c6830), the button's icon gap
      (`icon_and_label_gap_and_icon_size`), the drop-down's arrow column (`the_arrow_column_is_each_themes`),
      the expander, the slider, the switch and the separator. Left: gpui-component's own widgets keep their
      inner geometry, as the 0.9.1 note above lists; limits.md's L22, L23 and L169 name this entry for it.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *2027-01-01 (the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* holds the entry `(backlog 4734)` too, closed
      today into this one: the kit's `Button` takes its least height and its icon gap from its `Size`, with no setter.
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* still so in gpui-component 1.2.0, all
      read: the indicator of a check box and a radio button, the switch's track and thumb, the gap between a button's
      icon and its label, the arrow of `Select` and the height of a menu's row go by `Size`; the slider's thumb, the
      separator's 1 px and the accordion's arrow are constants; gpui-base's resize handle is 1 px wide with 4 px
      beside it (`HANDLE_SIZE`, `HANDLE_PADDING`). The connector's own widgets take each from the theme. limits.md:
      L169.
- [ ] [wish] (backlog 4829) Additional PRs as gaps are discovered during connector implementation
- [ ] [measure 0.8.4] (backlog 4847) The gpui showcase's Retina nudge
      (`native_theme_showcase_support::capture::nudge_content_size`, which
      `examples/showcase-gpui/main.rs` calls when the window opens and before
      `--screenshot`'s capture on macOS): two 1 px content-size changes, kept
      because gpui-pre once set its Metal drawable at the logical size on a
      Retina display, which only a real resize corrected. Whether gpui-pre
      0.3.9 still needs it cannot be read from Linux. At the next asset run,
      take a macOS capture without it (the frame check fails if it is still
      needed); drop it if the capture passes.
      *2027-01-01 (0.8.4's close-out):* waits for the macOS pictures of the comparison run, taken once without the
      nudge.
- [ ] [toolkit] (backlog 4867) PR: ColorSelect: apply the caller's refinement to the framed field
      (`color_picker.rs:488` lands on the wrapper; the field is
      `render_field`, `:762-813`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so, at the same lines; gpui-component 0.9.1
      applies the caller's refinement to the wrapper (`src/color_picker.rs:488`), the
      field being `render_field` (`:762-813`).
      *gpui round 26 (2026-12-24):* KDE's colour drop-down is `widgets::ColorField`. Left: gpui-component's own
      `ColorSelect` keeps its framing (README, the widget table).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. The kit's `ColorSelect` lays the caller's style on its wrapper, its field keeping its
      own fill and border; `widgets::ColorField` is the connector's.
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so: `render_field` (`src/color_picker.rs`) fills and frames
      the field from the kit's own colours and takes no style of the caller. limits.md: L170.
- [ ] [wish] (backlog 4879) a public way to mark an element's accessibility node disabled:
      gpui-base's `A11yDisabledExt` public (it is `pub(crate)`, gpui-base 0.8.0
      `a11y_disabled.rs:28`), or a GPUI `aria_disabled`, which neither gpui-pre 0.3.9
      nor gpui-fast 0.1.10 has. Until then `widgets::Slider` marks its themed root's
      node disabled through a crate-private copy of gpui-base's wrapper
      (`A11yDisabled`, native-theme-gpui `src/widgets/mod.rs`), which can go then
      (G3 T7, 2026-10-22).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-base 0.9.1's `A11yDisabledExt` is
      still `pub(crate)` (`src/a11y_disabled.rs:28`), and neither gpui-pre 0.3.12 nor
      gpui-fast 0.1.15 has an `aria_disabled`.
      *GPUI Kit 0.10.0 (2026-11-18):* still no public route, and a second reason for
      one: GPUI Fast 0.1.16 implements `IntoElement` for every `Element`
      (`src/element.rs:146`), while gpui-pre 0.3.12 requires each `Element` to bring
      its own (`src/element.rs:52`), so the copy's impl exists on one core only, gated
      on the connector's own `gpui-fast` feature, as gpui-base gates its copy
      (`src/a11y_disabled.rs:63-70`). An application on GPUI Fast must turn that
      feature on; one that turns on only `gpui-kit/gpui-fast` gets E0119 inside the
      connector. A public route would remove the copy and that failure
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T7).
      *GPUI Fast 0.1.16 (2026-11-18):* still so; gpui-fast 0.1.16 has no
      `aria_disabled`: its `div` has the same 21 `aria_*` setters as 0.1.15
      (`src/elements/div.rs:1380-1542`), none of them for a disabled state.
      *GPUI Kit 0.12.0 (2026-12-01):* still no public route: gpui-base 0.12.0's
      `A11yDisabledExt` is `pub` in a private module (`src/a11y_disabled.rs:28`) and
      re-exported `#[doc(hidden)]` as "not a public API" (`src/lib.rs:124-127`), and the
      `A11yDisabled` struct is not exported, its constructor `pub(crate)`
      (`src/a11y_disabled.rs:13`, `:19`); gpui-pre 0.3.15 and gpui-fast 0.1.20 have no
      `aria_disabled` (21 `aria_*` setters each, `src/elements/div.rs`). So the request
      for a public way stands. The 0.10.0 E0119 reason is gone: both cores implement
      `IntoElement` for every `Element` (gpui-pre 0.3.15 `src/element.rs:145`, gpui-fast
      0.1.20 `:146`), and the connector's copy no longer has an impl of its own
      (83681e20f).
- [ ] [error 0.8.4] (backlog 4946) PR: let an application set the window's appearance on Windows,
      as `App::set_window_appearance` sets `NSApplication.appearance` on macOS
      (gpui-pre-macos 0.3.9 `src/platform.rs:808-829`). On Windows the call is the
      trait's no-op (gpui-pre 0.3.9 `src/platform.rs:433`, gpui-fast 0.1.10 `:434`),
      and the title bar's dark mode, `DWMWA_USE_IMMERSIVE_DARK_MODE`
      (gpui-pre-windows 0.3.9 `src/util.rs:134-148`, `configure_dwm_dark_mode`), is
      set from the system's appearance alone, when the window opens
      (`src/window.rs:574`) and when the system's changes (`src/events.rs:1229-1240`);
      gpui-fast-windows 0.1.10 the same (`src/window.rs:575`, `src/events.rs:1240`).
      So the gpui showcase's title bar on Windows stays in the system's mode under
      a theme of the other one: the Screenshots run 40209162435 draws windows-11
      dark with a light title bar (pixel 243 at about 640,15, where iced and egui
      draw 32). The showcase asks gpui for the installed theme's mode on every
      install (`Showcase::show_window_appearance`, M9-164), which macOS takes and
      Windows does not. A fix in gpui-pre-windows: implement
      `Platform::set_window_appearance` by calling `configure_dwm_dark_mode` on
      each window with the appearance given, and keep it over the system's
      `ImmersiveColorSet` changes while one is set.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so. gpui-pre-macos 0.3.10 sets
      `NSApplication.appearance` at `src/platform.rs:784-800`; the trait's no-op is
      gpui-pre 0.3.10 `src/platform.rs:439` and gpui-fast 0.1.12 `:440`, which neither
      Windows platform overrides; `configure_dwm_dark_mode` (`src/util.rs:134-148`,
      unchanged) is still called from the system's appearance alone, when the window
      opens (gpui-pre-windows 0.3.10 `src/window.rs:574`, gpui-fast-windows 0.1.12
      `:579`) and when the system's changes (`src/events.rs:1229-1240`;
      gpui-fast-windows `:1245`).
      *GPUI Kit 0.9.1 (2026-11-17):* still so; gpui-pre-macos 0.3.12 sets
      `NSApplication.appearance` at `src/platform.rs:787-803`; the trait's no-op is
      gpui-pre 0.3.12 `src/platform.rs:439` and gpui-fast 0.1.15 `:440`, which neither
      Windows platform overrides; `configure_dwm_dark_mode` (`src/util.rs:134-148`,
      unchanged) is still called from the system's appearance alone, when the window
      opens (gpui-pre-windows 0.3.12 `src/window.rs:576`, gpui-fast-windows 0.1.15
      `:581`) and when the system's changes (`src/events.rs:1240-1251`;
      gpui-fast-windows `:1250`).
      *GPUI Fast 0.1.16 (2026-11-18):* still so for gpui-fast: the trait's no-op is
      gpui-fast 0.1.16 `src/platform.rs:468`, which gpui-fast-windows 0.1.16 does not
      override; its `configure_dwm_dark_mode` (`src/util.rs:134`, unchanged) is still
      called from the system's appearance alone, when the window opens
      (`src/window.rs:581`) and when the system's changes (`src/events.rs:1258`, in
      `handle_system_theme_changed`, `:1238`). gpui-pre was not read again here.
      *2027-01-01 (0.8.4's close-out):* 0.8.3 calls `DwmSetWindowAttribute` itself for the title bar
      (`set_title_bar_scheme`). Left: a Windows run that shows the bar following the theme's scheme against the
      system's; gpui's own `set_window_appearance` stays the toolkit's.
- [ ] [toolkit] (backlog 4986) **A search match that keeps the row's text colour, or a colour for
      the selected row.** gpui-component 0.10.0's `highlight_matches` (`Select`,
      `Combobox`, `Command`) draws a row's matched text in one colour,
      `list_highlight_foreground` (`src/label.rs:264-275`), while a hovered or
      selected row letters its own text `accent_foreground`
      (`src/searchable_list/item.rs:106-123`), so no one colour reads in the three
      states on every native theme; the gpui connector takes the resting text colour
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T2). An application can draw
      its own through `SearchableListItem::render_highlighted`. A draft, not sent
      without the maintainer's approval:

      > **Title:** `highlight_matches`: keep the row's text colour, or a colour for
      > the selected row
      >
      > With `highlight_matches(true)`, a `Select`, `Combobox` or `Command` draws the
      > matched part of a row's title in `list.highlight.foreground` whatever the
      > row's state, while a hovered or selected row draws its text in
      > `accent_foreground`. On a theme whose selected row has a text colour of its
      > own, the letters the user has just typed are hard to read, or cannot be
      > seen, on the row the keyboard cursor is on. Could the highlight keep the
      > row's own text colour and mark the match another way (a weight or an
      > underline), or take a second colour for a selected row?
      *GPUI Kit 0.12.0 (2026-12-01):* still so; gpui-component 0.12.0 draws the match in
      `list_highlight_foreground` (`src/label.rs:262-273`, `highlight_matches`), and a
      hovered or selected row still letters its text `accent_foreground`
      (`src/searchable_list/item.rs:112-123`, the file unchanged since 0.10.0).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* as backlog 2461: the kit's own `Select`
      and `Combobox` alone.
- [ ] [wish] (backlog 5012) **A focus callback on gpui-base's `Tabs`.** From 0.10.0 each tab in
      gpui-base's `Tabs` has a focus handle, the list is one tab stop, and the
      arrows, Home and End move the focus (`src/tabs.rs:160-173`), but `Tabs` gives
      no handle, callback or event for the focused tab. The gpui connector's
      `widgets::TabBar` learns it from a one-pixel child of each tab with a focus
      handle of its own and scrolls the strip to it, which a callback would replace
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T4). A draft, not sent
      without the maintainer's approval:

      > **Title:** `Tabs`: a callback when the keyboard focus moves to a tab
      >
      > Since 0.10.0 the arrows, Home and End move the focus between a `Tabs`'
      > tabs, but its owner cannot learn which tab has it, for example to scroll a
      > tab strip to the focused tab. Could `Tabs` take a callback with the focused
      > tab's index, or expose that index?
      *GPUI Kit 0.12.0 (2026-12-01):* still so; gpui-base 0.12.0's `Tabs` has `new` and
      `axis` alone (`src/tabs.rs:248`, `:261`) and a `Tab` no focus callback (its
      builder methods `:41-94`), so neither tells its owner which tab has the focus.
      Since 0.11.0 a left press on an enabled tab focuses it (`:196-207`), so the
      connector's probe in each tab is now a zero-size child with no listener, not a
      one-pixel one: a press at the tab's corner reaches the tab
      (`widgets::TabBar`, 5aca18f43).
- [ ] [wish] (backlog 5034) **A getter for gpui-base's reduce-motion preference.** gpui-base
      0.10.0 publishes `ReduceMotionPreference` and `set_reduce_motion_preference`
      (`src/reduce_motion.rs:85-127`), which protect an application's explicit
      choice from gpui-base's own readings, and no getter, so the gpui connector
      cannot tell whether the application has chosen: its request still switches the
      flag on over an explicit `Allow`, and an application that keeps motion sets
      the flag after `apply`. With a getter the connector would forward the theme's
      request only while the application has made no choice
      (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T8). A draft, not sent
      without the maintainer's approval:

      > **Title:** A getter for the reduce-motion preference
      >
      > `set_reduce_motion_preference` stores an application's explicit choice, but
      > there is no way to read it back. A theme layer that forwards the system's
      > reduce-motion request cannot tell whether the application has chosen. Could
      > gpui-base add a getter for the `ReduceMotionPreference` in effect?
      *GPUI Kit 0.12.0 (2026-12-01):* still so; gpui-base 0.12.0 publishes
      `ReduceMotionPreference` (`src/reduce_motion.rs:85`), `set_reduce_motion_preference`
      (`:111-128`) and `apply_system_reduce_motion` (`:68`), and no getter
      (`src/lib.rs:173-175`); the file changed only in its Windows imports.
      *gpui round 26 (2026-12-24):* the connector has a motion choice of its own, `set_motion_preference`
      (lib.rs; test `set_motion_preference_allow_wins_over_a_reduce_request`, `src/mapping/observer_tests.rs`,
      6e602f04d). Left: a choice made through gpui-base's own setter is not seen, and gpui-base still has no
      getter.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):*
      gpui-base 1.2.0 has the same three public parts and no getter; the connector sets the preference itself
      (`set_motion_preference`), so nothing shipped is wrong.
      *2027-01-01 (unit P10 of 0.8.4):* the same three public parts in `src/reduce_motion.rs` of gpui-base 1.2.0, no
      getter. limits.md: "The kit's own widgets (unit P10, 2027-01-01)".
- [ ] [toolkit] (limits, 2026-12-24: A selected alternate row's edge that cuts a device row in half draws that device)
      native-theme-gpui README, Limits, *A selected row's edge tints*: a selected alternate row's edge that cuts a
      device row in half draws that device row untinted, where `list.selected_edge_fill` states a bottom edge's tie
      (K715, K748). gpui 0.3.0 snaps a layout box's edges halves toward zero (`taffy.rs`, `layout_bounds`,
      `round_half_toward_zero`), giving that device row to the lower row where Qt gives it to the upper. Tried in
      the connector: the tint at gpui's own device row, which then lies on the neighbour's row or at the selected
      row's top where Qt draws the neighbour; left untinted. The request, not sent without the maintainer's
      approval: a layout snap that gives a tie to the upper box. Crate: gpui; size -; checked: gpui 0.3.0
      `taffy.rs` and `util.rs` read, the test
      `a_selected_rows_edge_device_row_is_tinted_where_gpui_and_qt_give_it_to_the_row`; release in the sorting: -.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-24: Where the rows' height times the scale is no whole number of device pixels)
      native-theme-gpui README, Limits, *A selected row's edge tints*: where the rows' height times the scale is
      no whole number of device pixels (30 at 0.75 and 1.25), a selected alternate row's edge that cuts a device
      row Qt gives the row is drawn untinted where gpui lays the row off that device row (K747). gpui 0.3.0 snaps
      each row's box on its own (`taffy.rs`, `layout_bounds`), so a row drifts from its unrounded place by up to a
      device row: at 0.75 and 1.25 every bottom edge's box ends one or two device rows above its cut one. Tried in
      the connector: the tint on the cut device row, which gpui then draws as the next row's. The request, not
      sent without the maintainer's approval: rows laid at their unrounded places, or their edges given by the
      application. Crate: gpui; size -; checked: gpui 0.3.0 `taffy.rs` read, the same test; release in the
      sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own
      (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-24: A text area's caret hides 300 ms after each key's press, its blink taking a new
      phase) native-theme-gpui README, Limits, *The caret beyond its blink*: a text area's caret hides 300 ms after
      each key's press, its blink taking a new phase, where `text_area.caret_typing` `ShownAtPress` keeps the
      blink's own phase (K807). gpui-base 1.0.0 restarts the blink at every keystroke (`BlinkCursor::pause`, from
      the interceptor `InputState::new_in_mode` installs), and the blink's phase is crate-private. Tried in the
      connector: nothing reaches the phase; `InputState::focus` only restarts it. The request, not sent without
      the maintainer's approval: a way to keep the blink's phase at a keystroke. Crate: gpui; size -; checked:
      gpui-base 1.0.0 `input/base/blink_cursor.rs` and `input/base/state.rs` read; release in the sorting: -.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-24: A line of both directions draws gpui-base's caret, with no flag, where)
      native-theme-gpui README, Limits, *The caret beyond its blink*: a line of both directions draws gpui-base's
      caret, with no flag, where `caret.direction_mark` `QtFlag` states Qt's flag (K808). gpui-base paints the
      caret itself, and whether it is shown in its blink is crate-private (`InputBaseState::show_cursor`,
      `BlinkCursor::visible`), so a flag the connector drew beside the caret (`InputState::cursor_bounds` places
      it) could not blink with it. The request, not sent without the maintainer's approval: the caret's blink
      state, or a caret the application draws. Crate: gpui; size -; checked: gpui-base 1.0.0 `input/base/element.rs`
      and `input/base/state.rs` read; release in the sorting: -. `[toolkit]`: class U with no release, what was
      tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-26: A Markdown list's marker is gpui-base's glyph or number)
      native-theme-gpui README, Limits, *A Markdown `TextView`'s lists and quotes*: a list's marker is the text
      "•" or the number, not `rich_text.bullet`'s 6 x 6 disc (K743) laid by `rich_text.layout` (K792 to K796).
      gpui-base draws the marker's text in a column that `list_style` refines as a box only (gpui-base 1.0.0
      `text/node.rs`, `render_list_item_row`). Tried in the connector: a `MarkdownExtensions` entry of its own for
      the list item (drawn by gpui-base as an empty box) and for the whole list (one block, which a selection or
      a range highlight takes whole), the trial
      `a_markdown_entry_of_ours_draws_no_list_item_and_takes_a_list_or_quote_whole`
      (`src/widgets/tests/toolkit_trials.rs`). The request, not sent without the maintainer's approval: the
      marker's element given by the application. Crate: gpui; size -; checked: gpui-base 1.0.0 and 1.1.0
      `text/node.rs` read, the trial written without a compile; release in the sorting: -. `[toolkit]`: class U
      with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-26: A Markdown list item's continuation paragraph and a nested list keep gpui)
      native-theme-gpui README, Limits, *A Markdown `TextView`'s lists and quotes*: an item's later paragraphs
      and a nested list are indented gpui-base's 1.4 body sizes, not `rich_text.list_indent` (40, K743, K744,
      K801). `geometry::list_marker` lays `list_indent` as the marker column's least width, which moves an item's
      first line only; gpui-base indents the rest by a `pl` and an `ml` of its own (gpui-base 1.0.0
      `text/node.rs`, `render_list_item_row`, `render_list_item`). Tried in the connector: the marker column, and
      a `MarkdownExtensions` entry of its own (the trial
      `a_markdown_entry_of_ours_draws_no_list_item_and_takes_a_list_or_quote_whole`). The request, not sent
      without the maintainer's approval: the list's indent as a refinement. Crate: gpui; size -; checked:
      gpui-base 1.0.0 and 1.1.0 `text/node.rs` read, the trial written without a compile; release in the
      sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own
      (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-26: Markdown list items stand a quarter body size apart)
      native-theme-gpui README, Limits, *A Markdown `TextView`'s lists and quotes*: list items stand a quarter
      body size apart, not `rich_text.block_spacing` (6 at Noto Sans 10, K797, K798). gpui-base spaces items by
      a `pt` of its own (gpui-base 1.0.0 `text/node.rs`, `render_list_item_row`), and the paragraph gap
      `geometry::paragraph_gap` sets does not reach inside a list. Tried in the connector: `list_style`, which
      refines the marker's column only, and a `MarkdownExtensions` entry of its own (the trial
      `a_markdown_entry_of_ours_draws_no_list_item_and_takes_a_list_or_quote_whole`). The request, not sent
      without the maintainer's approval: the items' gap as a style. Crate: gpui; size -; checked: gpui-base
      1.0.0 and 1.1.0 `text/node.rs` read, the trial written without a compile; release in the sorting: -.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-26: A Markdown quote inside a quote takes the stated right margin again)
      native-theme-gpui README, Limits, *A Markdown `TextView`'s lists and quotes*: `geometry::blockquote` lays
      `rich_text.quote`'s margins (40 either side, K745) by the quote's one refinement, which gpui-base applies
      at every level (gpui-base 1.0.0 `text/node.rs`, `BlockNode::Blockquote`), so a nested quote narrows by the
      right margin again, where Qt keeps one right margin at every level (K796). Tried in the connector: the
      margins on the one refinement, and a `MarkdownExtensions` entry of its own (the trial
      `a_markdown_entry_of_ours_draws_no_list_item_and_takes_a_list_or_quote_whole`). The request, not sent
      without the maintainer's approval: the quote's level given to its style. Crate: gpui; size -; checked:
      gpui-base 1.0.0 and 1.1.0 `text/node.rs` read, the trial written without a compile; release in the
      sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own
      (the rationale's C13).
- [ ] [toolkit] (limits L238) **A view whose scrolling can be made inert.** gpui README, Widgets, Disabled
      views: the scroll area round a disabled `List`, `Tree` or `DataTable` does not scroll by the wheel
      turned over the view, where a disabled Qt view keeps its place and its parent scroll area scrolls
      (K470; kde-more.md K776, probe Q35). gpui-base 1.0.0's `ScrollableMask`, which gpui-component 1.0.0's table lays over its rows
      whenever they overflow, takes the wheel in the capture phase and stops it (`src/scrollable_mask.rs`,
      `ScrollableMask::paint`), and its `VirtualList`, under the `List`, claims it through the crate-private
      `claim_scroll` (`src/scroll_bounce.rs`). A disabled `ViewFrame` stops the wheel in the capture phase
      before them, so the view keeps its place as KDE's (review 18 S2); the parent's step is stopped with
      it. Tried in the connector: no overflow scrolling while disabled (nothing to act on), a blocking layer
      over the view (it hides the parent's hit region too). The request, not sent without the maintainer's
      approval: an API that makes a view's scrolling inert, so the wheel goes on to its parent. Crate: gpui;
      size -; checked: the test `a_wheel_over_a_disabled_table_scrolls_nothing`; release in the sorting: -. `[toolkit]`: class U with no release, what was tried
      and what stopped it being the row's own (the rationale's C13).
      *2026-12-27:* since the gpui entry `(KDE K776)` closed (ee7c56abf), a disabled `ViewFrame` given the area's
      handle (`ViewFrame::wheel_to`) stops the wheel over the view and steps that area itself (test
      `a_wheel_over_a_disabled_table_scrolls_the_area_given`), so the area scrolls as KDE's; without the handle it
      stays still (`a_wheel_over_a_disabled_table_scrolls_nothing`). The request stands: with a view whose scrolling
      can be made inert, the wheel would go on to the area with no handle given.

### native-theme-iced connector

As under *KDE: the batch measurement's rows the core still builds* (Core API): each entry names its row of
kde-more.md `(KDE Kn)`; the decision is in the work folder's reviews/design-batch-triage.md or
reviews/design-probes-p1p8.md, the figures in the row. Read at the iced lane's head 80417e307; the rest of
iced's parts of those rows is built.

- [ ] [error 0.8.5] (review of the runner-environment fixes, 2026-12-28) **ios-13: a header label's ink lies
      outside the frame's rounded corner in a fallback face.** iced clips a text to a rectangle alone, so a table
      header's label in the box of a corner's arc keeps inside the arc by its face's ink alone. ios-13's headers,
      no padding before their labels, 18 high under the frame's corners of 9.5, have "Name"'s ink 5 below the
      frame's top in Noto Sans, inside the arc, and 4 below it in DejaVu Sans (CI's runner draws it), outside.
      `table::tests::every_table_keeps_inside_its_frames_corners` checks the headers' titles against the corners
      only where the face is static Noto Sans Regular (its other cases give the headers blank titles, as they give
      the cells), so CI does not see this. The other presets whose headers state no padding were never checked in
      DejaVu Sans either: adwaita's and material's, and macOS Monterey's and Tahoe's and Windows 11's. A title
      14 px on an 18 px line, as the tests lay it, stands at the inside's left edge, its box's top below the
      inside's top by (measured on the laid-out table, 2026-12-29): adwaita 6 under corners of 8, material 19
      under 11 (its box below the arc's), Monterey 5 under 4.5, Tahoe 5 under 5.5, Windows 11 0 under 3, ios-13 0
      under 9.5. To fix: keep a header's label out of the corner's arc, by a padding from each platform's own
      figures or by cutting the label to the arc; check each of those presets' titles in DejaVu Sans.

### Connectors: a public theme builder that takes the mode

- [ ] [wish] (backlog 5079) gpui's `to_theme(&resolved, name, is_dark: bool, ..)` could take a `ColorMode`, the type `Loaded::mode` carries and iced's `to_theme_in` takes (M8 T4 ruling, 2026-10-16): a break outside the maintainer's four M8 answers, which buys nothing while `Loaded` carries the mode; fold it into the 1.0 API pass.

### iced and egui: a gate for upstream functions that panic on their input

- [ ] [wish] (backlog 5083) G4 gives the gpui connector a gate for the upstream functions
      that panic on an argument's value: clippy's `disallowed-methods`, in a
      `clippy.toml` of its own, from an inventory of upstream's panic notes
      (G4's rationale P6 and its plan's Task 4,
      `todo_v0.7.0_gpui-kit-0.8.1-rationale.md` and `-plan.md`, in `docs/`
      until G4 closes, then in `docs/archive/`). The iced and egui connectors
      have the same gap: a call into iced, iced_aw or egui that panics on its
      input passes every lint they run, and only a test that reaches the call
      catches it. To do: the same inventory over those crates, each function
      sorted into one that panics on an argument's value (listed) or on
      framework state or misuse (not listed, with the reason), and a
      `clippy.toml` per connector, each entry shown to flag a planted call.
      Its place is those crates' next upgrade, as G4's sweep is the gpui
      connector's.

### Showcases: a gate for one showcase's citations of another's lines

- [ ] [wish] (backlog 5100) The egui and iced showcases cite the gpui showcase's own lines
      (`showcase-gpui/demo.rs:N`, `inspector.rs`, `main.rs`, `chrome.rs`,
      `info/chrome.rs`, `pages/icons.rs` and others) for what they copy from
      it, and no gate reads those citations. The egui showcase re-pointed them
      by content on 2026-10-23 and 2026-10-24 (7408549a, e9e42718); by
      b847149a, after the M9x fixes, 26 of the 50 named other lines, 24 of
      them by 83 to 476 lines, and nobody noticed until G4's Task 4 review.
      G4's Task 4 fix round re-pointed all 50 by content. To do: a gate like
      the citation gates, run by `scripts/check_release.sh` and CI, for every
      citation of a showcase's line from another showcase or a connector:
      either the cited line's text is recorded beside the citation and
      compared, or the citation names a symbol (a function, a constant) that
      is looked up at the cited line. The egui connector's citations of the
      gpui connector's `src/lib.rs` (in its `src/atlas.rs`, `src/plugin.rs`
      and `src/ext.rs`) have the same gap, and at b847149a several named
      other lines.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* the `[1.0]` entry *gpui: a citation
      gate for the connector's doc comments* asks for the same mechanism, a
      `file.rs:N` citation resolved against the file it names (there the
      pinned upstream sources, here the repo's own files), so the two gates
      can be built together.

### gpui: the panic gate's sweep reads function bodies too

- [ ] [wish] (backlog 5124) G4's gate for upstream functions that panic on their input
      (`connectors/native-theme-gpui/clippy.toml`) was built from an inventory
      of upstream's comment lines that mention a panic (G4's rationale P6).
      Its reviews then found panics that no doc line states, only by reading
      code: `StyledText::with_runs` panics on runs that do not fit its text
      (gpui-pre 0.3.10 `src/elements/text.rs:526-536`), `with_highlights`
      checks its ranges only with `debug_assert!` (`:445-446`), and the Linux
      text system slices the text by the runs' lengths
      (gpui-pre-wgpu 0.3.10 `src/cosmic_text_system.rs:1074`), which
      `shape_line`, `shape_line_by_hash`, `shape_text`, `layout_line`,
      `layout_line_by_hash` and `PlatformTextSystem::layout_line` reach. G4
      lists those and stops there.
      To do: the next GPUI Kit upgrade's sweep also reads the public
      functions' bodies of gpui-pre, gpui-fast, gpui-base and
      gpui-component for explicit panics on their arguments (`panic!`,
      `assert!`, indexing and slicing by an argument-derived value), and
      lists what it finds, each entry shown to flag a planted call, as G4's
      plan's Task 4 did.
      *GPUI Kit 0.8.1 (2026-10-27, G4):* the bodies read include gpui-kit's
      and those of the gpui-pre-* and gpui-fast-* sub-crates: the run-slicing
      panic was found in one of them (gpui-pre-wgpu 0.3.10
      `src/cosmic_text_system.rs:1074`), and
      `connectors/native-theme-gpui/clippy.toml`'s header, which asks for the
      body read, sets it no narrower scope than its comment sweep's.

### egui showcase: the Containers page at a text scale of 2

- [ ] [error 0.8.4] (backlog 5151) Found 2026-11-20 by `the_expander_header_is_its_stated_height_by_the_row_rule`
      (`23bbfa7e`, scale 2 added): under ios-13 at a text scale of 2, in the
      1280 x 720 window, the Containers page leaves its scroll view 31.5 px tall
      (607.5 to 639). Above it, the menu bar takes 54, the toolbar 75, the page tabs
      58 and the page's fixed part 420 (a wrapped caption, and nested panels in a
      128 px `Resize` whose right panel is 269 tall); the status bar takes 81. The
      central panel's response runs to 671.5, past the status bar's top at 639,
      from the scroll area's least height of 64 (egui 0.37.0
      `src/containers/scroll_area.rs:469`). Decide how the page's fixed part gives
      way at large scales (scrolled with the page, or shrunk), check the other
      pages and the gpui and iced showcases at 2 the same way, and add the case
      to a test.
      *2027-01-01 (0.8.4's close-out):* egui's page is done (unit S3, tests `the_nested_panels_stay_inside_the_page`
      and `every_page_has_its_room_at_a_text_scale_of_2`). Left: the gpui and the iced showcase at a text scale of
      2, looked at in the comparison run.

### gpui showcase: look at the overlays that open on input

- [ ] [error 0.8.4] (backlog 5182) The v0.7.0 release review looked at every page at rest
      (`docs/archive/todo_closed.md`, *Regenerate the gpui screenshots and review
      the showcase's visible changes*), not at what opens on input. Open each on
      screen under kde-breeze, adwaita and windows-11 and compare it with what the
      v0.5.9 plans set: the Dialog at upstream's 448px with its Close button at
      the footer's right, the two Sheets at 350px, the Popover without its old
      extra `p_4`, the HoverCard without the `container_margin` inset, menu rows
      turning their text `accent_foreground` on hover, and the Preferences sheet at
      600px (`PREFERENCES_WIDTH`).
      *Core round 60 (2026-12-24):* not a measurement (probe Q35's sorting): a review of the showcase. The check:
      build showcase-gpui and, under kde-breeze, adwaita and windows-11 (light), open each overlay at 1280 x 720:
      the Dialog (448 px wide, its Close button at the footer's right), both Sheets (350 px), the Popover (no extra
      `p_4`), the HoverCard (no `container_margin` inset), a menu with the pointer on a row (its text
      `accent_foreground`) and the Preferences sheet (600 px, `PREFERENCES_WIDTH`); capture each and measure the
      widths and places on the capture; a difference is an error of its own entry. Crate: showcase-gpui; size M.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). An overlay review open
      since v0.7.0; it needs desktop captures.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides. The overlays are opened in it under the three presets.

### gpui: the claim gates find a cited line by its content

- [ ] [wish] (backlog 5342) The gpui showcase's colour claims and prose citations name upstream
      lines by number, and the two claim gates
      (`showcase::every_colour_claim_is_read_at_the_line_it_cites`,
      `showcase::every_prose_citation_still_exists`) read them by number, so every
      upgrade re-points them: upstream releases every week, and each release has
      moved hundreds of cited lines (for GPUI Kit 0.10.0, 385 of the 386 failing
      citations were pure line moves). Change the two gates to find a claim's line by
      its content instead of its number: a redesign of the two gates and of the
      claims' format (`docs/archive/todo_v0.7.2_gpui-kit-0.10.0-rationale.md`, T11).

### gpui: the focus look of upstream's five controls

- [ ] [toolkit] (backlog 5369) From GPUI Kit 0.13.0 gpui-component's `Button`, `Toggle`, `Checkbox`,
      `Radio` and `Switch` show their focus look only while they have the focus and the
      last input was the keyboard (gpui-component 0.13.0 `src/styled.rs`,
      `is_focus_visible`). The connector cannot reach that rule: `is_focus_visible` is
      `pub(crate)` and reads the window's input kind, and no setting, style or plugin
      reaches it. So under a theme whose ring shows on any focus (`Always`) those five
      draw no focus look after a click, and their look ends at the next pointer move
      while the focus stays, where Breeze and WinUI keep the ring until the focus moves
      (`docs/platform-facts.md`, `focus_ring_keyboard_only`). The connector's README
      states it (*Limits*, *Focus look*). The request to upstream, not sent without the
      maintainer's approval: let the application decide whether a focused control shows
      its focus look, so that a theme's rule (any focus; a key's focus kept until it
      moves) can be followed. For these five it replaces request (4) of *GPUI Kit, from
      issue #4* above. Found in the GPUI Kit 0.13.0 move (0.8.2).
      *gpui round 26 (2026-12-24):* `widgets::Button`, `Checkbox`, `Radio` and `Switch` draw the theme's ring by
      its trigger and keep it until the focus moves (test `the_ring_stays_until_the_focus_moves`,
      `widgets/tests/button.rs`, f0441a2d4). Left: gpui-component's own five keep `is_focus_visible` (README
      *Focus look*); limits.md's L39 names this entry for it.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer).
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* still so in gpui-component 1.2.0:
      `is_focus_visible` (`src/styled.rs`) is `pub(crate)` and asks for the focus and a key as the last input.
      `Button`, `Toggle`, `Checkbox`, `Radio` and `Switch` use it, and the accordion, the stepper, the attachment and
      the questionnaire too. The connector's own controls follow the theme. Asked together with backlog 3108.
      limits.md: L39.

### gpui: the description list's label cells end short of their rows

- [ ] [toolkit] (backlog 5402) Since GPUI Kit 0.13.0 a label cell of gpui-component's
      `DescriptionList` is as tall as its own text, so its fill and its divider end
      short of a row that a taller value makes: the label and its item are `h_full` in
      a centred row (gpui-component 0.13.0 `src/description_list.rs`,
      `DescriptionList`), and taffy 0.16.1 no longer resolves a percentage against a
      height that comes from the box's own content (taffy 0.16.1
      `src/compute/flexbox.rs`, `known_cross_size_is_definite`). Measured on
      2026-12-09: 3 px short on the screen at scale 1 under kde-breeze, 2.5 px in a test
      window at scale 2 under five presets. The gpui showcase's Widget Info states it
      (`connectors/native-theme-gpui/examples/showcase-gpui/info/data.rs`,
      `description_list`, "label height"), and a test holds it
      (`the_description_label_cell_is_less_tall_than_its_row`), so that it fails when
      upstream repairs the list. The report for upstream, not sent without the
      maintainer's approval: the label and its item need a height that does not rest on
      a percentage (a stretched item). Found in the GPUI Kit 0.13.0 move (0.8.2).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* a test holds it
      (`the_description_label_cell_is_less_tall_than_its_row`); the kit's own layout.

### gpui: what GPUI Kit 1.0.0 changes that the move records (0.8.3)

The parts docs/archive/todo_v0.8.3_gpui-kit-1.0.0-spec.md lists under *Recorded, nothing to build*, each with its reason from
the rationale's M2, M6 and M7 (docs/archive/todo_v0.8.3_gpui-kit-1.0.0-rationale.md). The upstream places are gpui-component
1.0.0's, gpui-base's, gpui-kit's and gpui-fast 0.1.23's, read for the move on 2026-12-15 and the ones named here read
again in the registry's copies on 2026-12-26. A part that reuses a drawing path the showcase already shows is
recorded, not shown (0.8.2's rule H9, docs/archive/todo_v0.8.2_gpui-kit-0.13.0-rationale.md).

- [ ] [toolkit] (GPUI Kit 1.0.0, M7) GPUI Fast 0.1.23 shows no focus ring after a Ctrl or Cmd shortcut: its
      keyboard mode no longer counts Ctrl and Cmd shortcuts as keyboard input (Alt and Shift still count), so a focus
      that Ctrl+F moves, into the editor's search field for one, draws no ring there, where the default engine draws
      it; the connector's `FocusBand` follows `last_input_was_keyboard` and cannot tell. `FocusBand`'s doc names the
      exception. Crate: gpui; size -; checked: the rationale's M7 (*Keyboard mode*), no focus test failing on either
      engine (its §1.5); release in the sorting: closed when GPUI Fast counts those shortcuts as keyboard input again
      or gives the application the rule.
- [ ] [toolkit] (GPUI Kit 1.0.0, M7) GPUI Fast 0.1.23 snaps a quad's corner radii: a radius up to half the quad's
      logical size is clamped to half its size snapped to device pixels (gpui-fast 0.1.23 `src/window.rs`,
      `snap_corner_radii`, used by `paint_quad`), so a rounded clip can come out smaller than the stated radius
      (windows-11's 13.31 drawn 13.00 on every page, the move's scene comparison); the default engine keeps the
      radius. The connector cannot change it; the flare tests assert no seam on both engines. Crate: gpui; size -;
      checked: the rationale's M7 (*Rounded corners*), §1.3 and §1.6; release in the sorting: closed when GPUI Fast
      keeps a radius it is given.
- [ ] [toolkit] (GPUI Kit 1.0.0, M2) The workspace builds GPUI Kit 1.0.0 with a patched copy of `gpui_platform_web`
      0.3.0 (`tools/vendored/gpui_platform_web/`, its README): upstream's exact pin `unicode-properties = "=0.1.3"`
      cannot be resolved together with egui 0.38's `epaint`, which asks 0.1.5 (zed-industries/gpui issue #565); the
      copy's one change is upstream's PR #567 (merged 2026-12-14), which no release carried at the move (crates.io
      had `gpui_platform_web` 0.3.0 alone, read 2026-12-15; not read again since). The published gpui connector is
      packaged without the patch (`scripts/publish_gpui_alone.sh`), so an application that uses both egui 0.38 and
      GPUI Kit 1.0.0 cannot resolve until upstream releases the fix. Crate: gpui (the workspace); size -; checked:
      the copy's README, the rationale's M2 and M4b; release in the sorting: closed when a gpui-kit release depends
      on a `gpui_platform_web` release with the relaxed requirement: the connector's floor moves to it, and the
      copy, the `[patch.crates-io]` entry, the workspace's `exclude` and `scripts/publish_gpui_alone.sh` with the
      steps that call it go together.
- [ ] [wish] (GPUI Kit 1.0.0, D1) `Button::active` takes a caller's refinement of the pressed style (gpui-component
      1.0.0 `src/button/button.rs`); without one a button draws as in 0.13.0. Recorded: an API for callers that
      draws nothing new; backlog 3209 (closed, docs/archive/todo_closed.md) notes it does not reach `Toggle`. Crate:
      gpui; size -; checked: the rationale's M6; release in the sorting: -.
- [ ] [wish] (GPUI Kit 1.0.0, driver) gpui-kit 1.0.0's `driver` (feature `driver`, debug builds, `GPUI_KIT_DRIVER`
      set) drives an application's real windows from stdin or a socket: input, element queries, screenshots and
      recordings (`src/driver.rs`). Recorded: it draws nothing, and the showcases' captures do not need it (the
      rationale's §5). Whether the capture scripts could use it is not weighed. Crate: gpui; size -; checked: the
      rationale's M6 and §5; release in the sorting: -.

### Faults found while 0.8.3 was built, in no entry until 2027-01-01 (0.8.4)

The faults the builders and the looks at the pictures of 2026-12-30 found while 0.8.3 was built, sorted on 2026-12-31
in docs/todo_v0.8.4_open-entries.md ("pending (N)", N the number in the pending list of those days). Each names its
item there, in quotes, and the unit of docs/todo_v0.8.4_desktops-spec.md §9 that closes it. "Not verified" means that
a picture shows it and the code was not read for it.

#### The gpui connector

- [ ] [measure 0.8.4] A token's chip in adwaita's dark scheme: its fill is the tag's stated one. Look at it again with
      GNOME's pictures; no change before that. Crate: gpui, native-theme; size S; checked: the pending list of
      2026-12-30; unit: G1; sorted as "pending (588) token chip in adwaita dark"; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* GNOME's pictures exist since (unit G2). Left: to look at the chip beside
      them in the comparison run.
- [ ] [measure 0.8.4] The inspector's tab strip is white under adwaita: gpui draws `tab.bar`'s stated fill. Compare it
      with libadwaita's picture first. Crate: gpui, native-theme; size S; checked: the pending list of 2026-12-30;
      unit: G2; sorted as "pending (547) inspector's tab strip is white"; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* GNOME's pictures exist since (unit G2). Left: to look at the strip beside
      them in the comparison run.
- [ ] [error 0.8.5] material-3 states no padding of a popover's panel, so the popover's text touches the edge in gpui.
      Crate: native-theme; size S; checked: the pending list of 2026-12-30; unit: none; sorted as "pending (589, 605)
      popover text touches the edge"; release in the sorting: 0.8.5.
- [ ] [toolkit] (limits, 2027-01-01: gpui-component's own `Sidebar` hovers an item in the colour of the chosen one)
      The hover of an item in gpui-component's own side bar looks like a selected one: the kit's hover is the selected
      colour at 0.8, one colour for both states, in 1.1.0 and 1.2.0, with no setter found. `widgets::Sidebar` draws
      both states from the theme. Crate: gpui; size S; checked: gpui-component 1.2.0's source; sorted as "pending
      (583, 604) the kit's side bar: hover looks selected"; release in the sorting: -.
      *2027-01-01 (unit P10 of 0.8.4):* read in `src/sidebar/menu.rs`, `PreparedItem::render`: the hover is laid over
      the item's own style, so a caller's colour does not reach it.
- [ ] [toolkit] (limits, 2027-01-01: gpui-component's own `Settings` tints a revealed item in `selection`)
      gpui-component's `Settings` flashes a revealed row in the text selection's colour, in 1.1.0 and 1.2.0, with no
      setting found for the row's or its arrow's look. Crate: gpui; size S; checked: gpui-component 1.2.0's source;
      sorted as "pending (576) Settings: revealed row and arrow"; release in the sorting: -.
      *2027-01-01 (unit P10 of 0.8.4):* read in `src/setting/reveal.rs`, `ItemMark::render`: `selection` for the tint,
      the theme's `radius` for its corners, 0.5 rem out on each side by a constant. The arrow that unfolds a page is
      the side bar's own ghost `Button` (`src/sidebar/menu.rs`).
- [ ] [toolkit] (limits, 2027-01-01: gpui-component's own calendar fills a hovered day in the button's hover)
      gpui-component's calendar fills a hovered day with the push button's hover fill, one colour many widgets read,
      so the theme's own for a day cannot be given (`calendar.rs`, unchanged in 1.2.0). Crate: gpui; size S; checked:
      gpui-component 1.2.0's source; sorted as "pending (576, 596) calendar's hovered day"; release in the sorting: -.
      *2027-01-01 (unit P10 of 0.8.4):* read in `src/time/calendar.rs`: a hovered day is `tokens.secondary_hover`.
      `widgets::DateField` draws the theme's day, at rest and hovered.

#### Values of GNOME, Windows and macOS, and icons of the core

- [ ] [measure 0.8.4] macOS: a disabled chosen row has a contrast of 1.8 and 2.0. Whether a row of run F2 reads that
      state was not found; else it is a line for the runs RM1 to RM10. Crate: native-theme; size S; checked: the
      pending list; unit: M1; sorted as "pending (581) a disabled chosen row, macOS"; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the macOS presets letter a disabled row
      that is chosen in the disabled text's colour on the chosen row's fill; no run has drawn that state. A Mac run.
- [ ] [error 0.8.5] material-3 states no look of a disabled button that is on. The widget's side is built (8228b1fc9).
      Crate: native-theme; size S; checked: the pending list; unit: none; sorted as "pending (591) disabled button
      that is on, preset"; release in the sorting: 0.8.5.
- [ ] [unknown] windows-11 states no line of a status bar: WinUI has no status bar, and Win32's control is of another
      family, so no reading can give a WinUI value. The preset's silence is right. Crate: native-theme; size S;
      checked: WinUI's controls; unit: none; sorted as "pending (310) Windows' status bar line"; release in the
      sorting: -.
- [ ] [measure 0.8.4] Whether the focus ring shows again when the window comes back to the front: one question for the
      Windows run. Android's part is 0.8.5's. Crate: gpui, egui, iced; size S; checked: the code at v0.8.3; unit: F3;
      sorted as "pending (349) the ring after a return to the window", "pending (349) focus ring after the window
      comes back"; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* waits for a Windows run.

#### The egui connector and egui-widgets

- [ ] [error 0.8.5] egui: the page moves 4 px at a click on a slider's number box. The cause was not traced; trace it
      first. Crate: egui; size S; checked: not verified: a picture of 2026-12-30; unit: E2; sorted as "pending (573)
      the page moves 4 px at a click"; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* traced and mended (unit E2): the cause
      was the body's line spacing, and under the desktops' presets nothing moves. 0.4 points are left under
      material-3.
- [ ] [toolkit] egui fades the edge of a scrolled area by a rectangle (`paint_fade_areas`, egui 0.38.1
      `containers/scroll_area.rs`), which shows over a round corner of its frame. Crate: egui; size S; checked: egui's
      code; the picture itself not verified; unit: none; sorted as "pending (602) edge fade over a round corner,
      egui"; release in the sorting: -.

#### The iced connector

- [ ] [error 0.8.4] iced: the fills of a table's rows lie over its frame under macos-tahoe at scale 1. Crate: iced;
      size S; checked: not verified: pictures of 2026-12-30; unit: I2; sorted as "pending (565) fills over the frame,
      iced table"; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* a test of it measured another box and was taken out again (unit I2). Left:
      to look at the table's frame at scale 1 in the comparison run.
- [ ] [error 0.8.4] iced: whether the focus frame lies under a hover line: a rendered test at 1.25 and 1.5 decides it.
      Crate: iced; size S; checked: undecided; unit: I2; sorted as "pending (526) focus frame under a hover line";
      release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* a test of it lit another row and was taken out again (unit I2). Left: to
      look at a focused row with its neighbour hovered at 1.25 and 1.5 in the comparison run.
- [ ] [error 0.8.4] iced: `iced_aw`'s tab bar shows no chosen tab: the style gives it no line. Crate: iced; size S;
      checked: the code at v0.8.3; unit: I1; sorted as "pending (549, 558, 565) no chosen tab in iced_aw's bar";
      release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* `styles::aw::tab_bar` is not changed in 0.8.4, since `widgets::TabBar` draws
      the theme's own. Left: the line and the fill of the chosen tab from `tab.tab(SELECTED)` in that style, as far
      as `iced_aw`'s style has a slot for them.
- [ ] [toolkit] iced has no opacity for a group, so a dialog's parts fade one by one when it opens and closes, for a
      fraction of a second. Looked for: an opacity of iced's own over several widgets; there is none. Crate: iced;
      size S; checked: iced 0.14; no recording made; unit: none; sorted as "pending (364) a dialog's parts fade one by
      one, iced"; release in the sorting: -.

#### The egui and iced showcases

- [ ] [error 0.8.4] The iced showcase's Canvas sample is empty in the pictures; the hidden display shows it with a
      real renderer, so look there first. Crate: iced (showcase); size S; checked: undecided; unit: S4; sorted as
      "pending (549, 570) the empty Canvas sample"; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* the sample is drawn through a cache now (unit S4, test
      `the_kept_sketch_is_painted_again_under_another_theme`). Left: a picture on wgpu, the comparison run.

---

### Faults found while 0.8.4 was built, in no entry until 2027-01-01 (0.8.4)

What the builders, the reviews and the rows of 0.8.4 leave open, collected at its close-out. The units are those of
docs/todo_v0.8.4_desktops-spec.md §9. "Not run" means that the unit read the code and no test shows the fault.

#### One Mac run, one Windows run, one GNOME and KDE run

- [ ] [measure 0.8.4] **The Mac run**, the questions of the macOS presets in one. (a) the `[[open]]` groups of
      docs/unstated-properties.toml that name macos-*, and those of docs/contrast.toml: the transitions; the line
      inside the edge of monterey's opaque panels; the room and the image of a push button with a symbol, of a
      pop-up button's arrow, of a tag, an expander, a list's and a source list's rows; the padding of `toolbar.bar`
      and of a segment; the colour of the editable box's arrow; the stroke of the sort arrow and of a submenu's;
      `toolbar.separator`, `window.caption_icon`; `timings.menu_hover_close_ms`, `row_reveal_extra_ms`,
      `tooltip_linger_ms`; the ring of a source list's chosen row; the questions AppKit's API answers; the colour of
      four texts; a destructive button pressed on monterey, which eight palette pairs follow. (b) Under Increase
      Contrast: a tool button on 26, and on 15 the accented fills with each accent. (c) A zoomed window's title bar
      height, its lower line and the frame's line; an alert's distances on 27; the width of a tool button that is an
      image alone on 27, and with another image on 15. (d) The moment 27 chooses a pressed row (MAC-57.22 saw no
      change while it is held); Left and Right from an open menu of the menu bar; Enter and Space held on an
      `NSDatePicker` and on a day of its calendar. (e) Under an accent other than blue: the selected tab, a pressed
      row of a source list, a tool button under the pointer, a window that is not key (limits L201,
      fits-accents.md). (f) The switch with Differentiate Without Color (macos.md E46); a tiled and a full-screen
      window's frame (E47); whether a drag's start adds both axes (E36); the size and weight of a menu section's
      heading (E31); the switch's small and large sizes on 26, and the font and padding of every size but the normal
      one (E48); the pause after which typed letters begin a new word (F2I-3.3); a source list's row, a scroll bar's
      handle, a tab bar and a progress bar disabled; a busy bar from right to left and upright (MAC-49.1); the keys
      in menus and open lists the iced README's *Limits* lists. (g) The entries of this file that say "a Mac run".
      Settled by: one run of `tools/os-probe` on macOS 15, 26 and 27, its rows, and the values stated from them.
      Crate: native-theme, tools/os-probe; size L; checked: docs/unstated-properties.toml and docs/contrast.toml of
      the core lane, the macOS units' lists; unit: A4, A5, A6; release in the sorting: 0.8.4.
      *2027-01-01, asked besides:* (h) with Full Keyboard Access on, what Space and Return do on a push button, a check
      box, a radio button, a switch and a segment, press and release apart, and the arrows among radio buttons; a slider
      under Up, Down, Home and End, and a press on its groove. (i) The switch with Differentiate Without Color at scale 2
      (the ring's line). (k) An alert on 27 with a body text of 2, 3, 5 and 8 lines; a titled `NSBox` on 27. (l) A table
      with stripes alone and with grid lines alone, a row chosen. (m) A tool bar's leading end without a title, and the
      gap of two buttons side by side (MAC-57.16). (n) A tooltip's neighbour reached 300 to 600 ms after the first was
      left. (o) `NSProgressIndicator` spinning at `small` and `large`; an `NSDatePicker` with `presentsCalendarOverlay`.
      (p) The overlay scroll bar's going, a frame each 16 ms, with Reduce Motion off. What a run cannot give becomes
      `[unknown]`, with the run named.
- [ ] [measure 0.8.4] **The Windows run**, the questions of windows-11 in one. (a) the `[[open]]` groups of
      docs/unstated-properties.toml that name windows-11: a maximized window's title bar
      (`window.title_bar_maximized`, its height and its lower line); the time and the curve of a progress bar's
      fill, of a flyout and a calendar's popup, of a tooltip; whether a menu item has a fill at rest and a progress
      bar's fill a least width. (b) How a view with both scroll bars is drawn. (c) Enter and Space held on a
      `CalendarDatePicker` and on a day of its calendar. (d) The keys in menus and open lists the iced README's
      *Limits* lists. (e) The entries of this file that say "a Windows run". Settled by: one run of the probe's
      WinUI host, its rows, and the values stated from them. Crate: native-theme, tools/os-probe; size M; checked:
      docs/unstated-properties.toml of the core lane, the Windows units' lists; unit: W1, W2; release in the
      sorting: 0.8.4.
      *2027-01-01:* values of windows-11 that stand in WinUI's xaml alone (read at 2.7.2), light and dark, and that no
      run has confirmed. The window behind a dialog under high contrast: `ContentDialogSmokeFill`, the window's colour
      at 0.8. The far edge of a button's outline: `ControlStrokeColorSecondary`, #29000000 and #18FFFFFF. The accent
      button's outline: `ControlStrokeColorOnAccentDefault`, #14FFFFFF in both, its far edge
      `ControlStrokeColorOnAccentSecondary`, #66000000 and #23000000. What is held: the text and the check mark on the
      accent, `TextOnAccentFillColorSecondary`, #B3FFFFFF and #80000000; a tab, `LayerOnMicaBaseAltFillColorDefault`,
      #B3FFFFFF and #733A3A3A. To confirm in the same run: a dialog open under a contrast theme, and the five colours
      in its pictures.
      *2027-01-01, asked besides:* "1,234", "1,5" and "1 234" typed in a `NumberBox` under a regional format with a
      decimal point and one with a decimal comma, and the value read after Enter (windows.md E148).
- [ ] [measure 0.8.4] **What GNOME still has to answer.** Left in a submenu of a submenu under GNOME's own window
      manager; an editable drop-down under GNOME's own compositor, its arrow in high contrast and right to left, and
      another button pressed beside its open list; where the groove of an overlay scroll bar ends; whether Space
      opens a date button's calendar. The weight of the text in a tool button with an icon and a text; what a press,
      a key and the wheel do to a tooltip that still waits (GN-92.19 to GN-92.21); whether the portal reports a
      change of the mouse's double-click time (gnome.md E25); the keys in menus and open lists the iced README's
      *Limits* lists. Settled by: one run of the GNOME probe and its rows. Crate: native-theme, the three
      connectors; size S; checked: the GNOME units' lists; no row found; unit: G2, N6; release in the sorting:
      0.8.4.
      *2027-01-01:* three values of adwaita stand in libadwaita's style sheet alone, and no run has drawn them: how
      far inside an expander's header the keyboard's ring lies (the preset's offset -1), the fill of a side bar's row
      that is held and not chosen (16 % of the text), and that of a push button that is on and held (40 %). To confirm
      in the same run: an `AdwExpanderRow`'s header focused by the keyboard, an unselected side bar row held, a toggle
      button that is on held.
      *2027-01-01, asked besides:* a `GtkScale` with the focus under the arrows, Page Up, Page Down, Home and End, alone
      and with Ctrl, the wheel over it and a press on its groove; the chosen toggle of an `AdwToggleGroup` focused by
      Tab, light and dark (backlog 5784); the line between an entry and its arrow in high contrast. What the run cannot
      give becomes `[unknown]`, with the run named.
- [ ] [measure 0.8.4] **What KDE still has to answer.** Where a text area's placeholder of two lines stands and what
      lies between the lines (`text_area.placeholder.{centre_baseline,line_gap}`, open in
      docs/unstated-properties.toml); what Shift with a press on a header's section selects where a cell is current
      and no anchor is kept (K1264 measured it from an anchor column, K1266 measured cells); what a click with Shift
      on a tree's folder does to it. Settled by: a `QPlainTextEdit`, a column-selecting `QTableWidget` and a
      `QTreeWidget` in the KDE probe. Crate: native-theme, gpui; size S; checked: kde-more.md K1264, K1266; unit:
      P4; release in the sorting: 0.8.4.

#### What the model cannot say, or a preset does not state

- [ ] [error 0.8.4] windows-11 and the macOS presets state no `button.interaction`, so iced, which follows it, gives
      a check box and a radio button no focus by key there, and their rings never show. Settled by: rows for WinUI's
      and AppKit's keys, and the presets that state them. Crate: native-theme, iced; size M; checked: the snapshots;
      the report of unit K3; unit: none; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] The model has no field for a focus ring that moves in from outside: on macOS from about 15 px
      (MAC-60.41), on GNOME from 3.4 px in 200 ms (gnome.md E28, GN-84.13). Each connector draws the ring at its
      place from the first frame. To decide: a field, or a reason why not. Crate: native-theme, the three
      connectors; size M; checked: the rows named; the model's focus fields; unit: none; release in the sorting:
      0.8.4.
- [ ] [error 0.8.4] The model has no field for the wait between a click on a menu's item and the menu's going, 116
      to 125 ms on macOS (MAC-60.32). To decide: a field, or a reason why not. Crate: native-theme, the three
      connectors; size S; checked: the row named; unit: none; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] The model has no field for how long the window behind a sheet takes to dim and to come back;
      macOS' times are measured (MAC-60.38 and the rows beside it). To decide: a field, or a reason why not. Crate:
      native-theme, the three connectors; size S; checked: the row named; unit: none; release in the sorting: 0.8.4.
      *2027-01-01, decided:* the going needs no field: it goes with `dialog.exit_transition`, 260 ms against the 258 to
      268 measured. The coming gets a field, which is being built.
- [ ] [error 0.8.4] What the model cannot say of WinUI: a menu and a drop-down list that unroll (windows.md E73,
      E75); a part whose outline and text change at once while its fill fades, and a check mark that moves from
      state to state as an animated icon (E132); the fill of an expander's content (E141); the second glyph of an
      InfoBar's icon (E140); the weekday names in semibold and the line through a day that cannot be chosen (E12,
      W-27); a switch's ring that goes round its track alone (E134); how WinUI's own arrows are drawn. To decide for
      each: a field, or a reason why not. Crate: native-theme, the three connectors; size L; checked: the rows
      named; unit: A4; release in the sorting: 0.8.4.
      *2027-01-01, decided:* WinUI's own arrows need no field: `marks.arrow` states their shape, and each part its
      arrow's size, colour and pen. The others get fields or presets' values, which are being built.
- [ ] [error 0.8.4] The model has no field for what GNOME draws here: the line of 1 px between an entry and the
      arrow of an editable drop-down (GN-92.28); the 4 px of shade over the line above an alert's buttons
      (GN-92.11); a marked day, and the calendar's whole size (gnome.md E31); the 870 ms in which a hiding scroll
      bar comes and goes (E24). To decide for each: a field, or a reason why not. Crate: native-theme, the three
      connectors; size M; checked: the rows named; unit: none; release in the sorting: 0.8.4.
      *2027-01-01, decided:* no field for three of them. The line between an entry and its arrow is the line of
      `combo_box.edit_arrow_button`, a preset's value (GN-94.1). A marked day: no calendar of the three toolkits or of
      ours can mark one; a field comes with the first that can. The calendar's whole size: the connectors' calendars
      stand in a popup whose size follows from its cells, so nothing would read it. The other two are being built.
- [ ] [error 0.8.4] The model has no field for what macOS draws here: the 16 px before Cancel in a column of three
      buttons on 15 (F2D-2.4); an alert with a long text or an accessory view that starts at the leading edge on 27
      (MAC-58.8); the empty groove of a progress bar at 0 (MAC-CTL-9.4); a group box's title over its frame; the
      calendar's whole size (MAC-CTL-8.1); a selected row under stripes or a grid, square and as wide as the table
      (MAC-60.58); the line under the title bar and the second row under a table's header under Increase Contrast on
      27 (MAC-57.31); the chosen item of a tool bar that picks a page (MAC-57.21); the rest of a busy bar at each
      end of its way (MAC-49.1); a tooltip that glides to the next control (macos.md E41). To decide for each: a
      field, or a reason why not. Crate: native-theme, the three connectors; size L; checked: the rows named; unit:
      none; release in the sorting: 0.8.4.
      *2027-01-01, decided:* no field for five of them. The groove at 0: `progress_bar.fill.min_size` states it since
      the macOS unit, what is missing is the drawing. The calendar's whole size: as GNOME's, above. The lines under
      Increase Contrast on 27: `window.title_bar` and `list.header` say them, presets' values. The chosen item of a tool
      bar that picks a page: no toolkit here and no widget of ours has such a tool bar. The tooltip: `tooltip.glides` is
      true on macOS, and the 339 and 327 ms until the neighbour's text fit `timings.tooltip_reshow_delay_ms`; from how
      late on the full delay runs again, between 300 and 600 ms, is for the Mac run. The others are being built.
- [ ] [error 0.8.4] egui-widgets and the two other connectors hold values of a menu cut to the window in their own
      code: how often a scroller under the pointer scrolls a step (`STEP_EVERY`, 50 ms, K1005, in all three), and in
      egui-widgets the part of the view a page key scrolls (`PAGE`, 0.9, worked out from GN-89.15;
      `menu/scroll.rs`). They belong in the theme. Settled by: a field for each, stated with its row. Crate:
      native-theme, the three connectors; size M; checked: `git grep` of the two names in the lanes; unit: N2;
      release in the sorting: 0.8.4.

#### The gpui connector

- [ ] [error 0.8.4] In a table that selects nothing and names no mode a press on a header does not move the current
      cell, where K1184 says it does. Crate: gpui; size S; checked: the unit's report; not run; unit: P4; release in
      the sorting: 0.8.4.
- [ ] [error 0.8.4] The Menu key's point for a cell of a pinned column is reckoned as if the column were not pinned
      (K1218). Crate: gpui; size S; checked: the unit's report; not run; unit: P4; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] `SelectingList` and `SelectingTree` do not scroll the current row into view after a press, where
      Qt's views do after their wait (K348); `TablePlace` does. Crate: gpui; size M; checked: the unit's report;
      unit: P4; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] A `SelectingList` of several sections selects in its first section alone. Crate: gpui; size M;
      checked: the unit's report; unit: P4; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] Small faults of gpui's widgets, one change each: a table moved out of its `TablePlace` at run
      time keeps its current cell; adwaita's ring fades in again when its row scrolls back into view; a press on the
      scroll bar's groove away from the handle is not held; a middle press in a field's padding lets the component's
      frame take the focus; a right press on a field's prefix or suffix opens no menu; the dialog's close button and
      the calendar's arrows take the width of macOS' tool button, which no row states for them. Crate: gpui; size M;
      checked: the units' reports; not run; unit: none; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] What gpui's widgets do apart from their platform's: under GNOME a click anywhere on a tree's
      folder turns it, not on its arrow alone (GN-89.12); a side bar's item has no menu and no disabled state
      (GN-89.14); Control, Shift and A in a list of one selectable row unselect nothing (GN-89.6). Under macOS and
      Windows a table keeps gpui-component's keys (windows.md E102). Crate: gpui; size M; checked: gpui README,
      Limits; unit: none; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] In gpui and iced the editable drop-down's arrow changes at once under GNOME, whose fades in 200
      ms (GN-92.28). In all three a drop-down under Windows does not find a letter with an accent by its plain
      letter, as WinUI's does (windows.md E57). Crate: gpui, egui-widgets, iced; size S; checked: the READMEs,
      Limits; unit: none; release in the sorting: 0.8.4.
- [ ] [toolkit] gpui-component draws an icon inside its own widgets as a mask of one colour, so there an icon whose
      colour is not the text's takes the text's. Where the connector or the showcase draws the icon, it keeps its
      own. Crate: gpui; size S; checked: the unit's report; unit: P7; release in the sorting: -.

#### The egui connector and egui-widgets

- [ ] [error 0.8.4] A menu of egui's own buttons over a focused view gets no arrow key and no letter under
      kde-breeze, and the view gets none either; Control with a letter still reaches the application under an open
      menu, where K1300 says that the window gets nothing; and the view behind loses its focused look while a row
      has the focus, which KDE's list keeps. Crate: egui; size M; checked: the unit read the code; not run; unit:
      N2; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] A long drop-down list stands two frames at its top before it shows the chosen row. Crate: egui;
      size S; checked: the unit's report; unit: none; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] The arrow of a part filled with a linear gradient is drawn in one colour. Crate: egui; size S;
      checked: the unit's report; unit: E1; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] egui's number field reads a number with a separator between its thousands only up to the
      separator (GN-89.30), and under Windows' rules a press on one of its arrows takes the focus from the field.
      Crate: egui-widgets; size S; checked: egui-widgets README, Limits; unit: none; release in the sorting: 0.8.4.

#### The iced connector and its showcase

- [ ] [error 0.8.4] `widgets::ComboBox` draws its arrow at rest, under the pointer and disabled, and not pressed
      with the focus (`combo_box.edit_chevron(PRESSED|FOCUS_VISIBLE)`, "not read" in `UNREAD_HOMES` of
      `src/contract/homes.rs`). Crate: iced; size S; checked: that list in the iced lane, whose other lines give a
      reason; unit: S7; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] The header of a disabled table under adwaita, in the same colour as its container, is drawn at
      half its strength over the container, which is faded already: one level off on the window. Crate: iced; size
      S; checked: the integrator's report; unit: none; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] The macOS presets state no `layout.section_gap`, and where a theme states none the iced showcase
      sets a body line between a page's sections, which is another gap than gpui's and egui's. To decide: one gap
      for the three showcases. Crate: iced, gpui, egui (showcases); size S; checked: the presets' snapshots, the
      review of unit S4; unit: S4; release in the sorting: 0.8.4.
- [ ] [toolkit] Home, End and the page keys do not scroll a menu of the menu bar that is cut to the window: the
      state of `iced_aw`'s menu is private. `widgets::Menu` scrolls. Crate: iced; size S; checked: the unit's
      report; unit: none; release in the sorting: -.

#### Documents and scripts

- [ ] [error 0.8.4] docs/showcase-exceptions.toml still lists components of gpui-component that the gpui showcase
      shows since unit S1: `AttachmentActions`, `AttachmentGroup`, the parts of a message and a bubble,
      `ListSeparatorItem`, `Loading`, the header and footer of `Sidebar` and `Table`, `TableCaption`,
      `Questionnaire` and its parts. Their entries are closed, and `scripts/check_known_errors.py` names each row.
      Settled by: the rows taken out when the gpui lane is merged. Crate: docs; size S; checked: the script's notes;
      the gpui lane's copy; unit: S1; release in the sorting: 0.8.4.
- [ ] [error 0.8.4] `.github/workflows/screenshots.yml` takes its macOS pictures on macOS 26; macos-golden-gate is
      macOS 27's and has no picture in the README's gallery. Settled by: a job on a macOS 27 image, and its picture.
      Crate: .github, README; size S; checked: the workflow; unit: none; release in the sorting: 0.8.4.

#### iOS and Material (0.8.5)

- [ ] [error 0.8.5] **What ios-13 and material-3 still leave unstated.** The phones' parts of entries whose desktop
      parts are closed (docs/archive/todo_closed.md, *0.8.4's close-out*): backlog 55, 191, 226, 624, 835, 1216,
      1538, 1649, 2074, 2214, 2445, 2478, 2502, 2530, 2540, 2589, 3813, 4148, 4421, limits L105, L173 and L218,
      sweep O11 and O12. Each closed text says which fields it is about. Settled by: each field stated with its row
      in ios.md or material.md, or a reason in docs/unstated-properties.toml. Crate: native-theme; size L; checked:
      the closed entries; the presets not read for it; unit: none; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] material-3 and ios-13: the order of the rules for the label of a primary button (pressed,
      disabled, under the pointer), which the desktops' presets had wrong and 0.8.4 mended; and the gap between a
      dialog's text and its buttons under material-3. Crate: native-theme; size S; checked: the review of unit M4;
      not read; unit: none; release in the sorting: 0.8.5.

## Limits and showcase exceptions (sorted 2026-12-13)

Each entry here stands for a row of `docs/todo_v0.8.3_correct-values-facts/limits.md` marked NEW (and its rows
of class U) or of `exceptions.md` of class E or U, and names that row after its class; the row holds the
evidence, read at the commits its file names. A row of class U is an `[error]` until a trial is written down
(the rationale's C13). A row of limits.md without an id is named as `scripts/check_known_errors.py` reads it,
`(limits, design run N: …)` or `(limits, YYYY-MM-DD: …)`, by the start of its `limit` cell; those of class U
and release `-` write down in the row what was tried and are `[toolkit]`.

### Limits: connectors/native-theme-gpui/README.md

- [ ] [toolkit] (limits L26) gpui README, Limits: A translucent outline laid outside or across the edge
      shows the fill under it. Windows' 1 px outlines lie outside the fill; in gpui the fill runs under them,
      so the edge has another tone. Crate: gpui; size M; checked: snapshot windows-11 button.body: `align:
      outside`, #0000000f. Way round, not tried: the fill in an inset box of its own, or the colour mixed
      beforehand as egui does; release in the sorting: 0.8.3.
      *gpui round 26 (2026-12-24):* `PartFrame` ends the fill by the line's alignment (README *Strokes*). Left:
      no test of a translucent line outside the edge (windows-11's button); gpui-component's own widgets keep
      the fill under the line.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). The connector's
      `PartFrame` part is built and tested (`a_translucent_line_round_the_fill_does_not_show_it`,
      `a_parts_fill_ends_where_its_line_is_aligned`); what is left is gpui-component's own widgets.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):*
      `widgets::PartFrame` puts the line where the theme says; what is left is the kit's own widgets, whose frames no
      setter reaches.
      *2027-01-01 (unit P10 of 0.8.4):* what stops it lies in gpui: a quad has one fill and one border and lays the
      border over the fill (gpui 0.3.0 `src/scene.rs`, `Quad`), so a caller's style reaches the line's colour and
      width, not where the fill ends.
- [ ] [error 0.8.5] (limits L40) gpui README, Limits: `geometry::accordion` gives no width of the edge. The
      line is 1 px where ios-13 states a third of a pixel, and the same width where a theme file states
      another. Crate: gpui; size M; checked: README; ios.md 74; macos.md 41 becomes 1, so macOS ends right.
      Way round: an accordion of our own, as 4718's arrow and 5634's header ask; release in the sorting:
      0.8.5.
- [ ] [toolkit] (limits L48) gpui README, Widget icons: A freedesktop icon is looked up at 16 px. An icon
      drawn larger than 16 px, or on a scaled display, is the 16 px drawing enlarged, where the theme has one
      of its own for that size. Crate: gpui; size M; checked: icons.rs `WIDGET_ICON_SIZE` = 16. gpui hands the
      asset source a path without a size; way round, not tried: the size the widget draws at in the path;
      release in the sorting: 0.8.3.
      *gpui round 26 (2026-12-24):* `WidgetIcons::icon` looks an icon up at the size it draws at (README). Left:
      gpui-component's resolver still asks for 16 (`WIDGET_ICON_SIZE`, `icons/widget.rs`), and no test pins the
      connector's lookup.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). `icons/widget.rs`
      `WIDGET_ICON_SIZE` is 16 at v0.8.2 as now.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* `Inbox`, the one icon the kit draws far
      from 16 px, is looked up at its own size (unit P3, test `a_name_drawn_large_is_looked_up_large`). The kit's
      resolver gets a path and no size, so the others stay at 16.
- [ ] [toolkit] (limits L49) gpui README, Widget icons: The Markdown task box's mark does not go through
      the resolver. The mark is the toolkit's under every set. Crate: gpui; size M; checked: README. Goes with
      the check mark of every platform, backlog.md 191; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* tried by reading gpui-component 1.2.0:
      its Markdown draws the task's box itself, with no setter and no path of an asset.
- [ ] [toolkit] (limits, 2026-12-16: `[toolkit]`: official GPUI clips to a rectangle only) native-theme-gpui
      README.md, *Lists and tables*: `[toolkit]`: official GPUI clips to a rectangle only. A list or a table
      fills its whole box, so `ViewFrame` moves the view in until its square corners touch the line's inner
      edge: 2.3 px on each side under Adwaita (radius 9, line 1). GPUI Fast cuts the view by the round edge.
      Crate: gpui; size L; checked: gpui 0.3.0 `window.rs` `ContentMask` (a `Bounds`); the connector's test
      `a_view_stays_inside_its_frames_round_corners`; release in the sorting: closed when official GPUI clips
      by corner radii. Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, design run 15: A notch of the wheel is taken as 3 of gpui's lines) gpui's
      number field on macOS and Windows, the wheel: A notch of the wheel is taken as 3 of gpui's lines, so it
      is one step only where the platform sends 3 lines a notch. The constant is gpui's Linux one
      (gpui_platform_linux `SCROLL_LINES`: Wayland's `value120` over 120 times 3, X11's 3), a notch of Qt's
      120 parts on KDE (K243). Windows sends the lines its wheel setting gives (gpui_platform_windows
      `events.rs`, `wheel_scroll_amount`), 3 unless the user changed it, so another setting steps more or less
      than once a notch; macOS was not read. Other desktops are 0.8.4's (the release split of 2026-12-14).
      Crate: gpui; size S; checked: Read gpui_platform_windows' and gpui_platform_macos' wheel events; measure
      a notch on each; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; 0.8.4's close-out):* gpui hands on lines and not notches,
      so only a theme that states `input.wheel_steps` on another system than its own is touched: Windows sends the
      lines of its setting and macOS those the system counts (macos-rows.md F2I-8). `windows-11` steps once for each
      event, in a field with the focus (windows.md E66), and under the macOS presets the wheel steps nothing.
- [ ] [toolkit] (limits, design run 15: A column's index is told from the left) gpui's tables right to left, a
      screen reader: A column's index is told from the left. Right to left `widgets::TableMirror` lays the
      application's first column at the right (K246), and gpui-component tells assistive technology the index
      it lays, counted from the left: the rightmost column is told as the last. Tried: the index is set on
      component's own element round the delegate's content (`TableState::a11y_cell`, and `render_th`'s
      `aria_column_index(col_ix)`), after the delegate returns, and no delegate method is asked for it; the
      trial reads the window's accessibility tree: right to left the headers of the application's columns 0,
      1, 2 are told 2, 1, 0. Crate: gpui; size -; checked: gpui-component 1.0.0 table/state.rs `a11y_cell`,
      `render_th`; the tests `right_to_left_a_columns_told_index_is_its_laid_one`,
      `left_to_right_a_columns_told_index_is_its_own`; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: A `TablePlace` table's Control and a press turn the row over also
      where the application set `TableState::select_on_modifier_click(false)`) gpui's tables, Control and a
      press where the application turned modifier clicks off: A `TablePlace` table's Control and a press turn
      the row over also where the application set `TableState::select_on_modifier_click(false)`. The setting is
      a private field of gpui-component's `TableState`, which the crate cannot read; K274 (2) measured Qt's
      Control and a press. Crate: gpui; size -; checked: gpui-component 1.0.0 `table/state.rs`
      `select_on_modifier_click`; `table_mirror.rs` `TableMirror::cell_pressed`; release in the sorting: -.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, design run 15: The List's own keys move a row at a time and stop at the disabled
      third row) the gpui showcase built without `widgets`, the Basic list's disabled row: The List's own keys
      move a row at a time and stop at the disabled third row. gpui-component's `List` selects every row its
      keys and presses reach, whatever `ListItem::disabled` says (`list/list.rs`, `render_list_item`,
      `select_item`); the showcase refuses the disabled row and puts the List back on the row chosen before,
      but cannot make the List's keys step over it. With `widgets` the crate's `CurrentItem` moves the keys
      past it. Crate: showcases; size -; checked: gpui-component 1.0.0 `list/list.rs` read; `support.rs`
      `SampleListDelegate::set_selected_index`; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: The table's parts are gpui-component's (`Unmapped`)) gpui's tables
      under a shown grid with no line after the last column (`list.grid_line_after_last_column` `false`): The
      table's parts are gpui-component's (`Unmapped`). Each `widgets::TableCell` draws the grid's line on its
      own far edge and does not know whether its column is the last; no preset states `false` (kde-breeze
      states `true`, the others nothing). Crate: gpui; size -; checked: `table_parts.rs` `TableLook::of`,
      `TableCell`; release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what
      stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: The box stands up to 1 device pixel from Breeze's fractional height)
      gpui's combo box through `geometry::select` and `geometry::combobox`, at 1.25 and 1.5: The box stands up
      to 1 device pixel from Breeze's fractional height at 1.25 and up to 1.5 at 1.5. The refinement lays
      `combo_box.field(NONE).margin` (K250, K254) round the frame as the trigger's margin, and gpui lays each
      side of a margin, and the least height, on a device pixel before layout, halves toward zero (gpui 0.3.0
      `src/taffy.rs`, `margin.to_taffy` and the lengths' `to_taffy`, `src/util.rs` `round_to_device_pixel`;
      GPUI Fast 0.1.23 the same in `src/taffy.rs` and `fast/taffy.rs`), so 1 logical pixel at 1.5 is 1 device
      pixel. A box's height in device pixels is whole, so the 1.5 is measured against Breeze's fractional
      logical height (35 × 1.5 = 52.5). Measured (`the_fields_are_as_high_as_breezes`, Noto Sans 7 to 14 pt):
      kit's Select 31.2 for 32 at 1.25 (1 device pixel; 0.75 at 11 and 13.5 pt), at 1.5 1 device pixel, and
      1.5 at 11 and 13.5 pt (34 for 35, 38 for 39); exact at 1 and 2. `widgets::DropDown` lays the margin as
      an inset of its own and keeps Breeze's height within half a device pixel. Crate: gpui; size -; checked:
      the test named; gpui 0.3.0 and gpui-fast 0.1.23 `taffy.rs` read; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: A press in the margin round the frame does not reach the Button)
      gpui's push and tool buttons through `geometry::button` and `geometry::toolbar_button_rest`: A press in
      the margin round the frame does not reach the Button. Qt's `QPushButton::hitButton` tests
      `SE_PushButtonBevel`, the whole box (qtbase `qpushbutton.cpp`, read by the iced review 11), margin
      included (K180, K262); a `QToolButton` is tested by `QAbstractButton::hitButton`, which is taken to test
      the widget's rectangle (`rect().contains`), its margin included (K149): unverified, no Qt source being
      under `kde-measure/` or the cargo registry to read it in. A refinement of gpui-component's Button lays
      the margin as gpui's margin, outside the Button's own box, and gpui tests a press against that box (gpui
      0.3.0 `src/elements/div.rs`, `Interactivity::prepaint`, `insert_hitbox(bounds, ..)`); room inside the
      box would put the fill and border the Button paints on its own box at its edge, not 1 inside. A
      refinement cannot add an element round the Button either, and a wrapper of the application's own, the
      margin as its padding with an `on_click`, would take the press but not the look: gpui-component's Button
      draws its pressed and hovered looks from its own hitbox (gpui-component 1.0.0 `button/button.rs`,
      `Button::render`: `.active`, `.hover`, no `group_active`), so a press in the margin would act with the
      Button drawn at rest. `widgets::Button` is that wrapper with the look: it lays the margin as room of its
      own, which takes the press and shows it. Measured: `a_press_in_a_buttons_margin_presses_it` (push and
      tool buttons: `widgets::Button`'s margin takes the press, gpui-component's refined one does not). Crate:
      gpui; size -; checked: the test named; gpui 0.3.0 `div.rs` and gpui-component 1.0.0 `button.rs` read;
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: Noto Sans' `locl` forms) gpui's text under a Serbian or Macedonian
      locale (K260): Noto Sans' `locl` forms, б (U+0431) among them, are drawn in their general form. K260: Qt
      gives HarfBuzz the language of `QLocale().bcp47Name()`, so under sr and mk the face's `locl` lookups
      apply. gpui's `Font` (family, features, fallbacks, weight, style) and `TextRun` carry no language (gpui
      0.3.0 and GPUI Fast 0.1.23 `text_system.rs`), and a feature alone does not choose a language system. The
      widths the crate measures for K251 and K257 shape in the core's language (`fonts::qt_shaping_language`),
      so a label's box is Qt's while the glyphs in it are gpui's general ones. Crate: gpui; size -; checked:
      gpui 0.3.0 and gpui-fast 0.1.23 `text_system.rs` read; `the_shaping_language_chooses_k260s_form`;
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: In 18 of K259's 180 measured rows the label stands one device row from
      Qt's) gpui's tab label at scales 1.25 and 1.5 (K259): In 18 of K259's 180 measured rows the label stands
      one device row from Qt's. K259 puts the baseline at floor(D x (y + (H + A - Ds) / 2) + 1/2), y the tab's
      top in the window. gpui rounds each element's outer box to device pixels after layout (gpui 0.3.0
      `src/taffy.rs`: "We apply absolute edge rounding for each element's outer box in post-layout rounding",
      before `layout_bounds`), so where D x y is not whole the tab's own top is gone and the crate applies the
      rule to the top gpui lays. Of the 45 rows where D x y is not whole that gives Qt's row in 27; the 18
      others: 1.25 at 7, 8, 10, 11 pt and top 38, 9, 10.5, 12, 13.5 pt and top 39, 14 pt and tops 37 and 38;
      1.5 at 9, 10, 11, 13.5 pt and tops 37 and 39. Crate: gpui; size -; checked:
      `a_tabs_label_stands_on_k259s_row`; kde-measure/tab-label-rows `out_light_x1.25.txt`,
      `out_light_x1.5.txt`; release in the sorting: -. `[toolkit]`: class U with no release, what was tried
      and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: The placeholder and the caret stand at one side) gpui's empty
      single-line field with a placeholder that reads right to left, where the field cannot draw the
      placeholder apart: The placeholder and the caret stand at one side: in the crate's `TextField` over an
      `Input` that takes no `geometry::input` refinement both at the right; in gpui-component's `Input`
      without the crate's `TextField` both at the field's own side, the left of a left-to-right field. K246:
      Qt draws a placeholder by its own direction and the caret by the empty line's. gpui-base lays a single
      line's placeholder and its caret with one alignment (`input/base/element.rs`, `TextElement::prepaint`,
      each line's `align` the state's `text_align`). The crate's `TextField` draws such a placeholder itself
      at the right end of the text's box (`text_field.rs`, `placeholder_apart`), which needs the font
      gpui-base lays the text in, stated only by `geometry::input`'s refinement (`states_font`); without it
      the field puts the empty line at its placeholder's side (`own_side`), and a bare `Input` draws nothing
      of the crate's. Crate: gpui; size -; checked: gpui-base 1.0.0 `input/base/element.rs` read;
      `text_field.rs` `placeholder_apart`, `states_font`, `own_side`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: A label is as wide as gpui lays its text) gpui's tabs and drop-downs
      where the system's face of their font is not measured (K251, K257): A label is as wide as gpui lays its
      text, not Qt's width of it in whole pixels. K251 and K257: Qt measures a drop-down's items and a tab's
      label from the face's hinted advances, rounded up to a whole pixel. gpui gives no face's bytes, so the
      crate reads the system's face of the family (`native_theme::fonts::system_face`) and the core measures
      in it (`TextWidthFace`). Where that fails the crate falls back to gpui's own layout of the text, which
      sums unhinted advances and keeps the fraction: no system face of the family, one of another weight or
      slant, a face with variation axes or without `glyf` outlines, a character the face lacks, text of more
      than one script or with a right-to-left character (`widgets/bounding.rs`, `bounding_width` and
      `natural_width`), and builds without the `system-fonts` feature or off Linux and FreeBSD. How far a box
      then lies from Qt's was not measured. Crate: gpui; size -; checked: `widgets/bounding.rs` read; release
      in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the
      row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: A row below the view is brought to a whole row's top) gpui's tables, a
      row scrolled into view where the wheel left the view at part of a row: A row below the view is brought
      to a whole row's top, where KDE's per-pixel view scrolls the least pixels. The mirror scrolls a row into
      view by whole rows, as KDE's default views do (K274 (1), K296); gpui-component's list scrolls by pixels
      under the wheel, so a view can stand at part of a row, which KDE's default view never does (K354: 96
      where KDE's per-pixel list scrolls to 84, 150 for its table's 134). Crate: gpui; size -; checked:
      `table_mirror.rs` `TableMirror::reveal`; K354; the design ruling on probes P1 to P8, G-1; release in the
      sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own
      (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: The last row stands at the view's bottom) gpui's tables, a scroll that
      reaches the end of the rows: The last row stands at the view's bottom, where KDE's view stops at the
      rows left less the whole rows it shows. KDE leaves the fraction blank below the last row (K298: 6 for
      11 rows at 5.72 in view; K354: 17 and 25); gpui's `uniform_list` clamps its pixel offset to the content
      less the viewport (gpui 0.3.0 `elements/uniform_list`, `max_scroll_offset`), so 5.28, 16.47 and 24.47
      rows. Crate: gpui; size -; checked: gpui 0.3.0 `uniform_list` read; the tests
      `a_removed_current_rows_successor_out_of_view_is_scrolled_to_its_old_place`,
      `a_removed_block_scrolls_to_the_new_current_rows_old_place`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: A click on a row of a `DataTable` outside a `TablePlace`) gpui's
      tables outside a `TablePlace`, a click on a row: A click on a row of a `DataTable` outside a
      `TablePlace` scrolls the row into view at once, at its release. K348 and K362 measured KDE's views
      scroll nothing at a press and show the current item whole one double-click interval later.
      gpui-component's table selects at the click with its scroll on: `TableState::on_row_left_click` calls
      `select_row(row, true)` (the row to the view's top or bottom) and `on_cell_click` calls
      `select_cell(row, col, true)` (the row to the view's centre). Tried: in a `TablePlace` the mirror takes
      every press on a row at the press, before component's click, and chooses without a scroll
      (`TableMirror::cell_pressed`); a bare `DataTable` has no element of the crate's round it to take the
      press. gpui-component's `List` scrolls nothing at a click (`ListState::on_action_confirm`), and the
      showcase's list waits as KDE's (`support.rs` `start_list_wait`). Crate: gpui; size -; checked:
      gpui-component 1.0.0 table/state.rs `on_row_left_click`, `on_cell_click`; release in the sorting: -.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, design run 15: A `DataTable` outside a `TablePlace` has no current cell) gpui's tables
      outside a `TablePlace`, the keys that move the current cell alone: A `DataTable` outside a `TablePlace`
      has no current cell: Ctrl+Home, Ctrl+End and Control with the arrows change nothing, and Tab moves the
      focus out. K256: Qt moves the current cell with Control's keys and leaves the selection where it was,
      and Tab and Backtab go to the next and the previous cell (qtbase v6.12.1 `qtableview.cpp`,
      `QTableView::moveCursor`). gpui-component's table has no current cell apart from its selection. Tried:
      the crate's current cell (`TableMirror::current`) is moved by the keys `TablePlace` takes on its own
      element round the table (`current_keys`); gpui hands a key to the focused element and to the elements
      round it alone (`Window::dispatch_key_event` along `DispatchTree::dispatch_path`), the table's focus
      lies on gpui-component's own element, and the delegate's elements (`TableDelegate::render_tr`,
      `render_th`, `render_td`) lie inside it, so none of them hears a key; a binding of the crate's in
      component's `Table` context reaches only component's element, which has no listener for an action of
      the crate's. A bare `DataTable` has no element of the crate's round it to take the keys. Crate: gpui;
      size -; checked: gpui 0.3.0 `window.rs` `dispatch_key_event`, `key_dispatch.rs` `dispatch_path`;
      gpui-component 1.0.0 `table/data_table.rs`, `table/state.rs`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: Composed text is underlined by gpui) gpui-base 1.0.0's text input, under
      gpui-component's `Input` and `widgets::TextField`: Composed text is underlined by gpui-base's own line: 1 px,
      solid, in the text's colour. gpui-base gives the marked range a literal `UnderlineStyle` 1 px thick, not wavy;
      no setting. Equal to KDE's (K92 to K94) where the font's underline is 1 px thick, else the toolkit's. Crate:
      gpui; size -; checked: gpui-base 1.0.0 `src/input/base/element.rs`, the marked run, read; the ruling on the
      class (d) items, reviews/design-d-items.md, item 15; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-27: On GPUI Fast 0.1.24 gpui-component's 1 px line at a resizable column's edge lies over the header section's separator in every table)
      gpui README, Lists and tables (the paragraph on `HeadCell`): On GPUI Fast 0.1.24 gpui-component's 1 px line
      at a resizable column's edge lies over the header section's separator in every table. Inside a `TableLayer`
      the section's fill and separator are painted in a nested layer, which official GPUI 0.3.0 draws after the
      table's layer, so the separator hides component's line (`table_row_border`, `border` under the pointer), as
      Breeze draws only its own; on GPUI Fast 0.1.24 component's line comes after the separator in the scene that
      holds both, hovered, pressed and selected too (round 37g read both quads in one scene in all four tables,
      `scene_read::scene_place`). With gpui-component 1.0.0 and GPUI Fast 0.1.23 a table without component's
      border held it. Tried, each failed: the separators painted after the table's child in a nested layer, and in
      a sibling layer after the table's layer (round 37c: each doubled every separator and left them under the
      line); drawn deferred (`Window::defer_draw`, round 37e: the separator lies over the line, but deferred draws
      are painted after the window's whole tree, gpui-fast 0.1.24 `window.rs`, `draw_roots`, so a box the window
      paints after the table over its header, as gpui-component's `Sheet` or a bar floating over the table, lies
      under the separator). Not tried: finding which GPUI Fast 0.1.24 change puts component's line after the
      nested layer's separator (`fast/layer_primitives.rs`, `ScenePurpose::RowRecording`, read, not settled).
      Crate: gpui; size -; checked: the tests `in_a_table_layer_the_separator_lies_over_components_line` (both
      engines, round 37g), `a_sections_line_lies_over_its_own_fill` and
      `each_sections_line_takes_its_own_states_separator` (official GPUI alone),
      `a_box_painted_after_the_table_lies_over_its_separators` (all four tables, both engines); the deferred
      trial's run (round 37e report); release in the sorting: closed when GPUI Fast draws a nested layer above
      its parent's later shapes again. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-27: Under client-side decorations an inactive window's frame line is the installed theme's, not the one the theme resolved for an inactive window states)
      gpui README, the title bar's paragraph (Chrome & containers): Under client-side decorations an inactive
      window's frame line is the installed theme's, not the one the theme resolved for an inactive window states.
      kde-breeze states the inactive window's frame line apart from the active one's (`presets/kde.rs`,
      `title_bar_inactive_frame`). The title bar's foot takes it (`geometry::title_bar_inactive`, and
      `geometry::title_bar_inactive_unmapped` names it where unstated); the client frame round the window does
      not: gpui-component's `Root` wraps every window in its `WindowBorder` (`WindowStateHost::decorate`), which
      paints its line in the one installed `cx.theme().window_border` and reads the window's activation only for
      its shadow's opacity, with no hook for the line. Not tried: a swap of the global `Theme`'s `window_border`
      at each change of activation, as the global is one for every window (a second window would draw the first
      one's state) and each swap wakes every observer of the `Theme`. The request, not sent without the
      maintainer's approval: a frame line for an inactive window (a token, or a `WindowBorder` that takes its
      colour). Crate: gpui; size -; checked: gpui-component 1.1.0 `src/window_border.rs` (`WindowBorder`,
      `border_color`, `is_window_active`) and `src/root.rs` (`WindowStateHost::decorate`) read, no test pins it
      (gpui round 37h); release in the sorting: closed when gpui-component's client frame takes an inactive
      window's line. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own
      (the rationale's C13).
### Limits: connectors/native-theme-egui/README.md and the crate's mapping document

- [ ] [wish] (limits L66) egui README, Limits: A ring of the kind underline or fill is not drawn (a
      global one makes `to_theme` fail). Windows' focused field is marked by a 2 px line at its lower edge;
      egui cannot take that mark from the theme. Crate: egui; size M; checked: windows.md D22 is the value.
      The plugin paints the ring itself, so it can paint a line; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* decided in
      docs/todo_v0.8.4_desktops-spec.md (*A focused field*): WinUI's line is the field's own bottom side in its
      state, which egui draws; no platform asks for a global ring of that kind.
- [ ] [toolkit] (limits, 2026-12-16: The row of a text egui's own `Button` or `Label` places) egui README,
      Limits: The row of a text egui's own `Button` or `Label` places. At scale 1 it stands 1 px low at 7 pt
      (Hack, Ubuntu Light) and at 13.5 pt (Hack), and on KDE's row (K188) at 9 and 10 pt; at 1.25, 1.5 and 2
      it is 1 px off in some boxes. No setting of egui's moves a row inside its line, `[toolkit]`; the widgets
      crate's own texts stand on KDE's row. Crate: egui; size -; checked: the trial in boxes 30, 32 and 34
      high, the figures in the README's entry; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-16: Under a Serbian or a Macedonian locale б is drawn in its general form)
      egui, every text epaint shapes: Under a Serbian or a Macedonian locale б is drawn in its general form.
      Qt shapes every text in its locale's language, which turns on a face's `locl`: Noto Sans' б is glyph
      2092 under sr and mk, 457 under en, bg and ru, 0.09375 px wider at 10 pt (K260). epaint gives its shaper
      no language and egui has no setting for one; the widths and the advance the connector measures as Qt
      does (`fonts::bounding_width`, `fonts::natural_width`, `fonts::space_advance`) shape in Qt's language
      (`native_theme::fonts::qt_shaping_language`), so a measured box fits Qt's text, not the one drawn.
      Crate: egui; size -; checked: K260; epaint 0.38.0 `text/text_layout.rs` (read:
      `guess_segment_properties`, no language set); the test `kde_s_text_takes_the_locale_s_local_forms`;
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-16: A vertical scroll bar stays at the right from right to left) egui README,
      Limits, Scroll bars: A vertical scroll bar stays at the right from right to left. Breeze's is at the
      left (K246); egui's `ScrollArea` has no option for the side. Crate: egui; size -; checked: K246; the
      README's entry; release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what
      stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: The run-out after a touch drag is egui's) egui mapping document, `[unwritten]`:
      The run-out after a touch drag is egui's (`spacing.scroll.kinetic.decay_time`, 0 under reduced motion). egui
      coasts after a drag only where drag-to-scroll is on, by default on a touch screen alone
      (`DragScroll::OnTouch`), its speed falling by a time constant; Qt Quick's flick slows at a constant 1500
      px/s², from at most 2500 px/s (K80), which a time constant cannot state. The model has no field and gets none.
      Crate: egui; size -; checked: egui 0.38.1 `containers/scroll_area.rs` (`DragScroll`) and `style/scroll.rs`
      (`KineticScrollStyle::decay_time`), read; the connector's `style::finish`; the ruling on the class (d) items,
      reviews/design-d-items.md, item 5; release in the sorting: -. `[toolkit]`: class U with no release, what was
      tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: Below scale 1 a line egui's own widget draws lies where egui places it)
      egui README, Limits, Strokes & borders: Below scale 1 a line egui's own widget draws lies where egui places
      it, on egui's `f32` pixels. KDE draws a pen thinner than a device pixel as one device column or row at
      floor(s × c) at alpha w × s (PEN, K394 to K417). The width is built: the install plugin hands epaint every
      stroke thinner than a device pixel one device pixel wide at alpha w × s (`pixels::thin_strokes`); stating
      it in egui's `Style` was rejected, as a `Frame` lays its stroke's width around its content. The place is
      egui's: a rectangle's line inside the edge egui rounds from its `f32` product, a segment on the pixel middle
      egui rounds it to, not floor(s × c) in doubles; at 0.7 the product puts 36 of the whole places below 2,000
      on the other side of a tie. The connector's and the widgets crate's own parts follow PEN and CHILD in
      doubles (`pixels::ThinPen`, `pixels::DeviceBox`). Crate: egui; size -; checked: egui 0.38.0
      `Frame::total_margin` and epaint 0.38.0 `src/tessellator.rs` (`stroke_path`, `tessellate_rect`,
      `tessellate_line_segment`), read; the tests `a_span_is_worked_in_doubles_from_the_stated_scale`,
      `with_an_atlas_a_line_thinner_than_a_device_pixel_is_one_row`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: Below and above scale 1 a popup of a window off the screen's origin can
      lie one device pixel off KDE's place) egui's popups, menus and drop-downs: KDE puts a popup at r(s × g),
      g its global logical place (probe Q13, K558 X11, K559 KWin Wayland); egui draws it as an `Area` in
      the window's own surface, at the window's device origin plus egui's rounding of its place in the window,
      one device pixel off where the roundings disagree. Wayland tells a client no window place (winit 0.30.13
      `inner_position`); on X11 egui-winit gives it (`ViewportInfo::inner_rect`), so the widgets crate's own
      popups could be moved by the difference, egui's own not; not built. Crate: egui, egui-widgets; size -;
      checked: egui 0.38.0 `src/containers/area.rs`, egui-winit 0.38.0 `update_viewport_info`, winit
      0.30.13's Wayland window, read; release in the sorting: -. `[toolkit]`: class U with no release, what
      was tried and what stopped it being the row's own
- [ ] [toolkit] (limits, 2026-12-23: egui's own widgets count a double click within the drag distance as a
      straight line) egui README, the mapping table; `ThemeAtlas::install`: KDE pairs a double click's second
      press within 5 px of the first on each axis (K505, K541, K542), the drag distance apart (K544). egui has
      one distance for both, `InputOptions::max_click_dist`, which the install plugin sets to the theme's
      `timings.drag_threshold_px` (kde-breeze 10): a stock egui widget's double click reaches 10 points as a
      straight line from the first click's release. The crate's views pair their own presses as KDE does
      (`views::Presses`). Crate: egui; size -; checked: egui 0.38.0 `src/input_state/mod.rs` (`click_count`,
      `PointerState::begin_pass`), read; the test `a_drag_starts_past_the_themes_distance`; release in the
      sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own
      (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-27: No colour of the window's title bar, only light or dark)
      egui README, Limits, *The window's title bar*: No colour of the window's title bar, only light or dark. The
      window system draws the bar: eframe's `ViewportBuilder::with_decorations(true)` leaves it to the system, and
      egui hands it light or dark alone (`ViewportCommand::SetTheme`, the plugin's `Options::sync_window_theme`),
      as iced's L119. KWin 6.8.4 takes a window's scheme as a colour scheme file, by the X11 property
      `_KDE_NET_WM_COLOR_SCHEME` or the Wayland object `org_kde_kwin_server_decoration_palette` (design run 6, as
      L119 cites it). The Wayland route needs new `unsafe` (C13); the X11 route cannot be tried here: Plasma 6.8
      ships no X11 session and no `kwin_x11` is in the distribution's repositories (`pacman -Ss '^kwin'`: kwin
      6.8.4, Wayland only, 2026-12-26). Not built (egui round AU). Crate: egui; size -; checked: the egui README;
      native-theme-egui src/plugin.rs, the window theme's doc; release in the sorting: 0.8.3 (iced's L119, the
      same limit, is open as `[error 0.8.3]`). `[toolkit]`: class U, what was tried and what stopped it being the
      row's own (the rationale's C13).
### Limits: connectors/native-theme-egui-widgets/README.md

- [ ] [toolkit] (limits, 2026-12-23: Below scale 1 what an application lays in a table's body cell, and where
      egui tests the pointer, stand up to half a device pixel off the cell's ground and lines) egui-widgets
      `table::Table`: the table draws its body in the header's frame (the ruling 3a); a cell's contents and its
      pointer rectangles stand where egui's scroll area rounds the content, up to half a device pixel off. Crate:
      egui-widgets; size -; checked: egui 0.38.0 `containers/scroll_area.rs` (`ScrollArea::begin`), egui_extras
      0.38.0 `src/table.rs`, read; the tests `below_one_the_body_is_drawn_in_the_headers_frame`,
      `below_one_a_scrolled_body_moves_its_rows_by_whole_device_pixels`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [error 0.8.4] (limits L105) egui-widgets README, Rendering notes: `switch.show_state_glyphs` is not
      drawn. No preset states it. macOS, iOS and GNOME have a setting that puts marks on switches; what each
      draws was not read. Crate: egui-widgets, gpui, iced, native-theme; size M; checked: snapshots: empty in
      all seven. Sources to read: libadwaita `_switch.scss` and the desktop's setting for it; `tools/os-probe`
      and `tools/ios-host` with the setting on (CI); release in the sorting: 0.8.4+0.8.5.
      *Class changed 2027-01-01 ([measure 0.8.4] before; unit F1 has read it):* WinUI draws no marks and has no
      setting for them (windows.md E97); GNOME draws two when `show-status-shapes` is on (gnome.md E71). Left: unit G3
      for GNOME, unit W1 for Windows. macOS has the setting, what its switch then draws is [unknown] (macos.md E46;
      limits.md has the row). iOS is 0.8.5's.
      *2027-01-01 (0.8.4's close-out):* the GNOME reader gives the setting (unit G3). Left: none of the three
      connectors draws the two marks; gnome.md E71 and macos.md E46 have their shapes.
      *2027-01-01:* "[unknown]" above is no longer so for macOS: the marks' places, sizes and colours are measured
      (MAC-53.1 to MAC-53.3, MAC-56.3). The marks are being built. Left for the Mac run: the line of the ring of a switch
      that is off, its width and its colour, at scale 2.
- [ ] [error 0.8.5] (limits L109) egui-widgets README, Limits: egui underlines a link on hover or focus
      whatever the theme states. A platform whose links have no line shows one under the pointer. Crate:
      egui-widgets; size S; checked: egui 0.38.0 widgets/hyperlink.rs:49; links.rs module text. The text can
      be painted by our own widget; release in the sorting: 0.8.5.
- [ ] [toolkit] (limits, 2026-12-16: Hebrew or Arabic text stands at the left of its field) egui-widgets, the
      text fields: Hebrew or Arabic text stands at the left of its field. Qt puts a field's text by the text's
      own direction (K246); egui's `TextEdit` has one alignment for the field and nothing that tells its
      text's direction. The left is right for Latin text, the placeholder and an empty field's caret. Crate:
      egui; size -; checked: K246; egui 0.38.0 `widgets/text_edit/builder.rs` (read); release in the sorting:
      -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-16: From right to left a table wider than the view) egui-widgets,
      `table::Table` in a horizontal `ScrollArea`: From right to left a table wider than the view of a scroll
      area that scrolls across reaches all its columns only where the application says it stands in one. Qt's
      view scrolls from its right edge (K246). egui gives a widget no way to ask whether an area around it
      scrolls across: `UiStackInfo` of a scroll area carries no direction, and the area's directions are
      private. With `Table::in_horizontal_scroll_area(true)` the table overflows at the right, inside the
      area's content, and the area starts at the table's right edge and keeps as far from it as the table
      grows, as far as the area can scroll (at its start the table's right edge moves in its place); without
      it the table overflows at the left, where no offset reaches. The table scrolls the area by a scroll
      delta, of which egui keeps one a pass: another area that scrolls across and ends first takes it (one
      laid after the table inside the same area; where the area round the table scrolls only down, the next
      one that scrolls across), and an animated area keeps it as its target for the next pass, which a wheel
      scroll in the same pass drops and a running scroll animation takes on at its own pace, the right edge
      moving meanwhile. Crate: egui; size -; checked: K246; egui 0.38.0 `ui_stack.rs`,
      `containers/scroll_area.rs`, `Ui::scroll_with_delta_animation` (read); the tests
      `from_right_to_left_a_table_in_a_horizontal_scroll_area_is_reached_whole`,
      `from_right_to_left_a_scrolled_table_keeps_its_right_edge_in_every_pass`,
      `from_right_to_left_a_table_scrolled_to_its_start_keeps_its_last_column_in_view`,
      `from_right_to_left_columns_sized_after_the_first_pass_keep_the_right_edge`,
      `a_table_told_of_a_scroll_area_it_is_not_in_scrolls_none`; release in the sorting: -. `[toolkit]`: class
      U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [wish] (limits, 2026-12-23: A press on a row scrolls the current item whole the double-click
      interval and 100 ms later) egui-widgets README, Limits; showcase-egui, the Basic list;
      `sidebar::Sidebar`: A press on a row scrolls the current item whole the double-click interval and
      100 ms later, by a rule partly not measured. Measured by
      probes P1b and P17 (K362, K363) and built: counted from the press; a press of any button on a row
      starting it, with Ctrl or Shift too, on the current row too, a second press anew, one on a disabled
      row, under the rows or on no row not; any key the view receives while it holds the focus (one that
      changes nothing too) or any scroll of the view that moves it ending it with no scroll at its end; the
      focus leaving, a press on the scroll bar's handle that moves nothing and rows inserted or removed not.
      A key ends it as it goes down, its release does not (K444, probe G4). Measured by probes Q1 and
      Q6 and built: the wait ends the interval and 100 ms after the press (K503), a side bar's too as
      KDE's page list (K466); a left double click, its second press on the same row less than the
      interval after the first and within 5 points of it on each axis (kde-breeze's
      `timings.double_click_distance_px`, which the views read; K541, K542), with no press of
      another button between (K537), ends it with no scroll and leaves the current item where it is
      (K465, K500 to K505); a right or a middle double click leaves it running (K552). Not
      measured: Qt's coarse timer's 5 % either way, not copied; the side bar counts a scroll from one device
      pixel on and reads the nearest scroll area round it, also one that scrolls across alone. Crate:
      egui-widgets, egui; size S; checked: K303, K348, K362, K363, K444, K465, K466, K500 to K505;
      the tests `a_double_clicks_second_press_after_a_key_leaves_the_current_item`,
      `a_ctrl_double_click_leaves_the_item_deselected`, `a_third_press_after_a_double_click_chooses`,
      `a_press_shows_its_row_whole_one_double_click_interval_later`,
      `a_key_during_the_wait_ends_it_with_no_scroll`, `a_scroll_during_the_wait_ends_it_with_no_scroll`,
      `any_key_ends_the_wait_and_the_focus_leaving_does_not`, `a_right_press_starts_the_wait`,
      `a_press_on_the_basic_list_shows_its_row_whole_one_double_click_interval_later`,
      `a_wheel_or_a_key_during_the_basic_lists_wait_ends_it`, `a_double_click_ends_the_wait_with_no_scroll`,
      `a_press_on_a_sidebar_item_shows_it_whole_after_the_wait`. Sources to read: a probe of a double
      click's second press moved on a slant; release in the sorting: 0.8.3.
      *Retagged 2026-12-28* (the 0.8.3 close-out, rechecked after egui rounds BC, BD and BE, aafd45124, 5285443f8,
      18c8cc699, which changed the table's press, release and click rules in `table.rs`, not the wait): what is left
      is a measurement, the triage's MEASURE-0.8.4: a double click's second press moved on a slant (the views
      count the theme's distance on each axis, K505, K541, K542) and Qt's coarse timer at intervals other than 200,
      250, 400, 900 and 1000 ms (K503, K780; the README's Limits say so). The side bar's scroll is settled since:
      only the view's own scroll ends its wait (K1065, 65db327af).
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* what
      is left is a second press moved on a slant.
- [ ] [toolkit] (limits, 2026-12-23: An application's scroll of the body while a scroll from before the press
      still moves it ends no wait) egui-widgets README, Limits; showcase-egui, the Basic list: KDE's view ends
      the wait at any scroll that moves it, the application's too (K362); the list and the table end it at none
      that was moving as the wait began (egui's smoothing of a wheel's notch, an animated scroll) until the body
      stands still or the user scrolls it again, so an application's scroll in those passes is taken for the
      moving one. Crate: egui-widgets, egui; size -; checked: egui 0.38.0 `scroll_area::State` (`offset_target`,
      `vel` private), `PassState::scroll_target` behind the `pub(crate)` `Context::pass_state`, egui_extras'
      `TableBuilder` (no read of `scroll_to_row` or `vertical_scroll_offset`), read; the tests
      `a_scroll_moving_at_the_press_ends_no_wait_in_the_basic_list`,
      `a_scroll_during_the_wait_ends_it_with_no_scroll`; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13). Way round, not
      tried: a call by which the application tells the table of its own scroll.
- [ ] [toolkit] (limits, 2026-12-23: A press that moves a table's focus to another cell leaves Escape's filter
      off for one pass) egui-widgets `table::Rows::row`: KDE's view keeps the focus at Escape (K381); egui sets
      an event filter only on a widget that had the focus in the last pass too (egui 0.38.0
      `Memory::set_focus_lock_filter`), and `request_focus` puts back the default one, so an Escape in the pass
      right after a press that moved the focus to another cell drops it. One frame, not reachable by hand.
      Crate: egui-widgets; size -; checked: egui 0.38.0 `memory/mod.rs`, read; review U, minor 4; release in
      the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's
      own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: AltGr and a key reaches the menus' mnemonics as the character it types,
      on X11 and Wayland) egui-widgets `menu::mnemonic`, `typed`: core's `MnemonicKey` keeps keys with AltGr
      held out of the mnemonics (not measured); egui's `Modifiers` has no AltGr and egui-winit hands on the
      composed text with `alt` from winit's `alt_key()` alone, so AltGr+o reaches the crate as a plain `ø`,
      which a label marking `&ø` in an open menu takes. Crate: egui-widgets; size -; checked: egui-winit
      0.38.0 `lib.rs`, read; test `altgr_is_not_the_plain_letter`; review AC, minor 4; release in the sorting:
      -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: With a bar's menu open, a key the menu passes on reaches no plain key
      handler of the window) egui-widgets `menu::mnemonic`, `menu_key`: in KDE's Qt the key goes on to the bar
      and the window as a plain key press, firing no shortcut and reaching no focused widget (K682, K694), but
      the window's key handler sees it; egui hands an application its shortcuts and its key handling in one
      input, so the crate uses the key up (core round 43's `PassOn`) and a plain handler does not see it.
      Crate: egui-widgets; size -; checked: kde-more.md K682, K694, core round 43; egui 0.38.0
      `src/input_state/mod.rs`, read; test `a_key_a_bars_menu_passes_on_reaches_no_shortcut_and_no_field`;
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-24: A popup egui lays for the application, not through the crate, lands where
      egui rounds it on X11, not where KDE's Qt puts it) native-theme-egui `popups::place`, `place_popup`: egui
      keeps only the place it rounded an area to, so K558's r(s × (r(W / s) + o)) − W is applied only where the
      crate hands the plugin egui's place for the popup before it rounds it (the drop-down's lists, the date
      picker's calendar and month menu, a `BarTitle`'s and a `SubMenu`'s menu); egui's own `ComboBox`, `Popup`,
      menu bar menus and context menus an application opens itself stay one device pixel off where the
      roundings differ, unless it calls `place_popup`. Crate: egui; size -; checked: kde-more.md K558; egui
      0.38.0 `src/containers/area.rs`, read; tests `the_plugin_moves_a_popup_to_kdes_place_where_the_theme_states_it`,
      `the_open_list_lands_where_kdes_qt_puts_a_popup`; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-24: egui's own context menu opens at the pointer's place in the window and
      lets a press outside it through) egui `Response::context_menu`, `Popup::context_menu`: KDE's Qt opens a context
      menu at the pointer's global logical position rounded, flipped or slid at the edges (K701 to K703), and a press
      outside it closes it and reaches no widget (K705, K706); egui's own, which an application opens itself, keeps
      egui's place and hands the press on, and egui gives no hook for either. The crate's `menu::ContextMenu` does
      both where the theme states `layout.popup_placement` `GlobalRounded` and `layout.context_menu_dismissal`
      `OutsidePressConsumed` (`native_theme_egui::context_menu_place`, `consume_outside_press`). Crate: egui; size -;
      checked: egui 0.38.0 `src/containers/popup.rs`, read; tests
      `a_context_menu_opens_at_the_pointers_rounded_logical_place`,
      `a_context_menu_flips_and_slides_at_the_edges_as_kdes`,
      `a_press_outside_a_context_menu_is_used_up_where_the_theme_says_so`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [wish] (limits, 2026-12-23: At scale 1 and above a frame egui's own widget draws lies on egui's
      stroke kind, not on the part's stated stroke inset) egui: at scale 1 and above a `Button`'s,
      `TextEdit`'s, `ComboBox`'s or `Frame`'s line drawn by egui keeps egui's place (inside by its
      `StrokeKind`, half-width inset, circular corners), where Breeze lays the pen on the part's stated inset
      with its corners cut per axis (K215; probe FP); egui's `Visuals` and `Frame` hold no inset. Below scale
      1 under `QtRaster` audit 152 lays every frame the install plugin names on its part's stated path
      (`style::frame_paths`, `pixels::thin_strokes`; tests
      `below_one_a_named_frame_lies_on_its_part_s_stated_path`,
      `below_one_kde_breezes_frames_lie_on_their_parts_stated_paths`; the close-out run of the ignored
      `below_one_every_named_frame_lies_on_its_stated_path_through_a_period` closes it there). Crate: egui;
      size M; checked: K215, probe FP, round AD's report item 4; review AD S2; design-audit-152.md; release
      in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). Below 1 it is built (audit
      152: `style::frame_paths`, `pixels::thin_strokes`, fc945326d); at 1 and above egui's own widgets keep egui's
      `StrokeKind`, as at v0.8.2.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* half a
      device pixel and corner pixels of egui's own widgets; the crate's own lie right.
- [ ] [toolkit] (limits, 2026-12-25: Below scale 1 a frame of egui's own widget is laid on its part's stated
      path only where the plugin can name the part) egui `style::frame_paths`, `pixels::thin_strokes`: the
      plugin names a surface's and a popup's frame by its carrier, a widget's frame by the exact width,
      corners and colour the atlas wrote for it, and where two parts of different paths share those by the
      fill written under it; a widget frame whose colour changed after it was written (an
      application's `Ui::multiply_opacity` or `set_opacity`, a `disabled_opacity` below 1, a row hovered while
      its popup fades, a field's line while its fade runs) keeps egui's geometry, 0.0005 or 0.001 off the
      stated inset and up to 0.0015 off the stated corner; egui 0.38's widget frames carry nothing else that
      names the part (`Frame::paint`, `theme/default_style.rs`). Crate: egui; size -; checked:
      design-audit-152.md, sections 6 and 7; design-audit-152b.md; test
      `no_two_frames_of_different_paths_share_a_line_and_a_fill`;
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [wish] (limits, 2026-12-23: Below scale 1 a table's titles and columns stand off KDE's whole
      logical places) egui-widgets `table::Table`: Qt lays a header's sections on whole logical pixels
      (K454); egui lays a table's columns below 1 where its layout puts them, half a point off at some scales
      (at 0.8 the column line at 95.0 for KDE's 94.5; from right to left at 0.9 the line between two titles at
      186.5 for 187), so the device column a line falls on, and from right to left whether G10's clip keeps it,
      can differ from KDE's. The rules on the place (PEN, CHILD, G10) are built. Crate: egui-widgets; size M;
      checked: K152, K256, K454; round U's report; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). 396a4ef46 (K1085) gives
      the stretched share in whole logical pixels; below 1 the sections' edges are still egui's layout, and no test
      reads the entry's scales (0.8 left to right, 0.9 right to left).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* half a
      point, below scale 1 only.
- [ ] [wish] (limits, 2026-12-23: Below scale 1 the tab bar's last device row holds what iced's bar
      draws there) native-theme-iced src/widgets/tab_bar.rs, the bar's last row: Below scale 1 the tab bar's
      last device row holds what iced's bar draws there, not the current tab's outline. Probe G1 (K440)
      recorded it: the current tab is one antialiased rounded path down to y h + s² + 0.4995, below the bar, so
      below 1 its pen's band falls on the bar's last device row (0.4, 13.5 pt, row 32 under tab 0: #e8eaea
      light, #272a2d dark), and the base line is an aliased line at y = h cut by the bar's clip; the focus line
      there is U + s (Highlight − U) over that pixel (K441, 71 of 72). The connector draws neither the tab's
      outline below the bar nor the base line so. Crate: iced; size M; checked: probe G1, `out_g1_tabbase_*`,
      `out_g1_tab1.txt` (K440, K441); K252; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). No K440 or K441 handling
      in `widgets/tab_bar.rs`; iced had no below-1 fidelity at v0.8.2.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* one
      device row, below scale 1 only.
- [ ] [toolkit] (limits, 2026-12-23: At 0.8 a dialog's title's ink lies on whole device rows)
      native-theme-iced src/widgets/dialog.rs, the title: `[toolkit]`: At 0.8 a dialog's title's ink lies on
      whole device rows. Probe G3 (K443): KDE places the heading's ink continuously, its first row
      ceil(s Y + a) and its last floor(s Y + b), at 0.8 a in (3.8, 4] and b in [15.4, 15.6), 11 or 12 rows
      high. iced's renderer draws each glyph's origin on a whole device row (cosmic-text 0.15.0
      `LayoutGlyph::physical`, iced_tiny_skia 0.14.1 `draw`), so the ink is 11 rows wherever it stands; the
      trial at 0.8 puts it within a row of KDE's, 5 of 10 places one row off. Crate: iced; size -; checked:
      probe G3 (K443); K269 (4); the test `at_four_fifths_the_titles_ink_lies_within_a_row_of_kdes`;
      not tried: the title laid unsnapped, which by those sources the renderer rounds as the connector's
      baseline does; release in the sorting: closed when iced's renderer places glyphs off the device
      rows. Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-23: Below scale 1 the submenu a pointer opens in the menu of `menu::panel` in an application's own `MenuBar` follows where `iced_aw` laid the rows)
      native-theme-iced src/widgets/menu.rs, `EntryWidget`, `panel`: `[toolkit]`: Below scale 1 the submenu a
      pointer opens in the menu of `menu::panel` in an application's own `MenuBar` follows where `iced_aw` laid
      the rows, less than a device pixel off where they are drawn. The crate lays its menus as KDE lays a window
      (rule WIN), the bar's and, since review 33 M1, that menu with `menu::style`, the rows moved with the panel
      and as much wider, their hover, press and release tested where they are drawn (review 33 S1); `iced_aw`
      opens a submenu by its own layout of the rows. A bar's menus are fixed (review 34 S2): its overlay hands
      `iced_aw` the pointer where the row drawn under it is laid out (`Delayed::back`); no widget of the
      connector stands between an application's own bar and its menus. Crate: iced; size -; checked: the ruling
      on scales below 1, part 2, section 3; review 32, S1; review 33, M1 and S1; review 34, S2; the tests
      `below_one_an_own_bars_menu_is_laid_as_a_window`, `below_one_the_pointer_meets_the_rows_as_drawn`,
      `below_one_a_pointer_opens_the_submenu_of_the_row_drawn_under_it`; release in the sorting: closed when
      `iced_aw` lays its menus on device pixels. Entered as the row's own `[toolkit]`.
- [ ] [wish] (limits, 2026-12-23: A fading part whose fill and line are not laid as one set of cells shows its fill under its line)
      native-theme-iced src/paint.rs, `paint_part_in`: a part with an inner shadow is laid as cells in three
      layers (fill, shadow, line), each at a fade's opacity, so a fading line shows the faded fill under it,
      where Qt fades the widget's one picture; the parts that fall back to iced's quads (a per-side line round
      its corners, a part with round corners Qt Quick's scene graph draws, a line with round corners laid as
      one with its fill under an outer shadow at 1 and above, a box too small for its pen's path, cells too
      large to lay) keep the one-quad fade, not cut to the span below 1. Crate: iced; size M; checked: review
      of round 35, S3; review 36, S3; the ruling on B2 below scale 1, condition 4 and section 3.4; release in
      the sorting: 0.8.3.
      *Split 2026-12-28 (the 0.8.3 close-out):* a part with an inner shadow is built and closed
      (docs/archive/todo_closed.md; 868574e31, de84ed587: one picture faded once). Left: the parts that fall back to
      iced's quads keep the one-quad fade, as at v0.8.2 (the triage of the open 0.8.3 entries, part 3); `paint_part`'s
      doc and the iced README's Limits list them since iced round 71 (de84ed587). Retagged 0.8.4 (older than 0.8.3;
      scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* a few
      frames of a fade.
- [ ] [toolkit] (limits, 2026-12-23: Below scale 1 the ground of iced's own `container` under a `styles::*` container style lies where iced puts its quad, not on KDE's device span)
      native-theme-iced src/mapping/styles.rs, the container styles: `[toolkit]`: below scale 1 iced's container
      fills its quad at s × its bounds, antialiased on tiny-skia (0.75, x 10: column 7 a blend), on wgpu with
      `crisp` round(v + 0.001), one device pixel past KDE's span at a tie (0.7, x 12, 13 wide: 8..18 against
      8..17); no field of `container::Style` places the quad. The connector's own widgets draw those surfaces on
      the span (`widgets::tool_bar`, `status_bar`, `card`, `dialog`, `Tooltip`, `Segmented`, `part_box`). Crate:
      iced; size -; checked: the ruling on B2 below scale 1 and the grounds iced draws itself, section 4.2; the
      test `a_container_styles_ground_lies_where_iced_puts_its_quad`; release in the sorting: closed when iced
      places a container's quad on the device span KDE lays a child widget on. Entered as the row's own
      `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-23: Without a `window_scale` round the window, a bar a key moved from a focused text field takes the keys on a lit title)
      native-theme-iced src/widgets/menu.rs, `Titles`, `Delayed`: `[toolkit]`: the bar's keys are KDE's (iced
      round 38: K573 to K580, K629 to K635); with a focused text field KDE gives the bar no key on a title a
      move lit and two Escapes leave it lit (K568, K629); a widget of iced is handed no focus of another
      (iced_core 0.14.0 `Widget::update`); under a `window_scale` round the window a key moving the bar gives it
      no focus where another widget held it at the last key press (`scale::focus_held`, iced round 40, KQ-W-4,
      K634); without one the bar takes them where it holds the keyboard focus. Crate: iced; size -; checked:
      probes Q14 and Q18; the tests `a_clicked_empty_title_takes_the_arrows_where_the_bar_holds_the_focus`,
      `right_and_left_walk_the_titles_round_as_kdes` and `a_bar_moved_from_a_focused_field_takes_no_focus`; release in the sorting: closed when iced tells a widget
      whether another holds the focus. Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-23: Below a drag threshold of 15, iced's pane grid holds back a drag KDE starts)
      native-theme-iced src/widgets.rs, `pane_grid_lines`; `pane_drag::DragAfter`: `[toolkit]`: KDE starts a
      drag where |dx| + |dy| from the press is more than `timings.drag_threshold_px` (K565, K566: (5, 5) none,
      (6, 6) one, at 10); iced's `PaneGrid` drags past a private `DRAG_DEADBAND_DISTANCE` of 10 in a straight
      line (iced_widget 0.14.2 `src/pane_grid.rs`). The connector's grid holds a picked pane's moves back until
      |dx| + |dy| passes the stated threshold (iced round 38), KDE's above 14.14; at 14 or less, kde-breeze's
      10 among them, (6, 6) still starts no drag. Crate: iced; size -; checked: probe Q14; the test
      `a_pane_drags_past_the_themes_threshold`; iced_widget 0.14.2 and iced_aw 0.14.1 searched for a drag
      distance; release in the sorting: closed when iced's pane grid takes its drag distance from the
      application. Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-23: At a scale other than 1 a popup (a drop-down's list, a menu) of a decorated window, or of any window under Wayland, may lie a device pixel off where KDE places it)
      native-theme-iced src/scale.rs, `on_window`, `window_scale_at`: `[toolkit]`: on X11 KDE places a popup at
      the device pixel r(s × g), g its place on the screen with the window held at r(W / s), W the client
      area's device origin (K558); iced 0.14 gives only the outer position (iced_winit 0.14.1
      `window::position`, winit's `outer_position`; under KWin 6.8.4 a decorated window's frame is 36 X pixels
      above the client, KQ-W-5 to KQ-W-7), so the connector knows W only where the application states it
      through `window_scale_at`, for a window without decorations; under Wayland the compositor places popups
      (K559). Ask iced for the client area's (inner) position. Crate: iced; size -; checked: K558, K559,
      KQ-W-5 to KQ-W-7; the test `a_popup_lies_where_kdes_does_beside_a_window_at_a_stated_origin`; release in
      the sorting: closed when iced gives a window's inner position.
- [ ] [toolkit] (limits, 2026-12-23: A key a bar's open menu does not take reaches no key handler of the application)
      native-theme-iced `widgets::menu`, `Delayed::key`: `[toolkit]`: KDE hands such a key (core's `PassOn`) on as
      a plain key press to the menu, the bar and the window, no shortcut firing and the focused field typing
      nothing, where a window's own key handler would see it (probe Q25, KQ-25.2); iced 0.14 hands an uncaptured
      overlay event to every widget, a focused `text_input` typing it, and to the application's shortcuts and
      key subscription alike, so the menu captures it and no key handler of the application sees it. Ask iced
      for a way to send an event past the widgets to the application alone. Crate: iced; size -; checked: the
      tests `a_key_a_bar_s_open_menu_does_not_take_reaches_nothing`,
      `a_title_s_alt_letter_in_an_open_menu_reaches_not_the_application`; release in the sorting: closed when
      iced can send an event to the application alone.
- [ ] [toolkit] (limits, 2026-12-23: A window's own Alt-letter shortcut does not join a tie with a bar's title)
      native-theme-iced `widgets::menu`, `Titles::mnemonic`: `[toolkit]`: KDE's window shortcut on a letter a bar's
      title marks takes the first press (`activatedAmbiguously`) and the bar the next, in turn (K691, core's
      `MnemonicControlKind::Shortcut`); iced keeps no list of an application's shortcuts, which read keys no widget
      captured, so the connector's bar takes every Alt and letter its titles mark and the shortcut never fires
      while the bar is shown and enabled; beside the window's controls too (K696 to K700: the shortcut's turn
      after the controls', before the titles'), the window's dispatch asking core with the controls and titles
      alone (iced round 42). Ask iced for a way to list or register a window's shortcuts. Crate: iced;
      size -; checked: probe Q24 (K691), probe Q28 (K696 to K700), iced_runtime 0.14.0 `UserInterface::update`;
      release in the sorting: closed when iced lets a widget see the window's shortcuts.
- [ ] [toolkit] (limits, 2026-12-26: `[toolkit]`: iced draws no highlight for a selected part of a right-to-left run that ends its visual line)
      native-theme-iced `TextArea`, iced's `text_editor`: `[toolkit]`: iced draws no highlight for a selected part
      of a right-to-left run that ends its visual line. iced 0.14 lays a visual line's highlight from the range
      between its first glyph's start and its last glyph's end in visual order (iced_graphics 0.14.0
      `src/text/editor.rs`, `highlight_line`); where a right-to-left run ends the line, that end is the run's first
      character's, and a selection inside the run gets an empty range, so no fill, in every theme (seen in iced
      round 60's debug run: "ה", " ה", "ד", "ד " at K1093's break, the caret reported at the text box's corner).
      The function is drawn inside iced's `TextEditor`; the connector draws no highlight of its own (iced round
      61's ruling). Ask iced to lay the range per run in logical order. Crate: iced; size -; checked:
      iced_graphics 0.14.0 `highlight_line`, iced_widget 0.14.2 `input_method`; release in the sorting: closed
      when iced highlights such a selection. `[toolkit]`: class U with no release, what was tried and what
      stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-27: `[toolkit]`: a menu-bar menu taller than the window scrolls by the wheel alone, with no scrollers)
      native-theme-iced, the bar's menus, iced_aw's `MenuBar`: `[toolkit]`: a menu-bar menu taller than the window
      scrolls by the wheel alone, with no scrollers. A QMenu taller than the screen shows a scroller at each end,
      steps a row every 50 ms under the pointer and scrolls by the keys (K1005, K1090, K1091), as the connector's
      context menu does (iced writer 3). iced_aw keeps a bar menu's offset in `MenuState::scroll_offset`, both
      `pub(super)` (iced_aw 0.14.1 `src/widget/menu/menu_tree.rs`), and scrolls it by the wheel alone. Tried, by
      reading: a bar menu of one `Item` holding the connector's scrolled rows loses its rows' submenus and iced_aw's
      own hover and choice of a row, each row being an `Item` of its own. Issue to draft for iced_aw: "Menu: expose
      the scroll offset of an open menu, or scroll it by a row a step and by the keys", with the three QMenu
      behaviours above and the `pub(super)` fields named. The draft's facts, iced_aw 0.14.1: `MenuState` is
      `pub(super)` and so is its `scroll_offset` (`src/widget/menu/menu_tree.rs`); a bar menu scrolls by the wheel
      alone, by `GlobalParameters::scroll_speed`, which `MenuBar::new` sets to 60 a line and 1 a pixel
      (`src/widget/menu/menu_bar.rs`) and `MenuBar::scroll_speed` changes; no key and no scroller moves it. The
      one-`Item` trial above was done by reading only, not built. The bar menus scrolled by the wheel alone at
      v0.8.2 already; the row is new in 0.8.3. Crate: iced; size -; checked: iced_aw 0.14.1
      `menu_tree.rs` read; release in the sorting: closed when iced_aw lets the offset be driven.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-27: Alt and a letter pass over or focus a disabled widget that is not the crate's)
      native-theme-iced `widgets::mnemonic`, the window's dispatch: a disabled widget not of this crate (iced's
      `text_input`, whose operation meets its focus while disabled) is passed over or focused as iced's operations
      meet it, where Qt's dispatch stops a group box's letter at a disabled child and gives a label's buddy nothing
      where it is disabled (K657, K658); the crate's own widgets hand `Disabled`. iced's `Operation::focusable` hands
      a widget's id, bounds and `Focusable` state alone (`is_focused`, `focus`, `unfocus`), no disabled state
      (iced_core 0.14.0 `widget/operation.rs`, `widget/operation/focusable.rs`). Not tried: a list of the
      application's disabled widgets handed to the dispatch (an API of the connector's own). Split 2026-12-27 from the
      entry `(limits, 2026-12-24: Alt and a letter: no group box that can be checked, ...)` above. Crate: iced; size
      -; checked: iced_core 0.14.0 `widget/operation.rs` and `widget/operation/focusable.rs` read; release in the
      sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, 2026-12-27: A centred label's pen lies on a whole device pixel, where KDE's lies between them)
      egui-widgets, the labels it centres (`text.rs` `qt_centred_pen_x`, `qt_push_button_with_icon_x`,
      `qt_tool_button_with_icon_x`; `tab.rs`): KDE starts a centred text at box x + floor((W × 64 − A) / 2) / 64
      logical pixels, times the scale, not rounded to a pixel (K325; KP-3 at 1, 1.25, 1.5 and 2), and the crate hands
      egui that pen, but epaint rounds a galley's place to a whole device pixel when it tessellates it
      (`TessellationOptions::round_text_to_pixels`, true by default; epaint 0.38.0 `tessellator.rs`, whose comment
      says the galley's contents are already snapped to pixel coordinates), so the label lies up to half a device
      pixel from KDE's. Tried: the trial O6 (`o6_round_text_to_pixels_moves_only_the_galley`, native-theme-egui
      tests/text_trials.rs): with the option off only the galley's place moves; the option is the whole context's,
      every text the application draws. The limits row L-5 of the probe ruling (reviews/design-probes-p1p8.md §5),
      which the closed entry `(KDE K325) egui, where a centred text starts across (K350)` named, written 2026-12-27.
      Where egui lays a button's icon, which KDE puts on whole device pixels, was not read. Crate: egui-widgets; size
      -; checked: epaint 0.38.0 `tessellator.rs` read; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
### Limits: connectors/native-theme-iced/README.md and the connector's contract

- [ ] [toolkit] (limits L119) iced README, Limits: No colour of the window's title bar, only light or
      dark. The window system: winit hands iced a flag, and the system draws the bar. Crate: iced; size -;
      checked: iced_core 0.14.0 window/settings.rs, per contract/homes.rs; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). The v0.8.2 iced README
      states it.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* winit
      gives light or dark only, and the system draws the bar.
- [ ] [toolkit] (limits L125) iced README, Limits: On tiny-skia a translucent outline may show the fill
      under it. The fill runs under the outline, as in gpui, where the same is an error with two ways round;
      nothing was tried here. Crate: iced; size M; checked: connectors/native-theme-iced/src/mapping.rs, the
      module text; not seen (class corrected 2026-12-14); release in the sorting: 0.8.3.
      *iced, 2026-12-24 (stale audit; each test named run green):* Done: the crate's painter ends the fill where
      the line's alignment says, at a translucent line's inner edge (72769ab02; test
      `a_buttons_fill_ends_where_its_parts_line_lies`). Left: iced's own widgets drawn through `styles::*` on
      tiny-skia may still show the fill under a translucent outline (README *Limits*).
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). The v0.8.2 iced README
      states it; the crate's painter is built (72769ab02), iced's own widgets are left.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* iced's own widgets alone: tiny-skia
      draws the fill under the whole border (limits.md, L125).
- [ ] [wish] (limits L130) iced README, Limits: `focus_ring` draws rings only. Windows' line under a
      focused field is not drawn. Crate: iced; size M; checked: windows.md D22; `focus_ring.rs` is ours and
      can draw a line; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* decided as limits L66.
- [ ] [toolkit] (limits, 2026-12-23: After a theme change a text that sets no font or size of its own keeps the
      start's) native-theme-iced README.md, *Fonts*: After a theme change a text that sets no font or size of
      its own keeps the start's (L141's leftover). `native_theme_iced::settings` gives iced the theme's body text as the default
      font and size at the start; iced fixes both when it makes its renderer: `create_renderer` hands
      `Settings::default_font` and `default_text_size` to `Renderer::new` (iced_tiny_skia 0.14.1 and iced_wgpu
      0.14.0, `window/compositor.rs`), which keeps them in private fields and offers no call that changes
      them after. Tried, as the README's *Fonts* writes it down: the connector can change only the theme, not
      the renderer; the way round is the application's, a font and a size set on each text where the theme
      can change (`native_theme_iced::font`, `font_size`). Crate: iced; size -; checked: the two `create_renderer` read;
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-22: `[toolkit]`: `iced_aw`'s calendar has no year field) native-theme-iced
      README.md, *Limits*, Date, colour and time pickers: `[toolkit]`: `iced_aw`'s calendar has no year field.
      KDE's date picker types the year in a square raised box of three lines a side, 131 x 28 at 10 pt (K241;
      design run 15, Q7); `iced_aw` 0.14.1's `DatePicker` steps the year with two arrows round a label and
      takes no style for it, so `calendar.year_popup`, `year_bevel` and `year_field_chars` are not drawn.
      Crate: iced; size L; checked: iced_aw 0.14.1 `src/widget/overlay/date_picker.rs`, `on_event_month_year`
      (the year's arrows); release in the sorting: closed when the connector draws its own calendar, or
      upstream gives the year a field. Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-22: `[toolkit]`: `iced_aw`'s calendar lays its days itself) native-theme-iced
      README.md, *Limits*, Date, colour and time pickers: `[toolkit]`: `iced_aw`'s calendar lays its days
      itself. KDE's chosen and hovered day is a fill 1 inside the cell's top and 2 inside its bottom, the line
      under the weekday names a pen of 1 from 22.5 to 23.5, the numbers centred in the cell less one, 23 high,
      and 0.5 left of its middle, at every scale (K242); `iced_aw` 0.14.1 fills each day's whole cell as a
      pill (radius half its height), draws no line under the names and centres a number in its whole cell.
      Crate: iced; size L; checked: iced_aw 0.14.1 `src/widget/overlay/date_picker.rs`, `day_table`; release
      in the sorting: closed when the connector draws its own calendar, or upstream takes these from a style.
      Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-22: An outer shadow under a line laid inside the box over a translucent
      fill) native-theme-iced README.md, *Limits*, Strokes, corners, fills, shadows: An outer shadow under a
      line laid inside the box over a translucent fill, on an edge off the pixel grid. iced lays the fill and
      the line over the pixel the edge crosses one after the other, each by its own cover (iced_tiny_skia
      0.14.1 `engine.rs` `draw_quad`), and a widget cannot hand it two translucent shapes as one, so the
      shadow's cell there is held at opaque where `a(1 - c) > (1 - f c)(1 - l c)`: with kde-breeze's dark card
      shadow under an opaque inside line over a fill of 0.5, 1 step at a cover of 0.5 (drawn); at a round
      corner at most `(f + a - 1)² / (4 f)` of the shadow's contrast, `f` the fill's alpha: about 1.5 steps
      at 0.5, 13 at 0.8, 18 at 0.9, 23 as `f` nears 1 (`a` about 0.61; computed, not drawn or measured). No
      shipped preset draws such a part. Over an opaque fill it is
      fixed (closed in docs/archive/todo_closed.md). Crate: iced; size -; checked: tests
      `a_shadow_ends_with_the_box_under_a_translucent_line` (A and B) and
      `an_opaque_fill_under_an_inside_line_takes_the_whole_shadow`; tried: the fill ended inside the line (a
      seam at a corner's inner rim), the line's shape under a translucent fill (it shows through), one quad of
      fill and border (right on `wgpu`, wrong on `tiny-skia`, and a widget's `Renderer` does not say which it
      draws on); release in the sorting: closed when iced lays a quad's fill and border by one cover on every
      renderer. Entered as the row's own `[toolkit]`.
- [ ] [toolkit] (limits, 2026-12-23: Composed text is drawn by iced) iced_winit 0.14.1, under iced's `TextInput` and
      `widgets::TextField`: Composed text is drawn by iced_winit in a layer of its own with a 2 px line at its foot.
      iced_winit draws the text being composed over the field, with its own fill, and a line `UNDERLINE` = 2.0 high
      at its foot in the text's colour; no setting. KDE's line is the font's underline thickness, rounded, at least
      1 px (K94). Crate: iced; size -; checked: iced_winit 0.14.1 `src/window.rs`, the preedit's quads, read; the
      ruling on the class (d) items, reviews/design-d-items.md, item 15; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-24: A context menu slides and flips at the window's edges, not the screen's)
      native-theme-iced src/widgets/menu.rs, `context_place`: KDE's context menu is a window of its own and slides
      and flips at the screen's edges (K702, K703), past its window's; iced 0.14 lays an overlay out with its
      window's size as the bounds and draws it inside the window, and `iced_aw`'s `ContextMenu` is one, so the
      connector applies the rule at the window's edges. Crate: iced; size -; checked: K702, K703; iced_runtime
      0.14 `user_interface.rs`, the overlay's `layout`, read; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13): no popup window of
      its own for a widget in iced 0.14 (`window::open` opens top-level windows).
- [ ] [toolkit] (limits, 2026-12-26: `[toolkit]`: a context menu the Menu key opens for an item scrolled out of view opens inside the window, at its top or bottom edge)
      native-theme-iced README.md, Menus; src/widgets/menu.rs, `Context`: `[toolkit]`: a context menu the Menu key
      opens for an item scrolled out of view opens inside the window, at its top or bottom edge. KDE's view opens
      it at the item's centre wherever that lies, above or below the window on the screen (KQ-72.2, K1185); an
      iced overlay is laid in the window's bounds and drawn inside the window alone (iced_core 0.14.0
      `overlay::Overlay::layout`, handed the window's size), so the connector keeps the menu inside it on both
      axes (review 63 M1, iced round 64). Crate: iced; size -; checked: the tests
      `the_menu_key_opens_the_context_menu_for_a_cell_scrolled_out_of_view`,
      `the_menu_key_opens_a_lists_context_menu_at_the_current_rows_centre`; release in the sorting: -.
      `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
### Limits: README.md, native-theme/README.md, native-theme-build and the crates' first pages

- [ ] [error 0.8.5] (limits L154) native-theme README, Preset: `material-3` and `ios-13` have no reader; SF
      Symbols load on macOS alone. The README says both "are chosen explicitly", but `Preset::detect` gives
      them on Android and iOS. And on iOS the detected icon set is SF Symbols, which load on macOS alone, so
      an application has no system icons there. The settings are backlog.md 5463, 5464. Crate: native-theme;
      size L; checked: preset.rs `detect`; detect/icon_theme.rs; `SfSymbolsLoader::load`. The icons may need
      new `unsafe`: look for a safe call first (class corrected 2026-12-14); release in the sorting:
      0.8.4+0.8.5.
      *Class changed 2027-01-01 ([error 0.8.4] before; unit S5 of 0.8.4):* the README says now that `Preset::detect()`
      gives both on Android and iOS, and that iOS has no system icons. Left is iOS's half, 0.8.5's by this entry's own
      sorting.
### Limits: ROADMAP.md

- [ ] [toolkit] (limits L172) Upstream receivers: A TextView's rule takes the border's colour. The line in
      Markdown text is drawn in the window border's colour where the theme has one for separators. Crate:
      gpui; size S; checked: ROADMAP (read at 0.10.0, not re-read at 0.13.0); windows.md X4: the two differ in
      the dark scheme; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* gpui-component draws the rule in its
      border's colour and offers no other.
### Limits: Comments of the presets

- [ ] [error 0.8.4] (limits L194) presets/macos.rs, `toolbar_button_rest`, `toolbar_button_corners`:
      macos-monterey: the 1 px ring of a titled toolbar button at rest (#dfdfdf / #414141) is not stated.
      Titled toolbar buttons have no outline where the Mac draws one; a button with an icon alone has none.
      Crate: native-theme; size S; checked: the comment, run 45634379188. Not verified there: whether "Show
      toolbar button shapes" draws it; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* the macOS presets state one look of `toolbar.button` for a button with a
      title and one with a picture alone. To decide: a look of its own for the titled one, or a row of
      docs/value-findings.toml that it is not taken. Whether "Show borders" draws the ring is a Mac run's
      (macos-rows.md MAC-56.4).
- [ ] [error 0.8.5] (limits L209) presets/material.rs, `indicator`, `slider`, `switch`: The hover and press
      layer round a handle is filled into the box or left out. Material lays a circle round the check box (40
      px) and the slider's handle; we tint the box itself, or draw nothing. Radio button and switch were not
      looked up. Crate: native-theme, gpui, egui, iced; size L; checked: material.rs:2483 ("its pressed state
      layer is drawn around the handle"); platform-facts §2.5 (the 40 dp halo). Needs a part in the model;
      material.md has no row; release in the sorting: 0.8.5.
      *2026-12-26:* Compose Material 3 1.5.0 answers the radio button and the switch too: a 40 dp round state layer
      round the check box, the radio button and the switch (`StateLayerSize = 40.0.dp` in `CheckboxTokens.kt`,
      `RadioButtonTokens.kt`, `SwitchTokens.kt`), and none on the slider, whose handle narrows from 4 to 2 when
      pressed (`SliderTokens.kt`); the selected box's hover layer colour was not read (the work folder's
      `platform-measure/material/rows.md`, MAT-22).
- [ ] [error 0.8.5] (limits L210) presets/material.rs, `splitter`: The pressed handle's size (12 x 52) and
      corners "are not stated". The handle does not change its size when dragged. Crate: native-theme,
      connectors; size S; checked: the comment; the handle's part is the divider's. Goes with the grip the
      rationale's C6 adds; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (limits L212) presets/ios.rs, `indicator`: The pressed box's gradient is dropped. WebKit's
      check box stands in for iOS's (C2, rule 3) and draws a gradient when pressed; the value is known and
      left out. Crate: native-theme; size S; checked: presets/ios.rs cites RenderThemeIOS.mm for it (class
      corrected 2026-12-14); release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (limits L213) presets/ios.rs, `indicator`: Hovered, no fill is stated, "a connector draws
      its toolkit's own hovered fill". iOS changes nothing there, and ios.md states the rest fill for every
      other control (17, 18) but not for this one (29, marked as fixed). Crate: native-theme; size S; checked:
      the comment; ios.md 17, 18, 29; release in the sorting: 0.8.5.
- [ ] [measure 0.8.5] (limits L217) presets/material.rs, module text: The seed runs at the standard contrast
      level. Android lets the user raise the contrast; the medium and high schemes of Material were not read.
      Crate: native-theme; size S; checked: Source to read: Material's colour utilities (`contrastLevel`) and
      Compose; no machine needed; release in the sorting: 0.8.5.
- [ ] [wish] (limits, 2026-12-23: A plain list's hovered line at its rounded corners) the
      connectors' rounded edges: K306's list readings #e5e7e9 (light, at (5, 95)) and #1d2124 (dark, at
      (5, 76) and (4, 77)) are corner pixels of the rounded hover box (K461). Qt's thin line drawer cuts a
      corner's curve into straight pieces and composites each on its own, so a pixel two pieces meet takes
      two passes in 8-bit steps (220 then 23 at (5, 95), 25 then 216 at (5, 76)), not one at the pen's
      coverage: the clean room's description of Qt 6.12.1's compositing, Appendix A, gives all 328 pen pixels
      of probe H4 (a). The core states the colours and lays the straight sides exactly through Qt's kernel
      (presets/kde/tests.rs, `a_hovered_disabled_row_shows_k275_s_pixels`); each connector's renderer draws
      the corner pixels. Goes with limits.md's rows "On `tiny-skia` the pixels a box's edge crosses are
      covered in quarters" (iced's cover cells) and "A part a toolkit's own widget draws ends its fill where
      the toolkit does" (gpui's and egui's rounded edges). Crate: gpui, egui, iced; size with those rows;
      checked: K461 (`out_h4_list_{dark,light}_x1.txt`, `out_h4_fit.txt`), the description's section 4
      and Appendix A; release in the sorting: 0.8.3.
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* the plugin lays a rectangle's and a circle's
      thin line with Qt's thin-drawer passes, their coverage folded into one (`pixels::thin_strokes`,
      `qt_line`), not piece by piece as Qt composites a corner's curve. Left: K306's corner pixels (#e5e7e9,
      #1d2124), which no egui test checks, and the other connectors.
      *Split 2026-12-27 (the 0.8.3 triage):* gpui's and iced's corner pixels are built and closed
      (docs/archive/todo_closed.md); left: egui's, which no egui code or test reads (no K306 or K461 in the egui
      crates; egui's corners are its own, as at v0.8.2). Retagged 0.8.4 (older than 0.8.3: present at v0.8.2; scope
      ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* single
      corner pixels, #e5e7e9 and #1d2124.
- [ ] [wish] (limits, 2026-12-24: Under an empty icon theme two colour icons differ from `Theme=breeze`'s)
      presets/kde.rs, the empty `[Icons] Theme`: under an empty `Theme=` Qt draws dialog-information (#31a1f1, 224
      opaque px) and dialog-warning (#f29038, 128) where `Theme=breeze` draws #4ab3ea (244) and #f7831c (126), in both
      schemes (kde-more.md K726, K782); kde-breeze lays `breeze` there, so a connector draws breeze's. Probe Q37
      (K844): the same pixels come from `QIcon.setThemeName("breeze")` in the same process, and hicolor gives none, so
      under an empty theme Qt draws breeze's icons by its own loader; with `Theme=breeze` the platform theme draws
      other pixels, so the two differ in how the platform theme loads them, not in the theme. Open: which loader or
      engine draws K782's `Theme=breeze` pixels. Crate: native-theme; size S; checked: K726, K782, K844, the test
      `an_empty_icon_theme_draws_breeze_s_icons_in_their_own_colours`. Run: a later probe: under `Theme=breeze` the
      two icons with `QT_QPA_PLATFORMTHEME` kde and unset, beside `QIcon.themeName()` and `QIcon.fallbackThemeName()`,
      light and dark; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). The preset lays `breeze`
      under an empty theme from K844's reading; which loader draws K782's `Theme=breeze` pixels needs a probe.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* two
      icons' shade, under an icon theme set to nothing.
- [ ] [unknown] (limits, 2026-12-24: Qt's artificial bold over a face of 601 to 699) reader/kde.rs,
      `with_named_face`: probe Q29 (kde-more.md K723) read the bold over faces of 100 and 200 and the ExtraBold face
      plain; no installed face lies between 601 and 699, and making one would need a font file the probes do not
      read (D10). The reader reports the bold over such a face by the rule of 100 to 600, marked not measured
      (`UNMEASURED_FACE`). The run that failed: Q29's search of the installed faces. Crate: native-theme; size S;
      checked: K533 to K535, K723, the test `an_unmeasured_artificial_bold_or_slant_is_marked`.
- [ ] [wish] (limits, 2026-12-23: A busy bar's short step durations at a real display's frame rate)
      presets/kde.rs, `seen_stripes_motion`: K532 read Qt Widgets' busy bar at 2 to 30 ms a pair on the
      offscreen platform, its paints every 15 to 17 ms, the stripes moving 28 × 16 / d px a frame, seen as
      the nearer pair's move; the preset states the period and direction so seen at 16 ms frames. A real
      display's frame rate, which the fold depends on, and Qt Quick's bar at such durations were not read.
      Crate: native-theme; size S; checked: K532, the test
      `a_short_busy_step_is_seen_folded_by_breeze_s_frames`; Run: K532's probe on a Plasma session's
      display (and one of another refresh rate) at 5, 17 and 30 ms, and K531's Qt Quick bar at 5 and 17
      ms; release in the sorting: 0.8.3.
      *Core round 50 (2026-12-24):* stays open for the asset run, which runs on the real desktop (a Plasma
      session's display): K532's probe at 5, 17 and 30 ms is to run there; probe Q29 ran offscreen and could not
      give a display's frame rate.
      *Core round 60 (2026-12-24):* stays open for the asset run: added to the work folder's
      `prep/close-out-checklist.md` ('From core r60'), where the run on the Plasma desktop takes it.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). `BUSY_FRAME_MS` 16 is K532's
      offscreen reading; the real display's frame rate is not read.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* it
      shows in a busy bar's stripes only, at an animation speed almost nobody sets.
- [ ] [measure 0.8.5] (limits, 2026-12-23: Whether iOS and Material have mnemonics) presets/ios.rs,
      material.rs, `typography`: `ios-13` and `material-3` state no `typography.mnemonic_underline`;
      whether the platforms have keyboard mnemonics, and so whether stating none is right, was not
      gathered. Crate: native-theme; size S; checked: the mnemonics ruling §4 Core ("Other presets"), the
      test `a_mnemonic_s_line_follows_breeze_s_mode`; release in the sorting: 0.8.5.
- [ ] [wish] (KDE K674) fonts/text_width/mnemonic_line.rs, `qt_mnemonic_line`: what probe QU left
      open about the mnemonic's line, each refused (`None`) or named there: the first column at an exact
      half pixel under a line thicker than 1 px, not antialiased (`QtMnemonicLine::aliased_columns`); a
      title's right edge cutting its band and a left cut of a band that is not antialiased outside a
      push button (`QtMnemonicLine::cut_to_label`); that a mark's kerning, not the label's overflow, makes Qt cut
      (a reading of QU's lines); a face whose
      `underlineThickness` is 0 or less, or that has embedded bitmaps, or an odd one where its two
      halvings put the line in two places; the descent under hinting medium or full at scale 1, and
      the descent's bound under a fallback face; a pen left of the window's edge; the light scheme at
      scales 1.25 and 1.5, disabled labels, other faces than QU's seven, other controls than push
      buttons, check boxes, radio buttons and left-aligned labels;
      `hhea`'s pair met by no QU face (read only on the repository's Fira Mono with its OS/2 table cut).
      Probe Q29 settled a mark whose pieces sum to less than the unsplit text (kde-more.md K727): Qt does not
      cut its line, and `qt_mark_kerns` says `Some(false)` there (105b76a24, the test
      `a_mark_kerns_by_more_than_half_a_font_unit`).
      Probe Q26 settled: the left cut of a band that is not antialiased, for push buttons, at the
      button's rect less 2 px on each side, kerning or not (K708, `QtMnemonicLine::cut_to_push_button`);
      the light scheme at scales 1 and 2 for push buttons, check boxes, radio buttons and left-aligned
      labels (K707 to K710).
      Probe Q38 settled part of the first column at an exact half (K856 to K858; core round 63): at 11, 13, 15,
      16 and 18 px, scales 1.25, 1.5 and 1.75 and pens to 2047, from device x 16 the column is never painted, and
      `aliased_columns` answers there; below device x 16 no rule was found (K858), and other sizes and scales are
      still refused; the descent under hinting and a pen left of the window were not run (K870). Probe Q39 read
      disabled labels (K893: the line in its place, in the control's disabled text colour) and the line's
      rows and columns on seven controls (K894), not yet checked against `qt_mnemonic_line`.
      The seven faces' tables are read from the files QU measured (probe Q23 identified them) in the
      replay of all 10160 lines through `qt_mnemonic_line` and `qt_line_ascent`, skipped where the
      system's face is not that file. Crate:
      native-theme; size S; checked: kde-more.md K667 to K674 and K707 to K710, the tests
      `qu_s_lines_are_the_rule_s`,
      `qu_s_baselines_lie_an_ascent_below_the_top`, `the_face_s_tables_are_read_as_qt_reads_them`,
      `qu_s_lines_are_drawn_from_the_system_s_faces`,
      `fira_mono_s_tables_are_read_as_qt_reads_them_through_the_public_functions`,
      `a_push_button_centres_its_label_on_the_width_drawn`,
      `k857_a_wide_line_on_a_half_from_device_x_16_skips_its_first_column` and
      `k708_k709_a_push_button_cuts_its_line_inside_its_edge_a_check_box_at_its_label`;
      probe Q35 ran QU's `sweep` at 1.25, 1.5 and 1.75 with the pen on a half pixel at 24 to 72 pt, titles whose
      marked letter kerns at their right edge, faces with an odd thickness, with embedded bitmaps and with a
      thickness of 0, and `hintstyle` medium and full (K783 to K788); release in the sorting: 0.8.3.
      *Core round 60 (2026-12-24):* probe Q35 (kde-more.md K783 to K788) read the rest: hinting medium and full
      (K783: the rule holds on Qt's whole-pixel metrics; what the functions lack is the entry [error 0.8.3] (KDE
      K783)), an odd thickness halved down (K784, built: `qt_mnemonic_line` answers it), a thickness of 0
      (FontAwesome: `lineWidth` 1, `underlinePos` 0, its rows hidden by its glyphs' ink), embedded bitmaps (AR PL
      New Sung follows the rule on Qt's metrics), the titles' cut (K786, K787: every cut band passes the content's
      edge) and that every installed face has OS/2 (K788). Still open: the first column at an exact half under a
      wide aliased pen, measured with no rule (K785: by face, size and sometimes the pen's x; Qt's own line by its
      length and its start's binary magnitude), so `aliased_columns` keeps refusing it; a thickness of 0's rows and
      a negative one; how Qt takes a bitmap face's metrics; the 8 cut misses' cause (K786); a face with `hhea`'s
      pair alone; the hinted descent under a fallback face; a pen left of the window's edge; light at 1.5; disabled
      labels; other faces and controls.
      *Core round 61 (2026-12-24):* what is left, each with its run. The first column at an exact half under a wide
      aliased pen (K785) keeps its run, the first candidate of the work folder's `prep/next-round-pending.md`: probe
      Q37 did not run it (`kde-measure/batch/q37-rows.md`, what it did not measure, core round 62). The others: (1) a
      thickness of 0, whose rows FontAwesome's ink hid (K784): QU's `sweep` with the marked piece a space (`& `) in
      FontAwesome at 1, 1.25 and 2; (2) a negative thickness, which no installed face has (K784): the repository's
      Fira Mono with `post.underlineThickness` set to -50, loaded by `QFontDatabase::addApplicationFontFromData`,
      through QU's `sweep`; (3) how Qt takes a bitmap face's metrics, which `qt_line_ascent` and `qt_mnemonic_line`
      refuse (AR PL New Sung follows the rule on Qt's own metrics, K784): QU's figures (`QFontMetricsF`'s ascent,
      descent, `underlinePos` and `lineWidth`) of AR PL New Sung at QU's 35 sizes beside its tables as
      `QRawFont::fontTable` gives them; (4) the cause of K786's 8 misses (Noto Sans `&File` at 1.25, a mark that does
      not kern, K670): titles whose mark does not kern and whose band passes the content's edge, and titles whose mark
      kerns with the band inside it, at 1, 1.25 and 2, light and dark; (5) a face with `hhea`'s pair alone, which no
      installed face is (K788): the repository's Fira Mono with its OS/2 table cut to 77 bytes, loaded as in (2); (6)
      the hinted descent under a fallback face: QU's `sweep` under `hintstyle` full of a label whose marked letter Qt
      takes from a fallback face, its rows against that face's figures; (7) a pen left of the window's edge: QU's
      `sweep` with the pen moved to device x -0.5 to -8 by `QPainter::translate`; (8) light at 1.5: K786's `kernbig`
      titles in light at 1.5; (9) disabled labels: QU's widget lines with each control disabled, light and dark, at 1
      and 2; (10) other controls: a `QGroupBox`'s title and a `QTabBar`'s tab with a mnemonic (K627 saw one solid
      row), QU's seven faces, at 1, 1.25 and 2; other faces than QU's seven are QU's `sweep` on each family
      `QFontDatabase` lists (Q35's `faces` read 752 families' tables). No run reads a file under /usr itself: (2) and
      (5) take the repository's font, the rest Qt's own API.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). Measured since: K1020 to
      K1030 (probe Q46) and K893. Left, each returning `None`: `aliased_columns` for a wide pen on a half below device
      x 16 (K785, K858, K1030), a negative thickness, embedded bitmaps, the `cut_to_label` tie.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):*
      corners of a rule that answers `None` there; one device pixel.
### Limits: Comments of the readers, watchers and icon code

- [ ] [unknown] (limits, design run 4: A system font whose face the reader cannot read gets the line of the
      preset's own face) reader/kde.rs, the fonts' line metrics: A system font whose face the reader cannot
      read gets the line of the preset's own face (Noto Sans 1069 and 293 of 1000; Hack 1901 and 483 of 2048),
      the default the specification names (§3.1). `[unknown]`: no source, fontconfig holds no line metrics and
      the face is not read. Left are: the feature `system-fonts` off (no face is read at all), no face found,
      a `CBLC` or `bdat` table, an `EBLC` table with `USE_TYPO_METRICS`, no units per em, no ascent and
      descent. Each such font is reported (`Theme::diagnostics`, source "font metrics"). A face with an `EBLC`
      table alone is read since core C15, by the rule measured on three faces; a bold face that is not read
      takes the regular one's metrics (K184). Crate: native-theme; size -; checked: design run 4 (K175);
      design run 15, Q1 (measured: FreeType's rule, 70 of 70 face and size pairs); release in the sorting: -.
      `[unknown]`: class U with no release, and the row says no source gives it.

### Limits: several crates (rows of limits.md without an id)

- [ ] [toolkit] (limits, design run 4: A line that holds glyphs of a fallback face is as high as the style's
      own line) the connectors' text: A line that holds glyphs of a fallback face is as high as the style's
      own line. Qt lays the larger metrics of the faces in the line: "Hxg" in Noto Traditional Nushu, whose
      Latin letters come from Noto Sans, 18 high at 13 px. Which face a toolkit falls back to for which glyph
      is the toolkit's, so the theme cannot state the line. Crate: gpui, egui, iced; size -; checked: design
      run 15 (measured); release in the sorting: -. `[toolkit]`: class U with no release, what was tried and
      what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 4: Glyph shapes and text widths under hint style medium and full are the
      toolkit's own) the connectors' text: Glyph shapes and text widths under hint style medium and full are
      the toolkit's own. At scale 1 Qt draws fitted glyphs with whole-pixel advances ("Hamburgefonstiv" 106 at
      13 px in Noto Sans); gpui obeys no hinting, iced reads none, egui has one fitting, on or off. Crate:
      gpui, egui, iced; size -; checked: design run 15, Q2; release in the sorting: -. `[toolkit]`: class U
      with no release, what was tried and what stopped it being the row's own (the rationale's C13).
      *2027-01-01 (unit P10 of 0.8.4):* gpui's half is read, no run needed: on Linux it rasterises every glyph with
      `hint(true)` and lays out with `cosmic_text::Hinting::Disabled`, both literals (`cosmic_text_system.rs`,
      `render_glyph_image` and `layout_line_no_separators`, in gpui_renderer_wgpu 0.3.0 and gpui-fast-wgpu 0.1.25).
      fontdb 0.24 takes only folders and family names from fontconfig, and `set_text_rendering_mode` chooses LCD or
      grey alone, so no setting of the system's and none of the caller's reaches the hinting. Qt's half had run (gpui
      round 37c): off, slight and full give three pictures. Holds the entry "gpui's text does not follow the system's
      font hinting", closed today into this one.
- [ ] [toolkit] (limits, design run 4: The scale that decides on whole-pixel lines is the window's) the
      connectors' contexts: The scale that decides on whole-pixel lines is the window's, not the highest of
      all screens. Qt hints nothing once any of the application's screens has another ratio than 1
      (`isDprScaling()`); a connector knows its window's scale. Shows only with hint style medium or full and
      screens of different scales. Crate: gpui, egui, iced; size -; checked: design run 15, Q2;
      qfontconfigdatabase.cpp; release in the sorting: -. `[toolkit]`: class U with no release, what was tried
      and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 11: Its hover line lies on the line's own path) the connectors' check box:
      Its hover line lies on the line's own path. Breeze's lies 0.0005 px outside it; Qt's rasteriser shows
      that at scale 2 on 3 to 16 corner pixels by 3 to 4 steps, also during the fade (K211); below any
      toolkit's rasteriser. Crate: connectors; size -; checked: design run 11 M2: the `hover` way against
      `control`; design run 11b M4: the fade; the mechanism in Qt is not established; release in the sorting:
      -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's own (the
      rationale's C13).
- [ ] [toolkit] (limits, design run 13: Round the parts egui's own widgets draw the fill ends at the line's
      inner edge) egui README, Limits (Strokes & borders): Round the parts egui's own widgets draw the fill
      ends at the line's inner edge. Breeze fills to the line's centre (K215); egui's own widgets stop at its
      inner edge (a button, a slider's handle, a selected row, a pressed menu item, a text field, a panel),
      the figures design run 13 gives for egui's rect. egui 0.38.0 builds every frame's shape with
      `StrokeKind::Inside` (`containers/frame.rs`, `Frame::paint`; `widgets/checkbox.rs`,
      `widgets/slider_core.rs` and `ui.rs` the same), epaint 0.38.0 fills such a rect's path with the line
      laid inside it (`tessellator.rs`, `tessellate_rect`), and egui's `Style` has no stroke kind (`style/`),
      so no setting the connector writes moves the fill. Tried: a plugin's output hook after the install
      plugin's splits each rectangle drawn `Inside` with a fill and a line into a fill to the line's centre
      and the line alone; on egui's own `Button` under kde-breeze the fill then reaches the centre, but a
      rectangle the application paints with the same corners, fill and line is the same `RectShape` but for
      its place and is split too: the shapes carry no mark of the widget that drew them (the test
      `an_output_hook_split_of_the_fill_reaches_the_applications_rectangles_too`). Not tried: a split of only
      the rectangles that lie on a widget's rectangle of the pass (egui's `this_pass.widgets`); a rectangle the
      application paints on a widget's place would still be split, and a frame's rectangle need not be its
      widget's (the review of egui round T, minor 3). Crate: egui; size -;
      checked: egui 0.38.0 `containers/frame.rs` and `style/`, epaint 0.38.0 `tessellator.rs` read; the
      output-hook trial; release in the sorting: -. `[toolkit]`: class U with no release, what was tried
      and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, design run 15: A number is shown and read with `.` unless the application gives its
      separator) the connectors' number field, its decimal separator: A number is shown and read with `.`
      unless the application gives its separator. The model has no number locale: KDE's Qt writes and reads a
      spin box's number in the widget's `QLocale` (hu_HU shows 0,30) and, for a range of 1000 or more, takes
      group separators in typed text. The separator is the application's to give (iced:
      `NumberField::decimal_separator`; gpui: `NumberFieldState::decimal_separator`; egui:
      `SpinBox::decimal_separator`). Crate: connectors; size -; checked: qspinbox.cpp `validateAndInterpret`
      (qtbase v6.12.1); review of iced's number field, item 4; release in the sorting: -. `[toolkit]`: class U
      with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: Qt's artificial bold or slant on a named face is reported, not drawn)
      reader/kde.rs, `with_named_face`: where a font string asks a weight of 700 or more of a lighter named
      face, or italic or oblique of an upright one, Qt draws the named face emboldened or slanted
      artificially (K480; K518 to K520: over Medium too, nothing at 500 to 699, no second slant
      over an Italic face; K533 to K535: one step whatever weight from 700 up, over SemiBold too, the
      Bold face plain at 800 and 900, oblique as italic). The model has no word for it and no connector could draw it: cosmic-text
      0.15.0 and 0.19.0 hold an artificial slant (`CacheKeyFlags::FAKE_ITALIC`) and no artificial bold, and
      none of the three connectors asks a toolkit for either. The font states the named face's weight and
      style; the reader reports the case in the snapshot's diagnostics (source "font face"), a case no
      probe read (a face of 601 to 699 or below 300) marked not measured. Crate:
      native-theme; size -; checked: the tests `an_artificial_bold_is_reported`,
      `an_artificial_slant_is_reported`, `an_unmeasured_artificial_bold_or_slant_is_marked`; the design
      ruling on the class (d) items, item 2; release in the sorting: -.
- [ ] [toolkit] (limits, design run 15: Typed text is read with `,` between groups of digits) the connectors'
      number field, its group separator: Typed text is read with `,` between groups of digits, where the range
      reaches 1000 from zero, unless the application gives its separator. The model has no number locale:
      KDE's Qt reads a spin box's group separators in the widget's `QLocale`. The separator is the
      application's to give (iced: `NumberField::group_separator`; gpui: `NumberFieldState::group_separator`;
      egui: `SpinBox::group_separator`). Crate: connectors; size -; checked: qspinbox.cpp
      `validateAndInterpret` (qtbase v6.12.1), as `prep/number-field-qt-validator.md` describes it; release in
      the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it being the row's
      own (the rationale's C13).
- [ ] [wish] (limits, 2026-12-23: A press on a row of a list, a table or a side bar scrolls nothing)
      the connectors' lists and tables, the scroll after a press: A press on a row scrolls nothing; the
      double-click interval (`timings.double_click_ms`) and 100 ms after it the view shows the current item
      whole, as KDE's views do (K348, K303, K503). Measured by probes P1b and P17 (K362, K363): counted
      from the press, started by any press on a row (left with or without Control or Shift, right, middle;
      the current row's too) and by none on a disabled row or under the rows; any key the focused view
      receives, one that changes nothing too, or any change of its scroll ends the wait with nothing shown;
      a change of the rows, the focus leaving the view and a press on the handle that moves nothing do not.
      Probe Q1: the same at 250 and 900 ms (K464), KDE's page list waits as a list (K466). Probe Q6
      (real input), built: the wait is interval + 100 ms from the press (K503); a second press of the same
      button on the same row less than the interval after the first and within 5 px of it is a double click
      (K500, K505), which ends the wait with nothing shown, starts none and leaves the current row and
      the choice as they are, also after a key moved the current row (K501, K504); a second press on
      another row starts the wait anew (K502). Probe Q10, built (537d2bf5e): a press of another button
      between is no double click, each press a press on the row (K537); the 5 px count along each axis
      (K541, K542). Probe Q11, built: presses pair whatever they fall on, the pair spent by its
      double-click press (K549, K550); a right or middle double click leaves the first press's wait
      running (K552); Control and a double click on the chosen row clear its choice at the first release,
      as KDE's views of one chosen row do, the double click changing nothing (K554, K447). A key's release ends none (probe G4, K444). Probe Q29 (K728, K729), built:
      a fourth press pairs with the third, a double click ending the third's wait; a press on another cell
      of a table's row, more than 5 px off, is a plain press, with Control or Shift held too, the wait run
      from it; a right press after a left starts its own wait; left then right at one point, and a right or
      middle press on two rows within 3 px, are no double click of the view, the wait run from the second
      (test `a_fourth_press_another_cell_and_a_right_press_as_probe_q29_reads_them`; Control's and Shift's
      choice on another cell, K728's, not tested). Not measured: two taps of a finger (XTest has no
      touch device). Crate: iced (built: the list's, the table's and the side bar's wait
      and double click, tests
      `a_press_shows_the_current_row_one_double_click_later`,
      `a_second_press_is_a_double_click_within_the_interval_and_five_pixels`,
      `a_press_between_makes_no_double_click`,
      `presses_pair_as_qts_and_the_view_acts_by_button_and_row`,
      `presses_pair_as_qts_in_the_table`, `presses_pair_as_qts_in_the_side_bar`,
      `control_click_on_the_chosen_row_clears_the_choice`,
      `control_space_and_control_click_deselect_the_chosen_row`,
      `a_key_or_a_scroll_ends_the_wait_and_the_rows_changing_does_not`,
      `a_press_on_a_row_shown_in_part_shows_it_one_double_click_later`); size S; checked: K348, K362, K363,
      the ruling on the probes P1 to P8 (§2.1, §5), probes Q1, Q6, Q10, Q11 and Q29. Run: two taps of a finger; release in the sorting: 0.8.3.
      *Retagged 2026-12-28* (the 0.8.3 close-out): the iced README's wait paragraph, which still called a second
      press on another cell of a table's row, with Control or Shift held too, not measured, now states K728 (iced
      round 70, 868574e31) and only what K728 measured (iced round 71, de84ed587: 100 px apart, no double click, the
      wait run and the row scrolled whole); only two taps of a finger stay not measured. Left: that measurement, the
      triage's MEASURE-0.8.4.
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* what
      is left is two taps of a finger.
- [ ] [toolkit] (limits, 2026-12-23: gpui lays each length on a device pixel) gpui, every widget below scale 1:
      KDE's part spans r(s (x + w)) − r(s x) device pixels, which changes with x; gpui rounds every stated
      length to whole device pixels before layout, halves toward zero: a box 6 wide at 0.75 has 4 device
      pixels where KDE's 5, one 23 high at 0.5 has 11 where 12, three 6 wide in a row at 0.75 end on 12 where
      14. No stated length mends it, since gpui asks for the lengths before it gives the places. Crate: gpui;
      size -; checked: gpui 0.3.0 `taffy.rs`; the test `below_one_gpui_lays_each_length_on_a_device_pixel`;
      the date field's calendar too, whose rows of 24 are 25 at 0.2 where KDE's popup keeps 24 at every
      scale (KQ-29.16; test `in_the_popup_the_calendars_rows_are_24_on_whole_device_pixels`);
      release in the sorting: -. `[toolkit]`: class U with no release, what was tried and what stopped it
      being the row's own (the rationale's C13).
      *2027-01-01 (unit P10 of 0.8.4):* holds the entry `(exceptions 493)` too, closed today into this one. At scale 1
      and above the same rounding moves a label and what follows it by up to a pixel: a text is as wide as its line
      rounded up (gpui 0.3.0 `src/elements/text.rs`, `TextMeasure::measure`), and a box's edges are rounded to device
      pixels (`src/taffy.rs`, `TaffyLayoutEngine::layout_bounds`), the boxes in GPUI Fast 0.1.25 too. No setting for
      it was found.
- [ ] [wish] (limits, 2026-12-23: A label whose marked letter gpui draws in a fallback face gets no
      mnemonic line, and a label gpui lays right to left or mixed is drawn whole while the line shows) gpui's
      mnemonics: the keys, the line (core's `fonts::qt_mnemonic_line`) and the split label are built (gpui
      rounds 22 to 24). Left: (1) the face of a marked letter gpui draws in cosmic-text's fallback, for which
      gpui's `TextSystem::get_font_for_id` answers `None`; tried: core's `fonts::system_face`, which finds a
      face by family, not by the character; the way: a gpui API that names the face a run was drawn in, or
      core finding the system face that covers the character as fontconfig would; (2) a right to left or
      mixed label drawn whole: K711 and K713's pixels, but not an Arabic label's rows at its pieces' joins
      (K712, 0 to 5 px), which needs each piece shaped in its context; (3) a tab's split label (not
      measured); (4) gpui-component's `GroupBox` takes no mnemonic, and it has no label with a buddy; (5) a
      label holding a combining mark, or a character shaped into several glyphs of one cluster, drawn whole,
      its line not cut (how Qt splits it not measured). Push buttons (K707, K708), check boxes and radio
      buttons (K709) built in gpui round 25; the turns' order under cached views (K660) in gpui round 26
      (test `a_cached_view_drawn_again_keeps_its_controls_turns`). Crate: gpui; size
      M; checked: gpui 0.3.0 `text_system.rs`, K637 to K640, K670, K707 to K713; release in the sorting:
      0.8.3.
      *Split 2026-12-27 (the 0.8.3 triage):* (1), the face of a letter gpui draws in a fallback face, is the
      toolkit's: the entry `[toolkit] (limits, 2026-12-27: gpui's `TextSystem` names no fallback face, so a marked
      letter drawn in one gets no mnemonic line)` below. (2), (3), (4) and (5) stay here. (4) is not `[toolkit]`: its
      way, a group box of the connector's own, is not tried (gpui round 26: not cheap), and a group box's letter is
      also the entry `[error 0.8.4]` "gpui and egui: Alt and the letter of a group box's title". Retagged 0.8.4 (older
      than 0.8.3: present at v0.8.2, where gpui had no mnemonics; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* (3) and (4) are built: a tab's split
      label stands as Qt's (`a_tabs_split_label_is_centred_on_the_width_drawn`) and `widgets::group_box_mnemonic`
      takes the group box's letter. (2) and (5), an Arabic label's joins and a combining mark, are not worth their
      cost (docs/todo_v0.8.4_open-entries.md, *Decisions, and what is not worth a change*).
- [ ] [toolkit] (limits, 2026-12-27: gpui's `TextSystem` names no fallback face, so a marked letter drawn in one gets no mnemonic line)
      gpui's mnemonics, the line: the line is laid from the face's own underline metrics (core's
      `fonts::qt_mnemonic_line`), read through gpui's `TextSystem::get_font_for_id` for the font id of the marked
      glyph's run; where gpui draws the letter in a face the font chain did not name (cosmic-text's fallback), that
      call answers `None` (gpui 0.3.0 `text_system.rs`: it turns back only an id that a `Font` asked for resolved to,
      `CachedFont::Direct`), and the connector draws no line, where Qt draws it from the face it drew the letter in
      (K640). Tried: core's `fonts::system_face`, which finds a face by its family, not by the character it covers; no
      API of gpui's names the fallback face's family. The request, not sent without the maintainer: a gpui API that
      names the face a run was drawn in. Split 2026-12-27 from the entry `(limits, 2026-12-23: A label whose marked
      letter gpui draws in a fallback face gets no mnemonic line, ...)` above. Crate: gpui; size -; checked: gpui
      0.3.0 `text_system.rs` `get_font_for_id`; K637 to K640; release in the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: The context menu meets the window's edges where KDE's meets the
      screen's) gpui's `native_context_menu`, `menu.rs` `at_point`, `popup.rs` `QtPlaced::at_pointer`: the
      window's edges stand for the screen's (K702, K703), gpui drawing the menu inside its window. Built:
      the place below or above the pointer, the right-edge slide with no margin, the outside press (K701,
      K703, K705, K706; gpui round 25); right to left at the left edge the flip to the pointer's right
      (K702) and on X11 the pointer's global logical position rounded (K701; gpui round 26). Crate: gpui;
      size S; checked: probe Q27, gpui-base 1.0.0 `positioner.rs`, the tests
      `a_context_menu_opens_as_kdes_does_at_the_pointer`,
      `a_context_menu_meets_the_windows_edges_as_kdes_meets_the_screens`,
      `at_1_25_a_context_menu_stands_at_the_pointer_rounded_on_the_screen`; release in the sorting: 0.8.3.
      *2026-12-27 (the 0.8.3 triage):* what is left is the edges alone: gpui draws a menu inside its window
      (`widgets::Menu`'s layers lie in the window under both engines), so a menu near the window's edge slides or
      flips where Qt's, a window of its own, reaches past it; limits.md's row is class U now. `[toolkit]`: class U
      with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: A letter, or Alt and a letter, that a bar's open menu passes on reaches
      no key handler of the window, where KDE's reaches the window's plain key handlers) gpui's menus: Qt
      sends such a key as a plain press to the menu, the bar and the window, no shortcut firing (KQ-25.2);
      gpui's bindings and key listeners share one route, so the connector uses the key up and a window's own
      `on_key_down` listener is not reached. Crate: gpui; size -; checked: KQ-25.2, gpui 0.3.0 `window.rs`
      `dispatch_key_event`; release in the sorting: -. `[toolkit]`: class U with no release: the key's route
      is gpui's.
- [ ] [toolkit] (limits, 2026-12-24: gpui-component's own scroll bars draw a thumb's corner wider than half its
      side as a circle of half the side, where KDE's is a quarter ellipse cut on that axis alone)
      gpui-component's scroll bars: gpui-base clamps `thumb_radius` to half the thumb on both axes and paints
      a quad of one radius per corner, so kde-breeze's 4.5005 on an 8 px thumb is a circle of 4, not FP2's
      quarter ellipses; no hook lets the connector paint the thumb. Crate: gpui; size -; checked: gpui-base
      1.0.0 `scrollbar.rs` `clamp_thumb_radius`, `toolkit/base_layer.rs` `scrollbar_geometry`; release in the
      sorting: -. `[toolkit]`: class U with no release: the thumb is gpui-base's.
- [ ] [toolkit] (limits, 2026-12-24: The panel's box starts on a whole device pixel, where Kirigami's starts at
      s × x, its line there a partly covered pixel) gpui's `widgets::Dialog` at a fractional scale: gpui snaps
      an element's offset and layout to whole device pixels, so the connector starts the box where its line of
      whole device pixels ends at Kirigami's fill (`ceil(s × (x + 1))`, K412); the partly covered pixel
      before the line is not drawn. Crate: gpui; size -; checked: gpui 0.3.0 `Window::layout_bounds`,
      `pixel_snap_point`; the test `a_centred_panel_stands_on_a_whole_pixel_the_half_rounded_up`; release in
      the sorting: -. `[toolkit]`: class U with no release: the snapping is gpui's.
- [ ] [toolkit] (limits, 2026-12-23: The title's ink lies on whole device rows, where KDE places it
      continuously) gpui's `widgets::Dialog` below 1: KDE places K269's title ink at s × its logical place,
      unsnapped (K443: first ink row ceil(s Y + a), last floor(s Y + b), one interval of a and b per scale);
      gpui lays the text's box on a device pixel and rounds each glyph's device origin to a whole row. Crate:
      gpui; size -; checked: gpui 0.3.0 and GPUI Fast 0.1.23 `Window::paint_glyph`, `SUBPIXEL_VARIANTS_Y`;
      the test `below_one_gpui_places_a_glyph_on_a_whole_device_row`; release in the sorting: -. `[toolkit]`:
      class U with no release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: Below 1 the line between two header sections is drawn at every scale,
      where KDE leaves it out at some) gpui's tables right to left below 1: KDE draws a section's separator
      on floor(s × c) only where the fraction of s × c is below one half, c the section's rect's logical
      left edge in the window (K454: absent in 4 of 12 readings, 0.5 and 0.75 with the header at x 10,
      0.8 and 0.9 at 13); gpui rounds every stated length to device pixels before layout, so the logical
      place is lost and the line is drawn at every scale; where KDE draws it, on KDE's column in 5 of those 8
      readings and one device column left of it in 3 (0.5 at 13, 0.8 and 0.9 at 10): the window offset and
      the section's width, each laid on whole device pixels. `TablePlace`'s box is as wide as gpui lays the
      columns (built, review 19 of the gpui lane, M1); the empty area's line, drawn where the columns'
      unrounded sum rounded up puts the area's edge, on KDE's column in 9 of the 12, one left in 3 (the
      columns gpui lays, recorded in the test). Crate: gpui; size -; checked: gpui 0.3.0
      `taffy.rs`; the tests `the_header_separators_lie_as_breezes_in_both_directions`,
      `right_to_left_the_header_lines_are_k454s`, `the_box_holds_the_columns_as_gpui_lays_them`; release in
      the sorting: -. `[toolkit]`: class U with no
      release, what was tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-23: A drag starts at a straight-line move of more than 2 logical px from
      the press, where KDE's starts at \|dx\| + \|dy\| from the press more than `timings.drag_threshold_px`
      (10 by default)) gpui, a drag's start: Qt starts an item's or a text's drag where the Manhattan length
      of the move from the press is more than `startDragDistance` (probe Q14, K565, K566: at 10,
      (5, 5) and (10, 0) none, (5, 6), (6, 6) and (11, 0) one); gpui starts every `on_drag` where the straight
      distance from the press is more than its fixed `DRAG_THRESHOLD`, 2, which no element can change; the
      connector's one drag, a `TableMirror` column's resize handle, starts by gpui's, and whether
      `QHeaderView` waits for a distance before a section resizes was not read. Crate: gpui; size -; checked:
      gpui 0.3.0 and gpui-fast 0.1.24 `src/elements/div.rs`; release in the sorting: -. `[toolkit]`: class U
      with no release: the distance is a constant of gpui's element.
- [ ] [toolkit] (limits, 2026-12-23: A popup lies at the window's device origin plus its own offset rounded,
      where KDE's lies at its global logical place times the scale rounded) gpui, a popup's device place: a
      Qt popup's device origin is r(s × g), g its whole global logical place (probe Q13, K558 on X11,
      K559 on KWin Wayland); W + r(s × (g − w)) misses wherever the two differ. Official GPUI draws the
      connector's popups inside the window, GPUI Fast on X11 on a window of their own at the window's device
      origin plus r(s × the place in the window): both that form; GPUI Fast on Wayland hands the compositor a
      whole logical offset, KDE's form. This entry is the popups the engine places (a combo's list, the date
      picker, a tooltip); the menus the connector places itself are the `[measure 0.8.3]` entry below. Crate:
      gpui; size -; checked: gpui 0.3.0 `deferred`, gpui-fast-linux 0.1.23 `fast/popup_host/x11.rs`,
      `fast/popup_host/wayland.rs`; release in the sorting: -. `[toolkit]`: class U with no release: the
      popup's screen place is the engine's for the popups the connector does not place.
- [ ] [unknown] (limits, 2026-12-23: On X11 the connector's menus (a menu bar's menus, submenus, context
      menus, a menu covering its row) are moved to KDE's place from the window's origin as `Window::bounds()`
      gives it, stale in two cases; KWin's X11 session was not measured) gpui, the device place of the menus
      the connector places: KDE's popup lies at r(s × g), g = r(W / s) + o (K558); where the theme states
      `layout.popup_placement` `GlobalRounded` and the compositor is X11, the connector moves each menu it
      places to (r(s × (r(W / s) + p)) − W) / s in the window (`widgets/popup.rs` `QtPlaced`), W
      `Window::bounds()`'s origin × s. Official GPUI's `Window::bounds()` on X11 keeps the last
      `ConfigureNotify`'s x and y, the send-event flag not looked at (`gpui_platform_linux` 0.3.0
      `x11/client.rs`, `x11/window.rs` `set_bounds`): the creation bounds' before the first, the one before
      after a resize; under KWin on Xwayland the client's parent is the root (probe QW). Crate: gpui; size S;
      checked: those files, gpui-fast-linux 0.1.23 `fast/popup_host/x11.rs`, the review of gpui round 21, S4,
      the test `a_popup_moves_to_qts_rounded_global_place`; Run: on X11 under KWin at 0.75 and 1.25, official
      GPUI's `Window::bounds()` origin × s against the client window's root origin (`xwininfo -id`), after
      the map, a move by the title bar and a move by the application; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (no probe or measurement for 0.8.3: scope ruling 2026-12-27). `widgets/popup.rs`
      `QtPlaced` takes gpui's `Window::bounds()`; the run needs KWin's X11 session, which Plasma 6.8 on this machine
      does not ship (iced round 64).
      *Class changed 2027-01-01 ([measure 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* the
      reading needs an X11 session of KWin, which this machine does not have and cannot start; no run could be made.
- [ ] [toolkit] (limits, 2026-12-23: Under Wayland the connector's menus lie at the window's device origin plus
      their place rounded, where KWin's lie at r(s × (w + o))) gpui, the device place of the menus the
      connector places, Wayland: KWin holds the window's logical place w fractional (K559) and tells the
      client neither it nor the device place, so the connector cannot compute a popup's place inside its
      window (`PopupPlacement::GlobalRounded`'s doc). Crate: gpui; size -; checked: K559,
      `native-theme/src/layout.rs`; release in the sorting: -. `[toolkit]`: class U with no release: the
      window's place is the compositor's.
- [ ] [toolkit] (limits, 2026-12-23: Shift with Enter ends the paragraph, where KDE's breaks the line inside it)
      gpui, Shift with Enter in a text area: in a `QPlainTextEdit` and a `QTextEdit` Shift with Return breaks the
      line inside the paragraph, the block count staying 1, where Enter starts a new one (probe Q16, K584);
      gpui-base's text area holds no paragraphs and inserts the same line end for both, and no key binding of
      the connector's own can insert a break inside a paragraph: the text area cuts its rows at line feeds
      alone. KDE's plain text reads the same after both; whether what is drawn differs was not measured.
      Crate: gpui; size -; checked: gpui-base 1.0.0 `input/base/state.rs`, `enter`, `input/base/rope_ext.rs`;
      release in the sorting: -. `[toolkit]`: class U with no release: the text area's model is gpui-base's.
- [ ] [toolkit] (limits, 2026-12-23: Down makes a suggestion current without writing it into the field, where
      KDE's completer writes it) gpui, Down in a suggestion list: a `QLineEdit`'s completer writes the current
      row into the field at Down (K583, "alpha"); gpui-component's `Input::list` and its editor's completion
      menu move the selection and write a row only when it is confirmed, through the application's
      `ListDelegate`, whose row text the connector's `TextField` never sees (tried: Down then Escape keeps
      "al"). An application can write it in its delegate's `set_selected_index`. Crate: gpui; size -; checked:
      gpui-component 1.0.0 `input/list_popup.rs`; release in the sorting: -. `[toolkit]`: class U with no
      release: the list and its rows are gpui-component's and the application's.
- [ ] [toolkit] (limits, 2026-12-25: Under `input.interaction` `QLineEdit` an egui `TextEdit` that takes
      the focus by Tab keeps egui's own caret at the end of its text) egui: egui's TextEdit keeps no
      single-line mark readable from outside, so the install plugin cannot tell K957's single-line field from
      a field of many lines, whose text Qt does not select; the widgets crate's `LineField` selects all its
      text on a Tab where the theme states `QLineEdit` (K957), and the showcase uses it. Crate: egui; size -;
      checked: egui 0.38.0 source; release in the sorting: -. `[toolkit]`: class U with no release, what was
      tried and what stopped it being the row's own (the rationale's C13).
- [ ] [toolkit] (limits, 2026-12-25: In a Kirigami dialog a field of many lines keeps Tab only where the
      application gives it `TextEdit::lock_focus(true)`) egui-widgets, `Dialog` under `KirigamiDialog`: a field of many lines keeps Tab (K943) only
      where the application gives it `TextEdit::lock_focus(true)`; one without gives Tab to the dialog's order,
      and a locked field at its `char_limit` types no tab, so the dialog moves the focus (Kirigami's
      `TextArea` has no such limit: no KDE case meets it). egui tells no one outside the field whether it has
      many lines or which keys it locks: `Focus::focused_widget.filter` is private (egui 0.38.0
      `src/memory/mod.rs`), and AccessKit's `MultilineTextInput` role exists only with AccessKit on. The
      README asks an application to give a dialog's field of many lines `lock_focus(true)`. Crate:
      egui-widgets; size -; checked: egui 0.38.0 source; release in the sorting: -. `[toolkit]`: class U with
      no release, what was tried and what stopped it being the row's own (the rationale's C13).

### Limits: what the 0.8.4 work leaves out (2027-01-01)

Rows of docs/todo_v0.8.3_correct-values-facts/limits.md, in its sections of 2027-01-01.

#### The three connectors

- [ ] [toolkit] (limits, 2027-01-01: A setting no event reports can put the title bar back to the system's light or
      dark) An application under a theme of another scheme than the system's has its title bar set again at each
      change the system reports and each time its window is activated. A change that none of these tells of (the
      system's fonts) leaves the bar in the system's scheme until the next activation. Crate: connectors; checked:
      the specification §4; release in the sorting: -.

#### gpui

- [ ] [toolkit] (limits, 2027-01-01: gpui: a popover only fades where the theme lets it grow) macOS' popovers grow
      from a point; in gpui they are at full size from the start and fade over the growth's time. gpui scales no
      element with its text. `widgets::entrance_scales_unmapped` names each. Crate: gpui; checked:
      `popover.entrance_scale` 0 in the macOS presets; gpui 0.3.0 `Window::paint_glyph`; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: a dialog that grows has its content at full size, cut at its box) Under
      GNOME and macOS the box grows and the title, text and buttons stand still in it. A button is pressed where it
      is at rest from the start. Crate: gpui; checked: the test
      `a_growing_dialogs_button_is_pressed_where_it_is_at_rest`; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: the contents of an inactive title bar fade one by one) gpui fades no
      group of elements as one, so where two of them overlap the lower one shows through (GNOME, KDE).
      gpui-component's own `TitleBar` fades none. Crate: gpui; checked: the test
      `an_inactive_windows_content_fades_and_its_title_does_not`; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: bold text of a variable font keeps the kerning and the metrics of the
      regular weight) Official GPUI draws a font with a weight axis at its default weight; the connector makes the
      weights the theme states from the interface's font file. The outlines carry no hints, italic bold and other
      families stay as GPUI draws them, and a letter the family lacks can come from another font or stand too far
      apart. GPUI Fast draws the weights itself. Crate: gpui; checked: the README's section; GNOME's Adwaita Sans is
      such a font; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: under Windows' rules a press closes the tooltip of a label too, and under
      GNOME's a modifier closes one at its release where nothing has the focus) gpui does not tell whether a control
      takes the pointer, and tells a modifier's press to the elements round the focused one alone. Crate: gpui;
      checked: gpui README, Limits, Tooltips; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: the line under a label's letter comes late where the window's outer
      element is not given to `widgets::mnemonic_line_root`) gpui tells a modifier's press to the elements round the
      focused one alone; without that call the line comes with the next frame drawn for another reason. Crate: gpui;
      checked: gpui README, Limits, Mnemonics; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: no place shows where a dragged row will fall, no tool bar is moved or
      gathers what it has no room for, no field has a text beside it) No widget here does these, so
      `list.drop_indicator`, `toolbar.handle`, `toolbar.extension_button`, `toolbar.menu_arrow_room`,
      `input.helper_text` and `text_area.helper_text` are drawn by none. In egui the same but for the tool bar's; in
      iced `toolbar.menu_arrow_room`, `input.helper_text`, `message.fill_corners`, `message.icon_centred_up_to`,
      `tag.remove_gap`, the switch's label fields, `expander.content_indent` and `colors.link_visited`. Crate:
      connectors; checked: the three READMEs, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: dark text is lighter and light text heavier than GNOME's and KDE's) gpui
      corrects each glyph's edges by a gamma and a contrast of its own, which only its environment variables change
      (on Windows by DirectWrite's settings); `typography.rendering.coverage` reaches nothing. Crate: gpui; checked:
      gpui_renderer_wgpu 0.3.0, gpui_platform_windows 0.3.0 `system_font_rendering_params`; release in the sorting:
      -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: gpui-component's own fields keep a caret of 1 px that blinks in equal
      halves and does not fade) So its `Input` and `Textarea` outside `widgets::TextField`, the code editor, the
      time field and a text area with several carets. Crate: gpui; checked: gpui README, Limits, The caret beyond
      its blink; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: gpui-component's own `Textarea` is padded by its size, not by the theme)
      10 px across and 8 down in the normal size; `widgets::TextField::area` draws the theme's. Crate: gpui;
      checked: gpui README, Limits, Text fields; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: gpui-component's own text field shows no band round it after a click
      under GNOME and macOS) Both platforms ring a field that was clicked. The component has one switch for the band
      of all its controls, and the other controls' rings are the keyboard's, so after a click the field's line alone
      takes the ring's colour; `widgets::TextField` shows the theme's ring. Crate: gpui; checked: gpui README,
      Limits, Focus look; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: a right press on a plain `DataTable` or `Tree` of gpui-component goes no
      further) Outside `widgets::TablePlace` and `widgets::SelectingTree` the component stops the press, so a
      context menu of the application round it does not open. Crate: gpui; checked: told by the orchestrator's list
      (docs-batch/extra.md), not seen in a run; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: gpui-component's own dialog, tab bar, title bar and calendar read none of
      the fields 0.8.4 adds) Among them a dialog's shares of the button row and its text's place, a tab's margin, an
      inactive bar's opacity and the calendar's sizes. `widgets::Dialog`, `TabBar`, `TitleBar` and `DateField` read
      them. Crate: gpui; checked: gpui README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: a menu, popover or hover card of gpui-component inside a closing
      `widgets::Popover` stays until that has faded) 200 ms under `kde-breeze`, whose popover takes as long to go.
      Crate: gpui; checked: the gpui lane's report; gpui README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: gpui: two equal buttons of a dialog can be one device pixel apart in width)
      gpui lays each length on a whole device pixel, so a row that does not divide evenly gives one button a pixel
      more. Crate: gpui; checked: the gpui lane's report; release in the sorting: -.
- [ ] [error 0.8.4] (limits, 2027-01-01: gpui: a selection dragged past a text area's edge scrolls with each move of
      the pointer alone) While the pointer rests outside nothing scrolls, where the platforms' text areas go on by
      time. Crate: gpui; checked: unit P6's report; no measurement of a platform's own speed; release in the
      sorting: 0.8.4.
- [ ] [toolkit] (limits, 2027-01-01: gpui: a label can lie up to an eighth of a device pixel from KDE's) gpui puts a
      glyph's pen on a quarter of a device pixel below the widget. Crate: gpui; checked: gpui 0.3.0
      `Window::paint_glyph`; gpui-fast `quantize_axis` (unit P5); release in the sorting: -.

#### egui

- [ ] [toolkit] (limits, 2027-01-01: egui: two frames alike in line, corners and fill that differ in a side, a
      gradient or a continuous corner are drawn as egui's rectangles) The plugin knows a frame egui's own widgets
      draw by these three; a `Note::FramePathShared` says so. So is a frame an application gave a fill or a line of
      its own. The widgets crate's are drawn as stated. Crate: egui; checked: egui README, Limits, Corners; release
      in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: one curve for the edges of every text of a scheme) Windows corrects each
      text by its own colour. Under `windows-11` a pixel's alpha is off by up to 0.03 for black text and 0.07 for
      white, and a white label on the light accent button is about 0.2 lighter at half coverage (computed). Crate:
      egui; checked: egui README, Limits, Text rendering; W-42; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: a caret whose stroke the application changes inside a role's scope does
      not blink) The plugin draws the blink and sees the scope's own stroke alone. In a menu or popup styled by
      `role_modifier` egui's own blink goes on beside the fade, after its end too. Crate: egui; checked: egui
      README, Limits, The caret's blink; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: in an area of egui's own a press beside a narrow scroll bar handle can
      take it, and the groove takes none) egui gives a press within 5 px of a bar to the bar where nothing else lies
      under it. `native_scroll` and `ScrollBars` sense the whole width. Crate: egui; checked: egui README, Limits,
      Scroll bars; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: with `egui_extras`' table a scroll bar's held handle can leave the
      pointer by 6 px under macOS 26) egui runs the handle along the whole view and not between the groove's ends,
      so from one end to the other the two come apart by the room at both ends. Crate: egui; checked: unit X1's
      report; egui README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: the mark on a splitter's line comes by a call of its own, and the strip
      it is dragged in lies half the line's width beside it) `splitter_grip` draws the mark after the panel; egui
      centres the strip on the panel's outer edge and draws the line inside it. The mark's colour under the pointer
      changes at once, the line's fades. Crate: egui; checked: egui 0.38.1 `Panel::resize_panel`; release in the
      sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: a text field of egui's own lets the focus go at the arrow keys, Home and
      End where the theme states no rule for them) Under KDE's, GNOME's and macOS' rules it keeps it as they say.
      Crate: egui; checked: egui README, Limits, Qt's fields and views; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: egui's own animated progress bar shows a dot at the end of its filled
      part) egui draws a small turning arc there, a dot in a thin bar. `native_scope(Role::ProgressBar, ..)` takes
      it away. Crate: egui; checked: egui README, Limits, Progress bar; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: the shadow of a slider's handle is cast only in
      `native_scope(Role::Slider, ..)`) `native_set_style` has no end at which the connector could draw it. Crate:
      egui; checked: egui README, Limits, Widgets; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: the title of an egui `Window` that sizes itself to its content stays
      centred) `window_title` lays it where the theme says (`window.title_align`, macOS 26's at the start) by taking
      the title's whole room, which such a window does not have. Crate: egui; checked: egui README, Limits; release
      in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: a press on the button of an open menu closes it only where the popup has
      egui's own id) A popup the application opens and closes by itself is not seen, so GNOME's press closes it and
      opens it again. Crate: egui-widgets; checked: egui-widgets README, Limits; GN-89.24; release in the sorting:
      -.
- [ ] [toolkit] (limits, 2027-01-01: egui: a popover's arrow casts no shadow, and a popover at a corner of its
      control has no arrow) epaint's shadow and a `Frame`'s line are a rounded rectangle's. Crate: egui-widgets;
      checked: egui-widgets README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: an application's own selectable labels in a drop-down's list have no
      check mark) `combo_box::row` and a drop-down that knows its rows draw it (GNOME, macOS). Crate: egui-widgets;
      checked: egui-widgets README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: a plain drop-down's list is never narrower than the drop-down) Where the
      theme's margins make it narrower it is as wide and begins at its side; the editable one's list takes the
      margins. Crate: egui-widgets; checked: egui-widgets README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui: there is no tree) The crate has a list, a table and a side bar; what
      GNOME's and KDE's trees do was built in gpui alone. Crate: egui-widgets, iced; checked: egui-widgets README,
      Limits; release in the sorting: -.

#### egui and iced

- [ ] [toolkit] (limits, 2027-01-01: egui and iced: the system draws the title bar and the frame, so what the theme
      states of them is not drawn) The title's place, the caption buttons, the line of a tiled window and the
      opacity of an inactive bar's content. An application that draws its own bar reads them from the theme; iced's
      `widgets::window_states_unmapped` names them. Crate: egui, iced; checked: egui README and iced README, Limits;
      release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: egui and iced: no calendar stands on a page) egui_extras' and `iced_aw`'s
      pickers open over the window, so the box of such a calendar (`calendar.container`) is drawn by none. Crate:
      egui-widgets, iced; checked: the READMEs' Limits; release in the sorting: -.

#### iced

- [ ] [toolkit] (limits, 2027-01-01: iced: a gradient that runs neither across nor down is as long as the larger
      side of its box) CSS's, and so each platform's, counts both sides: on a square at 45 degrees iced's is half as
      long. Its corners are circular. Crate: iced; checked: iced README, Limits; the test
      `a_slanting_gradient_is_iceds`; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: a tree not wrapped in `widgets::window_scale` has circular corners, one
      colour for a gradient and one line round a box) iced tells a widget no scale, and the connector's own drawing
      needs it to lie on whole pixels. Crate: iced; checked: iced README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: iced's own widgets cast one shadow, without a spread, and none inside)
      Inner and further layers are dropped; `iced_aw`'s card has none. The connector's widgets draw all. Crate:
      iced; checked: iced_core 0.14.0 `Shadow`; release in the sorting: -.
- [ ] [error 0.8.4] (limits, 2027-01-01: iced: many parts change their looks at once though the theme states a fade)
      Among them a drop-down's field and rows, a menu and its bar, a segmented control, an expander, a list's, a
      table's and a side bar's rows, a tab bar, a splitter's line, a number field's buttons and a badge.
      `widgets::transitions_unmapped` and `widgets::fades_unmapped` name what an installed theme states of them.
      Crate: iced; checked: iced README, Limits, Parts drawn without motion; release in the sorting: 0.8.4.
- [ ] [toolkit] (limits, 2027-01-01: iced: the theme's motion tokens reach nothing) iced 0.14's theme carries
      colours alone and its own widgets change at once; the connector's take each part's own time. Crate: iced;
      checked: iced README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: a list opened in a dialog that still grows stands at its own size) It
      opens where the dialog will stand: iced lays what floats over a widget at a shift alone. Crate: iced; checked:
      iced README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: iced's own `Scrollable` does not draw the theme's groove, widths and
      least handle) No line at one edge, no narrower or shorter groove, no room at the handle's ends, no other width
      under the pointer, a least handle of 2 px. `widgets::scroll` draws all of them. Crate: iced; checked: iced
      README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: the date picker of `iced_aw` shows neither today nor another day's line,
      size or disabled look) Every day is a pill in one fill that can be chosen; `widgets::calendar_days_unmapped`
      names what the theme states beyond that. It reads no rule for its table and shows no rows of dates. Crate:
      iced; checked: `iced_aw` 0.14.1 `day_table`; iced README, Limits; release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: text is always smoothed in greys and hinted) `typography.rendering`
      reaches nothing, Windows' correction of a glyph's edges included. Crate: iced; checked: iced README, Limits;
      release in the sorting: -.
- [ ] [toolkit] (limits, 2027-01-01: iced: a picture that is no SVG takes no colour, so a tool button's picture icon
      and a tab bar's picture arrows do not follow the state) iced colours an SVG alone; its own `Button` tells an
      icon in it no state, `widgets::Button` does for an SVG. Crate: iced; checked: iced README, Limits; unit S4's
      report; release in the sorting: -.
- [ ] [error 0.8.4] (limits, 2027-01-01: iced: a slider takes no focus but under KDE) Under GNOME, macOS and Windows
      no rule for a slider's keys is stated, and iced's slider then takes no focus: its ring never shows and no key
      moves it. Crate: iced; checked: unit R1's mends; the test
      `a_theme_without_an_interaction_clears_the_sliders_focus`; release in the sorting: 0.8.4.

### Showcase exceptions: the parity groups

- [ ] [error 0.8.5] (exceptions 148) `material-3:chrome.menu_bar.h` and 8 more: material-3 leaves a menu title's and
      row's padding above and below out, so three toolkits show three heights; Material has no menu bar, so the
      preset must compose one. Its kde-breeze keys are `[error 0.8.3] (exceptions 148)`'s.
- [ ] [error 0.8.4] (exceptions 167) `chrome.menu_bar.theme.w` and 1 more: as 148: widths and places after the
      menu titles, unscoped, so it also hides such differences under every other preset. Size S; checked: keys
      read; release in the sorting: 0.8.3?+0.8.4+0.8.5.
      *The merge, 2026-12-25:* after the close-out capture: the two unscoped keys are scoped to the presets whose run
      still differs, which only that capture's dumps tell.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 189) `kde-breeze:chrome.menu.theme.light.h`: the group's reason in
      `docs/showcase-exceptions.toml`, "no preset states the room round a menu separator", is no longer true for
      kde-breeze: it states the room since 180baafd2 (`MENU_SEPARATOR_MARGIN`, `MENU_SEPARATOR_LINE_HEIGHT`;
      kde-more.md K86, K87; the KDE part of the value closed in docs/archive/todo_closed.md). The owner of the
      `[parity]` part: remove the key, or give it the reason a capture of the showcases shows; the same for the
      kde-breeze keys of the groups whose reason says "as 189". Size S; checked: the group's reason and key, test
      `the_room_the_exceptions_call_unstated_is_kde_s`; release in the sorting: 0.8.3.
      *Core round 59 (2026-12-24):* the group's reason corrected in `docs/showcase-exceptions.toml`: adwaita and material-3 state no room
      round a menu separator; kde-breeze states its menu's own (menu.panel(NONE)'s padding, K88; the separator's
      margin, K86, K87; rows at least 29 high, K41, K89), which the three showcases' menus take. The kde-breeze
      key goes, or gets the reason a capture shows, at the next asset run.
      *The merge, 2026-12-25:* after the close-out capture: the reason is true since core round 59; the kde-breeze key
      goes, or gets the reason the capture shows.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). The fix is built
      (180baafd2); the key goes at the close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.5] (exceptions 189) `material-3:chrome.menu.theme.y`: material-3 states no room round a menu
      separator and no row padding above and below (its rows' padding left and right only, 16); ios-13 no room round
      a separator either. The group's other key, kde-breeze's, is `[error 0.8.3] (exceptions 189)`'s; the desktops'
      part is `[error 0.8.4] (exceptions 189)`.
- [ ] [error 0.8.4] (exceptions 196) `chrome.menu.theme.w` and 1 more: as 189 (menu width: row and panel
      padding left out). Size S; checked: keys read; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Core round 59 (2026-12-24):* the reason's "no preset states the room round a menu separator" corrected to adwaita's and
      material-3's: kde-breeze states the room (K86 to K89, K41) and the three showcases' menus take it; the
      kde-breeze part of the keys goes with a capture, the other presets' part is exceptions 189's 0.8.4 and
      0.8.5 entries.
      *The merge, 2026-12-25:* after the close-out capture: the kde-breeze part of the keys goes, or gets the reason
      the capture shows.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). kde-breeze's room is
      built; the key goes at the close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 203) `chrome.menu.theme.h`: as 189 (the menu's height sums it). Size S;
      checked: keys read; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Core round 59 (2026-12-24):* the reason's "no preset states the room round a menu separator" corrected to adwaita's and
      material-3's: kde-breeze states the room (K86 to K89, K41) and the three showcases' menus take it; the
      kde-breeze part of the keys goes with a capture, the other presets' part is exceptions 189's 0.8.4 and
      0.8.5 entries.
      *The merge, 2026-12-25:* after the close-out capture, as 196.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). As 196: the key goes at
      the close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 209) `chrome.menu.theme.reload.w` and 6 more: as 189 (the rows' widths). Size
      S; checked: keys read; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Core round 59 (2026-12-24):* the reason's "no preset states the room round a menu separator" corrected to adwaita's and
      material-3's: kde-breeze states the room (K86 to K89, K41) and the three showcases' menus take it; the
      kde-breeze part of the keys goes with a capture, the other presets' part is exceptions 189's 0.8.4 and
      0.8.5 entries.
      *The merge, 2026-12-25:* after the close-out capture, as 196.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). As 196: the keys go at the
      close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 227) `chrome.menu.theme.separator_1.y` and 3 more: as 189: iced draws the
      separator with no room round it, gpui and egui with their own. Size S; checked: snapshots, as 189;
      release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Core round 59 (2026-12-24):* the reason's "no preset states the room round a menu separator" corrected to adwaita's and
      material-3's: kde-breeze states the room (K86 to K89, K41) and the three showcases' menus take it; the
      kde-breeze part of the keys goes with a capture, the other presets' part is exceptions 189's 0.8.4 and
      0.8.5 entries.
      *The merge, 2026-12-25:* after the close-out capture, as 196.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). As 196: the keys go at the
      close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 236) `chrome.menu.theme.system.y` and 1 more: as 189. Size S; checked:
      snapshots, as 189; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Core round 59 (2026-12-24):* the reason's "no preset states the room round a menu separator" corrected to adwaita's and
      material-3's: kde-breeze states the room (K86 to K89, K41) and the three showcases' menus take it; the
      kde-breeze part of the keys goes with a capture, the other presets' part is exceptions 189's 0.8.4 and
      0.8.5 entries.
      *The merge, 2026-12-25:* after the close-out capture, as 196.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). As 196: the keys go at the
      close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.5] (exceptions 243) `material-3:chrome.toolbar.y`: material-3 leaves the tool bar's padding
      out; its place also follows the menu bar (148). Size S; checked: material.md has no row for it (41 and
      C8 are the buttons'); release in the sorting: 0.8.5.
- [ ] [error 0.8.4] (exceptions 249) `menu@adwaita:chrome.toolbar.preferences.fill` and 1 more: no defect of
      its own: goes when the menu stands and measures alike (182, 189). Size S; checked: reason read; release
      in the sorting: 0.8.4+0.8.5.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.5] (exceptions 256) `material-3:chrome.side_panel.y` and 5 more: no defect of its own: goes
      when the menu bar's height agrees (148). Size S; checked: reason read; release in the sorting: 0.8.5.
- [ ] [toolkit] (exceptions 267) `adwaita:chrome.side_panel.settings.h` and 127 more: a line of text with
      a fractional height: iced keeps the fraction, gpui and egui round it, so boxes differ by one pixel; a
      text engine's own rounding. Below the widget, by the sorting (class U), until a trial says so. Size -;
      checked: gpui-pre 0.3.16 style.rs:554-556; epaint 0.38.0 text_layout.rs:686; iced's side not re-read;
      release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): iced keeps the fraction of a line's height,
      gpui and egui round it.
- [ ] [error 0.8.4] (exceptions 409) `menu@kde-breeze:chrome.side_panel.settings.mode.border` and 6 more: no
      defect of its own: goes when the menus agree (182, 189) and the shadows are stated (gnome.md 3.21,
      kde.md B20, material.md C10). Two keys (`chrome.page_tabs.basic.fill`) carry a note "undecided" since
      2026-10-22 and were never decided. Size S; checked: comment in the file, lines 414 to 416; release in
      the sorting: 0.8.3+0.8.4+0.8.5.
      *The merge, 2026-12-25:* after the close-out capture: the kde-breeze keys are of the `menu` run; they go when
      the menus agree in it (189's kde-breeze part) and the popup's shadow is stated (kde.md B20; the kde-breeze
      builder cites no B20 at 37a36cf50, not read further).
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 424) `rest@kde-breeze/light:chrome.side_panel.settings.palette.text` and 44
      more: as 174. Size S; checked: as 174; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *The merge, 2026-12-25:* built: gpui follows the desktop's text rendering (`mapping.rs` maps
      `typography.rendering`, `lib.rs` `install_text_rendering`; test `text_rendering_maps_each_answer`); the keys go
      after the close-out capture.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). The fix is built
      (`install_text_rendering`, test `text_rendering_maps_each_answer`); the keys go at the close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides. The reason says that each toolkit smooths a text in its own way, while gpui now follows the
      desktop's rendering.
- [ ] [error 0.8.4] (exceptions 474) `menu@adwaita:chrome.side_panel.settings.mode.fill` and 2 more: no defect
      of its own: goes when the menus agree (182, 189). Size S; checked: reason read; release in the sorting:
      0.8.3+0.8.4+0.8.5.
      *The merge, 2026-12-25:* after the close-out capture: the `menu` run's keys go when the menus agree (182, 189).
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [toolkit] (exceptions 482) `adwaita:chrome.side_panel.inspector_tabs.theme.w` and 5 more: gpui lays
      text and boxes on whole pixels, one pixel apart from iced. The reason's two last parts speak of
      material-3, but every key is adwaita's: to be cut. Below the widget, by the sorting (class U), until a
      trial says so. Size -; checked: gpui-pre 0.3.16 style.rs:554-556; keys read; release in the sorting:
      0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): gpui rounds a text's width up to whole
      pixels.
- [ ] [error 0.8.5] (exceptions 510) `material-3:basic.buttons.primary.w` and 1 more: the reason gives no
      cause: it says what padding the theme states, which explains no difference. Either rounding (then as
      493) or a real difference nobody looked at. Size S; checked: reason and keys read; git: from the first
      list of 2026-09-30; release in the sorting: 0.8.5.
- [ ] [error 0.8.4] (exceptions 517) `adwaita:chrome.status_bar.toggle.w` and 1 more: as 510: no cause given.
      Size S; checked: as 510; release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.5] (exceptions 524) `material-3:chrome.status_bar.toggle.fill`: material-3 states no look for
      a flat button that is on, so each toolkit draws its own selected fill. Not sure: Material 3's baseline
      text button has none (material.md C5, 51); an icon button's selected look would be the nearest (41).
      Size S; checked: reason; material.md; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (exceptions 537) `material-3:basic.column_1.w` and 5 more: column edges on half pixels,
      rounded apart. Below the widget, by the sorting (class U), until a trial says so. Size -; checked:
      gpui-pre 0.3.16 taffy.rs rounds each edge to device pixels; release in the sorting: 0.8.5.
- [ ] [toolkit] (exceptions 548) `adwaita:basic.column_2.w` and 6 more: as 537: a column's width is the
      difference of two rounded edges. Below the widget, by the sorting (class U), until a trial says so. Size
      -; checked: as 537; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): a column's width is the difference of two
      rounded edges.
- [ ] [error 0.8.4] (exceptions 560) `adwaita:basic.column_2.h` and 3 more: gpui's text area pads its text 10
      and 8 px where Breeze states 5 and Adwaita 0, and the column follows. Upstream, workaround possible:
      `Size::XSmall` pads 4 and 0, the rest from the root (not tried). The reason's part on the switch label
      gap is out of date (711). Size M; checked: gpui-component 0.13.0 sizing.rs `input_px`, `input_py`;
      textarea.rs `Sizable`; release in the sorting: 0.8.3+0.8.4.
      *gpui round 26 (2026-12-24):* kde-breeze's part is built as backlog 789's (`widgets::TextField::area` at
      `Size::XSmall`; test `the_text_areas_text_sits_6_in_across_and_down`, GPUI Fast only, 313d4a9ed). Left:
      adwaita's 0 across, which `XSmall`'s 4 cannot reach (0.8.4's preset), and a `Textarea` without `widgets`.
      *The merge, 2026-12-25:* after the close-out capture: kde-breeze's text area is built (gpui round 26), so its
      keys go or get the capture's reason; adwaita's 0 across is 0.8.4's.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). kde-breeze's part is built
      (`TextField::area`, test `the_text_areas_text_sits_6_in_across_and_down`); adwaita's 0 is left.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [toolkit] (exceptions 577) `adwaita:basic.column_5.h`: no defect of its own: goes when the tabs
      (993) agree; the reason speaks of material-3, the key is adwaita's. Size S; checked: keys read; release
      in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): it follows from the lines' heights of group
      267.
- [ ] [error 0.8.4] (exceptions 583) `adwaita:basic.buttons.heading.w` and 11 more: bold text in Adwaita Sans,
      one variable font file, is drawn at normal weight by gpui on Linux. The cause is gpui's text system,
      which asks for every face at the normal weight. It will also hide gnome.md 3.1 (bold button labels) in
      gpui. Size L; checked: gpui-pre-wgpu 0.3.16 cosmic_text_system.rs:411, :578, `glyph_metrics(&[])` :242,
      :449; the same in gpui-fast-wgpu 0.1.22. Not tried: giving gpui's text system a bold copy of the face
      made from the variable file; if that draws, this is an error of size L. Untried, so an error until a
      trial shows otherwise (rationale C13) (class corrected 2026-12-14); release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* built for the interface's family with official GPUI on Linux and FreeBSD
      (unit P2, test `gpui_draws_the_weight_written_out`). No code is left: the comparison run of the three
      showcases over the merged lanes decides.
- [ ] [toolkit] (exceptions 600) `adwaita:basic.buttons.default.w` and 3 more: as 493. Below the widget,
      by the sorting (class U), until a trial says so. Size -; checked: as 493; release in the sorting:
      0.8.4+0.8.5.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): gpui rounds a text's width up to whole
      pixels.
- [ ] [error 0.8.4] (exceptions 609) `hover@basic.buttons.default.border`: the reason is out of date: all
      seven presets state the hovered button's line, so our own variant always draws the Basic button and the
      limit is not reached; the key hides a difference that should fail the check. Size S; checked: snapshots
      button.body HOVER; mapping/builders.rs `hover_border`; demo.rs `bordered`; no run made; release in the
      sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [toolkit] (exceptions 615) `adwaita:basic.buttons.default.label.y` and 23 more: as 267: labels
      centred on a fractional line. Below the widget, by the sorting (class U), until a trial says so. Size -;
      checked: as 267; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): iced keeps the fraction of a line's height,
      gpui and egui round it.
- [ ] [error 0.8.5] (exceptions 651) `material-3:basic.buttons.tooltip.x` and 5 more: each toolkit's text
      shaper gives a word a slightly different width. Below the widget, by the sorting (class U), until a
      trial says so. Size -; checked: reason read, not looked up upstream; release in the sorting: 0.8.5.
- [ ] [toolkit] (exceptions 662) `kde-breeze:basic.checkboxes.unchecked.w` and 2 more: as 493 and 651.
      Below the widget, by the sorting (class U), until a trial says so. Size -; checked: as 493; release in
      the sorting: 0.8.3+0.8.4.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): gpui rounds a text's width up to whole
      pixels.
- [ ] [error 0.8.4] (exceptions 691) `adwaita/dark:basic.checkboxes.disabled.mark.mark` and 1 more: the reason
      is untrue: it says the widget does not know the page's colour, while our gpui check box fades fill, mark
      and border as one over it; the keys hide a difference that should fail the check. Size S; checked: gpui
      widgets/checkbox.rs `faded_over`, since b37ddfa62 (2026-09-30); no run made; release in the sorting:
      0.8.4.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [toolkit] (exceptions 698) `basic.radios.option_a.indicator.border` and 1 more: antialiasing of a 1
      px ring, each renderer its own. Below the widget, by the sorting (class U), until a trial says so. Size
      -; checked: reason read, not looked up upstream; release in the sorting: 0.8.3.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* each
      renderer smooths a 1 px ring its own way, below the widget; `docs/showcase-exceptions.toml` gives that reason
      for its keys.
      *2027-01-01 (unit P10 of 0.8.4):* the class stands on the reason in `docs/showcase-exceptions.toml`; no trial
      was run.
- [ ] [error 0.8.5] (exceptions 705) `material-3:basic.radios.option_a.indicator.fill`: as 698, on the radio's
      inner edge. Below the widget, by the sorting (class U), until a trial says so. Size -; checked: as 698;
      release in the sorting: 0.8.5.
- [ ] [toolkit] (exceptions 723) `adwaita:basic.switches.off.label.y` and 9 more: as 267: edges rounded
      apart by a pixel. Below the widget, by the sorting (class U), until a trial says so. Size -; checked: as
      267; release in the sorting: 0.8.3+0.8.4.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): iced keeps the fraction of a line's height,
      gpui and egui round it.
- [ ] [error 0.8.4] (exceptions 744) `adwaita:basic.text_inputs.heading.w` and 3 more: as 583 and 651: the
      width of bold headings. Size S; checked: as 583; the half on iced's widths not looked up. Untried, so an
      error until a trial shows otherwise (rationale C13) (class corrected 2026-12-14); release in the
      sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* built as 583. No code is left: the comparison run of the three showcases
      over the merged lanes decides.
- [ ] [toolkit] (exceptions 753) `basic.text_inputs.placeholder.text.present`: the check is blind here:
      gpui draws the placeholder but reports no place for it, so its colour, wrong wherever the platform's
      placeholder is not its secondary text (docs/todo.md, line 3089), is compared with nothing. Size M;
      checked: reason read, not re-read at 0.13.0. Way round: the text field of our own that line 3089 needs,
      or a place read from the painted frame; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): gpui-base 1.2.0 gives the place of the
      value's text and none of the placeholder's.
- [ ] [toolkit] (exceptions 759) `adwaita:basic.text_inputs.placeholder.text.y` and 4 more: as 753; the
      places left over are rounding (267). Size S; checked: as 753; release in the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the reason in
      docs/showcase-exceptions.toml was read again and holds (unit S7): gpui-base 1.2.0 gives the place of the
      value's text and none of the placeholder's.
- [ ] [toolkit] (exceptions 769) `basic.text_inputs.disabled.text.text`: gpui draws a disabled field's
      text at half the stated strength, so paler than the platform's, under every preset. Upstream, workaround
      possible: hand it a colour that gives the stated one once halved over the field (possible wherever that
      colour is in range; not tried). Size M; checked: gpui-base 0.13.0 input/base/element.rs:3930:
      `color.opacity(0.5)`; release in the sorting: 0.8.3.
      *gpui round 26 (2026-12-24):* `widgets::TextField` hands gpui-base the disabled text colour at twice its
      alpha, so the stated one is drawn (test `field_glyphs_take_the_themes_colours`, GPUI Fast only,
      72ec4abd0). Left: gpui-component's own `Input` without `widgets` keeps the halved colour; no limits.md row
      records it apart from this entry.
      *The merge, 2026-12-25:* after the close-out capture: the showcase's `widgets::TextField` draws the stated
      colour (gpui round 26), so the key goes or gets the capture's reason; gpui-component's own `Input` without
      `widgets` still halves it, which no limits.md row records.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). `widgets::TextField` is
      built (test `field_glyphs_take_the_themes_colours`); gpui-component's own `Input` still halves the colour, as at
      v0.8.2.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* the
      connector's field hands the colour at twice its alpha (`widgets::TextField`), and the key is gone from
      `docs/showcase-exceptions.toml`; what is left is the kit's own `Input`, which halves a disabled text's colour
      with no setter.
      *2027-01-01 (unit S5 of 0.8.4):* limits.md records it, "gpui-component's own text field and drop-down
      (2027-01-01)".
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so: gpui-base 1.2.0 halves a disabled field's text in its
      own paint (`src/input/base/element.rs`, `color.opacity(0.5)`). limits.md: "gpui-component's own text field and
      drop-down (2027-01-01)".
- [ ] [toolkit] (exceptions 775) `rest@adwaita:basic.text_inputs.focused.border` and 1 more: gpui draws
      its own border and 3 px ring round a focused field, not the theme's inset ring. Upstream, workaround
      possible: `Input::focus_bordered(false)` and our own ring, as our other widgets draw it (not tried).
      Size M; checked: gpui-component 0.13.0 input/input.rs:458 `pub fn focus_bordered`; release in the
      sorting: 0.8.3.
      *gpui round 26 (2026-12-24):* kde-breeze's focused field is built: `widgets::TextField` draws its line in
      DecorationFocus and no ring (tests `kde_shows_a_focused_field_by_its_line_alone`, 6e2331d3a, and
      `the_field_ring_after_a_click_and_a_key`, 72ec4abd0, `widgets/tests/text_fields.rs`). Left: adwaita's
      inset ring (the exception's key, 0.8.4's preset), and gpui-component's own `Input` without `widgets`,
      which keeps its border and 3 px ring.
      *The merge, 2026-12-25:* moved to 0.8.4: both keys are adwaita's, and adwaita is 0.8.4's preset.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):*
      `widgets::TextField` draws the theme's line and ring, and adwaita's key is gone from
      `docs/showcase-exceptions.toml`; what is left is the kit's own `Input` and its ring. Unit K3 looks at the
      connector's own ring of a focused field under adwaita, which was not looked at for this sorting.
      *2027-01-01 (unit S5 of 0.8.4):* limits.md records it, "gpui-component's own text field and drop-down
      (2027-01-01)".
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so: `Input` and `Select` of gpui-component 1.2.0 draw their
      ring by `focus_ring_style` (`src/input/input.rs`, `src/select.rs`). limits.md: "gpui-component's own text field
      and drop-down (2027-01-01)".
- [ ] [error 0.8.4] (exceptions 782) `adwaita:basic.text_inputs.focused.text.text` and 2 more: the check is
      blind here: since a blinking caret may be caught on or off, the focused field's text colour is compared
      under no preset. A caret held still for a capture would end it. Size S; checked: reason and keys read;
      release in the sorting: 0.8.4.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides. Its one key is adwaita's dark field: a caret held still, as `CursorBlinkRate` 0 gives it under
      KDE, was not tried for a capture.
- [ ] [error 0.8.4] (exceptions 790) `menu@basic.text_inputs.focused.border` and 1 more: two things under one
      reason: in gpui a field looks unfocused while a menu is open (the showcase's own menu bar takes the
      focus; keys could be routed without it, not tried); and the key `rest@material-3` is no menu capture, so
      its reason is wrong. Its cause may be material.md C1, the 2 px line of a focused field. Size M; checked:
      keys read; demo.rs `MenuBar` tracks its own focus; material.md C1; release in the sorting: 0.8.4+0.8.5.
      *2027-01-01 (0.8.4's close-out):* a menu run decides the first key; the second is material-3's, 0.8.5's.
- [ ] [error 0.8.4] (exceptions 797) `adwaita:basic.text_area.field.h` and 1 more: as 560: the text area's
      height. Size S; checked: as 560; release in the sorting: 0.8.3+0.8.4.
      *The merge, 2026-12-25:* after the close-out capture, as 560.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.4] (exceptions 804) `adwaita:basic.text_area.field.text.x` and 3 more: as 560: the text's
      place in it. Size S; checked: as 560; release in the sorting: 0.8.3+0.8.4.
      *The merge, 2026-12-25:* after the close-out capture, as 560.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.5] (exceptions 825) `material-3:basic.drop_down.trigger.arrow.x`: material-3 leaves the
      arrow's column out, so each toolkit places the arrow its own way. Size S; checked: reason; material.md
      87 gives the padding behind it only; release in the sorting: 0.8.5.
- [ ] [toolkit] (exceptions 831) `kde-breeze:basic.drop_down.trigger.arrow.mark`: as 813, the arrow's
      colour, which is the muted one whatever the theme states. Size S; checked: as 813; docs/todo.md, line
      3055; release in the sorting: 0.8.3.
      *gpui round 26 (2026-12-24):* `widgets::DropDown` letters its arrow in `combo_box.chevron(state)` (test
      `the_focused_arrow_turns_with_the_pointer`, `widgets/tests/drop_down.rs`, GPUI Fast only, 52fa28240).
      Left: gpui-component's own `Select` without `widgets` keeps the muted arrow; no limits.md row records it
      apart from this entry and 813's.
      *The merge, 2026-12-25:* after the close-out capture: `widgets::DropDown` letters its arrow in
      `combo_box.chevron(state)` (gpui round 26), so the key goes or gets the capture's reason; gpui-component's own
      `Select` without `widgets` keeps the muted arrow, which no limits.md row records apart from 813's.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). `widgets::DropDown` is
      built (test `the_focused_arrow_turns_with_the_pointer`); gpui-component's own `Select` is left.
      *2027-01-01 (unit S5 of 0.8.4):* limits.md records it, "gpui-component's own text field and drop-down
      (2027-01-01)".
      *Class changed 2027-01-01 ([error 0.8.4] before; unit P10 of 0.8.4):* still so in gpui-component 1.2.0: `Select`
      paints its `Caret`, or an icon of the caller's, and its placeholder in `muted_foreground` (`src/select.rs`).
      `widgets::DropDown` draws the theme's.
- [ ] [error 0.8.5] (exceptions 843) `basic.segmented.control.w` and 13 more, material-3's part: material-3 states no
      padding of a segment above and below, so the control differs per toolkit. KDE's part is built and closed
      (docs/archive/todo_closed.md, *Closed items from Showcase exceptions: the parity groups*). Size M; checked:
      reason; release in the sorting: 0.8.3+0.8.5.
- [ ] [error 0.8.5] (exceptions 862) `kde-breeze:basic.segmented.day.x` and 1 more: gpui insets the segments
      by 4 px in a track where KDE and Material state none: the showcase's constant, or a 0 the presets should
      state. Size S; checked: demo.rs `SEGMENTED_TRACK_PADDING`; snapshots segmented_control.track; release in
      the sorting: 0.8.3+0.8.5.
      *gpui round 26 (2026-12-24):* `SEGMENTED_TRACK_PADDING` is used only in the showcase built without
      `widgets`; `widgets::SegmentedControl` draws no track under kde-breeze (test
      `kde_draws_no_track_and_no_ring`, bf0065da2). Left: the showcase built without `widgets` keeps the 4 px
      inset, and Material's part (0.8.5).
      *The merge, 2026-12-25:* after the close-out capture: `widgets::SegmentedControl` draws no track under
      kde-breeze (gpui round 26), so kde-breeze's key goes or gets the capture's reason; the showcase built without
      `widgets` keeps `SEGMENTED_TRACK_PADDING`, and Material's part is 0.8.5's.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      `widgets::SegmentedControl` is built (test `kde_draws_no_track_and_no_ring`); the showcase built without
      `widgets` is left.
      *Moved on 2027-01-01 to 0.8.5 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):*
      0.8.4's part is done: `widgets::SegmentedControl` draws no track under kde-breeze, whose key is gone, and the
      showcase built without `widgets` keeps the kit's own 4 px, as the README says. Left: Material's part, its keys
      in `docs/showcase-exceptions.toml` with the reason that material-3 states no padding of the track.
- [ ] [error 0.8.5] (exceptions 917) `kde-breeze:basic.list.scrollbar.h` and 1 more: the kde-breeze key is the
      missing place of gpui's bar (896); the material-3 key goes when material.md 14, 17 and C9 are built.
      Size S; checked: as 902 and 896; release in the sorting: 0.8.4+0.8.5.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* gpui's bar is recorded now (unit S7),
      and the keys of kde-breeze and adwaita are gone. Left is material-3's.
- [ ] [error 0.8.5] (exceptions 930) `adwaita:basic.list.scrollbar.thumb.h` and 1 more: as 917. Size S;
      checked: as 917; release in the sorting: 0.8.4+0.8.5.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* gpui's bar is recorded now (unit S7),
      and the keys of kde-breeze and adwaita are gone. Left is material-3's.
- [ ] [error 0.8.5] (exceptions 937) `material-3:basic.expander.details.h` and 8 more: material-3 leaves out
      whether an expander has a frame, its arrow's side, gap and indent: gpui draws a frame, iced and egui
      none. Partly covered (material.md 29, 30, 89, 90, C7); side, gap and indent in no row. Size S; checked:
      snapshots expander; material.md; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (exceptions 951) `material-3:basic.expander.details.arrow.x` and 4 more: as 937. KDE's part is
      `[error 0.8.3] (exceptions 951)`'s. Size S; checked: as 937; release in the sorting: 0.8.5.
- [ ] [error 0.8.4] (exceptions 965) `kde-breeze:basic.expander.details.arrow.mark` and 1 more: iced and egui
      draw the expander's arrow as a filled triangle where Breeze, libadwaita and WinUI draw a chevron
      (macOS's is a triangle by platform-facts §2.27, a chevron by macos.md 98). Size M; checked: egui-widgets
      expander.rs `triangle`; showcase-iced.rs "a filled triangle"; platform-facts.md §2.27; release in the
      sorting: 0.8.3+0.8.4.
      *iced, 2026-12-24 (stale audit; each test named run green):* iced's part is built: iced draws Breeze's
      chevron (2a72d3899; see backlog 821), so "iced and egui fill a triangle" no longer holds for iced. Left:
      egui's triangle; the group stands until a parity run of the three showcases' dumps.
      *egui's part, 2026-12-24 (egui round AF, the stale audit):* egui-widgets' expander draws the theme's
      chevron (c152cdb22, test `the_expander_draws_the_themes_arrow`). Left: iced.
      *The merge, 2026-12-25:* built in both: egui-widgets' expander and iced's `widgets/mark.rs` `expander_arrow`
      draw the theme's chevron; the keys go after the close-out capture.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27). Built in egui (c152cdb22,
      test `the_expander_draws_the_themes_arrow`) and in iced (2a72d3899); the keys go at the close-out capture.
      *2027-01-01 (0.8.4's close-out):* no code is left: the comparison run of the three showcases over the merged
      lanes decides.
- [ ] [error 0.8.5] (exceptions 978) `material-3:basic.table.heading.y`: no defect of its own: goes when the
      expander above it agrees (937). Size S; checked: reason read; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (exceptions 1004) `material-3:chrome.side_panel.inspector_tabs.theme.x` and 3 more:
      material-3 states no space between tabs, and egui then leaves 6 px where the two others leave none; the
      preset should state it. Size S; checked: snapshots tab.item_gap null; material.md has no row; release in
      the sorting: 0.8.5.

### Showcase exceptions: [iced_aw]

- [ ] [toolkit] (exceptions 103) color_picker: kde-breeze's part is built: `styles::aw::color_picker`
      takes `popover.panel` and `input.field(NONE)`'s line, and the iced showcase's Extra page shows a
      `ColorPicker` (7f1437acc, test `color_picker_bars_in_the_field_line`). Under the other presets it takes
      the same parts, and no source of their platform's colour picker was read. Size M; checked: styles/aw.rs,
      `color_picker`; what each platform's control looks like has to be read first; release in the sorting:
      0.8.3+0.8.4+0.8.5.
      *2027-01-01 (0.8.4's close-out):* to decide: what a `ColorPicker` of `iced_aw` takes under a desktop whose own
      colour picker no source describes. Today it takes the popover's panel and the field's line of each.
      *Class changed 2027-01-01 ([error 0.8.4] before), decided:* no desktop has a control of this form, so there is
      nothing to measure. It keeps the theme's popover and field line.
- [ ] [measure 0.8.4] (exceptions 104) date_picker: kde-breeze's part is built: `styles::aw::date_picker`
      takes `menu.panel(NONE)` and the list's labels and highlights, and the iced showcase's Extra page shows
      two `DatePicker`s (7f1437acc, tests `date_picker_days_as_list_rows`,
      `two_date_pickers_keep_their_own_dates`); what iced_aw's calendar takes no style for is in the iced
      README's *Limits*. Under the other presets it takes the same parts, and no source of their platform's
      date picker was read. Size M; checked: styles/aw.rs, `date_picker`; what each platform's control looks
      like has to be read first; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *2027-01-01 (0.8.4's close-out):* as (KDE K241): it waits for AppKit's calendar overlay, a Mac run.
      *Class changed 2027-01-01 ([error 0.8.4] before):* as (KDE K241).
- [ ] [toolkit] (exceptions 108) slide_bar: kde-breeze's part is built: `SlideBar` takes no style, and
      `widgets::slide_bar` gives it the slider's groove (`slider.track`); the iced showcase's Extra page shows
      it (7f1437acc, test `the_slide_bar_is_the_groove`). Under the other presets it takes their slider's
      groove, and no source of their platform's slide bar was read. Size M; checked: widgets/frames.rs,
      `slide_bar`; what each platform's control looks like has to be read first; release in the sorting:
      0.8.3+0.8.4+0.8.5.
      *2027-01-01 (0.8.4's close-out):* to decide, as for the colour picker: today it takes each desktop's own
      slider groove.
      *Class changed 2027-01-01 ([error 0.8.4] before), decided:* no desktop has a control of this form, so there is
      nothing to measure. It keeps the theme's slider groove.
- [ ] [toolkit] (exceptions 109) time_picker: kde-breeze's part is built: `styles::aw::time_picker`
      takes `popover.panel`, `popover.text` and the selection colour, and the iced showcase's Extra page shows
      a `TimePicker` (7f1437acc, test `time_picker_hand_in_selection`); KDE has no clock face, its time
      picker is two number fields (K133). Under the other presets it takes the same parts, and no source of
      their platform's time picker was read. Size M; checked: styles/aw.rs, `time_picker`; what each
      platform's control looks like has to be read first; release in the sorting: 0.8.3+0.8.4+0.8.5.
      *2027-01-01 (0.8.4's close-out):* to decide, as for the colour picker: today it takes each desktop's own
      popover and selection.
      *Class changed 2027-01-01 ([error 0.8.4] before), decided:* no desktop has a control of this form, so there is
      nothing to measure. KDE enters a time in two number fields (K133), of the others no row
      has one. It keeps the theme's popover and selection colour.

### iced: values without a source (sweep, 2026-12-24)

The sweep of native-theme-iced for values with no source (reviews/sweep-unsourced-iced.md, K1 to K11 reach
kde-breeze, O1 to O14 other themes). Built in iced round 47: K1's corners (a bar title rounded by
`menu_bar.item(NONE).corners`), K10 (the time picker's hand and the colour picker's bars `iced_aw`'s own), K11
(the accent and secondary status containers iced's own class's border), O7 (a bar title's looks from `menu_bar`
alone, else iced's flat button's), O9 (the step arrows no longer the combo box's chevron) and O10 (an unfocused
text selection no longer a list's). K6 and O2 were built in round 47 and undone in round 48 (the review of
round 47, M1 and M3): the model states an editable combo box's padding as the text field's, and the 0.8.0
spec's §5 the menu's popover padding; O2 and O5 are closed as wrong findings (docs/archive/todo_closed.md). The
entries below need a datum, a measurement or a ruling.

- [ ] [wish] (sweep O14) An unstated `combo_box.arrow_inset` places a plain combo box's arrow column the
      field's trailing padding from its edge (`mapping.rs` `combo_box_padding_with`, `drop_down.rs` `column_in`),
      where the model's doc says the line's width. It reaches no bundled preset's plain combo box (windows-11's
      trailing padding is 0, so its padding is the line); whether the editable box, back in the text field's
      padding since round 48 (sweep K6), reaches one was not checked again. Not built in round 47: iced's `PickList` lays its label up to the arrow by its one padding, so
      the arrow at the line takes the label's room with it, and the label's end the doc states needs the
      connector's own label room. Crate: iced; size S; checked: reviews/sweep-unsourced-iced.md O14; release in
      the sorting: 0.8.4.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* it
      reaches no bundled preset's plain combo box, as the entry says.

## Post-1.0

### Mobile readers
- [ ] [error 0.8.5] (backlog 5463) iOS: `from_ios()` via `objc2-ui-kit`
- [ ] [error 0.8.5] (backlog 5464) Android: `from_android()` via `jni` + `ndk`, Material You (API 31+)

### Markdown: inline code, list markers and blockquotes in the model
- [ ] [unknown] (backlog 5481, WinUI and AppKit) How WinUI's `RichTextBlock` and AppKit's `NSTextView` draw
      inline code, list markers and block quotes: no row of windows.md or macos.md reads them and no run asked
      for them, so `windows-11`, `macos-monterey` and `macos-tahoe` leave `rich_text` unstated until a reading
      exists. Crate: native-theme; size S; checked: the fact files, 2027-01-01; release in the sorting: -.
- [ ] [error 0.8.5] (backlog 5481) iOS's and Material's rich text, as the 0.8.4 entry above: UIKit's attributed
      text and Compose's text; `ios-13`'s and `material-3`'s `rich_text` follows. Crate: native-theme; size S;
      checked: as the 0.8.4 entry; release in the sorting: 0.8.5.

---

## Deferred (pre-1.0)

### Font DPI
- [ ] [error 0.8.4] (backlog 5500) An X11 client through Xwayland on a GNOME or Budgie Wayland session draws the text-scaling factor twice: it gets the `Xft.dpi` gnome-settings-daemon writes as 96 × `text-scaling-factor` × the window scale (gnome-settings-daemon 51.0 `plugins/xsettings/gsd-xsettings-manager.c:666-668`, `:742`, `:797-798`), winit 0.30.13 and gpui-pre-linux 0.3.9 take their X11 scale factor from it (`src/platform_impl/linux/x11/util/randr.rs:41-53`, `:145-146`; `src/linux/x11/client.rs:2671-2678`), and the GNOME reader, which sees a `wayland` session, reports the factor, which the connectors apply again. Core cannot see a client's backend, and the connectors' entry points take no window (M8 Step 6 ruling, 2026-10-16). The lengths winit and gpui scale by the factor on X11, which GTK does not, are theirs, not ours. The same holds for an X11 session started with `startx` from a text login: it runs in the text login's session, whose `XDG_SESSION_TYPE` is `tty` (one of pam_systemd's session types, `pam_systemd(8)` `type=`, systemd 262), so the reader reports the factor and the X11 toolkit's `Xft.dpi` scale carries it too. The rule stays `x11` exactly (Step 6 ruling); `DISPLAY` or `WAYLAND_DISPLAY` would guess the backend, not know it. Waits on a way for the reader to learn the backend the client actually uses (Xwayland, `startx`), which no toolkit exposes to a theme reader today.
  *GPUI Kit 0.8.1 (2026-10-27, G4):* still so: gpui-pre-linux 0.3.10 takes its X11 scale factor from `Xft.dpi` at `src/linux/x11/client.rs:2674-2681` (0.3.9 `:2671-2678`), and gpui-fast-linux 0.1.12 does the same (`:2711-2718`).
  *GPUI Fast 0.1.16 (2026-11-18):* still so: gpui-fast-linux 0.1.16 takes its X11 scale factor from `Xft.dpi` at `src/linux/x11/client.rs:2713-2720` (0.1.12 `:2711-2718`; the file is unchanged from 0.1.15). gpui-pre-linux was not read again here.
      *2027-01-01 (0.8.4's close-out):* the core asks for the display server (`DisplayBackend`,
      `ThemeContext::with_display_backend`) and gpui tells it. Left: egui's and iced's showcases and READMEs, in the
      round of renamed names now being built.

### docs.rs feature badges
- [ ] [wish] (backlog 5505) docs.rs `doc(cfg)` badges: mark each feature-gated item on docs.rs with the feature it needs. It needs nightly's `doc_cfg` (`#![cfg_attr(docsrs, feature(doc_cfg))]` and `--cfg docsrs` in `[package.metadata.docs.rs]`); until then the item's rustdoc names the feature in prose (the v0.5.9 second pre-merge review's Task 6).

### iced: filing variable-font weights is a workaround for cosmic-text 0.15
- [ ] [wish] (backlog 5511) iced 0.14 draws text with cosmic-text 0.15, which matches a face only at the weight fontdb filed it at (`font/fallback/mod.rs:279-287`, `:299-303`, `:446-456`), and fontdb 0.23 files a variable font at its OS/2 weight alone (`lib.rs:1034-1037`, `:1161`). The iced showcase therefore files an extra face at each weight a variable face's `wght` axis covers (`register_weight` in `connectors/native-theme-iced/examples/showcase-iced.rs`), and the iced connector's README and *Font Configuration* docs teach consumers the same. cosmic-text 0.19 matches a variable face at any weight its axis covers itself (`variable_weight_match`, `font/system.rs:38-44`, used at `font/fallback/mod.rs:285`, `:301`). When iced moves to cosmic-text 0.19 or later, remove `register_weight` and the recipe, and check whether the nearest-face fallback in `drawable_font` is still needed for families with no face at a weight.

### iced showcase: the macOS system menu goes in after the window opens
- [ ] [measure 0.8.4] (backlog 5514) On macOS the iced showcase puts its menus into the system menu bar from `update`, on a message `boot`'s task sends (`system_menu` and `boot` in `connectors/native-theme-iced/examples/showcase-iced.rs`, M9b T17), which an `iced::application` runs once its window is open (`iced_winit-0.14.0/src/lib.rs:108-113`), so possibly after the window's first frame, and winit's default app menu can stand for that frame. Not in `boot`: iced 0.14 builds winit's event loop with winit's default menu on and offers no way to turn it off (`iced_winit-0.14.0/src/lib.rs:79-81`; the egui showcase turns it off through eframe's `event_loop_builder`, `with_default_menu(false)`), and winit installs that menu when the application has finished launching (`winit-0.30.13/src/platform_impl/macos/app_state.rs:139-143`), inside the event loop's run (`iced_winit-0.14.0/src/lib.rs:451`), which `boot` comes before (`:105`), so it would replace a menu `boot` installed. Proposal: run the showcase as an `iced::daemon`. A daemon opens no window of its own (`iced-0.14.0/src/daemon.rs:76-78`), so its boot task runs at once (`iced_winit-0.14.0/src/lib.rs:108-119`); an `update` on its message installs the menus and then opens the window (`window::open` with `main`'s and `capture_window_settings`' settings), `view`, `title` and `theme` take the `window::Id`, and the run exits on the window's close. The menus are then in before any window or frame exists, provided winit's launch handling, which installs its default menu, has run by the time `update` handles the boot task's message: that order is assumed here, not read from the sources, so when the entry is picked up, check that winit's launch handling cannot replace a daemon's menus. Not taken in M9b (controller's ruling, M9b T17 fix round 1): a daemon opens and closes its window itself, which changes the start, the exit and the window settings on every platform, for one frame of winit's menu on macOS that no capture shows.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* built (unit S4): on macOS the showcase
      puts its menus up before its window. No Mac has run it: a Mac run.

### gpui: Settings and dock splitters draw upstream's renderer
- [ ] [toolkit] (backlog 5523) gpui-component 0.7.0's `Settings` divider and the dock's edges install gpui-component's own resize-handle renderer internally (`setting/settings.rs:416`, `dock/dock.rs:143`), so the splitter colours `base_layer::resizable_theme` writes do not reach them. Ask upstream for a handle-appearance setter on `Settings` (and the dock), then route the splitter colours through it.
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* still so. `Settings` builds its divider with
      gpui-component's `h_resizable` (`setting/settings.rs:416`), which installs
      `resize_handle_appearance` (`resizable.rs:30`); the dock's edge handle is
      gpui-component's `resize_handle` (`dock/dock.rs:144`, `resizable.rs:46`)
      and its splits draw `render_resize_handle` (`dock/dock.rs:58`).
      *GPUI Kit 0.8.1 (2026-10-27, G4):* still so; `setting/settings.rs` and
      `resizable.rs` are unchanged, the dock's edge handle is `dock/dock.rs:142`
      (0.8.0 `:144`) and its splits' `render_resize_handle` still `:58`.
      *GPUI Kit 0.9.1 (2026-11-17):* still so; `Settings` builds its divider with
      `h_resizable` (gpui-component 0.9.1 `src/setting/settings.rs:465`), which installs
      `resize_handle_appearance` (`src/resizable.rs:30`, the file unchanged); the dock's
      edge handle is `resize_handle` (`src/dock/dock.rs:142`, `src/resizable.rs:46`) and
      its splits draw `render_resize_handle` (`src/dock/dock.rs:58`), that file
      unchanged.
      *GPUI Kit 0.12.0 (2026-12-01):* still so; `Settings` builds its divider with
      gpui-component's `h_resizable` (gpui-component 0.12.0 `src/setting/settings.rs:667`),
      which installs `resize_handle_appearance` (`src/resizable.rs:30`, `:51-53`); the
      dock's edge handle is `resize_handle` (`src/dock/dock.rs:153`, `src/resizable.rs:46`)
      and its splits draw `render_resize_handle_with` (`src/dock/dock.rs:61-69`). That
      renderer paints the line in `border` and the pill in `muted_foreground`
      (`src/resizable.rs:119`, `:134`), not the `ResizableTheme` colours the connector
      writes, and `Settings` has no setter for its handle (its builder methods
      `src/setting/settings.rs:53-137`).
      *gpui round 26 (2026-12-24):* the dock's splits take the theme's line (`DockSkin`; test
      `the_docks_split_has_the_themes_line`, 8f77c6830). Left: `Settings`' divider and the dock's outer edge
      (README *Limits*).
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer). The dock's splits are built (gpui
      round 26, test `the_docks_split_has_the_themes_line`); `Settings`' divider and the dock's outer edge need a
      setter upstream.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* still so
      in gpui-component 1.2.0. `settings.rs`, `resizable.rs` and `dock.rs` give the divider of `Settings` and the
      dock's outer edge no setter (unchanged in 1.2.0).
      *2027-01-01 (unit P10 of 0.8.4):* read again, still so: `Settings` builds its `h_resizable` itself
      (`src/setting/settings.rs`), and the dock its edge's handle (`src/dock/dock.rs`, `render_resize_handle`). The
      kit's dock can leave out the lines between its splits (`set_split_divider_line_visible`), not its edge's.
      limits.md: "The kit's own widgets (unit P10, 2027-01-01)".

### gpui: a citation gate for the connector's doc comments
- [ ] [wish] (backlog 5555) The showcase's citations are checked by gates (`every_colour_claim_is_read_at_the_line_it_cites`, `every_prose_citation_still_exists`); the connector's own `src/*.rs` doc comments have none, so the 0.7.0 bump re-read about 200 of them by hand. Add a gate that resolves their `file.rs:N` citations against the pinned upstream sources.
      M8 T21 fix round 1 (2026-10-17), the duplicate rule: the lines of the entry "A
      mechanical check of the library's prose `file:line` citations"
      (*native-theme-gpui connector*, *Research*; fb7f7ace):
      A mechanical check of the library's prose `file:line` citations against
      the locked registry sources (the showcase's colour claims have one,
      `every_colour_claim_is_read_at_the_line_it_cites`); the 0.7.1 review
      mapped 1237 of them by script (v0.6.1 spec, Appendix A).
      *GPUI Kit 0.8.0 (2026-10-22, G3 T10):* the 0.8.0 bump renumbered by script 582
      citation chains, 723 digit runs in 33 files of the connector's crate,
      `docs/showcase-exceptions.toml` and `tools/showcase-support/src`
      (Task 2, 901918a1); by hand Task 3b re-pointed 100 of the 188 chains
      the script set aside, 5 more it found outside that list and
      `scripts/connector_parity_exceptions.toml:461` (ea7de303); Task 3
      read 5 of them with the panels whose claims 0.8.0 changed (60ebf586).
      The 0.7.0 bump had re-read about 200 by hand.

### M7 fix phase (2026-10-16)
- [ ] [toolkit] (backlog 5621) epaint 0.36.2 asserts that a glyph fits its font atlas (`TextureAtlas::allocate`, `epaint/src/texture_atlas.rs:226-231`), so a text size whose glyph is wider than `max_texture_side` (at most 16 × 1024, `epaint/src/text/fonts.rs:975`) panics, in release builds too. Ask upstream to skip such a glyph as `allocate_glyph_uncached` already skips one of zero width (`epaint/src/text/font.rs:270`). Until then the egui connector lowers every size it hands egui to `ThemeAtlas::text_size_cap`, derived per pass from `max_texture_side`, `pixels_per_point` and the installed faces' widest `head` box (M7-04, M7 T1); a size the application hands egui itself is its own to clamp.
      Correction (M7 T1 fix round 1): the cap's width is a static face's `head` box and, for a variable or CFF face, the widest of its glyphs' own control boxes at the weight drawn (the `head` box bounds a variable face's default instance only), less the growth TrueType hinting's integer pixels per em allows; the residuals are stated on `ThemeAtlas::text_size_cap`.
      *Retagged 2026-12-27* (upstream candidate, not posted without the maintainer). Still so in epaint 0.38.0
      (Cargo.lock) and 0.38.1: `TextureAtlas::allocate` asserts the glyph's width; `ThemeAtlas::text_size_cap` guards
      it.
      *Class changed 2027-01-01 ([error 0.8.4] before; the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* the
      assertion is in egui's atlas; `ThemeAtlas::text_size_cap` keeps a theme's size below it.

### M7 close (2026-10-16): items carried to M8, M9a and the presets
The egui connector's and egui widgets' fix phase (M7, `c5ff9271..`, ledger "## M7") left these. Each sits here until its milestone takes it.
M8 T21 (2026-10-17): its `[v0.7.0]` entries are under *M7 close (2026-10-16), its
`[v0.7.0]` entries* in *This cycle (v0.7.0)*.
M9c T13 (2026-10-24): that section's last entry closed (efb1d47e) and the section left
this file; its closed entries are in [`archive/todo_closed.md`](archive/todo_closed.md)
under *Closed items from M7 close (2026-10-16): items carried to M8, M9a and the presets*.
- [ ] [toolkit] (backlog 5631) egui text-size cap residuals (M7 T1): the TrueType `ISECT` instruction, the autohinter's CJK and Indic script groups, and hinting settings an application changes itself are unbounded in the hinting source, so they are not covered. Neither is a viewport two immediate levels up during its very first pass, which loses that pass's parts.
      *Retagged 2026-12-27* (older than 0.8.3: present at v0.8.2; scope ruling 2026-12-27).
      `ThemeAtlas::text_size_cap` is M7's code; the residuals are unchanged.
      *2027-01-01 (the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* unit E2, which first tries
      `FontTweak::hinting`; if that changes nothing, this becomes `[toolkit]` with that trial.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* tried: egui's hinting is set per face
      and has no size, so switching it off changes the text at 13 points as well (unit E2).

### egui showcase: the Basic list's contents paint over its frame by fractions of a point
- [ ] [toolkit] (backlog 5640) The egui showcase's Basic list draws its `ScrollArea` straight into `list_frame`'s inside, with no margin (`connectors/native-theme-egui/examples/showcase-egui/pages/basic.rs:1371`, `:1484` at 56e1c9de). egui paints the frame's fill and stroke under the content (`Frame::begin` reserves the background's shape first, egui 0.36.2 `src/containers/frame.rs:379`), and nothing clips the content to the frame's rounded inside, so three things the scroll area paints reach over the frame's line by fractions of a point. M9c T9 rounded the row fills at the frame's corners (M9-110, bbd12680, 56e1c9de); these are what its review found beyond that (the M9c T9 review, its probe rects at 1 pixel per point).
      (1) material-3 (`material-3.toml` `[light.scrollbar] groove_width_px` 12, `[light.scrollbar] thumb_width_px` 4, `[light.scrollbar] overlay_mode` false): the solid rail is the view's height, inset `(groove − thumb) / 2` = 4 from the frame's inside on each side (`connectors/native-theme-egui/src/style/derived.rs:83-110`; egui `src/containers/scroll_area.rs:1297-1301`, `:1356-1363`), and rounded by its widget visuals' radius (egui `:1505-1511`), more than half its 4 pt width, so the tessellator clamps it to 2 (epaint 0.36.2 `src/tessellator.rs:637-642`). Its top cap reaches 12.30 pt from the frame's top-right arc centre, past the inner arc (11) and 0.3 pt past the frame's outer edge (12), and the same at the bottom. It is painted in `scrollbar.track_color`, which the review read as `list.background_color` on material-3, so it can wipe a sliver of the border's arc at both right-hand corners.
      (2) macos-tahoe (`macos-tahoe.toml` `[light.scrollbar] overlay_mode` true, `[light.scrollbar] thumb_width_px` 7, `[light.defaults.border] corner_radius_px` 6, `[light.defaults.border] line_width_px` 0.5): the floating thumb lies flush with the inside's right edge, and its 3.5 pt cap reaches about 6.33 pt from the top-right arc centre, past the inner (5.5) and the outer (6) radius, while the thumb is shown; hovered, it is drawn wider. This is computed from the probe's rects, not seen on screen.
      (3) macos-tahoe and macos-monterey (`macos-tahoe.toml` and `macos-monterey.toml` `[light.defaults.border] line_width_px` 0.5): the scroll area lays its rows on whole pixels (egui `src/containers/scroll_area.rs:797-803`), half a point right of the frame's inside, so a filled row covers the frame's 0.5 pt right line along its height; at rest the selected Item 2 does.
      The controller's ruling of 2026-10-23 (M9c T9 fix round 1): no code now. A fix lays the list's content inside the frame's line so that nothing it paints crosses the line, for example a frame-flush `ScrollArea` clipped to the inside, its rows on the inside's own edges. Settle before 1.0 with a kittest over the three presets that reads the rail's, the thumb's and the rows' painted rects against the frame's inside and its arcs.
      (4) gpui on gpui-pre (from code and arithmetic, M9c T9b round 1; the iced showcase's bar keeps inside its frame since then, ledger M9-158): the Basic list is a `geometry::list` box, rounded and `overflow_hidden` (`connectors/native-theme-gpui/src/geometry.rs:699-706`), whose `List` fills it (`size_full`, gpui-component 0.8.0 `src/list/list.rs:544-549`) and lays gpui-base's `Scrollbar` over itself (`:612-614`; absolute and full size, gpui-base 0.8.0 `src/scrollbar.rs:1281-1285`). gpui-base paints the track as a square quad `scrollbar.groove_width` wide at the right edge, the full height (`:1422-1446`, painted at `:1625`). gpui-pre's content mask is the box's inside as a rectangle (gpui-pre 0.3.9 `src/style.rs:638-678`), so the track's square corners lie in the inside's corners, `ri·√2` from the inner arc's centre (`ri` = `list.border.corner_radius` − `line_width`). gpui-pre paints a box's border after its children (`src/style.rs:742-755`), so the line stays whole; what shows is a nub past the frame's outer edge `r`. Shown at rest (`ScrollbarMode::Always`, `connectors/native-theme-gpui/src/lib.rs:337-341`): material-3 15.56 against 12 (+3.56), the ten r 8 / w 1 presets 9.90 against 8 (+1.90), kde-breeze 5.66 against 5 (+0.66), windows-11 4.24 against 4 (+0.24, a transparent track). While scrolling only (`Scrolling`): adwaita 11.31 against 9 (+2.31), ios-13 13.44 against 10 (+3.44), macos-tahoe 7.78 against 6 and macos-monterey 6.36 against 5 (transparent tracks). The thumb, inset `(groove − thumb) / 2` from the right and the top and rounded by `defaults.border.corner_radius` clamped to half its width (`connectors/native-theme-gpui/src/base_layer.rs`, `scrollbar_geometry`; gpui-base `:1209-1240`, `:1603-1607`), crosses only on ios-13, while shown: 10.69 against 10. GPUI Fast clips the box's children to its curved padding edge, so none of this shows there. It is the List case of the [upstream] entry "File the gpui-kit issue: gpui-pre clips a rounded box's children to a rectangle"; no gpui code changes for it.
      *Issue #4 (0.7.1):* kde-breeze's track is transparent now, as windows-11's is: its
      +0.66 nub no longer shows.
      *Fixed (0.8.2, 2026-12-03):* items (1) and (2): the list's scroll bar ends where its
      outer side meets the frame's arcs (`ScrollArea::scroll_bar_rect`, `pages/basic.rs`,
      `fn list`, `arc_inset`), held under material-3 and kde-breeze by
      `the_basic_lists_scroll_bar_keeps_inside_the_frames_corners`. Items (3) and (4) stay.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* the egui list is the widgets crate's own
      now, which draws the frame's corners over its rows (unit S3, test
      `a_lists_fills_and_bar_keep_inside_the_frames_arcs`). (4) is gpui's rectangular clip, backlog 2816.

### Documentation audit of 0.7.1: what needs more than a text edit
- [ ] [measure 0.8.4] (backlog 5704) The gpui README's *Backends* and `CONTRIBUTING.md` leave the
      doctests out of the GPUI Fast test run because each names gpui-pre as
      `gpui`; no doctest names `gpui::` any more (all name `gpui_kit`). A run of
      `cargo test --doc -p native-theme-gpui --features gpui-fast,native,watch`
      settles whether the exclusion, its reason and the `gpui` dev-dependency
      kept for the doctests can go.
      *2027-01-01 (0.8.4's close-out):* the run is a step of the CI and of scripts/check_release.sh now. Left: that
      it is green once; then this entry closes.
- [ ] [wish] (backlog 5710) The gpui README's *Compatibility* table cannot carry the
      `gpui-fast` bound as a row: `compat.rs`'s
      `the_readme_states_the_manifest_floors` accepts only its fixed list of four
      crates and `rust-version`; the bound is a sentence under the table.

### 0.8.0's platform units: what has no source yet (2026-11-23)

- [ ] [measure 0.8.4] (backlog 5784) **adwaita**'s focus rings the model cannot place (M2.FS4, 2026-11-24): libadwaita 1.10.0 rings a check
      box and a radio button on `checkbutton`, the box of the indicator and its label (`border-radius: $check_radius +
      3px`, 9 px; `padding: 3px`, 4 px with `.text-button`; `_checks.scss:3-12`),
      not on the indicator, and `CheckboxParts` has no part for that box, so the check box and the radio keep the
      global ring (2 at -2), drawn round the indicator; a colour swatch's ring (`colorswatch`, 4 at -2,
      `_color-chooser.scss`) has no widget in the model; a checked toggle in a toggle group is ringed 1 px outside in
      white at 75 % mixed 50 % with transparent (`_toggle-group.scss:118`), which the preset does not state (a segment
      states the normal toggle's ring at 0, `:63`, checked or not); OSD and opaque buttons, card buttons and boxed
      rows have no part of their own (`_buttons.scss:116`, `:158`, `:334`, `_lists.scss:344`).
      The same gap on **windows-11** (2026-11-24): WinUI's CheckBox and RadioButton set `FocusVisualMargin`
      -7,-3,-7,-3, the focus visual round the whole control, its indicator and its label (`docs/platform-facts.md`
      §2.1.5, `focus_ring_offset`; `CheckBox_themeresources.xaml:275` at microsoft-ui-xaml 8463f45), not round the
      indicator; with no part for that box the check box and the radio keep the Button's global ring (offset 1),
      drawn round the indicator.
      *2027-01-01 (0.8.4's close-out):* built: `checkbox.container` and `radio.container` carry the ring on GNOME
      and on Windows. Left: the ring of a checked toggle in a group, 1 px outside, which adwaita does not state; the
      other parts named here are no widgets of the model.
      *Class changed 2027-01-01 ([error 0.8.4] before):* the model can say it, `segmented_control.segment` takes a
      `focus` while it is selected; open is the value alone: the chosen toggle focused by Tab, for the GNOME run.
- [ ] [error 0.8.5] (backlog 5827) **material-3**'s list frame: `docs/platform-facts.md` §2.15 gives Material's list no outline
      (`border.color` none, `border.line_width` 0) and no rounded corners (`border.corner_radius` 0), while the
      preset's `fn list` (`native-theme/src/presets/material.rs`) gives the list's container the default border, a
      1 px line (`BORDER_WIDTH`) and a radius of 12 (`CORNER_RADIUS`), from 0.7.2's `resolve_border_inheritance`. To
      settle: which is right.
- [ ] [error 0.8.5] (backlog 5832) **material-3**: about 110 0.7.2 keys are carried `(uncited)` in `material.rs`; five state colours (expander
      hover; link hover, pressed and disabled; scroll bar pressed handle) have no source for what they become under a
      seed; whether `surface_bg` reaches the menu panel (the popover's token in Material) is not settled; many fields are
      unstated (default button, combo box arrow area and open states, list row height and header states, menu active
      and bar states, tab gaps and borders, toolbar padding and button states, card border and padding, expander arrow
      and indent, `font_whole_pixels`).
- [ ] [error 0.8.5] (backlog 5838) **ios-13**: every widget padding, the button's checked pair and default colours, the check mark's stroke,
      the radio dot's size, list and menu row heights, the tab indicator, toolbar height, dialog entrance, tooltip delay,
      card outline and corners are unstated; whether UIKit's link, focus ring and caret follow the tint is unverified.
      **ios-26** is not bundled: rc1's facts leave at least 30 of the 38 fields without an iOS 26 source (no dialog,
      spinner, expander, splitter, scroll bar, segmented control, tab, tooltip, progress bar, slider thumb, switch,
      icon sizes, check box and menu gaps).
- [ ] [error 0.8.5] (backlog 5848) **State values 0.7.2 states without a source** (M2.FS, 2026-11-23): model parity now requires a value
      the unresolved 0.7.2 theme states under a state to be a rule for that state (`from_state` set), so the builders
      state these as 0.7.2 does, each equal to the rest value and cited `0.7.2 <preset>.toml (uncited)`: **adwaita**
      `button.hover_text_color`, `button.active_text_color`, `link.hover_text_color`, `link.active_text_color`,
      `list.hover_text_color`, `menu.hover_text_color`, `tab.hover_text_color`, `tab.active_text_color`;
      **material-3** `button.hover_text_color`, `button.active_text_color`, `link.hover_text_color`,
      `slider.thumb_hover_color`; **ios-13** `link.hover_text_color`, `list.hover_text_color`, `tab.hover_text_color`.
      The switch's on-thumb diameter is stated for `CHECKED` from constants already carried `(uncited)` on adwaita
      and windows-11 (`switch.thumb_diameter`). Find each one's source; where `docs/platform-facts.md` has a row for
      it, check that the row gives this value (not checked in M2.FS).
      *2027-01-01 (the 0.8.4 sorting, docs/todo_v0.8.4_open-entries.md):* units G1 (GNOME 1.1, 1.4) and W1 (Windows
      U37) for 0.8.4; Material's and iOS's part then moves on to 0.8.5.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* GNOME's values have their rows (unit
      G1), Windows' theirs (unit W1). Left: material-3's and ios-13's.
- [ ] [error 0.8.5] (backlog 5858) material-3's and ios-13's motion tokens: both state none, as `[error 0.8.4]
      (backlog 5858)` says for the desktops; Material 3's duration and easing tokens and UIKit's are to be
      researched first.

### material-3: values Compose Material 3 1.5.0 refutes (2026-12-26)

Read from Compose Material 3 1.5.0's own files (androidx 919e948e, Apache-2.0), the model 0.8.5 follows (decision C2 of
docs/todo_v0.8.5_phones-spec.md), each value read twice, and where named on the Android host's runs 51607729928 and
51652468417 (Android 17, SwiftShader, 320 dpi); the draft rows MAT-1 to MAT-49 are in the work folder's
`platform-measure/material/rows.md` (the advance report of 2026-12-26). The preset cites Google's web components
(`v0_192`, material-web) for each value below, which is why material.md's rows did not refute them.

- [ ] [error 0.8.5] (Material 34) presets/material.rs, `radio.dot`: 10 (`RADIO_DOT_SIZE`), where Compose draws the
      dot 12 (`RadioButtonDotSize = 12.dp`, `tokens/RadioButtonTokens.kt`; draft row MAT-24). material.md's row 34
      calls the 10 `FIXED ALREADY` against material-web, not against Compose. Crate: native-theme; size not
      estimated; checked: `RADIO_DOT_SIZE` in material.rs, the work folder's `platform-measure/material/rows.md`
      MAT-24. Run: none, the token states it; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (Material, menu) presets/material.rs, the menu's row: `menu.icon_text_gap` 16
      (`MENU_ICON_TEXT_GAP`), `menu.item` padding left and right 16 (`MENU_ITEM_PADDING_HORIZONTAL`) and 48 as the
      row's most height (`MENU_ROW_HEIGHT` in `max_size`), where Compose's `DropdownMenuItem` pads its content 12
      on each side and 12 between a leading icon and the text (`DropdownMenuItemHorizontalPadding = 12.dp`, default
      content padding 12 across, 0 down) and makes 48 the row's least height (`sizeIn(minHeight =
      MenuListItemContainerHeight)`, `MenuListItemContainerHeight = 48.dp`; `Menu.kt`, `MenuDefaults.kt`; draft row
      MAT-29). Not settled there: which items an application's context menu on a phone uses (the expressive
      selectable items pad otherwise). Crate: native-theme; size not estimated; checked: the three constants in
      material.rs, MAT-29. Run: none for the plain item; release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (Material 1) presets/material.rs, `list.item_label`: 14 (`typography.body`), where Compose's list
      row sets its label in body-large, 16 (`ItemLabelTextFont = BodyLarge`, `tokens/ListTokens.kt`; draft row
      MAT-31), as material.md's *Body size* says ("If the body stays 14, `list.item_label` still needs its own
      16"). Not settled: the row's padding, where `ListItem.kt` (8 above and below, 16 at the sides, 16 after the
      leading content) and `ListTokens.kt` (10 above and below, 12 between) disagree; which one a `ListItem` lays
      out was not traced (the Android probe pass P-4 measures it). Crate: native-theme; size not estimated; checked:
      the material-3 snapshot's `list.item_label` (14 px), MAT-31. Run: P-4 for the padding; release in the
      sorting: 0.8.5.
- [ ] [error 0.8.5] (Material, state layer) presets/material.rs, the pressed state layer 0.12
      (`PRESSED_STATE_LAYER_OPACITY`, material-web's), which the snapshot's pressed fills of check box, tab, list and
      side bar carry, where Compose's is 0.1 (`PressedStateLayerOpacity = 0.1f`, `tokens/StateTokens.kt`, beside
      hover 0.08, focus 0.1 and dragged 0.16; draft row MAT-8), and the Android host drew 0.082 to 0.088 on a
      filled button held 1500 ms (run 51607729928, both runs). Not settled: the other parts' layers on a device
      (check box, list and tab were not drawn there). Crate: native-theme; size not estimated; checked:
      `PRESSED_STATE_LAYER_OPACITY` in material.rs, MAT-8. Run: the Android probe passes for the other parts;
      release in the sorting: 0.8.5.
- [ ] [error 0.8.5] (Material, focus) presets/material.rs, `focus_ring`: a ring 3 wide, offset 2, keyboard only
      (`FOCUS_RING_WIDTH`, `FOCUS_RING_OFFSET`, `FOCUS_RING_KEYBOARD_ONLY`, material-web's), where Compose draws no
      ring by default: its `RippleDefaults.ThemeConfiguration` is `Focus.Opacity`, a focus state layer at 0.1
      (`Ripple.kt`, `tokens/StateTokens.kt`), the inset ring (outer 2, inner 3) being an option (draft row MAT-5);
      on the Android host a Tab focus changed no pixel outside the button's bounds (run 51607729928, both runs).
      Keyboard only agrees. Not settled: which focus configuration Android's own applications set. Crate:
      native-theme and the connectors' focus drawing; size not estimated; checked: the three constants in
      material.rs, MAT-5. Run: none for Compose's default; release in the sorting: 0.8.5.

### 0.8.0's checked buttons: what the parked facts leave pending (2026-11-23)

- [ ] [measure 0.8.5] (backlog 5866) The checked toolbar button (`toolbar.button(CHECKED)`) on **ios-13** is unstated: the parked facts
      leave its fill pending (U114, U116, U118, U123; `docs/facts/ios/button.toml` on `v0.8.0-rc1` at `78ee0efd`),
      and the iOS tool bar's selected item is not measured. Since M2.FS3 the ios-13 push button states its checked
      fill, its checked and pressed fill and its checked label, which the **ios-13** item above still names among
      the unstated values. **macos-monterey** and **macos-tahoe** state the checked toolbar button since 18476013b
      (M2.FS4c13: the toolbar-bezel button as an on toggle, os-probe run 45634379188).

### 0.8.0's context: flags and axes without data (2026-11-24)

- [ ] [error 0.8.5] (backlog 5923) `ThemeContext::bold_text` changes nothing in any preset: the weight step is
      pending on iOS and Android and has no source elsewhere (`docs/archive/v0.8.0-spec.md` §6,
      resolution step 2). A builder applies an accessibility flag only through a rule a cited
      source states for its platform; `kde-breeze`'s module documentation says that none of
      them changes anything on KDE. Find each platform's rule for `bold_text`,
      `button_shapes` and `differentiate_without_color` and state it.
      *Class changed 2027-01-01 ([error 0.8.4] before; 0.8.4's close-out):* macOS has no setting for bold text, and
      its presets follow the other two flags (unit M3); no source names such a setting on another desktop. Left: iOS
      and Android.
- [ ] [wish] (backlog 5929) The model has no flavor and no density axis (KDE Kirigami, Material 3
      Expressive, compact or touch density): no verified values for them were in scope
      (`docs/archive/v0.8.0-spec.md` §3, `ThemeContext`). `ThemeContext` is
      `#[non_exhaustive]`; an axis comes with its data.

### 0.8.0's presets: the macOS generation without the `macos` feature (2026-11-24)

- [ ] [error 0.8.4] (backlog 5947) `Preset::detect()` on macOS without the `macos` feature returns
      `MacosMonterey`, as 0.7.2 does (`native-theme/src/preset.rs`): the `SystemVersion.plist`
      read that would tell `MacosTahoe` without AppKit waits for a proof on a macOS 26 runner
      (`docs/archive/v0.8.0-plan.md`, `M3` item 2, which allows leaving it so).
      *2027-01-01 (0.8.4's close-out):* still so. A Mac run on macOS 26 reads `SystemVersion.plist` without AppKit;
      the source allows leaving it.

### 0.8.0's presets: no public builder (2026-11-24)

- [ ] [wish] (backlog 5954) 0.8.0 has no public trait for an application's own preset: an implementor would
      need a public way to construct every part of a `ResolvedTheme`, so an application's own
      look is a palette, a patch or a transform over a bundled preset
      (`docs/archive/v0.8.0-spec.md` §6). Decide before 1.0 whether a public builder is offered.

### 0.8.0's presets: values and their sources (2026-11-24)

- [ ] [measure 0.8.4] (backlog 5961) `scripts/check_preset_citations.py` on 2026-11-29, after the look-ups of plan rule 4 (M5.R4), counts
      per builder in `native-theme/src/presets/` (citations; of them `platform-facts.md`, `0.7.2 <file> (uncited)`,
      another source): `adwaita.rs` 271 (100, 120, 51), `ios.rs` 223 (1, 116, 106), `kde.rs` 438 (300, 100, 38),
      `macos.rs` 499 (222, 93, 184), `material.rs` 352 (169, 129, 54), `windows.rs` 398 (174, 103, 121);
      `helpers.rs` none (2026-11-28: 146, 125, 122, 144, 143, 130 uncited). A value still cited `(uncited)` is 0.7.2's,
      carried for parity and not verified (`docs/archive/v0.8.0-plan.md` §1, rules 3 and 4): rc1's facts
      (`docs/facts/` at `v0.8.0-rc1`) do not cover its kind (a widget other than the button; KDE's, GNOME's and
      Material's layout and corner radii), state it as pending, or name another upstream source. The values below
      differ from rc1's facts and are not applied; each names the builder's key and value (0.7.2's TOML, uncited),
      rc1's fact, its value and source. Settle each by the upstream source at the release's pin, then cite or change it.
  - kde-breeze: `defaults.border.color` #bcc0bf / #4d545b, `role.window.border` = KColorUtils::mix(Window, WindowText,
    frame contrast 0.2) = #c6c8c9 / #4c4e51 (breeze 6.8.2 `kstyle/breezehelper.cpp:142-144`, kguiaddons 6.31.0 by
    `tests/vectors/kcu_mix.tsv`); `dark.defaults.icon_theme` "breeze-dark", `token.icons.theme` "breeze" for both
    schemes ([Icons] Theme's default, plasma-integration 6.8.2 `khintssettings.cpp:92`); `button.border.padding.top`
    6, Button_MarginWidth 6 + Frame_FrameWidth 2 − the shadow margin 1.001 − the stroke 1.001 = 5.998 from the
    stroke's inner edge (breeze 6.8.2 `breezestyle.cpp:3555-3564`, `breezemetrics.h`; the cited horizontal 6 has the
    same gap).
  - adwaita (libadwaita 1.10.0, GTK 4.24.1): light `button.{font,hover_text,active_text,checked_text}_color`,
    `popover.font.color`, `sidebar.font.color`, `window.title_bar_font.color` #2e3436, the inherited window or
    surface foreground #000006cc (`_colors.scss:33`, `:71`, `:49`, `:41`); dark `defaults.muted_color` #929292,
    `role.window.foreground_inactive` #ffffff8c (`_labels.scss:13-15`); dark `defaults.selection_background` #3584e4,
    `role.selection.background` #3584e440 (`_views.scss:11-13`); dark `defaults.info_color` #3584e4 and
    `info_text_color` #ffffff, no info colour in libadwaita; dark `defaults.link_color` #5b9bf8, the dark standalone
    accent #81d0ff (`_colors.scss:265`, as `doc/css-variables.md:137-140` gives it); dark `defaults.shadow_color`
    #00000040, `shade_color` #00000640 (`_colors.scss:141`); `defaults.line_height` 1.21, `.body` 1.4
    (`_labels.scss:59-62`); `text_scale.caption.size` 9, 0.82 × 11 = 9.02 pt (`:69-73`); `dialog_title.size` 15,
    `.title-2` 14.96 pt (`:40-43`); `display.size` 20, `.title-1` 19.91 pt (`:35-38`); `icon_sizes.dialog` 22 and
    `.panel` 20, none in GTK (`gtkenums.h:216-238`); `button.min_width` 64, 16 + 17 + 17 = 50 px
    (`_buttons.scss:21`, `:72-74`); `button.icon_text_gap` 8, 6 px with an icon (`_buttons.scss:626-628`).
  - macos-monterey / macos-tahoe: `icon_theme` "sf-symbols", `token.icons.theme` absent (AppKit has none; Xcode 16.4,
    26.6); monterey `button.min_width` 64, measured 16 px regular and large (os-probe run 41006842699, macOS 15.7.9,
    `geometry.toml`); monterey `button.icon_text_gap` 4, measured 2 px (same run).
  - windows-11 (microsoft-ui-xaml 2.5.1): `defaults.font.family` "Segoe UI", Body's "Segoe UI Variable"
    (`TextBlock_themeresources.xaml:11`); `defaults.line_height` 1.43, Body's from the font
    (`TextBlock_themeresources.xaml:16`); `button.min_width` 64 and `min_height` 32, WinUI states none (0, the
    FrameworkElement defaults).
  - material-3 (material-web 2.5.0, Compose Material 3 1.5.0-beta02 at androidx e4d933c9; 0.7.2's tokens were
    material-web cbd34a89): `defaults.font.size` 14 and `mono_font.size` 14, body-large 16 (`MaterialTheme.kt:113`,
    `TypeScaleTokens.kt:30-31`); `mono_font.family` "Roboto Mono", Android's "monospace" (android-17.0.0_r1
    `data/fonts/fonts.xml:253-255`); `button.min_width` 64, 58 dp (`Button.kt:1053`); `button.border.padding` top and
    bottom 10, 8 dp (`Button.kt:915`); `defaults.{info,warning,success}_color` and their text colours, which Material
    has no role for (`_md-sys-color.scss`); `defaults.border.color` outline #79747e / #938f99, where rc1's window
    border is outline-variant (`_md-comp-divider.scss:23`).
  - ios-13 (iOS 18.6 simulator, ios-host runs at `v0.8.0-rc1`): dark `defaults.link_color` #0a84ff,
    `UIColor.linkColor` #0984ff; `defaults.selection_background` #007aff / #0a84ff, a selected cell's #d1d1d6 /
    #3a3a3c (the text selection #0055a533 / #0053a659); light `defaults.selection_text_color` #ffffff, #000000;
    `defaults.border.color` the opaque separator (cited), where rc1's window border is `separatorColor` #3c3c434a /
    #54545899; `text_scale.section_heading.weight` 600, Headline's 590 (UIFont weight 0.3); `focus_ring_width` 2,
    measured 3; `focus_ring_offset` 1, measured −1.5; `icon_sizes.toolbar` 24, a toolbar symbol's 17.
  - Pending in rc1, so still uncited: KDE none; adwaita none; ios `accent_text_color`, `warning_text_color`,
    `shadow_color`, `disabled_opacity`, the mono font, `icon_theme` and four icon sizes; macos the icon sizes, the
    default and mono fonts, monterey `combo_box.min_width`; windows the mono font, `icon_theme`, four icon sizes,
    `button.icon_text_gap`, `shadow_enabled`; material the section heading's style, `icon_theme`, two icon sizes and
    every colour (the seed `input.accent` is pending). The look-ups' records: `.superpowers/sdd/v0.8.0-plan/M5/R4/`.
      *2027-01-01 (0.8.4's close-out):* counted again today: adwaita 21 literals without a source, kde-breeze 24,
      windows-11 17, the three macOS presets 86; ios-13 116 citations and material-3 129 are 0.8.5's. Left: each
      literal's row, or its reason.

### gpui Widget Info: swatches for a part's own focus ring (2026-11-24)

- [ ] [wish] (backlog 6039) adwaita states the switch track's and the slider thumb's own focus ring
      (8e78e9d0c), which gpui draws (`widgets::part_focus`); the gpui showcase's Widget Info
      writes it as a text line with no swatch (also the tab bar's, `tab_bar_ring` in
      `connectors/native-theme-gpui/examples/showcase-gpui/info/layout.rs`): the claim gate's
      `HOME_PROPERTIES` in `connectors/native-theme-gpui/src/showcase.rs` cannot read a
      `….focus.stroke.color` home, and a checked switch is read at FOCUSED|CHECKED where the
      homes name FOCUSED. A change of the claim rules, so a design item.

### egui: `Layer`, an enum of one variant (2026-11-28)

- [ ] [wish] (backlog 6096) `connectors/native-theme-egui/src/style/states.rs`'s `Layer` kept only `AsGiven` when
      the cut removed `Layer::Composite` (the 0.7.2 model's state layer composited over the idle
      fill): every `FillSource::layer`, `Cx::layer` and `Layer::paint` call now writes a stated
      colour as given. Fold the enum into its payload (drop the `layer` fields and call
      `to_color32` where `paint` is called), a refactor that changes no drawn value. The same
      holds for `style::states::Unstated`, which kept only `Egui` when `Unstated::Copy` went.
