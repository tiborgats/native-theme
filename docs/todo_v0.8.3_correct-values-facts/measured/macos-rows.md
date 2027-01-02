# macOS: the rows measured in advance for 0.8.4, December 2026

The measurement files as they were written, one after the other. Their captures, dumps and scripts stay in the
maintainer's work folder; the probes are on the branches `v0.8.4-probes`, `v0.8.4-probes-gnome` and
`v0.8.4-probes-winui`. What they change in the preset stands in [macos.md](../macos.md), section *Measured in December
2026*. A later row beats an earlier one where it says so.

## macOS: what earlier probe runs and Apple's documents settle now (step 2)

2026-12-24. Draft rows MAC-1 to MAC-15 for the goal list `goal.md` (its last column names them). No new probe code and
no new run: every value comes from os-probe runs already made, read again here, from Apple's public documents, or
from GitHub's runner list. Each reading was made twice by a script and the two outputs compared (`cmp`, identical
every time): `tools/evidence.py` (the TOML values) to `out/evidence-run1.txt` and `-run2.txt`, `tools/focus_ring.py`
to `out/focus_ring-run{1,2}.txt`, `tools/ring_colour.py` to `out/ring_colour-run{1,2}.txt`, `tools/mixed_mark.py` to `out/mixed_mark-run{1,2}.txt`.

**Runs read.**
- 42272240639 (2026-11-06): passes symbols, reads, reads-rtl on macOS 15.8.2 (24H232) and 26.7.2 (25G332), backing
  scale 1. On branch `origin/v0.8.0-tools-probe-m2`, folder `docs/evidence/os-probe/2026-11-06-run-42272240639/`
  (`os-probe-macos-<v>/<pass>/probe.toml`, the PNGs beside them).
- 42328425189 (2026-11-07): events pass, macOS 15.8.2 and 26.6.2; same branch, folder
  `docs/evidence/os-probe/2026-11-07-run-42328425189/`.
- 45489450935 (2026-11-24): events pass, macOS 15.8.2 and 26.7.2; in this tree,
  `docs/evidence/os-probe/2026-11-24-run-45489450935/`.

**The runners' settings.** The reads pass records `accessibilityDisplayShouldReduceMotion = true` and
`accessibilityDisplayShouldReduceTransparency = true` on both images (Increase Contrast and Differentiate Without
Colour false), light appearance (`NSAppearanceNameAqua`), screen 1024 × 768 at scale 1. Every row below holds under
those settings; none was read with Reduce Motion or Reduce Transparency off.

**Licences.** Apple's documentation pages were read through their JSON form
(`developer.apple.com/tutorials/data/...`), quoted, not copied. The probe and its outputs are the project's own.

### Summary

| row | goal rows | what | answer | settled? |
|---|---|---|---|---|
| MAC-1 | G33.6, G33.14 | an alert's icon | a 64 × 64 pt image view on 15 and 26; the image 128 × 128 (warning, informational), 32 × 32 (critical) | yes: FM r28 and r91 "NO SOURCE" now have one; the presets' 64 confirmed |
| MAC-2 | G33.3, G33.4, G33.9 | an alert's layout | window 260 × 180 (15), 260 × 176 (26) for "Message" and one button; the icon centred across, its top 20 pt below the window's top on both | partly: the top padding 20 (FM r89's CHOICE) measured; the presets' `dialog.panel.min_size` width 320 refuted (an alert is 260 wide) |
| MAC-3 | G01.9, G07.1 to G07.6, G12.19, G13.7 | AppKit's focus ring round a focusable view | a 4 px band at scale 1: 3 px outside the view, 1 px inside, square corners; colours that F080's #0066f57f (L) and #1aabff7f (D) predict within one level | yes for width, offset, colour, kind, corners; **refutes the presets' focus ring width 3** (PF §2.1.5's 3); offset -1 confirmed and now measured on 26 |
| MAC-4 | G06.1, G06.4 | AppKit's animation defaults | `NSAnimationContext` duration 0.25 s, timing function nil, outside and inside a grouping; the five named CAMediaTimingFunctions' control points | the defaults yes; the tokens fast / standard / emphasized have no AppKit source (stays OPEN-ENTRY) |
| MAC-5 | G05.1, G05.3, G05.4, G34.7 | the tool tip's timings | first show 1506 to 1591 ms (four runs × two images); after about 2 s away the next tip takes the full delay again; 300 ms after leaving, the first tip is still on screen | show delay confirmed (twice); reshow and linger give bounds only, not values |
| MAC-6 | G03.3, G03.6, G26.2, G26.7 | a symbol in a toolbar item | drawn as the "star" symbol's 20 pt, regular, medium configuration on 15 and 26; toolbar plus title bar 52 pt high (icon only, both; with labels 52 on 15, 66 on 26) | partly: the symbol size; the "small" size mode was not applied by the probe (sizeMode stayed 1), so no small value |
| MAC-7 | G02.10 | text rendering | greyscale antialiasing at 1 and 2 px a point (no coloured pixel), `AppleFontSmoothing` absent, `AppleAntiAliasingThreshold` 4, on 15 and 26 | yes for the runners' defaults |
| MAC-8 | G02.8, G02.9 | font fallbacks | ten scripts' substitutes for the system font, both versions; emoji `.Apple Color Emoji UI` on both | yes (en-US) |
| MAC-9 | G03.8, G46.9 | right-to-left mirroring | the old reads-rtl run passed only `-AppleLanguages (he)`: the layout direction stayed left to right (raw 0) | **no**: the run did not reach right to left; the pass as the workflow has it now must be run (probe-passes.md) |
| MAC-10 | G10.2, G15.14 | the mixed check box's dash | 26: a 6 × 2 pt bar with round ends, white, centred; 15: 8 to 8.5 × 2 pt, #ffffff (L) / #dce8fa (D) | partly: size and colour; its place on 15 not settled |
| MAC-11 | G46.10 | control sizes | the HIG: macOS default control size 28 × 28 pt, minimum 20 × 20 pt (hit target) | no for the model's control sizes (a hit-target rule only) |
| MAC-12 | G06.6, G46.7 | Reduce Motion | the HIG's rule for apps, quoted | no value: what AppKit itself changes stays OPEN-ENTRY |
| MAC-13 | G14.2 | `textContainerInset` | Apple's page states no default | no: the probe must read it |
| MAC-14 | G01.18 | contrast thresholds | the HIG quotes WCAG AA: 4.5:1 up to 17 pt, 3:1 at 18 pt and for bold | yes for the threshold the entry counts against |
| MAC-15 | G46.11 | runner images | GitHub lists macOS 15 and 26 (arm64 and intel) and Xcode 27; no macOS 14, 13 or 12 | yes: no Sonoma, Ventura or Monterey runner |
| MAC-16 | G07.9 | the focus ring's appear motion | shrinks onto the bezel from 13 to 17 px out and fades in: drawn states 76 to 134 ms and 283 to 334 ms after the call; leaves in one frame; the same with Reduce Motion on and off | partly: the motion's existence, extent and end; the curve and exact duration not (the runners redraw it only every 50 to 117 ms) |
| MAC-17 | G26.6, G26.3 | the toolbar item button | 15: 55 x 22 body, radius 5.25, rest outline #0000000d / #ffffff0d, hover fill the same, pressed #0000001a / #ffffff1a; 26: 57 x 36 capsule, body #fdfdfd, #f1f1f1, #e4e4e4 (L) over #f9f9f9 | partly: no icon and no checked state in the sheet; 26's colours over one background only |

### MAC-1: an alert's icon (goal G33.6, G33.14; FM r28, r91)

Set-up: the symbols pass's alert (`tools/os-probe/src/macos/symbols.rs`): `NSAlert` with message text "Message", one
default button, style warning, informational and critical, `layout` called; the image views found in the alert's
window with their frames in window coordinates (origin bottom left).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-1.1 | G33.6 | `_NSAlertImageView` | frame | [98, 96, 64, 64] on 15.8.2, [98, 92, 64, 64] on 26.7.2, every style | dark appearance; other message lengths | run 42272240639, `os-probe-macos-{15,26}/symbols/probe.toml` `[macos.symbols.alert.*]`; `out/evidence-run1.txt` | new: FM r28 "NO SOURCE" has its source; confirms the presets' `dialog.icon.size` 64 | `dialog.icon` |
| MAC-1.2 | G33.14 | the alert's image | size | 128 × 128 (warning, informational: the app icon), 32 × 32 (critical: the caution badge's image), drawn into the 64 pt view | how the critical badge is composed | same | new | `dialog.icon` |

**Settled:** `dialog.icon.size` 64 on both generations, measured.

### MAC-2: an alert's layout (goal G33.3, G33.4, G33.9; FM r88, r89)

Set-up: as MAC-1; the window frame and the image view's frame.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-2.1 | G33.3 | the alert's window | size for "Message" and one button | 260 × 180 (15.8.2), 260 × 176 (26.7.2) | whether 260 is a minimum or comes from the text; the maximum; a long message | run 42272240639 symbols, `window_frame_xywh` | **refutes** the presets' `dialog.panel.min_size` width 320: an alert is 260 wide; the height 140 is not refuted (176 to 180) | `dialog.panel.min_size` |
| MAC-2.2 | G33.4 | the icon | space above it | 20 pt on both (window height minus the view's top: 180 - 160, 176 - 156) | the space below the buttons; the sides | same | confirms FM r89's 20 for the top, now measured | `dialog.header_padding` or the panel padding |
| MAC-2.3 | G33.9 | the icon | across | centred: (260 - 64) / 2 = 98, the view's x on both | the title's and the button's alignment (not read) | same | new: the macOS 11+ layout (GM MAC-D01) for the icon | `dialog` layout |

**Settled:** the top padding 20; one alert size; the icon centred. Not settled: button gap, side and bottom padding,
the text's alignment, sizes for longer texts (probe-passes.md P-ALERT).

### MAC-3: the focus ring (goal G01.9, G07.1 to G07.6; PF §2.1.5)

Set-up: the reads pass's focus view (`tools/os-probe/src/macos/reads.rs`): a titled window, content 240 × 120, an
`NSView` subclass at [40, 40, 120, 40] that accepts first responder, its focus ring mask its bounds, Full Keyboard
Access on (`isFullKeyboardAccessEnabled = true`); the window captured with `screencapture -l` focused and unfocused,
aqua and darkAqua, scale 1. `tools/focus_ring.py` compares the two captures pixel by pixel.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-3.1 | G07.2, G07.5 | the ring | width and place | 1308 px differ; the band runs from 3 px outside the view to 1 px inside it on every side (view x 40 to 159, band x 37 to 162; the same in y), on 15 and 26, light and dark | scale 2; a ring round a rounded bezel | run 42272240639 reads, `focus_view/{aqua,darkAqua}-{focused,unfocused}.png`; `out/focus_ring-run1.txt` | **refutes** the presets' `focus_ring.stroke.width` 3 (PF §2.1.5): the band is 4 px; confirms `offset` -1 (inner edge 1 px inside), now on 26 as well; agrees with F080 `button.body.focus.width` 4px | `focus_ring.stroke.width`, `offset` |
| MAC-3.2 | G07.6 | the ring | corners | on the square view the band's corner lacks one pixel only (the top-left 4 × 4 block: 15 of 16 pixels) | the corner radius on a rounded part | same | confirms "concentric with the part" (`corners` None) for a square part | `focus_ring.corners` |
| MAC-3.3 | G01.9, G07.3 | the ring | colour | captured inside the band: #7caef6 over #f6f6f6 (15 L), #80b3fa over #ffffff (26 L), #216993 over #282828 (15 D), #1c648e over #1e1e1e (26 D). At alpha 0x7f (assumed, not solved: one backdrop per case) F080's #0066f57f / #1aabff7f predict every channel within 1 level (exactly on 26 and 15 D); the presets' #0067f47f / #1aa9ff7f within 1 level too (`tools/ring_colour.py`) | the alpha itself (it needs two backdrops); the outermost pixel row is 2 levels lighter (the outer edge's anti-aliasing) | same; `out/ring_colour-run1.txt` | confirms the presets' colours within one level; F080's fit better (green off by one in the presets) | `colors.focus_ring` |
| MAC-3.4 | G07.4 | the ring | inner stroke | one band, one colour | - | same | confirms `inner_stroke` none | `focus_ring.inner_stroke` |

**Settled:** focus ring kind ring, width 4, offset -1, corners concentric, the colours within one level, at scale 1. Not settled:
the trigger (when it shows without Full Keyboard Access), scale 2.

### MAC-4: animation defaults (goal G06.1, G06.4)

Set-up: the reads pass's timing reads: `+[CAMediaTimingFunction functionWithName:]` of each QuartzCore name and its
four control points; `+[NSAnimationContext currentContext]` outside a grouping and inside `beginGrouping`.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-4.1 | G06.4 | `NSAnimationContext` | duration, timing function, implicit animation | 0.25 s, nil, false, outside and inside a grouping, 15 and 26 | the curve a nil timing function gives (Apple's page says nil is the default and does not say what pacing follows) | run 42272240639 reads `[macos.reads.timing.animation_context]`; developer.apple.com `NSAnimationContext.timingFunction` and `.duration` (read 2026-12-24; the duration page gives no default) | confirms F080 `motion.durations.context_default` 250 ms, on both versions | `motion_tokens` (the default transition) |
| MAC-4.2 | G06.1 | CAMediaTimingFunction | control points | linear (0, 0, 1, 1); easeIn (0.42, 0, 1, 1); easeOut (0, 0, 0.58, 1); easeInEaseOut (0.42, 0, 0.58, 1); default (0.25, 0.1, 0.25, 1); the same on 15 and 26 | which curve each AppKit control uses | same, `[macos.reads.timing.functions.*]` | new: the named curves; no AppKit token names a "fast" or "emphasized" motion | `motion_tokens` curves |

**Settled:** the default duration and the named curves. Not settled: any token a theme could call fast, standard or
emphasized (backlog 5858 stays open).

### MAC-5: the tool tip's timings (goal G05.1, G05.3, G05.4)

Set-up: the events pass's tool tip trials (`tools/os-probe/src/macos/buttons/events.rs`): the cursor moved onto a
button "Tip", the windows whose class contains ToolTip polled every 5 ms; cold (after 1 s away), warm (300 ms
planned away after the first tip), rested (5 s away).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-5.1 | G05.1 | `NSToolTipPanel` | delay to show | run 42328425189: 1516 / 1506 ms (15), 1591 / 1590 ms (26); run 45489450935: 1557 / 1551 ms (15), 1591 / 1580 ms (26) (cold / rested) | `NSInitialToolTipDelay` is absent (the run's README) | `out/evidence-run1.txt`; both runs' `button-pass-events/probe.toml` `[macos.button_pass.events.tool_tip.*]` | confirms FM r32 (1500 to 1600), the second run agreeing with the first within 51 ms | `timings.tooltip_show_ms` |
| MAC-5.2 | G05.4 | the first tip | stays after the pointer leaves | run 42328425189 warm: the panel was still listed visible (`visible_before`) when the pointer came back 300 ms after leaving, and "shown" 17 / 8 ms later | how long it stays | same | bound: `tooltip_linger_ms` at least about 300 ms, or the tip does not hide on leaving at all; the "8 and 17 ms" of that run's README is this, not a reshow delay | `timings.tooltip_linger_ms` |
| MAC-5.3 | G05.3 | the next tip | after about 2 s away | run 45489450935 warm: away 1940 ms (15), 2018 ms (26) (planned 300), nothing visible before, shown after 1526 / 1577 ms | a return between 0.3 and 1.9 s; moving straight to a neighbour | same | bound: any reshow window is shorter than about 1.9 s from leaving | `timings.tooltip_reshow_ms`, `tooltip_reshow_delay_ms` |
| MAC-5.4 | G34.7 | the panel | size and place for "Tip" | 28 × 18, at the screen point the probe put the cursor on (x 487 on 15, 482 on 26) | the offset from the pointer in y; a long tip | same | confirms FM r68's 28 × 18 | `tooltip.panel` |

### MAC-6: symbols in a toolbar (goal G03.3, G03.6, G26.2)

Set-up: the symbols pass's toolbar windows: an `NSToolbar` with symbol items ("star"), display modes icon only and
icon and label, size modes asked as regular and small; each item's image view rendered and matched against the
pass's reference grid of "star" renders (69 point sizes × 9 weights × 3 scales).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-6.1 | G03.3, G03.6 | `NSToolbarImageView` | the symbol's drawn configuration | best match 20 pt, regular, medium (distance 0.0015 on 15, 0.0 on 26) in every mode; the glyph's box 22 × 21 px at scale 1; the view 53 × 37 (icon only) | the small size mode: `sizeMode_raw` was 1 in the "small" cases too, so small was never drawn; the second item drew nothing | run 42272240639 symbols `[macos.symbols.toolbar.*]` | new: a symbol item draws at 20 pt. The presets' `icons.sizes.toolbar` 24 is neither this nor PF §2.1.8's 32 / 24 (image items); which of the two the field means is not decided here | `icons.sizes.toolbar` |
| MAC-6.2 | G26.2 | title bar with toolbar | height | 52 (icon only, 15 and 26); 52 (with labels, 15); 66 (with labels, 26) | unifiedCompact and the other styles | same, `titleBar_and_toolbar_height` | confirms 52 (FM r111's second option) for icon only; new: 26 grows to 66 with labels | `toolbar.bar.min_size` |

### MAC-7: text rendering (goal G02.10; backlog 31)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-7.1 | G02.10 | an `NSTextField` label, "Ag Hamburgefonstiv", 13 pt | antialiasing | 0 coloured pixels at 1 and 2 px a point (greyscale only), 218 to 219 grey levels at 1, 250 at 2; 15 and 26 | a Mac whose user turned font smoothing off; the runner has no physical display | run 42272240639 reads `[macos.reads.text_rendering]`, `text_rendering/text-{1x,2x}.png` | new: greyscale, no subpixel order | `typography.rendering.antialiasing`, `subpixel_order` |
| MAC-7.2 | G02.10 | user defaults | smoothing keys | `AppleFontSmoothing` absent, `CGFontRenderingFontSmoothingDisabled` absent, `AppleAntiAliasingThreshold` 4.0 | - | same | new | `typography.rendering.smoothing` |

### MAC-8: font fallbacks (goal G02.8, G02.9)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-8.1 | G02.8 | `CTFontCreateForString` over `.AppleSystemUIFont` | the substitute per script (PostScript, family) | emoji `.Apple Color Emoji UI`; hiragana `.CJK Symbols Fallback SC`; han `.PingFang UI Text SC` (15), `.PingFang UI SC` (26); hangul `.Apple SD Gothic NeoI`; arabic `.SF Arabic`; hebrew `.SF Hebrew`; thai `.ThonburiUI`; devanagari `.Zither India` (15), `.SF Devanagari` (26); cyrillic and greek the system font itself | other preferred languages (the cascade changes with them) | run 42272240639 reads `[macos.reads.fallbacks.substitutes]` | new: settles F080 U319 / U602 for en-US; two scripts differ between 15 and 26 | `typography.fallbacks` |
| MAC-8.2 | G02.9 | the same | emoji | `.Apple Color Emoji UI` on 15 and 26 | - | same | confirms F080 (tahoe) and extends it to 15 | `typography.emoji_family` |

### MAC-9: right to left (goal G03.8, G46.9): not settled

The run's `reads-rtl/settings.txt` says it passed `-AppleLanguages (he)` only; `NSApp`'s
`userInterfaceLayoutDirection` stayed 0 (left to right) and every symbol view's direction was 0, on 15 and 26. The
workflow now passes `-AppleLanguages "(he)" -AppleTextDirection YES -NSForceRightToLeftWritingDirection YES` to this
pass (`.github/workflows/os-probe.yml`, the reads-rtl step), and no run since has used it. Nothing about mirroring
is settled; the pass must run (probe-passes.md, run 1).

### MAC-10: the mixed check box (goal G10.2, G15.14)

Set-up: the reads pass's `checkbox_mixed` case: an `NSButton` switch, mixed state, "Checkbox", regular size, drawn
with `cacheDisplayInRect:` at 2 px a point into a render grown by 8 pt. `tools/mixed_mark.py` takes the light pixels
(r, g and b each at least 0xc0) inside the 16 pt image rect.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-10.1 | G10.2 | the dash on 26.7.2 | size, ends, colour | 12 × 4 px at scale 2 (6 × 2 pt), columns 10 to 21 and rows 14 to 17 of the 32 px rect: centred; its end columns half covered (round ends); #ffffff on the accent (#0077f9 L, #067dff D) | scale 1 | run 42272240639 reads, `controls/{aqua,darkAqua}-regular-checkbox_mixed-2x.png`; `out/mixed_mark-run1.txt` | new; its shape: [fits.md](../fits.md) M13 | `marks.mixed`, `checkbox.checkmark` |
| MAC-10.2 | G10.2 | the dash on 15.8.2 | size, colour | 17 × 4 px (L) and 16 × 4 px (D) at scale 2 (8 to 8.5 × 2 pt), rows 16 to 19; #ffffff (L), #dce8fa (D) | where the 14 pt box sits inside the 16 pt rect, so the dash's offset from the box's centre | same | new (size, colour); place not settled | `marks.mixed` |

### MAC-11 to MAC-14: Apple's documents

| # | goal | element | property | fact | not settled | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-11.1 | G46.10 | controls | size | "macOS 28x28 pt 20x20 pt" under the columns default control size and minimum control size ("Offer sufficiently sized controls") | the drawn sizes of mini, small and large controls | HIG *Accessibility*, developer.apple.com/design/human-interface-guidelines/accessibility (read 2026-12-24) | new, a hit-target rule; it states no control size of the model | none (L215 stays) |
| MAC-12.1 | G06.6 | Reduce Motion | what an app does | "reducing automatic and repetitive animations, including zooming, scaling, and peripheral motion"; "Replacing transitions in x-, y-, and z-axes with fades"; "Tightening animation springs to reduce bounce effects" | what AppKit's own controls change | HIG *Accessibility*, same page; the HIG's *Motion* page states nothing for macOS ("No additional considerations for iOS, iPadOS, macOS, or tvOS") | new, a rule for apps; no value | `motion_tokens` under Reduce Motion |
| MAC-13.1 | G14.2 | `NSTextView.textContainerInset` | default | the page gives none; it says the text has a further inset, `lineFragmentPadding` | the default inset | developer.apple.com/documentation/appkit/nstextview/textcontainerinset (read 2026-12-24) | not settled: the probe must read it | `text_area.field.padding` |
| MAC-14.1 | G01.18 | text contrast | the threshold | WCAG AA as Accessibility Inspector uses it: 4.5:1 up to 17 pt, 3:1 at 18 pt, 3:1 for bold | the pairs themselves (arithmetic on the presets' colours, not a measurement) | HIG *Accessibility*, "Strive to meet color contrast minimum standards" | confirms the threshold backlog 3649 counts against | none |

### MAC-15: runner images (goal G46.11)

| # | goal | element | property | fact | not settled | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-15.1 | G46.11 | GitHub-hosted macOS images | which exist | macOS 26 (`macos-26`, `macos-latest`, intel `macos-26-intel`), macOS 15 (`macos-15`, intel `macos-15-intel`), Xcode 27 (`xcode-27`); the page names no macOS 14, 13 or 12 | whether the `macos-14` label still resolves (it would need a run, and this task triggers none) | github.com/actions/runner-images, `README.md` on `main` (read 2026-12-24) | new: Sonoma, Ventura and Monterey have no listed runner | the `macos-monterey` preset's range |
| MAC-15.2 | G46.11 | virtual machines of older macOS | a way to run 12 to 14 | Apple's Virtualization framework installs a macOS restore image into a VM (`VZMacOSRestoreImage`, macOS 12.0 and later) | whether a 12 or 13 restore image installs on today's hosts; no CI service checked offers one | developer.apple.com/documentation/virtualization/vzmacosrestoreimage (read 2026-12-24); Cirrus Labs' image templates list only Sonoma, Sequoia, Tahoe and golden-gate (github.com/cirruslabs/macos-image-templates `README.md`) | new: a Mac running the probe in a VM is the one way named | - |

### MAC-16: the focus ring's appear motion (goal G07.9; F080 U182)

Added 2026-12-24 (step 2, second batch). Set-up: run 45489450935's focus-transition pass (branch `m2-fs4c`, commit
`60ac80e4`; macOS 15.8.2 and 26.7.2, scale 1, Full Keyboard Access on by `AppleKeyboardUIMode` 2), as the image has
Reduce Motion (on) and in the `-reduce-motion-off` variant (`defaults write` reduceMotion false, read back 0): the push
sheet's regular plain and default push buttons, each made first responder about 3000 ms into a whole-screen
`screencapture -v` recording and resigned about 6000 ms in, aqua and darkAqua; 16 recordings. The tree keeps only
their `probe.toml` (`docs/evidence/os-probe/2026-11-24-run-45489450935/`), so the run's two artifacts
`os-probe-macos-{15,26}-focus-transition` were downloaded (`gh run download`, 2026-12-24) to
`artifacts/run-45489450935-focus-transition/`. `tools/focus_transition.py` decodes each `.mov` with ffmpeg to the
button's frame grown by 30 px (its inner crop within 3 bytes of the workflow's own frame PNGs, every frame: the local
ffmpeg 9.1 is not the runner's 9.0.2), takes the frame times from the workflow's `-frames.csv`, finds the frames whose
pixels outside the bezel change (at least 100 by more than 8 in a channel), and per changed frame solves each pixel's
alpha a against the frame before the first change, as if the ring's straight colour were F080's #0066f5 (aqua) /
#1aabff (darkAqua) (an assumption: one backdrop per recording, as MAC-3.3). The disappearance is one frame in every
recording, so the call's moment in recording time is taken as that frame's time minus (unfocus_at_ms -
focus_at_ms) (an assumption: the same latency for both calls). `out/focus_transition-run1.txt` and `-run2.txt`:
identical (`cmp`).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-16.1 | G07.9 | the focus ring of a regular push button | appear: timing | 12 of 16 recordings draw three states (four in one: 15 darkAqua default, Reduce Motion on) between the last frame without a ring and the static ring: the first 76 to 134 ms after `makeFirstResponder:`, the static ring 283 to 334 ms after it; 183 to 217 ms from the first drawn state to the static ring; the states 50 to 117 ms apart. The same on 15 and 26 and with Reduce Motion on and off. The other 4 (each pass's first recording: aqua regular-plain, 15 and 26, both settings) draw the static ring at once, in one frame, -25 to +2 ms from the aligned call | the curve (only one or two states between the first and the static ring); the start (the first drawn state may come up to one redraw after the motion begins); the cadence on a real display: the recordings hold 57 to 60 frames a second on 15 and 34 to 38 on 26; across the motion the probe's ticker outside the crop changes in 7 to 9 of 13 to 14 frames (15) and 2 to 8 of 6 to 9 (26) while the ring holds each state for 2 to 6 frames, so on these runners the ring is redrawn about every 50 to 117 ms; why each pass's first ring does not move | `artifacts/run-45489450935-focus-transition/os-probe-macos-{15,26}-focus-transition/button-pass-focus-transition{,-reduce-motion-off}/{aqua,darkAqua}/transition-regular-{plain,default}.mov`, `-frames.csv`, `probe.toml` `[macos.button_pass.focus_transition.*]`; `out/focus_transition-run1.txt` | new: the ring moves on focus, for about 0.2 s of drawn states ending about 0.3 s after the call; Reduce Motion does not stop it on these images | `focus_ring` (no transition field) |
| MAC-16.2 | G07.9 | the same | appear: shape and alpha per state | on the bezel's middle row and column: first state, an even wash from 13 to 17 px outside the bezel (every side) in to the bezel, a 0.04 to 0.07 on its plateau (about 9 to 14 % of the static ring's); second (three-state recordings), a band reaching 4 to 8 px outside the bezel, a 0.19 to 0.31 on its plateau (about 50 to 60 %); last, the static ring, 2 to 3 px outside the bezel as found here (MAC-3's 3 px outside a view's edge), a 0.43 to 0.55 on its plateau. The four-state recording has, at +50 ms, a band reaching 10 px out at a 0.09 to 0.10 between the wash and the 4 px band. So the ring shrinks onto the bezel and grows opaque together. F080's colour explains the wash within 9 bytes in every channel (the static ring's pixels at the bezel's edge only within up to 87) | the ring's inner edge in each state (under the bezel); its alpha itself (one backdrop); whether the wash starts larger than 17 px before the first drawn state | same | new | `focus_ring` |
| MAC-16.3 | G07.9 | the same | disappear | in one frame in all 16 recordings (16.7 ms after the frame before on 15; 17 to 50 ms on 26): no fade | the same at a real display's rate | same | new: the ring leaves without motion | `focus_ring` |

**Settled:** the ring has an appear motion (shrink and fade in, about 0.2 to 0.3 s) and no disappear motion, on 15
and 26, with Reduce Motion on or off, at scale 1. Not settled: the curve and the exact duration (the runners redraw
the ring only every 50 to 117 ms), scale 2, and why the first ring of a process does not move.

### MAC-17: the toolbar item button (goal G26.6, G26.3; backlog 1571)

Added 2026-12-24. Set-up: the controls pass's toolbar sheet (probe.toml `[macos.button_pass.controls.toolbar_sheet]`):
an `NSToolbar` item whose view is an `NSButton` (`NSBezelStyleToolbar`, `NSButtonTypeMomentaryPushIn`, title "Button",
no image) in a window whose content view with the backdrop box lies under its transparent title bar; states normal,
hovered (cursor on the button, mouse-entered dispatched), highlighted (`highlight: YES`) and pressed (a real
mouse-down, captured during the button's tracking); each over the window's background and over black, white and grey.
Runs 45345116763 and 45456990497 (2026-11-24), each in the default and the red-accent pass, macOS 15.8.2 and 26.7.2,
Reduce Transparency off, scale 1. Their captures are only on `origin/m2-fs4c` at `354f4166`; they were read with
`git show` into `artifacts/toolbar-sheets-354f4166/` (344 files). `tools/toolbar_button.py`: on 15 the layer solved
from the black and white captures (equal to the probe's own `-layer.png` to 0 bytes in every state), the fill at the
part's middle row 4 px in, the bezel and corners from the coverage; on 26 no layer (the glass takes another look over
each backdrop, run 45456990497's README), colours from the capture over the window's background, the shape from the
capture over black. `out/toolbar_button-run1.txt` and `-run2.txt`: identical (`cmp`). Points are pixels at scale 1.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-17.1 | G26.6 | the item's button | size | 15: view 57 x 25 (intrinsic 55 x 22, alignment insets 1, 1, 2, 1), body drawn 55 x 22 at [833, 10] in every state; 26: view 57 x 36 (intrinsic 57 x 36, no insets), body drawn over the whole view in every state | an image item; other titles; the small size mode | both runs' `probe.toml` `toolbar_sheet.controls.toolbar_button`; `out/toolbar_button-run1.txt` | new | `toolbar.button` size |
| MAC-17.2 | G26.6, G26.3 | the body, macOS 15 | fill and outline per state | normal: no fill, a 1 px outline #0000000d (L) / #ffffff0d (D); hovered: the body filled #0000000d / #ffffff0d; highlighted and pressed: #0000001a / #ffffff1a; the same in both runs and under the red accent | the checked state (`selectedItemIdentifier`): not in the sheet | `artifacts/toolbar-sheets-354f4166/2026-11-24-run-*/os-probe-macos-15-controls*/button-pass-controls*/{aqua,darkAqua}/controls_toolbar/<state>{-over-black,-over-white,-layer}.png` | confirms backlog 1571's pressed #0000001a / #ffffff1a, now for an item's button; **refutes** for this button the entry's "AppKit's buttons draw nothing on hover": it fills #0000000d / #ffffff0d; bears on L194 (G26.4): the outline's layer is #0000000d / #ffffff0d (over this sheet's #eaeaea and #242424 that is #dedede and #2f2f2f by arithmetic, not a capture read) | `toolbar.button_*` fills |
| MAC-17.3 | G26.6 | the body, macOS 15 | corners | radius 5.25 px (hovered, highlighted, pressed; rms 0.046 to 0.061), 5.5 px from the rest outline (rms 0.106); top-left and bottom-left alike | the right-hand corners (not read) | same | new | `toolbar_button_corners` |
| MAC-17.4 | G26.6 | the label, macOS 15 | colour per state | most opaque ink pixel over the body: #0000008c, #00000092, #000000dd, #000000dd (L, normal, hovered, highlighted, pressed); #ffffff80, #ffffff86, #ffffffe8, #ffffffe8 (D); the run's `measure_controls.py` reads the label alone as #0000008c at rest and hovered and #000000d9 pressed (D #ffffff80, #ffffffe5): hover leaves it, pressing darkens it; ink bounds [841, 15, 39, 10] in every state | - | same; `docs/evidence/os-probe/2026-11-24-run-45456990497/os-probe-macos-15-controls/controls-toolbar_sheet.toml` (tree) | new | `toolbar.button` label colours |
| MAC-17.5 | G26.6, G26.3 | the body, macOS 26 | colour per state over the window's background | background #f9f9f9 (L) / #1b1b1b (D) left of the capsule; body normal #fdfdfd / #1a1a1a, hovered #f1f1f1 / #252525, highlighted and pressed #e4e4e4 / #303030; a lighter rim, L 2 px #ffffff, #f3f3f3, #e7e7e7 (normal, hovered, pressed), D 1 px #2f2f2f, #383838, #434343; label's farthest pixel #272727, #252525, #232323 (L), #dcdcdc, #dedede, #dfdfdf (D), bounds [844, 21, 39, 10]. Aqua highlighted reads #d9d9d9 over a background #efefef in 2 of the 4 passes (45345116763 default, 45456990497 accent) | the glass over other backgrounds: over black it reads #131313, #1e1e1e, #2a2a2a in every pass, over white #fdfdfd or #545453 (normal) from pass to pass; why the background read #efefef twice | `.../os-probe-macos-26-controls*/.../controls_toolbar/<state>{,-over-black,-over-white}.png`; `out/toolbar_button-run1.txt` | new; bears on L195 (G26.5): the dark rim at rest reads #2f2f2f on this sheet, not #3e3e3e, but over the window's background only | `toolbar.button_*` (macos-tahoe) |
| MAC-17.6 | G26.6 | the body, macOS 26 | corners | a capsule: the radius fits 17.0 to 17.75 px (rms 0.16 to 0.21) for the 36 px high body (half its height 18), top-left and bottom-left | the right-hand corners (the window's own rounded corner cuts the part's top right) | same (over-black captures) | new | `toolbar_button_corners` (macos-tahoe) |
| MAC-17.7 | G26.6, G26.7 | the item | icon | none drawn: the button has a title and no image (`cell_imageRectForBounds` 0 x 0) | an icon's size, colour and states: needs an image item in the sheet | `probe.toml` `toolbar_sheet.controls.toolbar_button` | not settled | `toolbar.button` icon |

### MAC-18: the sheet and the popover, macOS 15 (goal G33.2, G33.12, G32.2 to G32.4)

Added 2026-12-25. Set-up: the dialogs pass (probe.toml `[macos.dialogs.<appearance>.{sheet,popover_min_y,popover_max_x}]`):
a titled parent window, content 600 x 360 from [120, 200], frame [120, 200, 600, 388]; the two-button alert begun as a
sheet on it; an `NSPopover` (content 200 x 100, transient) shown from a push button "Anchor" (screen [320, 360, 78,
32]) at preferredEdge min Y and max X. Each captured over the parent's content painted black and then white (an
`NSBox` added last to the content view; `region_inside_parent_content` true in every case) and the layer solved
from the two (a backdrop window below a child window goes below its parent too, run 51695951352; one made the
parent's child window is dimmed with it under the sheet, run 51707658674). Run 51709888734 (2026-12-25), macOS
15.8.3 (24H241), scale 1, Reduce Transparency off (the dialogs job's `probe.toml`: `accessibilityDisplayShouldReduceTransparency = false`; the focus-rings jobs of the same run read it on): 24 of 24 dialog layers solve (9 alerts, the sheet and 2 popovers,
in aqua and darkAqua); run 51707658674 read the same frames, radii and min Y fills on the same image. Neither run's
macos-26 dialogs job was given a runner (GitHub: "not acquired by Runner ... capacity constraints"), so nothing here
is 26's. `tools/dialogs_layers.py` over `runs/51709888734/os-probe-macos-15-dialogs` (`layer.measures`, and the
popovers' `-layer.png` for the arrow) to `out/dialogs_layers-run1.txt` and `-run2.txt`: identical (`cmp`). Points
are pixels at scale 1; window rows and columns count from the window frame's top left.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-18.1 | G33.12 | the sheet | placement | frame [290, 304, 260, 180]: centred across the parent's frame ((600 - 260) / 2 = 170) and its centre at the frame's centre height (304 + 90 = 200 + 194); 76 pt below the content's top; run 51695951352 with a 520 pt parent: [250, 304, 260, 180], centred too | 26; a taller sheet than the parent | `sheet_frame_xywh`, `parent_frame_xywh` | new: on 15 a sheet is centred in its parent, not hung from the title bar | `dialog` placement |
| MAC-18.2 | G33.12 | the parent under a sheet | dimming | the painted content reads #666666 over black and #cccccc over white (L), #0c0c0c and #6f6f6f (D) at the region's corner: by arithmetic a layer #aaaaaa at alpha 0.6 (L) and about #141414 at 0.61 (D) | its motion; 26 | `capture.over_{black,white}.backdrop_raw` | new | `dialog` scrim |
| MAC-18.3 | G33.2 | the sheet's panel | fill, corners, shadow | alpha 1.0 at most, body alpha 0.912 (L) / 0.828 (D), fill #dfdfdfe9 / #272727d3; top corners fit radius 9.75 pt (L, rms 0.09) and 11.0 pt (D, rms 0.13); the shadow's strongest pixel outside the frame #03030353 (L), #000000f7 (D; there the drawn box is 262 x 182, 1 px past the frame on each side) in a box [13, 31, 314, 229] / [8, 25, 325, 235] of the 340 x 260 region | the bottom corners; why the fits differ by appearance; 26 | `sheet.capture.layer.measures` | new, measured on a sheet; bears on FM r48's lg radius 10 (M): the fits lie either side of it, 9.75 and 11.0 | `dialog.panel` corners, fill |
| MAC-18.4 | G32.2, G32.3 | the popover's panel | fill, corners, shadow | window 226 x 126 for the 200 x 100 content (13 pt on each side); body alpha 0.655 (L) / 0.635 (D), fill #d7d7d7a7 / #2b2b2ba2 (min Y); the corners away from the arrow fit radius 9.25 pt (L, rms 0.09 to 0.10) and 10.5 pt (D, rms 0.27); the shadow's strongest pixel outside #00000018 (L) / #0000001c (D) at min Y, #0000000f / #00000011 at max X | the corners beside the arrow (max X's top left is not a circle fit, rms 7.8); 26 | `popover_{min_y,max_x}.capture.layer.measures` | new, measured; bears on FM r48's lg radius 10 (M): the fits lie either side of it, 9.25 and 10.5 | `popover` corners, fill, shadow |
| MAC-18.5 | G32.4 | the popover's arrow | depth, base, tip | the layer's pixels of at least half the body's alpha: 12 pt deep on both edges in L (min Y: window rows 113 to 124 under the body's last row 112; max X: window columns 1 to 12 left of the body's first column 13), 12 to 13 in D (its edge line); 28 pt across where it meets the body, narrowing to 3 to 4 px at the tip; the tip at the anchor's centre (min Y: x 358.5 against the anchor's 359; max X: y 377 against 376) and 3 to 6 pt inside the anchor's frame | the arrow's curve; the threshold's choice moves base and tip by a pixel or two; 26 | `-layer.png` of `popover-{min_y,max_x}`; `out/dialogs_layers-run1.txt` | new: GM MAC-PO01 has its measurement on 15 | `popover.arrow` |

**Settled on macOS 15:** the sheet's placement (centred), its panel and the parent's dimming; the popover's panel and
arrow. Not settled: every value on 26 (its dialogs job ran in neither run), the motions (G32.5, G33.11, not read
here), scale 2.

**macOS 26.** Added 2026-12-25. Run 51712932105 (head `b3fc82381`), the dialogs pass on macos-26 alone, macOS 26.7.3
(25G342), runner image macos26 20261215.0569.1, scale 1, the same set-up as above except that the parent's frame is
[120, 200, 600, 392] and the anchor button [320, 360, 68, 24]; `accessibilityDisplayShouldReduceTransparency` reads
false (settings.txt: the workflow writes it false for the pass and restores the image's 1 after; run 51709888734's
probe.toml reads false too, against "on" in the set-up above). The sheet's and the popovers' panels are glass
(`NSGlassView` under the window, both appearances); both popovers' `effectiveAppearance_name` is
`NSAppearanceNameVibrantLight` / `NSAppearanceNameVibrantDark`. 24 of 24 dialog layers solve by the tool's count (no
`error` in any layer, `region_inside_parent_content` true in all six sheet and popover pairs); one of them, aqua's
`alert-accessory`, has 516 alpha-out-of-range pixels (spread up to 79 bytes): its text field shows a focus ring and
a caret over white and neither over black, so that layer is not valid over the field (no row below reads it; every
other layer 0). `tools/dialogs_layers.py` over `runs/51712932105/os-probe-macos-26-dialogs` to
`out/dialogs_layers-26-run1.txt` and `-26-run2.txt`: identical (`cmp`). The captures' SHA-256 in
`runs/51712932105/CAPTURES.sha256` (72 PNGs). Same counting conventions as MAC-18.1 to MAC-18.5.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-18.6 | G33.12 | the sheet, macOS 26 | placement, size | frame [290, 348, 260, 96] in both appearances: centred across the parent's frame ((600 - 260) / 2 = 170) and its centre at the frame's centre height (348 + 48 = 200 + 196); 116 pt below the content's top; 260 x 96 with no icon (`_NSAlertImageView` [98, -28, 32, 32] `isHidden` true), "Message" (.SFNS-Bold 13) at [20, 20, 220, 16], Cancel and OK 110 x 28 side by side at y 52 (x 16 and 134) | a taller sheet than the parent; the alert window's own layout on 26 against the sheet's | `sheet_frame_xywh`, `parent_frame_xywh`, `sheet.reads` | new: on 26 too a sheet is centred in its parent; as a sheet the two-button alert drops its icon and is 96 high | `dialog` placement |
| MAC-18.7 | G33.12 | the parent under a sheet, macOS 26 | dimming | the painted content reads #666666 over black and #cccccc over white (L), #0c0c0c and #6f6f6f (D) at the region's corner, the same as 15's: by arithmetic a layer #aaaaaa at alpha 0.6 (L) and about #141414 at 0.61 (D) | its motion | `sheet.capture.over_{black,white}.backdrop_raw` | new: 15's scrim holds on 26 | `dialog` scrim |
| MAC-18.8 | G33.2 | the sheet's panel, macOS 26 | fill, corners, shadow | alpha 1.0 at most, body alpha 0.706 (L) / 0.727 (D), fill #f9f9f9b4 / #232323bf (fill mode #fbfbfbb4 / #222222b9); top corners fit radius 26.25 and 26.75 pt (L, rms 0.87 and 1.03), 26.75 and 26.75 pt (D, rms 0.74); the shadow's strongest pixel outside the frame #03030355 (L), #010101f5 (D; there the drawn box is [39, 39, 262, 99], 1 px past the frame left, above and right, 2 px below) in a box [17, 34, 306, 142] / [11, 27, 319, 149] of the 340 x 176 region | the bottom corners; the glass over other backgrounds than the dimmed parent | `sheet.capture.layer.measures` | new, measured; bears on FM r48's lg radius 10 (M): 26's fits, 26.25 to 26.75, lie far above it | `dialog.panel` corners, fill (macos-tahoe) |
| MAC-18.9 | G32.2, G32.3 | the popover's panel, macOS 26 | fill, corners, shadow | window 226 x 126 for the 200 x 100 content (13 pt on each side), as on 15; body alpha 0.706 (L) / 0.733 (D) at min Y, 0.702 / 0.737 at max X; fill #f9f9f9b4 / #2b2b2bbc (min Y; D fill mode #1f1f1fbb), #f9f9f9b3 / #212121bc (max X); alpha at most 0.847 and 0.843 (L, min Y and max X), 0.882 (D); the corners away from the arrow fit radius 20.75 pt (L, rms 0.55 to 0.56; max X's top right 21.0) and 20.5 to 20.75 pt (D, rms 0.36 to 0.39); the shadow's strongest pixel outside #00000018 (L) / #0000001d (D) at min Y, #0000000e / #00000011 at max X | the corners beside the arrow (max X's top left is not a circle fit, rms 6.1 and 6.2) | `popover_{min_y,max_x}.capture.layer.measures` | new, measured; bears on FM r48's lg radius 10 (M): 26's fits, 20.5 to 21.0, lie far above it | `popover` corners, fill, shadow (macos-tahoe) |
| MAC-18.10 | G32.4 | the popover's arrow, macOS 26 | depth, base, tip | the layer's pixels of at least half the body's alpha: 10 pt deep in L (min Y: window rows 114 to 123 under the body's last row 113; max X: window columns 2 to 11 left of the body's first column 12), 11 in D (rows 114 to 124, columns 1 to 11); 25 (min Y) and 24 (max X) px across in its first row or column in L, 30 and 28 in D, narrowing to 4 px at the tip; the tip at the anchor's centre (min Y: x 353.5 against the anchor's 354; max X: y 372.5 against 372); the window's edge lies on the anchor's (min Y: window bottom 384 = the anchor's top; max X: window left 388 = the anchor's right), so the tip stops 2 to 3 pt (min Y) and 1 to 2 pt (max X) outside the anchor's frame, where on 15 it reached 3 to 6 pt inside | the arrow's curve; the threshold's choice moves base and tip by a pixel or two | `-layer.png` of `popover-{min_y,max_x}`; `out/dialogs_layers-26-run1.txt` | new: GM MAC-PO01 has its measurement on 26 | `popover.arrow` (macos-tahoe) |

**Settled on macOS 26:** the sheet's placement (centred) and size, its glass panel and the parent's dimming (the same
as 15's); the popover's panel and arrow. Not settled: the motions (G32.5, G33.11, not read here), scale 2, Reduce
Transparency on (the pass ran with it off on both images).

### MAC-19: a link's focus ring (goal G38.5, G07.7)

Added 2026-12-25. Set-up: the focus-rings pass's link, a selectable label "Link" with `NSLinkAttributeName`
https://example.com (allowsEditingTextAttributes), made by `labelWithString:` of an `NSTextField` subclass whose
`textView:clickedOnLink:atIndex:` records the click and answers YES, so no application opens; 13 Tabs from a cleared
first responder, then a real click at its centre, each followed by a capture compared with the rest capture inside
the label's frame grown by 8 pt. Run 51709888734, macOS 15.8.3 and 26.7.3 (25G342), aqua and darkAqua,
`AppleKeyboardUIMode` 2 and 0; run 51707658674's macos-15 job read the same. `tools/link_ring.py` over the run's two
focus-rings folders to `out/link_ring-run1.txt` and `-run2.txt`: identical (`cmp`).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-19.1 | G38.5, G07.7 | a link in a label | ring after Tab | none: Tab never reaches it (`canBecomeKeyView` and `acceptsFirstResponder` NO; with mode 2 the 13 Tabs cycle the 9 other controls, with mode 0 the text field and the table), on 15 and 26, both appearances | a link in an `NSTextView` (its own key-view rules) | `button-pass-focus-rings-kbd-{2,0}/probe.toml` `controls.link`, `<appearance>.tabs` | new | `link` focus |
| MAC-19.2 | G38.5, G07.7 | a link in a label | ring after a click | none: the click makes the field editor (`NSTextView`) first responder and the delegate records it (index 2, the application still active), `focusRingMaskBounds` 0 x 0 and 0 pixels changed from rest round the label, in every mode, appearance and OS version | - | `<appearance>.clicks.link` | new: a link shows no focus ring on either trigger | `link` focus |

### MAC-20 to MAC-35: run C (0.8.4)

Added 2026-12-27. Set-up: branch `v0.8.4-probes` (worktree `probes-runC`), commits 4dbd2be22 and ffa41dbc7 (the run C
probe additions: `stop_animation`, the motion recordings, the focus-rings toolbar and table, the toolbar image press,
the new table defaults, the scroll edge window, the destructive alert, the striped and recorded sheet, the menus'
section header check, narrow menu and watch thread, the spell checker calls; the workflow's `*-rt-on` passes and the
events step's reduceTransparency false), then 4853ff2d7 (a sheet recording's screencapture interrupted with
`kill -INT` before it is killed). Runs: 52053201519 (head ffa41dbc7, 2026-12-27; probe, menus, menus-rt-on, dialogs,
dialogs-reduce-motion-off, dialogs-rt-on, window-rt-on, text, controls, focus-rings, motion, events on macos-15 and
macos-26; the 26 menus job was cancelled unstarted for want of a runner and rerun once, then green) and 52059484392
(head 4853ff2d7; dialogs-reduce-motion-off, motion-reduce-motion-off and focus-transition on both); 52052347427
(reads, 26) compiled the toolbar fix. Images macOS 15.8.3 (24H241) and 26.7.3 (25G342), scale 1; every image has
Reduce Transparency and Reduce Motion on; the passes write reduceTransparency false (read back 0) unless named
`-rt-on` (true, read back 1), and `-reduce-motion-off` writes reduceMotion false. Artifacts in
`runs/<run id>/os-probe-macos-<v>-<pass>/`. `tools/runC_all.sh` runs every `tools/runC_*.py` reading below (and
`focus_transition.py`, `ft_digest.py` on the new focus-transition jobs) into a folder: run twice to
`out/runC-run1/` and `out/runC-run2/`, identical (`diff -r`).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-20.1 | G01.16 | system colours | colours that cannot be converted to sRGB (L230) | one: `scrubberTexturedBackgroundColor`, "not convertible: NSColorType 1 (Pattern color ...)", once per appearance, on 15.8.3 and 26.7.3 (run 52053201519's probe pass, 846 hex values each) and in each of the 17 colour tables under `docs/evidence/os-probe/` (14, 15, 26; 2 failures each); every other colour converts | - | `out/runC-run1/runC_reads.txt` (`runC_reads.py`) | new: L230 is this one pattern colour | colour reader |
| MAC-21.1 | G07.7 | Full Keyboard Access | why reads and reads-rtl differ | the reads job writes `AppleKeyboardUIMode` 2 before the probe (settings.txt: image's absent, write 2 exit 0, restored after) and reads `isFullKeyboardAccessEnabled` true; reads-rtl writes nothing and reads false; the same in 52052347427 (reads, 26, true) | - | runs 51618929382, 52052347427 `reads*/settings.txt`, `probe.toml`; `runC_reads.txt` | new: settled, a set-up difference | - |
| MAC-22.1 | G08.2, G08.3 | the caret | blink: fade and timing | the caret fades on and off over about 100 to 133 ms each way (aqua and darkAqua, Reduce Motion on and off alike); after the first blink, full on about 517 to 567 ms, full off about 233 to 267 ms, a period (rise to rise) of 1000 to 1067 ms; at focus on 15 it shows at once (no ramp) for 17 to 67 ms before the first fade, on 26 it fades in over about 117 to 150 ms and stays on about 583 to 633 ms; all as luminance levels of the caret's box per frame | the time-out (recordings 6 s long); a real display's rate (frames 16.7 ms apart) | run A's six focus-transition runs (51930221877, 51930231171, 51936679639, 51937290034, 51937975869, 51937987237), `transition-caret` recordings; `runC_caret.txt` | new: fade measured; full on plus one fade about 617 to 700 ms, full off plus one fade about 333 to 400 ms, near G08.2's 650 / 350 | `caret` blink, fade |
| MAC-23.1 | G22.12 | menu | section header (`sectionHeaderWithTitle:`) | a class method: the metaclass responds (true), instances do not (`class_instancesRespondToSelector` false), `class_getClassMethod` finds it, on 15 and 26; a menu "Section", Item 1, Item 2 is 70 x 76 (15) and 74 x 82 (26) against 67 x 76 and 71 x 82 for three plain items; the item reads `isSectionHeader` true; the panel's fill and alpha as a plain menu's | the header's text colour and font (not read from the capture) | run 52053201519 menus `section_header`; `runC_menus.txt` | refutes run 51695951352's NO (it asked the instances); measured | `menu.section_label` |
| MAC-23.2 | G22.16 | menu | least width | a menu of one item "I": 32 x 32 (15), 36 x 34 (26) | - | `narrow` | new | `menu` min width |
| MAC-23.3 | G22.15, G06.7 | menu | close (after `cancelTracking`) | polled from a second thread every 20 to 30 ms: alpha first below 1 at 6 to 40 ms (15) and 8 to 33 ms (26), 0 at 205 to 235 ms (15) and 218 to 244 ms (26), the window gone at 246 to 272 ms (15; one at 763) and 242 to 282 ms (26; one poll of 3 samples saw no fade, gone at 525); 64 closes per version | the curve (samples too sparse) | every case's `watch_thread` | new: a fade of about 200 to 240 ms | `menu` exit transition |
| MAC-23.4 | G22.15, G06.7 | menu | click on an item (flash, then fade) | mouse-up posted from the watch thread; aqua 15: the row #e0e0e0 at 157 ms, highlight #55a8ff at 185 ms, the window's alpha from 0.776 at 295 ms to 0 at 438 ms, gone 490 ms; dark 15: #3b3b3b at 159, #3077c3 at 236, fade 288 to 466, gone 532; aqua 26: #5eacff at 182, #6db3ff at 304, alpha 0.068 at 406, 0 at 449, gone 469; dark 26: #2f69c0 at 183, alpha 0.775 at 232 to 0 at 424, gone 444 (ms from the mouse-down, where the watch starts) | whether the highlight blinks (the first ~100 ms after the mouse-up are not sampled; each sample takes about 20 ms); on 26 it goes out once (MAC-63.23, run 53225646206, 2027-01-02) | `plain_4.click` | new: the item stays highlighted while the menu fades, about 150 to 250 ms | `menu` exit transition |
| MAC-23.5 | G46.6, G22.1 | menu | panel with Reduce Transparency on | opaque: 15 #ececec (aqua) and #323232 (dark) against #d8d8d8 at 0.776 and #292929 at 0.729 off; 26 #f2f2f2 and #141414 against #f8f8f8 at 0.698 and #262626 at 0.771 off; the same for the submenu, section header and narrow menus; sizes unchanged | - | menus-rt-on against menus; `runC_menus.txt` | new | `menu` fill (RT) |
| MAC-24.1 | G22.1 | combo box | the list's panel | not measured: the list window's layer is 0; a backdrop ordered below it reads the parent's own colour (#eaeaea / #ffffff), so the pair cannot be solved; the list stays open | the list's fill and alpha | `combo_box.open.menu_windows.w0.layer` error | open: needs the parent's content painted under the list, as the dialogs pass paints it | `combo_box.list` |
| MAC-25.1 | G46.6 | window | background with Reduce Transparency on | 15 aqua: title bar (top + 10) #ffffff against #ececec off, content #f6f6f6 against #eaeaea (key); 15 dark: #262626 against #343434, content #282828 against #242424; 26 aqua: #ffffff both; 26 dark: #1e1e1e against #1b1b1b | a second desktop picture (both runs over Solid Colors / Black) | window-rt-on (52053201519) against window (51695951352); `runC_window_rt-{15,26}.txt` | new | `window` fill (RT) |
| MAC-26.1 | G46.6, G33.1, G32.1 | sheet, alert, popover | panel with Reduce Transparency on | opaque (alpha 1.0): 15 aqua sheet and popover #f6f6f6, alert #eaeaea; 15 dark sheet #383838, popover #373737, alert #2c2c2c; 26 #f2f2f2 (aqua) and #141414 (dark) for all three; off: 15 sheet #dfdfdf at 0.912, popover and alert #d7d7d7 at 0.655 (aqua); 26 sheet #fbfbfb at 0.706, alert #f7f7f7 at 0.725 | - | dialogs-rt-on against dialogs | new | `dialog`, `popover` fill (RT) |
| MAC-27.1 | G12.21, G27.2 | alert button | destructive (`hasDestructiveAction` YES on the first button) | "Delete": keyEquivalent empty (no Return; Cancel keeps Escape); red text: 15 aqua #ff3b30, 26 aqua #ff383c, dark #f01e14 on both; bezel: 15 aqua #ffffff as Cancel, 15 dark #9a9a9a / #545454 (over white / black) as Cancel; 26 aqua tinted #fbc9ca / #c69495, 26 dark #865657 / #4b1c1d; with Reduce Transparency on 15 dark #616161, 26 aqua #f5c3c4, 26 dark #4f2020 | - | dialogs, dialogs-rt-on `destructive`; `runC_destructive.txt` | new: the destructive role's text colour per version; 26 tints the bezel | `StatusForeground`, dialog buttons |
| MAC-28.1 | G33.11, G06.7, G46.7 | sheet | entrance and exit, Reduce Motion on | in one frame each way, 15 and 26 | - | dialogs, dialogs-rt-on `sheet-motion` recordings; `runC_sheet_motion.txt` | new | `dialog.entrance_transition` |
| MAC-28.2 | G33.11, G06.7 | sheet | entrance and exit, Reduce Motion off, 15 | a fade in place, no slide: the sheet's level rises over about 150 to 200 ms, the parent's dimming over about 200 to 250 ms; out over about 267 to 300 ms (two runs, aqua and darkAqua) | the curve | 52053201519 and 52059484392 dialogs-reduce-motion-off | **refuted** by MAC-60.36: it scales about its centre as on 26, from 0.900 | `dialog.entrance_*` |
| MAC-28.3 | G33.11, G06.7 | sheet | entrance and exit, Reduce Motion off, 26 | a fade and a scale about the sheet's centre: the OK button's width from 0.84 to 0.89 of its rest width in the first frames to 1.02 (an overshoot) and back to 1.00, its centre moving with it; the level rises over about 183 to 200 ms, the dimming over about 233 ms; out over about 233 to 267 ms (the default button loses its blue at once, so the exit's scale is not read) | the exit's scale; the curve; the first faint frames | 52059484392 dialogs-reduce-motion-off; `runC_sheet_scale.txt`; 52053201519's 26 darkAqua recording failed (screencapture killed after 21 s; fixed in 4853ff2d7) | new; its 0.84 is **refuted** by MAC-60.36: that is the OK button's width in two blended frames, the scale begins at 0.900 | `dialog.entrance_distance`, `entrance_transition` |
| MAC-29.1 | §4.3 `MaterialSpec`, G33.1, G32.1 | sheet, popover | blur of what lies under | 4 pt black and white stripes under each panel: the stripes' 8 px component inside, against the opaque panel with Reduce Transparency on (its own content), and against (1 - alpha) x the outside margin's (no blur): 15 sheet aqua 4.7 / 5.2 / 5.6 (alpha 0.912: too little shows to tell), dark 1.9 / 2.1 / 10.2; 15 popovers 3.6 / 4.7 / 57 (aqua), 1.4 / 1.0 / 61 (dark); 26 sheet 3.8 / 4.1 / 18.8, 1.5 / 1.2 / 16.3; 26 popovers (the two edges) 2.9 and 6.1 / 3.9 and 4.5 / 49 (aqua), 0.8 and 2.9 / 0.5 and 0.7 / 44 (dark) with Reduce Motion on, but 5.6 and 19.3 (aqua) and 4.7 and 12.4 (dark) with Reduce Motion off | why 26's popover passes some stripes with Reduce Motion off (perhaps still in its entrance; not verified); the blur radius | dialogs, dialogs-reduce-motion-off, dialogs-rt-on `*-over-stripes.png`; `runC_stripes.txt` | new: the backdrop is blurred to nothing at 8 px, except 26's popover with Reduce Motion off | the glass material |
| MAC-30.1 | G26.9 | toolbar button | takes focus (Tab) | with Full Keyboard Access (mode 2) Tab cycles text field, toolbar "First", "Second", text field, each with a ring (box 2 px out on 15, 3 px on 26); with mode 0 the toolbar buttons answer `canBecomeKeyView` NO and Tab stays on the text field; 15 and 26 | - | focus-rings `toolbar_table`; `runC_focus.txt` | new: only under Full Keyboard Access | `toolbar.button_takes_focus` |
| MAC-30.2 | G07.7 | focus ring | time-out | none: the ring unchanged at about 1, 5 and 10 s after the Tab (the push button with mode 2, the text field with mode 0), 15 and 26 | longer than 10 s | `ring_timeout` | refutes a time-out (backlog 2122) | `focus_ring` |
| MAC-30.3 | G24.4, G07.7 | table | focused, with a selected row | no ring drawn (`focusRingMaskBounds` 200 x 120, no ring pixels); the row's fill turns from #dcdcdc to #0064e1 (aqua) and from #464646 to #0059d1 (dark), 15 and 26 | - | `table_row_selected` | new: focus shows as the selection's colour | `list` focus |
| MAC-31.1 | G34.1, G34.4 | tooltip | panel, Reduce Transparency off | 26 aqua: fill #e0e0e0 to #dadada at alpha 0.90 to 0.91, square corners (radius fit 0.25), ink #3f3f3f, shadow strongest #00000049; 26 dark: #2b2b2b / #292929 at 0.82 to 0.86, radii 1.25 to 1.5, ink #ededed, shadow #0000008a; 15 aqua #d9d9d9 at 0.90, square, shadow #00000034; 15 dark #292929 at 0.82, radii 0.75 to 1.0, shadow #0000008b | the corners in dark (the outline inflates the fit) | 52053201519 events (reduceTransparency false, read back 0); `runC_tooltip-{15,26}.txt`; run 51618929382's (the image's Reduce Transparency) could not be solved | new | `tooltip` |
| MAC-31.2 | G34.3 | tooltip | greatest width | the long tip wraps at a panel 253 x 102 on 15 and 26, as in run 51618929382; tips 28 x 18, two lines 74 x 32 | a tip of one-letter words (run C did not add it) | the same | unchanged: still open | `tooltip.max_width` |
| MAC-32.1 | G01.6 | text field | spelling mark | the continuous check marks nothing in 5 s; `checkSpellingOfString` finds "brwon" at [10, 5] (language en); the mark drawn by `setSpellingState:range:` (read back 1): rows 21 to 23 (3 px, just under the glyphs), 39 px wide, 10 dots 3 px wide with 1 px gaps; aqua centre row #ff6c64 / #ff736b, edges #ffb2ae; dark #dc7b7b / #d37676, edges #814e4e; 15 and 26 the same | the mark under a real typing session | text `spelling`, capture `spelling-set`; `runC_spelling.txt` | new | `colors.spelling_error` |
| MAC-33.1 | G06.7, G15.18 | check box | check and uncheck | the frames that change, the press included (down about 3000 ms, up about 100 ms later): 15 on 100 to 183 ms, off 33 to 150; 26 on 83 to 367 ms, off 50 to 183; Reduce Motion on and off within the same spread | the mark's own motion apart from the press | motion, motion-reduce-motion-off; `runC_motion*.txt` | new: bounds only | `checkbox.check_reveal` |
| MAC-33.2 | G06.7, G17.5 | switch | thumb | 15: on 300 to 467 ms over 12 to 18 frames, off 283 to 350; 26: on 400 to 767 ms over 18 to 23 frames, off 200 to 467 (press included; Reduce Motion on and off) | the curve | the same | new: bounds only | `switch` thumb transition |
| MAC-33.3 | G06.7, G29.3 | segmented control | selection change | 2 to 4 frames, 33 to 200 ms (press included), 15 and 26 | a slide (none seen) | the same | new | `segmented_control` |
| MAC-33.4 | G35.4 | spinner | period | frames 33.3 ms apart, the drawing repeats after 800 ms; 119 to 120 frames over 3967 ms; 15 and 26, Reduce Motion on and off | - | the same | new | `spinner.timing` |
| MAC-33.5 | G35.4 | spinner | room (drawn beyond the control) | none: over every frame of the recording the drawing lies inside the 32 x 32 px frame (x and y 12 to 43 of the 56 px crop), 15 and 26, aqua and darkAqua | - | motion `spinner`; `runC_spinner_room.txt` | new: confirms `macos.md` row 78 (no larger room) | `spinner.room` |
| MAC-33.6 | G07.9 | focus ring | appear: the fifth 26 repeat | run 52059484392's focus-transition jobs (16 recordings): inside run A's ranges (26: first state +86 to +117 ms, static +286 to +317; 15: +75 to +100, +275 to +300); 26 now 40 recordings over 5 dispatches | - | `runC_focus_transition-52059484392.txt`, `runC_ft_digest.txt` | confirms RUNA-3.1 | `focus_ring` |
| MAC-34.1 | G26.6 | toolbar button | pressed, image only, not checked (macOS 34) | fill: 15 aqua #ececec rest, #dfdfdf hovered, #d2d2d2 pressed, icon #676767 to #3c3c3c pressed; 15 dark #343434, #414141, #4e4e4e, icon #aeaeae to #e5e5e5; 26 aqua #ffffff, #f2f2f2, #e6e6e6; 26 dark #252525, #393939, #484848 | - | controls `toolbar_states_sheet`, `clicked-toolbar_image.png`; `runC_toolbar_image.txt` | new: settles macOS 34 | `toolbar` button |
| MAC-34.2 | G24.11 | table, outline | defaults of a new one | `NSTableView new` and `NSOutlineView new`: `gridStyleMask` 0 (no grid), `usesAlternatingRowBackgroundColors` NO, style 0 (automatic), rowSizeStyle 0, intercellSpacing 17 x 0, rowHeight 24; 15 and 26 | - | controls `new_table_defaults` | new: grid and alternate rows off by default | `list.grid_shown`, `alternate_rows` |
| MAC-34.3 | G04.6 | scroll view | content scrolled under a toolbar (edge fade) | a full-size-content window with a toolbar: content insets 52 (15) and 66 (26) at the top; scrolling 37 pt changes the bar's pixels by at most 6 to 7 (15) and 13 (26) of 255 in a channel; under 15's bar a smooth gradient (row means 212 to 221 aqua, 65 to 75 dark), no stripes; under 26's the 8 pt stripes show as a soft wave of period 16 rows (row means 233 to 245 aqua and 27 to 40 dark, rising to 253 and 48 in the bar's last 9 rows); below the bar the stripes start at full contrast on the next row on both | the fade's exact profile | controls `scroll_edge`; `runC_scroll_edge.txt` | new: content under 26's bar shows blurred through it; no fade below the bar | `layout.scroll_edge_fade` |
| MAC-34.4 | G20.2, G20.5 | scroll bar | knob hovered and pressed | 15 legacy: the knob #c2c2c2 at rest to #7d7d7d (aqua), #6f6f6f to #989898 (dark), pressed as hovered; 15 overlay: hidden at rest, shown on hover; 26 legacy: no change hovered or pressed; 26 overlay: hidden at rest, shown on hover, pressed as hovered | - | controls `scroller_knob_*`; `runC_scroller.txt` | new: settles the hover look | `scrollbar` thumb |
| MAC-34.5 | G20.5 | scroll bar | the overlay knob's own colour | solved over black and white: 15 #6a6a6a at alpha 0.875 (aqua), #f8f8f8 at 0.576 (dark); 26 #000000 at 0.522, #ffffff at 0.569 | - | the same, `-over-black` / `-over-white` | new | `scrollbar.thumb_color` |
| MAC-35.1 | G46.1 | system windows | scale 2 | not on a runner: the images run at scale 1 with no way to set 2 for the system's own windows | - | - | no runner settles it: needs a Mac | - |
| MAC-35.2 | G05.6 | pointer | double-click distance | not on a runner: posted clicks never count as a double click even 0 pt apart (P10c), so the distance cannot be found by posting | - | - | no runner settles it: needs a Mac | - |
| MAC-35.3 | - | scroll view | trackpad scrolling (momentum, overscroll) | not on a runner: no trackpad; posted wheel events are line events only | - | - | no runner settles it: needs a Mac | - |
| MAC-35.4 | - | every part | macOS 12, 13, 14 | not on a runner for 12 and 13 (no image); 14 only as reads (MAC-15) | - | - | no runner settles it: needs a Mac | - |

### MAC-36 to MAC-49: run D (0.8.4)

Added 2026-12-27. Set-up: branch `v0.8.4-probes` (worktree `probes-runC`, branch `v0.8.4-probes-runC`), commit
ba7811f00 on 4853ff2d7 (the run D probe additions: a ticker flipped every 5 ms during the sheet recordings; the
striped captures repeated 1 s and 3 s later; the combo box list over the parent's painted content and the icon menu's
views; tool tips of one-letter words, near the screen's right and bottom edges; 188 grabs of the indeterminate bar
16 ms apart; the incremental find highlight drawn by `NSTextFinder`; the reads pass's intrinsic-size cases, a field
160 pt wide, an `NSBox` alone and 24 stacked, a focused field's caret with Latin and Hebrew text; the window pass's
margin 100 pt and four explicit toolbar display modes; the interaction pass's half-shown row and a slider on 0 to
1000; the workflow's `window-desktop2` pass). Run 52070988181 (head ba7811f00, 2026-12-27; dialogs,
dialogs-reduce-motion-off, dialogs-rt-on, events, menus, text, reads, reads-rtl, window, window-desktop2, controls,
interaction on macos-15 and macos-26). Six jobs were cancelled unstarted for want of a runner ("The job was not
acquired by Runner of type hosted even after multiple attempts": 15 reads-rtl, window, window-desktop2; 26 controls,
dialogs, text) and rerun once (attempt 2): all six green. Images macOS 15.8.3 and 26.7.3, scale 1, Reduce
Transparency and Reduce Motion on in the image; the passes set them as run C's did (reduceTransparency false, read
back 0, unless `-rt-on`; `-reduce-motion-off` writes reduceMotion false). Artifacts in
`runs/52070988181/os-probe-macos-<v>-<pass>/`. `tools/runD_all.sh` runs every `tools/runD_*.py` reading below (with
`runC_sheet_motion.py` on run D's recordings) into a folder: run twice to `out/runD-run1/` and `out/runD-run2/`,
identical (`diff -r`).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-36.1 | - | sheet recording | why 3 of run C's 26 recordings hung | without a ticker, 26's recordings (runs 52053201519, 52059484392) ran 6.4 to 25.4 s against the 6 s limit (`-V6`), three killed with no file, the rest 51 to 83 frames; 15's ended at 6.1 to 6.3 s with 281 to 354 frames; with an 8 x 8 pt `NSBox` in the parent's corner flipped every 5 ms by a common-modes timer during the recording (504 to 630 flips), every one of run D's 12 recordings (dialogs, dialogs-reduce-motion-off, dialogs-rt-on; 15 and 26; aqua and dark) ended on its own with exit 0 at 6.1 to 7.1 s with 293 to 343 frames | why `screencapture -v` overruns on 26 when the screen changes little (inferred from the fix; one 26 recording without the ticker, rt-on, ended on time with 52 frames) | `runD_sheet_recording.txt`; the same tool on the run C artifacts | settled: the recorder fixed; the recordings below are whole | - |
| MAC-37.1 | G33.11, G06.7 | sheet | exit scale, Reduce Motion off, 26 | the sheet's outline (dips on row 212 and the centre column, `runD_sheet_scale.py`) shrinks about its centre from 0.996 to 0.923 of its rest size over 183 ms (aqua, 3067 to 3250 ms) and to 0.950 over 117 ms (dark, 3717 to 3833 ms), about 0.4 of the size a second, the width and the height alike, while it fades, then the outline is lost; run 52059484392: 0.992 to 0.923 (0.905 at depth 3) | the scale where the outline is lost (the last 50 to 70 ms of the fade) | dialogs-reduce-motion-off `sheet-motion-frames`; `runD_sheet_scale-52070988181.txt`, `runD_sheet_scale-52059484392*.txt` | new: the exit mirrors the entrance's scale (MAC-28.3) | `dialog.exit_transition` |
| MAC-37.2 | G33.11, G06.7, G06.1 | sheet | entrance curve, Reduce Motion off, 26 | the outline's scale per 16.7 ms frame: aqua 0.904 (1117 ms), 0.916, 0.939, 0.977, 1.011 (1267 and 1283 ms), at rest 1.000 from 1333 ms; dark 0.912 (1783), 0.923, 0.935, 0.950, 0.969, 0.992, 1.019 (1883), 1.011, 1.008, 1.004, 1.004, rest from 1967 ms; the overshoot of 1 to 2 % rules out every named cubic Bezier timing function (their values stay within 0 to 1): a spring or a keyed curve | the spring's parameters (too few frames: 6 to 11) | the same | new; the curve fitted: MAC-60.37; from the first frame with an outline, 100 to 150 ms to the peak and 184 to 216 ms to rest | `dialog.entrance_transition` |
| MAC-37.3 | G33.11, G06.7 | sheet | fade, Reduce Motion off, run D | `runC_sheet_motion.py` on run D's whole recordings: 15 sheet up 150 to 200 ms, down 217 to 267 ms, the parent's dimming up 233 to 283, down 250 to 267; 26 sheet up 183 to 233, down 250 to 300, dimming 233 up, 250 to 300 down | - | `runC_sheet_motion-52070988181.txt` | confirms MAC-28.2 and MAC-28.3 on recordings that were not cut short | `dialog.entrance_transition` |
| MAC-38.1 | G06.7, G17.5, G06.1 | switch | thumb curve, 15 | the thumb (on the crop's middle rows the longest run of columns within 14 of the lightest, the runs at the crop's edges left out) travels 15.5 to 17 px, 16 to 19 px wide; fitted p = f((t - t0) / D) over each move's frames (8 moves: on and off, aqua and dark, Reduce Motion on and off): Core Animation's default function (0.25, 0.1, 0.25, 1) fits best in 5, rms 0.016 to 0.048, D 268 to 338 ms; easeOut (0, 0, 0.58, 1) best in 2 and level in 1, rms 0.015 to 0.048, D 200 to 246 ms; linear 0.035 to 0.060, easeInEaseOut 0.032 to 0.077, easeIn 0.056 to 0.089 | a spring (not tried) | run C's motion and motion-reduce-motion-off `switch` recordings (52053201519, 52059484392); `runD_switch_curve.txt` | new; fitted again over 98 frames: MAC-60.39; a decelerating curve, the default timing or easeOut, about 200 to 340 ms | `switch` thumb transition |
| MAC-38.2 | G06.7, G17.5 | switch | thumb curve, 26 | not fitted: at the press the thumb widens from 19 to 20 px to 32 px (aqua) and in dark its face leaves the light run (1 px wide) while it moves, so the measure finds the travel in 1 to 5 frames only; the fits on them have rms 0.17 to 0.88 | the curve | the same | settled by MAC-60.40, a spring: it needed a measure of the glass thumb's edges (its outline), not its face | `switch` thumb transition |
| MAC-38.3 | G15.18, G22.15 | check box, menu | mark and menu fade curves | not fitted: the check box changes over 1 to 4 frames (MAC-33.1), the menu's fade is sampled every 20 to 30 ms by a second thread (MAC-23.3); neither gives enough points for a curve | the curves | - | the menu's close is settled by MAC-60.32; the check mark's is not: no runner recording here has the points; needs a recording of the mark alone at 60 Hz, or the layers' animations read (not a read the probe makes) | - |
| MAC-39.1 | §4.3 `MaterialSpec`, G32.1 | popover | stripes passed with Reduce Motion off, 26 (MAC-29.1) | the striped captures repeated 1 s and 3 s after the first are identical to it inside the frame (largest difference 0) in every panel and appearance; the 8 px component inside: 26 popover anchored at max x 19.3 (aqua) and 12.4 (dark), at min y 5.6 and 4.7, the sheet 3.8 and 1.5 (run C's values); 15 at most 4.7 | why the max-x popover passes more (the cause) | dialogs-reduce-motion-off `late`; `runD_stripes.txt` | settled in part: not an unfinished entrance, a steady state | `MaterialSpec` (popover) |
| MAC-40.1 | G28.8, G22.1 | combo box | the open list's panel | over the parent's painted content (the pair's Paint under the list): 15 aqua #d8d8d8 at alpha 0.776, dark #292929 at 0.729; 26 aqua #dadada at 0.776, dark #2a2a2a at 0.733 (the most frequent value, on 11263 to 12623 of 16699 to 17200 px) | - | menus `combo_box` (`region_inside_window_content`: true on 26; on 15 the region's right 7 px lie outside the parent); `runD_menus.txt` | new: as a menu's panel (MAC-23.5) | `combo_box` list |
| MAC-40.2 | G28.8, G22.2 | combo box | the open list's corners | bottom corners (the layer turned upside down; the top meets the field's focus ring): 15 aqua 9.5 px (rms 0.06), dark 10.5 (0.10, the 1 px outer line); 26 aqua 11.5 (0.11), dark 12.75 (0.17) | 15's right-hand corners (the region's right edge lies outside the parent there); the top corners | `runD_radii-menus-box.txt` | new | `combo_box` list |
| MAC-41.1 | G46.6, G11.3, G11.11 | window | desktop picture tinting | Solid Colors/Yellow.png set (read back; Reduce Transparency off; Black.png restored after) against the image's Black.png: 15 aqua title bar (top + 10) #fcf7ed / #fcf8ed against #ececec, content #f6f3ea against #eaeaea, not key #f0ede5 / #f1ede5 against #e4e4e4 (largest difference 12 to 16); 15 dark title bar #464136 against #343434, content #3d3626 / #3e3726 against #242424 (25 to 26); 26 aqua #ffffff unchanged (0); 26 dark #352e1d (plain, tab group) and #342d1d (toolbar cases) against #1b1b1b, title bar and content, key and not key (25 to 26) | the tint's rule (one other picture only) | window-desktop2 against window (run D); `runD_desktop2-{15,26}.txt` | new: the window fill follows the desktop picture on 15 (light and dark) and on 26 in dark; 26 light stays white | `window` fill (tinting) |
| MAC-42.1 | G34.3 | tooltip | greatest width | a tip of "a " repeated to 300 characters: panel 263 x 88, ink 247 pt wide, insets 6 and 10 (aqua; 15 and 26 the same); the long sentence: panel 253 x 102, ink 236; so the text wraps at a width of at least 247 pt and less than 247 pt plus one "a " advance | the advance of "a " (not measured) | events `tool_tips.letters`; `runD_tooltip.txt` | measured: about 247 pt (FM r71's value to compare) | `tooltip.max_width` |
| MAC-42.2 | G34.7 | tooltip | placement near the screen's edges | the cursor 10 pt inside the right edge (x 1014): the tip moves left to 770..1023, 1 pt inside the 1024 pt screen, top 19 pt below the cursor; the cursor 10 pt above the visible frame's bottom: the tip flips above the cursor (its bottom 17 pt above, its left at the cursor), 15 and 26, aqua and dark | - | events `tool_tips.edges`; `runD_tooltip.txt` | new | `tooltip` position |
| MAC-43.1 | G11.8, G09.1 | window | shadow with a 100 pt margin | the layer's alpha out from the body (alpha 0.99 or more) along the middle column and row, key windows: reach (the last pixel of alpha 1/255 or more) top 30 to 33 px, bottom 66 to 72, left and right 46 to 54, all inside the 100 px margin; alpha at 2, 16 and 32 px: aqua top 0.06 to 0.08, 0.02 to 0.03, 0; bottom 0.31 to 0.33, 0.21 to 0.23, 0.09 to 0.10; sides 0.18 to 0.20, 0.08 to 0.09, 0.02 to 0.03; dark top 0.10 to 0.14, 0.02 to 0.04, 0 to 0.01; bottom 0.55 to 0.57, 0.38 to 0.40, 0.17 to 0.18; sides 0.32 to 0.35, 0.15 to 0.17, 0.03 to 0.05; 15 and 26 within these, every case | a blur model fitted to the profile | window (run D); `runD_window_margin.txt` | new: run C's 40 px margin cut the bottom and the sides | `window` shadow |
| MAC-43.2 | G11.1, G04.15 | window | dark corner radius (the outer line's contour) | on the outermost contour with the shadow beside it subtracted (`runD_radii.py`): dark 15 11.25 to 11.5 px against light 10.0, dark 26 17.75 (plain, expanded, tab group), 21.5 to 21.75 (compact), 27.75 (unified, separators) against light 17.0, 21.0 and 27.0 to 27.25; the dark contour lies 1 px outside the light body's (edge rows 39 and 40), so the dark outline follows the light corner 1 px out (r + 1 within 0.5 px); 26's fits rms 0.37 to 0.83 (not circles), 15's 0.10 to 0.13 | 26's curve shape (G04.15) | run 51695951352 window layers; `runD_radii-window.txt` | measured: the dark radius is the light one; the outline adds 1 px | `window` corners |
| MAC-43.3 | G26.2, G11.6, G26.7 | toolbar | display mode set explicitly | `setDisplayMode:` before `setToolbar:` does not hold: every case reads `displayMode` 2 (iconOnly), `iconAndLabel` set included, except the first toolbar the process makes (aqua `toolbar_unified`, read 1, iconAndLabel); all the toolbars share one identifier; on 26 that first window's title bar is 66 pt against 52 for every later unified one (runs 51618929382 and 51695951352 the same: aqua 66, dark 52, in that order), on 15 52 for both, and the aqua unified mode cases' title bars differ from that first one's only at the item (165 to 196 px at x 435 to 460, y 15 to 30 from the window's top left); every other mode case's title bar equals its base case's (0 px differ), 15 and 26 | why the mode changes after the first toolbar (a shared identifier synchronises the toolbars, not verified); the look of iconAndLabel apart from the first case | window `toolbar_displayMode_raw`; `runD_window_margin.txt` | new: 26's 66 pt unified title bar is the iconAndLabel mode, 52 pt iconOnly | `toolbar` height per display mode |
| MAC-44.1 | G46.3, G22.2, G33.2 | menu, alert, sheet | corner radius with Increase Contrast | the black contrast line's contour (edge row 39, every case): 15 menu 6.75 to 7.0 px, alert and sheet 11.25; 26 menu 13.25 to 13.5, alert and sheet 27.5 to 27.75; the base panels' bodies (edge row 40 light; 39 dark, its outer line): 15 menu 5.0 to 5.75 (light), 6.5 (dark), alert 9.25 / 10.25, sheet 10.0 / 11.0; 26 menu 12.25 to 12.5 / 13.25, alert 26.5 to 26.75 / 26.5, sheet 26.5 to 27.0 / 27.0; the contrast line lies 1 px outside the light body, on the dark one's outer line, and its radius is the body's plus 0 to 2 px | - | run A (51930202540) menus-contrast and dialogs-contrast against 51695951352 menus and 51709888734 / 51712932105 dialogs; `runD_radii-contrast.txt` | measured: Increase Contrast keeps the corner and draws its line 1 px out | `menu`, `dialog` corners (contrast) |
| MAC-44.2 | G39.1 | group box (`NSBox` primary) | corner radius | `cornerRadius` reads 0 and `borderWidth` 1 on both; one box's fill is black at alpha 8/255, 24 stacked give 136 (1 - (1 - 8/255)^24 = 0.53); the stack's outline fitted: 15 1x 4.75 px aqua (rms 0.05), 4.5 dark (0.07), 2x 9.0 and 8.25 px (rms 0.32 to 0.38); 26 1x 12.0 px (rms 0.14), 2x 24.5 px (12.25 pt, rms 0.44), aqua and dark alike | why `cornerRadius` reads 0 (the drawn radius is AppKit's own) | reads `box_stack`, `controls/<app>-box-stack-<scale>.png`; `runD_radii-menus-box.txt` | new: 15 about 4.5 to 4.75 pt, 26 about 12 pt | `group_box` corners |
| MAC-44.3 | G04.14, G12.9 | push button | radius per control size, 15 | not measured: the 15 push and box renders at 2x are the 1x artwork drawn in 2 px pairs, so a circle fit on them measures the 1x pixel steps, not a radius (the fit gave 6.5 px for regular, not a usable value) | each size's radius | run 51618929382 reads renders | not settled: needs on-screen captures over black and white at each size (a probe change) | `button` radius per size |
| MAC-45.1 | G17.1, G28.9, G18.1, G13.6 | switch, combo box, slider, text field | size at their intrinsic size | sized to `intrinsicContentSize` (the slider and combo box 120 pt wide): 15 switch 26 x 15 (mini), 32 x 18 (small), 38 x 22 (regular, large), drawn edge to edge; combo box height 13, 16, 20, 20, drawn 2 pt taller (from 1 above); slider height 13, 16, 20, 20, drawn 116 of 120 pt (2 pt inset each end); field 15, 19, 21, 21 high, 160 pt wide drawn the whole width; 26 regular: switch 54 x 24, combo box 120 x 24 drawn 122 x 26, slider 120 x 16, field 24 high drawn 26 | - | reads `*_intrinsic`, `text_field_wide`; `runD_reads.txt` | new: the renders run C's `sizeToFit` cases left unsized | `switch`, `combo_box`, `slider`, `input` sizes |
| MAC-45.2 | G46.9, G13.9 | text field | text and caret with right-to-left | a field 160 pt wide, focused, the caret at the text's end: "Item" and Hebrew "אבג" are both drawn from the field's left (15 x 5, 26 x 7) with alignment natural (0), base writing direction natural (-1), under left-to-right and under reads-rtl's right-to-left (`userInterfaceLayoutDirection` 1, `-NSForceRightToLeftWritingDirection YES`) alike; the caret after "Item" at its right end (15 x 29 to 31, 26 x 31 to 33), for the Hebrew text at its left end (15 x 3 to 4, 26 x 5 to 6: the logical end of right-to-left text) | the alignment of a right-aligned or explicitly right-to-left field | reads and reads-rtl `text_field_caret`; `runD_caret.txt` | new: natural alignment stays left even under the right-to-left layout | `input` alignment (RTL) |
| MAC-45.3 | G46.9, G12.14 | push button | title in both directions, 15 and 26 | the reads-rtl renders against the reads renders: 26 every size identical; 15 mini identical, small, regular and large differ by the title alone, at 2x a shift of 1 px leaves 0 px, at 1x the title is re-rendered at a sub-pixel offset (203 to 269 px left after the best shift); the bezel identical | - | run D reads and reads-rtl; `runD_push_rtl-{15,26}-52070988181.txt` (run 51618929382 the same) | new: the button is not mirrored; 15's title moves by about 1 px | `button` (RTL) |
| MAC-46.1 | G22.7 | menu | item icon view | an item given a 16 x 16 pt image: 15 `_NSMenuItemImageView` 17 x 16 pt at x 14, 3 pt below its 22 pt row's top, the image 16 x 16, its label at x 35 while the other items' labels start at x 12; 26 the view 14 x 14 pt at x 16, 5 pt below its 24 pt row's top, the image read back 14 x 14, every item's label at x 34 (the icon column kept for all) | - | menus `icon.app_menu_windows`; `runD_menus.txt` | new: 26 draws the icon at 14 pt | `menu.icon_size`, icon gap |
| MAC-47.1 | G01.5 | text | find highlight (incremental match) | `NSTextFinder drawIncrementalMatchHighlightInRect:` into a transparent bitmap: a plain #ffff00 opaque rectangle exactly filling the rect, no rounding and no outline, at 1x and 2x, aqua and dark alike, 15 and 26 | the find bar's own highlight on a text view (needs `performTextFinderAction:`, see MAC-47.2) | text `match_highlight`; `runD_match.txt` | new: settles the incremental match highlight only | `colors.find_highlight` |
| MAC-47.2 | G01.5 | text | the find bar's steady highlight | not run: showing the find bar needs `performTextFinderAction:` or a menu item's action sent to the text view, a call that acts on the app, beyond the read-only FFI the probe may use | the steady highlight | - | not settled: needs approval for an acting call in the probe | `colors.find_highlight` |
| MAC-47.3 | G13.12 | text field | Cmd-A with a main menu | not run: a main menu whose item sends `selectAll:` needs `NSMenuItem initWithTitle:action:keyEquivalent:` (unsafe in objc2-app-kit: it names an action selector), beyond the read-only FFI the probe may use | whether Cmd-A selects all through the menu | - | not settled: needs approval for that call | `input.interaction` |
| MAC-48.1 | G05.11, G24.13 | list, sidebar | a click on a half-shown row | the clip view scrolled down by half a row (to y 12; visible 12 to 142); a click on row 5 (130 to 154) selects it and scrolls the clip to y 24 (the row whole), the scroll seen 443 to 662 ms after the click was posted; list and sidebar alike, 15 and 26 | the wait apart from the scroll's own motion (one sample of the clip's origin per change) | interaction `click_half_hidden_row`; `runD_interaction.txt` | new: the row is scrolled whole after about 0.45 to 0.65 s | `list` row reveal |
| MAC-48.2 | - | slider | keys on 0 to 1000 | from 10: Right and Option-Right give 60 (a step of 50, 5 % of the range); Page Up gives 1000; Page Down from 500 gives 0; 15 and 26 (run C on 0 to 100: Right 55 from 50, Page Up 100) | - | interaction `slider_keys.range_0_to_1000`; `runD_interaction.txt` | new: an arrow moves 5 % of the range, the page keys go to the ends | `slider` keys |
| MAC-49.1 | G19.6 | progress bar | indeterminate: period and motion | 188 grabs of the bar (150 pt wide) about 16 ms apart (8 to 76) over 3 s, the drawn part's ends followed on its middle row: 15: a segment about 40 px long (38 to 53) slides from one end to the other, squeezing to 6 px at each end where it rests about 150 to 200 ms, each way about 1.33 s, so a period of about 2.67 s (the edges repeat best at a shift of 2670 to 2678 ms, rms 1.6 to 2.0 px); 26: the filled part grows from one end to the full width, then shrinks into the other end, rests there as a 4 px dot about 95 to 150 ms, then the same from that end, a period of about 1.90 s (best shift 1900 to 1904 ms; the dot at the right end at 770 ms and again at 2675 ms); aqua and dark alike | stripes (none drawn) | controls `indeterminate_bar` (`controls_more/bar-indeterminate-NNN.png`); `runD_bar.txt` | new | `progress_bar` indeterminate motion |

### MAC-50 to MAC-56: run E (0.8.4)

Added 2027-01-01. Runs, in `runs/<run id>/`, branch `v0.8.4-probes`:

- 53052267363 (macOS 15.8.3 24H241 and 26.7.3 25G342): passes `accents`, `events-rt-on`, and `settings` without its
  toolbar button shapes (that run's script did not read the pane).
- 53055070374 (the same two images): pass `settings` whole.
- 52070988181 (2026-12-27, the same two systems): pass `controls`, read again for RM1's three limits.
- 53059862067 (macOS 27.0.1 26A434, image `xcode-27`): passes `accents`, `settings`, `events-rt-on`; 53068466399 (the
  same image): `events-rt-on` again.

All captures: backing scale 1, so 1 pixel is 1 pt. Reduce Transparency is off in `accents`, `settings` and `controls`
(read back 0, and `accessibilityDisplayShouldReduceTransparency = false` in each probe.toml), on in `events-rt-on`
(read back 1); Reduce Motion is on, as the images have it; Increase Contrast is off. A colour `#rrggbbaa` is a layer:
straight colour and alpha solved from the captures over black and over white. Coordinates are from the control's or the
window's top left. Nothing here is fitted. Each setting was written with `defaults write`, read back with
`defaults read`, and the images' values restored and read back at the step's end (`settings.txt`); the toolbar button
shapes were switched on and off in System Settings itself.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-50.1 | RM7 | the accent | reported `controlAccentColor` per `AppleAccentColor` | the same on 15 and 26; aqua / dark: absent (multicolour) #007aff / #007aff; -1 graphite #989898 / #8c8c8c; 0 red #e0383e / #ff5257; 1 orange #f7821b / #f7821b; 2 yellow #ffc726 / #ffc600; 3 green #62ba46 / #62ba46; 4 blue #007aff / #007aff; 5 purple #953d96 / #a550a7; 6 pink #f74f9e / #f74f9e | graphite with `AppleAquaColorVariant` written too (not verified whether System Settings writes it) | 53052267363 accents, `accents.tsv` and each `probe.toml` `[macos.environment.accent.*]`; the key read back by `defaults` and by the probe's process | measured; no two of the eight written values are reported alike | accent |
| MAC-50.2 | RM7 | multicolour | against blue | no control differs in any capture, 15 and 26, aqua and dark; `controlAccentColor` the same | an application that names its own accent (the probe names none) | the same; `out/runE_same.txt` | measured: multicolour is blue here | accent |
| MAC-50.3 | RM7 | the parts under each accent | painted colours | the tables below; every pixel column in [macos-run-e-accents.toml](macos-run-e-accents.toml) | another wallpaper (the window's background is opaque here) | 53052267363 accents, `<accent>/<appearance>/specimens/{normal,highlighted,clicked-*}-layer.png`, `menu-key-w0-layer.png`; `tools/runE_accents.py`, `tools/runE_table.py` | measured | the accent's fills |
| MAC-50.4 | RM7 | the parts that hold no accent | which | 15: the selected segment, a toolbar button switched on, the disabled check box and radio button (on), the disabled slider's filled part. 26: the pop-up button's arrows, the disabled slider's filled part; there the selected segment, the toolbar button switched on and the disabled check box and radio button do hold it | - | the same | measured | the same |
| MAC-50.5 | RM7 | graphite, 15 dark | fills | not grey but white layers: default button, check box and radio button #ffffff80, switch #ffffff83, slider and progress bar #ffffff8d, pop-up cell #ffffffa0; pressed: #ffffff9e, switch #ffffffa1. 15 aqua and 26 paint opaque greys | - | the same | measured | the accent's fills, graphite |
| MAC-50.6 | RM7 | graphite | focus ring | aqua: nearly opaque, #98989df9 outermost (the other accents: about 0.49 alpha); dark: #c3c3c37c to #c7c7c785, as translucent as the other accents'; 15 and 26 | - | the same, `focus_ring.row` | measured | `focus_ring.color` |
| MAC-50.7 | RM7, backlog 5821, 5863 | highlight colour of its own | `AppleHighlightColor` "1.000000 0.733333 0.721569 Red", accent absent | only the text field differs (the selected text's ground, #f6c4c5 aqua, #8b5759 dark: the values the red accent gives, not the #ffbbb8 written); of the NSColors `selectedTextBackgroundColor`, `selectedControlColor` (the same two values), `textInsertionPointColor` and the text view's (#e0383e, #ff5257); every accented control and the menu's row stay blue; 15 and 26 | the other highlight colours; an "Other" colour without a name | the same, `highlight-red/`; `out/runE_same.txt` | measured | selection, caret |
| MAC-50.8 | RM7, backlog 5821 | the NSColors that follow the accent | selection, selection of text, focus ring, caret | every one of them under each start in [macos-run-e-nscolors.toml](macos-run-e-nscolors.toml); 15, 26 and 27 report the same values; the focus ring has alpha 7f but for graphite in aqua, which is an opaque #99999e; in blue, aqua / dark: `selectedContentBackgroundColor` #0064e1 / #0059d1, `selectedTextBackgroundColor` #b3d7ff / #3f638b, `keyboardFocusIndicatorColor` #0067f47f / #1aa9ff7f | the same under Increase Contrast | 53052267363 and 53059862067 accents, each `probe.toml`, `[macos.button_pass.specimens.colors.<appearance>]`; read on 2027-01-01 for the fit | measured | `roles.selection`, `roles.text_selection`, `roles.focus_ring`, `roles.caret` |
| MAC-50.9 | backlog 5863 | a push button switched on (toggle), 15 | its fill | the gradient of the default button beside it, at most 2 of 255 away in any row but the first and the last: aqua and dark, at rest and pressed, under the default accent and the red one. In a window that is not key, default accent: #e5e5e5 aqua, #ffffff80 dark, pressed about #d6d6d6 and #ffffff9e. Disabled, no accent: #e5e5e580 aqua, #ffffff40 dark, one colour. The label: white aqua at rest, white of about alpha d8 dark and pressed. The shadow of the default button and of the toggle is not the plain button's: aqua a blue glow, #0071ff09 above, #007bff38 then #0066e50a below, #0080ff10 at the sides; dark black at 1b above, 33 then 07 below, 20 at the sides (not fitted); disabled, the plain disabled button's. Against run E the blue dark button reads otherwise there: #1769e6 to #145fcd, pressed from #249ff4, run E (15.8.3) #177ae4 to #146ecd, pressed from #247bf3; the cause is not known | the other accents; macOS 12 to 14 | run 41006842699 (macOS 15.7.9), commit 4ee2b529, `docs/evidence/os-probe/2026-10-30-run-41006842699/os-probe-macos-15/button-pass{,-accent-red,-not-key}/`, `regular-toggle_on` and the default button; read on 2027-01-01 | measured: the default button's gradient | `button.body(CHECKED)` (macos-monterey) |
| MAC-51.1 | L193 | slider, pressed, 15 | the filled part | unchanged by the press: 0 of 1904 pixels left of the knob differ, aqua and dark (rows #0a7ef8, #0a82ff, #0a82ff, #0a7ffa; dark #177be5 four times); the same under all nine accents. 26 for comparison: aqua #0077f9 to #006be1, dark #067dff to #1e8aff | macOS 12 to 14 | 52070988181 controls, `controls/{normal,clicked-slider_knob}-layer.png`; `out/runE_rm1-run1.txt`; 53052267363 accents | settles L193 for 15: no pressed colour | `slider_fill_pressed` |
| MAC-51.2 | L199 | segment, pressed (the middle one, not selected), 15 | its sides and edges | aqua: fill #f0f0f0; left separator column #00000037 (at rest #00000023), right #00000023 then #0000000f (at rest #00000026, #0000000d); above the fill #00000002, #00000027; below it #00000050, #00000009. Dark: fill #ffffff64 (at rest #ffffff0d); left #35353535 (at rest #5a5a5a22), right #5a5a5a22 (at rest #36363634); top rows #7c7c7c48, #ebebeb72, #fafafa66; bottom #92929260, #00000006 | macOS 12 to 14; an outer segment | 52070988181 controls, `controls/clicked-segment-layer.png`; `out/runE_rm1-run1.txt` | settles L199 for 15 | `segment_edge` |
| MAC-51.3 | L195 | toolbar button, 26 | rim over other backgrounds | it follows what lies under the glass, so it is no fixed layer. Dark at rest, body / left rim / top two rows: over the window #1a1a1a / #2f2f2f / #2a2a2a, #242424; over black #131313 / #252525 / #141414, #1b1b1b; over #808080 #585858 / #7a7a7a / #8a8a8a, #686868; over white #fdfdfd / #ffffff / #fefefe, #ffffff. Aqua: over the window and over white #fdfdfd / #ffffff; over #808080 #cccccc / #e1e1e1 / #b9b9b9, #dadada; over black as in dark. Hovered and pressed in the output | a moving or patterned background | 52070988181 controls, `controls_toolbar/<state>{,-over-black,-over-grey,-over-white}.png` (content under a transparent title bar); `out/runE_rm1-run1.txt` | measured: one value per background only | `toolbar_button_rest` (macos-tahoe) |
| MAC-52.1 | RM1's rest, G34.1, G34.4 | tooltip, Reduce Transparency on | panel | opaque, the same on 15 and 26: aqua #f6f6f6, square corners (radius fit 0.25), text #4a4a4a; dark #383838 with two lines inside its edge, #565656 then #3e3e3e, text #ebebeb, radius fit 2.0 (rms 0.47: the two lines disturb the fit). Shadow strongest: 15 #00000035 / #0000008c, 26 #00000049 / #0000008a | the corners in dark; the dark text's colour. **Derived** (2027-01-01) from the strongest pixels above: light, controlTextColor (black at 216 of 255, composited #262626 over the panel) would show a coverage of (246 - 74) / (246 - 37.6) = 0.825, the 0.830 of the 15 key title (F2W-3.4), so the ink would fit #000000d8 on both; an error of one level in the ink moves the coverage by 0.005. Dark, white at 216 of 255 gives at most #e1e1e1 over #383838, darker than the #ebebeb read, so controlTextColor is refuted; the colour is not derived, as no coverage is known for it: the 0.721 of the dark key title would need 304 of 255, and white itself a coverage of 0.90. **Corrected on 26 (2027-01-02, run 53225646206, MAC-62.1):** read from a tip of full blocks the ink is #000000b2 in light and #ffffffe5 in dark, which over these panels give exactly the #4a4a4a and the #ebebeb above: those pixels were wholly covered, and the coverage of 0.825 does not hold here. 15 was not read so; its strongest pixels are the same | 53052267363 events-rt-on, `tool_tips`; `tools/runC_tooltip.py`, `out/runE_tooltip-{15,26}.txt`; with it off: MAC-31.1 | new | `tooltip` (reduced transparency) |
| MAC-52.2 | the same | tooltip, Reduce Transparency on | sizes | as with it off: 28 x 18, two lines 74 x 32, the long tip 253 x 102, one-letter words 263 x 88 | - | the same | unchanged | `tooltip` |
| MAC-53.1 | RM8, backlog 5923 | differentiate without colour | what it changes | the switches only: a bar in the switch that is on, a ring in the one that is off. Of the other controls, the toolbar, the menu's fills and the `NSColor`s nothing follows it, 15 and 26, aqua and dark, pressed controls too (left out as noise: at most 8 of 255 levels in one pixel of the progress bar, 4 in a toolbar symbol, 5 in the menu's layer, all seen in the button shapes' start too; and `scrubberTexturedBackgroundColor`, a pattern image whose printed address changes at each start) | controls the specimens lack (tabs, tables, a level indicator) | 53055070374 settings, `baseline/` against `differentiate-without-color/` (`accessibilityDisplayShouldDifferentiateWithoutColor = true`); `tools/runE_settings.py`, `out/runE_settings-{15,26}.txt` | measured | switch marks |
| MAC-53.2 | RM8 | switch on, the bar | place and colour | 15 (frame 42 x 25): x 12, y 9 to 14, 1 x 6 pt, #ffffff aqua and dark; none when disabled. 26 (54 x 24): x 11 to 12, y 8 to 15, 2 x 8 pt with soft ends, #fcfcfc; drawn when disabled too, its middle rows opaque. Corrected at scale 2 on 26: #ffffff and, in dark, #fefefe (MAC-63.8, run 53228675521, 2027-01-02) | - | the same; `tools/runE_marks.py`, `out/runE_marks-{15,26}.txt` | measured | switch marks |
| MAC-53.3 | RM8 | switch off, the ring | place and colour | 6 x 6 pt; 15: x 26 to 31, y 9 to 14; 26: x 39 to 44, y 9 to 14; the darkest pixels over the track's own layer: 15 #00000064 on #0000001a (aqua), #ffffff65 on #ffffff1a (dark); 26 #00000058 on #0000001c (aqua), #f6f6f654 on #e4e4e41c (dark) | the line's width (under 2 px at scale 1); a disabled switch that is off (26: the line 1.5, #00000042 / #ffffff3f, disabled the same, MAC-63.8, run 53228675521, 2027-01-02) | the same | measured | switch marks |
| MAC-54.1 | RM8, L194 | toolbar button shapes | the user default | `com.apple.universalaccess`, key `showToolbarButtonShapes`, 1 when on, absent before; the switch "Show toolbar button shapes" in System Settings, Accessibility, Display; 15 and 26 | the key read from an application; `defaults write` of the key (not tried); AppKit's headers name no call for it | 53055070374 settings, `defaults-diff.txt` (the defaults before and after the press), `display-pane-pressed.txt`, `sdk-names.txt` | measured | the setting's flag |
| MAC-54.2 | RM8, L194 | toolbar button shapes on, 15 | what it changes | the image-only toolbar button (`NSBezelStyleToolbar`) gets the 1 pt outline that a titled one has at rest without it: #dfdfdf on #ececec (aqua), #414141 on #343434 (dark), x 1 to 40, y 1 to 22 of its 42 x 25 frame, no fill. The titled button's outline moves by one level (#dfdfdf to #e0e0e0). Two `NSToolbarItem`s with an image and no view (`isBordered` NO and YES) get none | hovered | 53055070374 settings, `toolbar-button-shapes/`; `out/runE_settings-15.txt`, `out/runE_marks-15.txt` | measured | `toolbar_button_rest` |
| MAC-54.3 | RM8, L194 | toolbar button shapes on, 26 | what it changes | nothing in the sheet: no toolbar button or item differs at rest; an item with `isBordered` NO stays without a shape | an application built another way; hovered | the same, `out/runE_settings-26.txt` | measured: no visible effect here | - |
| MAC-55.1 | RM8 | bold text | whether macOS has it | no such switch in Accessibility, Display on 15 or 26 (the pane's text part has the text or menu bar size and "Prefer horizontal text"), and AppKit's headers (SDK 15.5 and 26.5) name no such setting; the only name with "BoldText" is a rotor type for assistive programs | the other panes of System Settings (not listed) | 53055070374 settings, `display-pane.txt`, `display-pane.png`, `sdk-names.txt` | measured: none found | the flag's documentation |
| MAC-56.1 | RM7 | macOS 27: the accent | reported `controlAccentColor`; multicolour; highlight colour | the same values as on 15 and 26 for every `AppleAccentColor`; multicolour pixel for pixel as blue; the highlight colour changes the text field alone, as in MAC-50.7 | as MAC-50.1 | 53059862067 accents, `accents.tsv`; `out/runE_same.txt` | measured | accent |
| MAC-56.2 | RM7 | macOS 27: the parts under each accent | against 26 | the fills of the enabled parts at rest within 1 level per channel of 26's (the switch 2), the default button, the progress bar and the toolbar buttons the same. Different: the menu's highlighted row is the reported accent, opaque (26: a layer at alpha bf); the disabled check box and radio button (on) hold no accent (#00000013 aqua, #ffffff13 dark; 26: the accent at alpha 70); the disabled switch's alpha is b4 (26: 71); the pressed toolbar button is less changed (blue #0066eb aqua, #148eff dark; 26: #0061e6, #239dff) | - | 53059862067 accents; `out/runE_accents-{26,27}.txt`; the tables below | measured | the accent's fills, 27 |
| MAC-56.3 | RM8 | macOS 27: differentiate without colour | the marks | the switches only, at 26's places and sizes (MAC-53.2, MAC-53.3); the disabled switch's bar too | as MAC-53.1 | 53059862067 settings; `out/runE_settings-27.txt`, `out/runE_marks-27.txt` | measured | switch marks |
| MAC-56.4 | RM8, L194 | macOS 27: toolbar button shapes | whether it is there | no: the Display pane has no "Show toolbar button shapes"; it has "Show borders" (identifier `AX_SHOW_BORDERS`), which 15 and 26 have not | what "Show borders" writes and draws (not pressed; whether it replaces the other is not verified) | 53059862067 settings, `display-pane.txt` | open | the setting's flag, 27 |
| MAC-56.5 | RM8 | macOS 27: bold text | whether it has it | no such switch in the Display pane, no name in AppKit's headers (SDK 27.0) | the other panes | 53059862067 settings, `display-pane.txt`, `sdk-names.txt` | measured: none found | the flag's documentation |
| MAC-56.6 | RM1's rest | macOS 27: tooltip, Reduce Transparency on | panel | aqua: opaque #f6f6f6, text #4a4a4a, round corners (radius fit 4.75, rms 0.06; 26: square), 2 pt higher than on 15 and 26: 28 x 20, two lines 74 x 34, the long tip 253 x 104, one-letter words 263 x 90; shadow strongest #00000049 | dark: in both runs no tool tip window showed within 8000 ms over any of the buttons, while aqua's did; the cause is not known. With Reduce Transparency off the dark tips showed (run 53051111562 events) | 53059862067 and 53068466399 events-rt-on; `out/runE_tooltip-27.txt` | aqua measured twice alike; dark open | `tooltip` (reduced transparency), 27 |

#### The painted colours per accent (MAC-50.3)

One line per part, one column per accent; `a..b` are the top and the bottom of the part (the second and the last pixel but
one of a column the label, mark or knob does not reach); eight digits hold an alpha below ff. `focus_ring` lists the
translucent pixels of one row across the field's left edge, outside first. `selected_text` is the ground as drawn over the
field. `menu_row_highlighted` is the row's layer over the desktop. The full columns are in [macos-run-e-accents.toml](macos-run-e-accents.toml).

##### macos-15 aqua

| part | multicolour | graphite | red | orange | yellow | green | blue | purple | pink | highlight-red |
|---|---|---|---|---|---|---|---|---|---|---|
| controlAccentColor | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| default_button | 2790ff..037bfe | 8d8d8d..7d7d7d | e13b41..db1b20 | f7821d..f56e00 | f2bd20..f0b300 | 59b93b..3dad1a | 2790ff..037bfe | ad37b0..a016a3 | ed66a4..ea4d95 | 2790ff..037bfe |
| push_button | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff |
| checkbox_on | 248eff..087eff | 8c8c8c..7f7f7f | e0383e..dd1e25 | f77f1a..f66f00 | f2bb1d..f1b300 | 57b738..41ae1f | 248eff..087eff | ac33af..a219a5 | ed63a3..ec4f98 | 248eff..087eff |
| checkbox_mixed | 248eff..077eff | 8c8c8c..7f7f7f | e1383e..dc1e24 | f7801b..f57000 | f2bc1d..f0b400 | 57b738..40af1e | 248eff..077eff | ac33af..a119a5 | ed63a3..ea4f97 | 248eff..077eff |
| radio_on | 258ffe..077eff | 8c8c8c..7f7f7f | e1383e..dc1e25 | f7801a..f57000 | f3bc1c..f0b400 | 58b838..40af1e | 258ffe..077eff | ad34af..a119a5 | ee64a3..ea5097 | 258ffe..077eff |
| switch_on | 0279fa..248cfb | 7b7b7b..8a8a8a | d8191f..de363e | f06b00..f37d1b | ebaf00..eeb81d | 3caa19..57b438 | 0279fa..248cfb | 9d14a0..aa32ad | e54b92..ea61a1 | 0279fa..248cfb |
| slider_fill | 0a82ff | 969696 | dd2128 | f67100 | f0b402 | 43af21 | 0a82ff | a21ca6 | eb5199 | 0a82ff |
| progress_fill | 0a82ff | 969696 | dd2128..dd2027 | f57100 | f0b402 | 43af21 | 0a82ff | a21ca6 | eb5199..eb5198 | 0a82ff |
| segment_selected | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff | ffffff |
| popup_arrow_cell | 258eff..067dff | 8c8c8c..7e7e7e | e03940..dc1d24 | f6801c..f66f00 | f2bc1e..f0b300 | 57b83a..40ae1d | 258eff..067dff | ac34b0..a118a5 | ed64a4..eb4f97 | 258eff..067dff |
| checkbox_disabled_on | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 | e9e9e980..efefef80 |
| radio_disabled_on | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 | e7e7e780..f1f1f180 |
| switch_disabled_on | 0278fa81..248cfb81 | 7b7b7b81..88888881 | d61a1f82..dd373d81 | f16a0081..f37f1a81 | ebae0081..efb81e81 | 3ba91a82..57b43781 | 0278fa81..248cfb81 | 9c14a081..aa31ac81 | e64b9282..e963a081 | 0278fa81..248cfb81 |
| slider_disabled_fill | 0000000a | 0000000a | 0000000a | 0000000a | 0000000a | 0000000a | 0000000a | 0000000a | 0000000a | 0000000a |
| toolbar_toggle_on | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf |
| toolbar_image_on | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf | dfdfdf |
| default_button_pressed | 137cea..0067ea | 797979..696969 | cd272d..ca161a | e36e09..e16500 | dea90c..dda500 | 45a527..359f15 | 137cea..0067ea | 9a239c..931195 | d95290..d74487 | 137cea..0067ea |
| checkbox_on_pressed | 107aeb..016aeb | 787878..6b6b6b | cd242a..cb151b | e36b06..e36400 | dea709..dea400 | 43a324..379e16 | 107aeb..016aeb | 981f9b..941196 | d94f8f..d84488 | 107aeb..016aeb |
| checkbox_mixed_pressed | 107beb..006aeb | 787878..6b6b6b | cd242a..ca161b | e36c07..e16400 | dea709..dca500 | 43a324..359f16 | 107beb..006aeb | 981f9b..931195 | d94f8f..d74487 | 107beb..006aeb |
| radio_on_pressed | 117bea..006aeb | 787878..6b6b6b | cd242a..ca161b | e36c06..e16500 | dfa808..dda500 | 44a424..359f16 | 117bea..006aeb | 99209b..931196 | da508f..d74488 | 117bea..006aeb |
| toolbar_toggle_on_pressed | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 |
| toolbar_image_on_pressed | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 | b9b9b9 |
| slider_fill_pressed | 0a82ff | 969696 | dd2128 | f67100 | f0b402 | 43af21 | 0a82ff | a21ca6 | eb5199 | 0a82ff |
| switch_on_pressed | 0065e5..1178e7 | 676767..767676 | c61619..ca222a | de6300..df6907 | d9a200..dca409 | 349c15..43a024 | 0065e5..1178e7 | 901192..971f9a | d34384..d74e8e | 0065e5..1178e7 |
| segment_selected_pressed | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 | f0f0f0 |
| focus_ring | 0067f57c/0066f57f/005fe389 | 98989df9 | d421277c/d520267f/c51e2389 | ea6f007c/ed70007f/dc680089 | f3b90e7c/f3bb0e7f/e1ad0d89 | 4cab317c/4cab2e7f/479e2b89 | 0067f57c/0066f57f/005fe389 | 8427867c/8326857f/79237b89 | ec3a8e7c/ed388d7f/dc348289 | 0067f57c/0066f57f/005fe389 |
| selected_text | b3d7ff | e0e0e0 | f6c4c5 | fddabb | ffeebe | d0eac8 | b3d7ff | dfc5e0 | fdcbe2 | f6c4c5 |
| menu_row_highlighted | 0b82ffbf..0b83ffbd | a1a1a1d8..a0a0a0d2 | dc2028bf..e02229bc | f67100bf..f97300bd | f0b403bf..f2b603bd | 43af21bf..44b222bc | 0b82ffbf..0b83ffbd | a31ca6bf..a51ca8bd | eb5198bf..ed529abd | 0b82ffbf..0b83ffbd |

##### macos-15 darkAqua

| part | multicolour | graphite | red | orange | yellow | green | blue | purple | pink | highlight-red |
|---|---|---|---|---|---|---|---|---|---|---|
| controlAccentColor | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| default_button | 177ae4..156ecd | ffffff80 | ee4044..d63a3d | f47300..db6800 | eab004..d29f03 | 4bb22c..44a028 | 177ae4..156ecd | cc2ecb..b72ab6 | e64b91..ce4482 | 177ae4..156ecd |
| push_button | ffffff40 | ffffff40 | ffffff40 | ffffff40 | ffffff40 | ffffff40 | ffffff40 | ffffff40 | ffffff40 | ffffff40 |
| checkbox_on | 1768e4..1660d1 | ffffff80 | ec3f43..d93a3e | f27100..df6800 | e8ae04..d5a004 | 4baf2c..45a129 | 1768e4..1660d1 | ca2dc9..ba29b9 | e44a90..d24484 | 1768e4..1660d1 |
| checkbox_mixed | 1768e4..1460d0 | ffffff80 | ec3f44..d83a3e | f27200..dd6900 | e8ae04..d4a003 | 4baf2d..44a128 | 1768e4..1460d0 | ca2dc9..b92ab8 | e44a90..d04484 | 1768e4..1460d0 |
| radio_on | 1868e3..1560d1 | ffffff80 | ed3f43..d83a3e | f37200..de6900 | e8ae03..d4a004 | 4cb02c..44a129 | 1868e3..1560d1 | cb2dc8..b92ab9 | e44a8f..d04484 | 1868e3..1560d1 |
| switch_on | 1b63ce..1e6ce5 | ffffff83 | d63f42..ed4449 | dc6b07..f37507 | d2a10b..e9af0b | 49a22e..51b133 | 1b63ce..1e6ce5 | b92fb7..cc32cb | cf4885..e54e94 | 1b63ce..1e6ce5 |
| slider_fill | 177be5 | ffffff8d | ee4044 | f47300 | eab004 | 4cb12d | 177be5 | cc2ecb | e64b91 | 177be5 |
| progress_fill | 177be5 | ffffff8d | ee4044 | f47300 | e9b004 | 4bb22d..4bb12d | 177be5 | cc2ecb..cc2dcb | e64b91..e54b91 | 177be5 |
| segment_selected | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a | e3e3e35a |
| popup_arrow_cell | 1779e3..156fd0 | ffffffa0 | ec3f44..d93a3e | f27100..de6900 | e7ae05..d4a004 | 4baf2d..45a129 | 1779e3..156fd0 | ca2dca..b92ab9 | e44a91..d14484 | 1779e3..156fd0 |
| checkbox_disabled_on | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 | ffffff1e..ffffff23 |
| radio_disabled_on | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 | ffffff1e..ffffff22 |
| switch_disabled_on | 1d64ce82..1f6ce682 | ffffff43 | d5414482..ed454982 | dc6c0882..f3760882 | d2a10c82..e9b10e82 | 49a32f82..50b33582 | 1d64ce82..1f6ce682 | ba31b882..cc35ca82 | ce498582..e64e9582 | 1d64ce82..1f6ce682 |
| slider_disabled_fill | ffffff0d | ffffff0d | ffffff0d | ffffff0d | ffffff0d | ffffff0d | ffffff0d | ffffff0d | ffffff0d | ffffff0d |
| toolbar_toggle_on | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 |
| toolbar_image_on | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 | 414141 |
| default_button_pressed | 247bf3..2073e6 | ffffff9e | fd4e55..ef484e | ff7c00..f57500 | f8ba11..eab00d | 5cc03a..54b535 | 247bf3..2073e6 | d73bd9..cb36cd | f559a2..e75398 | 247bf3..2073e6 |
| checkbox_on_pressed | 247af3..2173e8 | ffffff9e | fc4d55..f24850 | ff7b00..f77500 | f7b811..ecb00e | 5bbe3a..56b536 | 247af3..2173e8 | d73ad9..ce36cf | f458a2..e9529a | 247af3..2173e8 |
| checkbox_mixed_pressed | 247af3..1f73e7 | ffffff9e | fc4d55..f0484f | ff7b00..f67500 | f7b811..ebb00e | 5cbe3a..55b635 | 247af3..1f73e7 | d73ad9..cc36ce | f458a2..e85399 | 247af3..1f73e7 |
| radio_on_pressed | 257af2..2073e8 | ffffff9e | fd4e54..f0494f | ff7b00..f67500 | f7b910..ebb00e | 5cbf39..55b635 | 257af2..2073e8 | d73ad8..cc36cf | f458a1..e85399 | 257af2..2073e8 |
| toolbar_toggle_on_pressed | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 |
| toolbar_image_on_pressed | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 | 676767 |
| slider_fill_pressed | 177be5 | ffffff8d | ee4044 | f47300 | eab004 | 4cb12d | 177be5 | cc2ecb | e64b91 | 177be5 |
| switch_on_pressed | 2676e6..2b7ef3 | ffffffa1 | ef4d53..fd525b | f47807..ff7e07 | ebb115..f7ba19 | 5ab63b..60c03f | 2676e6..2b7ef3 | cc3ccd..d83fda | e7579b..f45da5 | 2676e6..2b7ef3 |
| segment_selected_pressed | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 | fafafa66..ffffff64 |
| focus_ring | 1da9ff7c/1aabff7f/1aabff7f/30b1fc8f/ffffff0d/ffffff0d | c3c3c37c/c5c5c57f/c5c5c57f/c8c8c88f/ffffff0d/ffffff0d | ff7b7f7c/ff7a7e7f/ff7a7e7f/fd878a8e/ffffff0d/ffffff0d | ffb33a7c/ffb33a7f/ffb33a7f/fdb94d8e/ffffff0d/ffffff0d | fffb1d7c/fffb1a7f/fffb1a7f/fdf9308e/ffffff0d/ffffff0d | 8ef76b7c/8df76a7f/8df76a7f/96f5788e/ffffff0d/ffffff0d | 1da9ff7c/1aabff7f/1aabff7f/30b1fc8f/ffffff0d/ffffff0d | dc79de7c/dd78df7f/dd78df7f/de84df8f/ffffff0d/ffffff0d | ff77d67c/ff76d57f/ff76d57f/fd83d78e/ffffff0d/ffffff0d | 1da9ff7c/1aabff7f/1aabff7f/30b1fc8f/ffffff0d/ffffff0d |
| selected_text | 3f638b | 696969 | 8b5759 | 896647 | 8b7a3f | 5c7654 | 3f638b | 705771 | 89576e | 8b5759 |
| menu_row_highlighted | 177be4bf..177ae3bc | 737373d2..737373cf | ef4044bf..ec4044bc | f47300bf..f27200bd | eab004bf..e8af04bc | 4cb22dbf..4ab02dbd | 177be4bf..177ae3bc | cc2dcbbf..ca2dcabc | e64b92bf..e44b90bc | 177be4bf..177ae3bc |

##### macos-26 aqua

| part | multicolour | graphite | red | orange | yellow | green | blue | purple | pink | highlight-red |
|---|---|---|---|---|---|---|---|---|---|---|
| controlAccentColor | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| default_button | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| push_button | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 |
| checkbox_on | 0077f9 | 949494 | db373c | f17f1a | f9c225 | 60b644 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| checkbox_mixed | 0077f9 | 949494 | db373c | f17f1a | f9c225 | 60b644 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| radio_on | 0077f9 | 949494 | db373c | f17f1a | f9c225 | 60b644 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| switch_on | 0077f8..0076f7 | 939393 | da373c..d9373c | f07f1a..ef7e1a | f8c125..f7c025 | 60b544..5fb543 | 0077f8..0076f7 | 903c91 | f04d99..ef4c99 | 0077f8..0076f7 |
| slider_fill | 0077f9 | 949494 | da363c | f17e19 | f9c125 | 5fb544 | 0077f9 | 923c92 | f14d9a | 0077f9 |
| progress_fill | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| segment_selected | 0077f9 | 949494 | db373c | f17f1a | f9c225 | 60b644 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| popup_arrow_cell | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db |
| checkbox_disabled_on | 0076f470 | 90909071 | d6363d71 | ec7d1b70 | f2be2671 | 5db34671 | 0076f470 | 8d3b8f70 | ec4d9870 | 0076f470 |
| radio_disabled_on | 0076f470 | 90909071 | d6363d71 | ec7d1b70 | f2be2671 | 5db34671 | 0076f470 | 8d3b8f70 | ec4d9870 | 0076f470 |
| switch_disabled_on | 0075f171..0075ef71 | 8f8f8f72 | d5363c72..d2363c72 | ea7c1b71..e87c1b71 | f0bc2672..eeba2672 | 5cb14672 | 0075f171..0075ef71 | 8c3b8e71 | ea4d9771..e84d9771 | 0075f171..0075ef71 |
| slider_disabled_fill | 0000001e | 0000001e | 0000001e | 0000001e | 0000001e | 0000001e | 0000001e | 0000001e | 0000001e | 0000001e |
| toolbar_toggle_on | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| toolbar_image_on | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| default_button_pressed | 006ee6 | 898989 | ca3238 | df7518 | e6b322 | 58a83f | 006ee6 | 863787 | df478e | 006ee6 |
| checkbox_on_pressed | 006be1 | 858585 | c53236 | d97317 | e1af21 | 57a43d | 006be1 | 833684 | d9458b | 006be1 |
| checkbox_mixed_pressed | 006be1 | 858585 | c53236 | d97317 | e1af21 | 57a43d | 006be1 | 833684 | d9458b | 006be1 |
| radio_on_pressed | 006be1 | 858585 | c53236 | d97317 | e1af21 | 57a43d | 006be1 | 833684 | d9458b | 006be1 |
| toolbar_toggle_on_pressed | 0061e6 | 7f7f7f | c71f25 | de6902 | e6ae0d | 49a12d | 0061e6 | 7c247d | de3685 | 0061e6 |
| toolbar_image_on_pressed | 0061e6 | 7f7f7f | c71f25 | de6902 | e6ae0d | 49a12d | 0061e6 | 7c247d | de3685 | 0061e6 |
| slider_fill_pressed | 006be1 | 858585 | c53136 | d97217 | e1ae21 | 56a33d | 006be1 | 843684 | d9458b | 006be1 |
| switch_on_pressed | 006be0..006adf | 848484 | c43236..c33236 | d87317..d77217 | e0ae21..dfad21 | 57a33d..56a33d | 006be0..006adf | 823683 | d8458a..d7448a | 006be0..006adf |
| segment_selected_pressed | 006be1 | 858585 | c53236 | d97317 | e1af21 | 57a43d | 006be1 | 833684 | d9458b | 006be1 |
| focus_ring | 0067f57c/0066f57f/0062ea85 | 98989df9 | d421277c/d520267f/cb1f2485 | ea6f007c/ed70007f/e26b0085 | f3b90e7c/f3bb0e7f/e8b20d85 | 4cab317c/4cab2e7f/49a32c85 | 0067f57c/0066f57f/0062ea85 | 8427867c/8326857f/7d247f85 | ec3a8e7c/ed388d7f/e2368685 | 0067f57c/0066f57f/0062ea85 |
| selected_text | b3d7ff | e0e0e0 | f6c4c5 | fddabb | ffeebe | d0eac8 | b3d7ff | dfc5e0 | fdcbe2 | f6c4c5 |
| menu_row_highlighted | 0b82ffbf | a2a2a2d7 | dc2028bf | f67100bf | f0b403bf | 43af21bf | 0b82ffbf | a31ca6bf | eb5198bf | 0b82ffbf |

##### macos-26 darkAqua

| part | multicolour | graphite | red | orange | yellow | green | blue | purple | pink | highlight-red |
|---|---|---|---|---|---|---|---|---|---|---|
| controlAccentColor | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| default_button | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| push_button | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 |
| checkbox_on | 077dff | 8e8e8e | ff575b | f88520 | ffc706 | 65bc4a | 077dff | a755a9 | f854a0 | 077dff |
| checkbox_mixed | 077dff | 8e8e8e | ff575b | f88520 | ffc706 | 65bc4a | 077dff | a755a9 | f854a0 | 077dff |
| radio_on | 077dff | 8e8e8e | ff575b | f88520 | ffc706 | 65bc4a | 077dff | a755a9 | f854a0 | 077dff |
| switch_on | 077dfe..077cfd | 8d8d8d | fe575b..fd565a | f78420..f68420 | fec606..fdc506 | 65bb4a..64bb49 | 077dfe..077cfd | a655a8..a654a8 | f7549f..f6539f | 077dfe..077cfd |
| slider_fill | 067dff | 8e8e8e | ff565a | f8851f | ffc706 | 65bb4a | 067dff | a654a8 | f854a0 | 067dff |
| progress_fill | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| segment_selected | 077dff | 8e8e8e | ff575b | f88520 | ffc706 | 65bc4a | 077dff | a755a9 | f854a0 | 077dff |
| popup_arrow_cell | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb |
| checkbox_disabled_on | 0982ff70 | 90909071 | ff5b5d70 | f8872471 | ffcb0970 | 68be4f71 | 0982ff70 | a859aa70 | f858a071 | 0982ff70 |
| radio_disabled_on | 0982ff70 | 90909071 | ff5b5d70 | f8872471 | ffcb0970 | 68be4f71 | 0982ff70 | a859aa70 | f858a071 | 0982ff70 |
| switch_disabled_on | 0981fd71..0980fa71 | 8f8f8f72..8e8e8e73 | fd5a5d71..fa5a5d71 | f6862472..f3862472 | fdc90971..fac70971 | 67bc4e72..67ba4e72 | 0981fd71..0980fa71 | a758a971..a458a771 | f6579f72..f4579d72 | 0981fd71..0980fa71 |
| slider_disabled_fill | ffffff1e | ffffff1e | ffffff1e | ffffff1e | ffffff1e | ffffff1e | ffffff1e | ffffff1e | ffffff1e | ffffff1e |
| toolbar_toggle_on | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| toolbar_image_on | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| default_button_pressed | 1987ff | 979797 | ff6367 | f88e31 | ffcc19 | 71c158 | 1987ff | ae61b0 | f860a7 | 1987ff |
| checkbox_on_pressed | 1f8aff | 999999 | ff676b | f99136 | ffcc1e | 74c35c | 1f8aff | b066b1 | f965a9 | 1f8aff |
| checkbox_mixed_pressed | 1f8aff | 999999 | ff676b | f99136 | ffcc1e | 74c35c | 1f8aff | b066b1 | f965a9 | 1f8aff |
| radio_on_pressed | 1f8aff | 999999 | ff676b | f99136 | ffcc1e | 74c35c | 1f8aff | b066b1 | f965a9 | 1f8aff |
| toolbar_toggle_on_pressed | 239dff | afafaf | ff757a | ffa53e | ffe923 | 85dd69 | 239dff | c873ca | ff72c1 | 239dff |
| toolbar_image_on_pressed | 239dff | afafaf | ff757a | ffa53e | ffe923 | 85dd69 | 239dff | c873ca | ff72c1 | 239dff |
| slider_fill_pressed | 1e8aff | 999999 | ff676a | f99135 | ffcc1e | 74c25c | 1e8aff | af65b0 | f965a9 | 1e8aff |
| switch_on_pressed | 1f89fe..1f89fd | 989898 | fe676b..fd666a | f89036..f79036 | fecb1e..fdca1e | 74c25c..73c15b | 1f89fe..1f89fd | af66b0..af65b0 | f865a8..f764a8 | 1f89fe..1f89fd |
| segment_selected_pressed | 1f8aff | 999999 | ff676b | f99136 | ffcc1e | 74c35c | 1f8aff | b066b1 | f965a9 | 1f8aff |
| focus_ring | 1da9ff7c/1aabff7f/25affe85 | c3c3c37c/c5c5c57f/c7c7c785 | ff7b7f7c/ff7a7e7f/fe818585 | ffb33a7c/ffb33a7f/feb74385 | fffb1d7c/fffb1a7f/fefb2584 | 8ef76b7c/8df76a7f/92f67185 | 1da9ff7c/1aabff7f/25affe85 | dc79de7c/dd78df7f/de7fe085 | ff77d67c/ff76d57f/fe7bd884 | 1da9ff7c/1aabff7f/25affe85 |
| selected_text | 3f638b | 696969 | 8b5759 | 896647 | 8b7a3f | 5c7654 | 3f638b | 705771 | 89576e | 8b5759 |
| menu_row_highlighted | 1769e6bf | 757575d2 | ef4044bf | f47300bf | eab004bf | 4cb22dbf | 1769e6bf | cc2dcbbf | e64b92bf | 1769e6bf |

##### macos-27 aqua

| part | multicolour | graphite | red | orange | yellow | green | blue | purple | pink | highlight-red |
|---|---|---|---|---|---|---|---|---|---|---|
| controlAccentColor | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| default_button | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| push_button | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 |
| checkbox_on | 0077f9 | 949494 | da373d | f17f1a | f9c225 | 60b544 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| checkbox_mixed | 0077f9 | 949494 | da373d | f17f1a | f9c225 | 60b544 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| radio_on | 0077f9 | 949494 | da373d | f17f1a | f9c225 | 60b544 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| switch_on | 0077f8..0076f7 | 939393 | d9373d..d8373d | f07f1a..ef7e1a | f8c125..f7c025 | 60b444..5fb443 | 0077f8..0076f7 | 903c91 | f04d99..ef4c99 | 0077f8..0076f7 |
| slider_fill | 0077f9 | 949494 | da373d | f17f1a | f9c225 | 60b544 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| progress_fill | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| segment_selected | 0077f9 | 949494 | da373d | f17f1a | f9c225 | 60b544 | 0077f9 | 913c92 | f14d9a | 0077f9 |
| popup_arrow_cell | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db | 000000db |
| checkbox_disabled_on | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 |
| radio_disabled_on | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 | 00000013 |
| switch_disabled_on | 0074f3b4..0073f3b4 | 919191b4..909090b3 | d3363ab4 | eb7d19b4..eb7b19b4 | f3bd25b4..f2bc25b4 | 5daf42b5 | 0074f3b4..0073f3b4 | 8d3a8fb4..8d3a8eb4 | eb4b96b4..ec4b95b4 | 0074f3b4..0073f3b4 |
| slider_disabled_fill | 00000024 | 00000024 | 00000024 | 00000024 | 00000024 | 00000024 | 00000024 | 00000024 | 00000024 | 00000024 |
| toolbar_toggle_on | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| toolbar_image_on | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |
| default_button_pressed | 006ee6 | 898989 | ca3238 | df7518 | e6b322 | 58a83f | 006ee6 | 863787 | df478e | 006ee6 |
| checkbox_on_pressed | 006be1 | 858585 | c53237 | d97317 | e1af21 | 57a33d | 006be1 | 833684 | d9458b | 006be1 |
| checkbox_mixed_pressed | 006be1 | 858585 | c53237 | d97317 | e1af21 | 57a33d | 006be1 | 833684 | d9458b | 006be1 |
| radio_on_pressed | 006be1 | 858585 | c53237 | d97317 | e1af21 | 57a33d | 006be1 | 833684 | d9458b | 006be1 |
| toolbar_toggle_on_pressed | 0066eb | 848484 | cc242a | e36e07 | ebb312 | 4ea632 | 0066eb | 812982 | e33b8a | 0066eb |
| toolbar_image_on_pressed | 0066eb | 848484 | cc242a | e36e07 | ebb312 | 4ea632 | 0066eb | 812982 | e33b8a | 0066eb |
| slider_fill_pressed | 006be1 | 858585 | c53237 | d97317 | e1af21 | 57a33d | 006be1 | 833684 | d9458b | 006be1 |
| switch_on_pressed | 006be0..006adf | 848484 | c43237..c33237 | d87317..d77217 | e0ae21..dfad21 | 57a23d..56a23d | 006be0..006adf | 823683 | d8458a..d7448a | 006be0..006adf |
| segment_selected_pressed | 006be1 | 858585 | c53237 | d97317 | e1af21 | 57a33d | 006be1 | 833684 | d9458b | 006be1 |
| focus_ring | 0067f57c/0066f57f/005fe389/76adfaec/ffffffd9/ffffffd9/ffffffd9 | 98989df9/ffffffd9/ffffffd9/ffffffd9 | d421277c/d520267f/c51e2389/e8878aec/ffffffd9/ffffffd9/ffffffd9 | ea6f007c/ed70007f/dc680089/f5b276ec/ffffffd9/ffffffd9/ffffffd9 | f3b90e7c/f3bb0e7f/e1ad0d89/f9da7dec/ffffffd9/ffffffd9/ffffffd9 | 4cab317c/4cab2e7f/479e2b89/9fd28fec/ffffffd9/ffffffd9/ffffffd9 | 0067f57c/0066f57f/005fe389/76adfaec/ffffffd9/ffffffd9/ffffffd9 | 8427867c/8326857f/79237b89/bc8abdec/ffffffd9/ffffffd9/ffffffd9 | ec3a8e7c/ed388d7f/dc348289/f594c1ec/ffffffd9/ffffffd9/ffffffd9 | 0067f57c/0066f57f/005fe389/76adfaec/ffffffd9/ffffffd9/ffffffd9 |
| selected_text | b3d7ff | e0e0e0 | f6c4c5 | fddabb | ffeebe | d0eac8 | b3d7ff | dfc5e0 | fdcbe2 | f6c4c5 |
| menu_row_highlighted | 007aff | 989898 | e0383e | f7821b | ffc726 | 62ba46 | 007aff | 953d96 | f74f9e | 007aff |

##### macos-27 darkAqua

| part | multicolour | graphite | red | orange | yellow | green | blue | purple | pink | highlight-red |
|---|---|---|---|---|---|---|---|---|---|---|
| controlAccentColor | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| default_button | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| push_button | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 |
| checkbox_on | 067dff | 8f8f8f | ff565b | f78520 | ffc706 | 66bc4a | 067dff | a754a9 | f753a0 | 067dff |
| checkbox_mixed | 067dff | 8f8f8f | ff565b | f78520 | ffc706 | 66bc4a | 067dff | a754a9 | f753a0 | 067dff |
| radio_on | 067dff | 8f8f8f | ff565b | f78520 | ffc706 | 66bc4a | 067dff | a754a9 | f753a0 | 067dff |
| switch_on | 067cfd..067cfc | 8e8e8e..8d8d8d | fd555a..fc555a | f58420..f48320 | fdc506..fcc506 | 65bb49..65ba49 | 067cfd..067cfc | a653a8..a553a7 | f5529f..f4529e | 067cfd..067cfc |
| slider_fill | 067dff | 8f8f8f | ff565b | f78520 | ffc706 | 66bc4a | 067dff | a754a9 | f753a0 | 067dff |
| progress_fill | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| segment_selected | 067dff | 8f8f8f | ff565b | f78520 | ffc706 | 66bc4a | 067dff | a754a9 | f753a0 | 067dff |
| popup_arrow_cell | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb | ffffffdb |
| checkbox_disabled_on | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 |
| radio_disabled_on | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 | ffffff13 |
| switch_disabled_on | 0b7efdb5..0b7dfbb5 | 8f8f8fb4..8e8e8eb5 | fd595cb4..fb585cb5 | f58525b4..f38525b4 | fcc50bb5..fbc40bb5 | 67ba4eb5..67b94cb5 | 0b7efdb5..0b7dfbb5 | a758a8b5..a756a8b5 | f4589fb5..f2569fb5 | 0b7efdb5..0b7dfbb5 |
| slider_disabled_fill | ffffff24 | ffffff24 | ffffff24 | ffffff24 | ffffff24 | ffffff24 | ffffff24 | ffffff24 | ffffff24 | ffffff24 |
| toolbar_toggle_on | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| toolbar_image_on | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |
| default_button_pressed | 1987ff | 979797 | ff6367 | f88e31 | ffcc19 | 71c158 | 1987ff | ae61b0 | f860a7 | 1987ff |
| checkbox_on_pressed | 1e8aff | 9a9a9a | ff676b | f89136 | ffcc1e | 75c35c | 1e8aff | b065b1 | f864a9 | 1e8aff |
| checkbox_mixed_pressed | 1e8aff | 9a9a9a | ff676b | f89136 | ffcc1e | 75c35c | 1e8aff | b065b1 | f864a9 | 1e8aff |
| radio_on_pressed | 1e8aff | 9a9a9a | ff676b | f89136 | ffcc1e | 75c35c | 1e8aff | b065b1 | f864a9 | 1e8aff |
| toolbar_toggle_on_pressed | 148eff | a0a0a0 | ff666b | ff962f | ffda14 | 76ce5a | 148eff | b964bb | ff63b2 | 148eff |
| toolbar_image_on_pressed | 148eff | a0a0a0 | ff666b | ff962f | ffda14 | 76ce5a | 148eff | b964bb | ff63b2 | 148eff |
| slider_fill_pressed | 1e8aff | 9a9a9a | ff676b | f89136 | ffcc1e | 75c35c | 1e8aff | b065b1 | f864a9 | 1e8aff |
| switch_on_pressed | 1e89fd..1e88fc | 999999..989898 | fd666a..fc666a | f69036..f58f35 | fdca1e..fcca1e | 74c15b | 1e89fd..1e88fc | af64b0..ae64af | f663a8..f563a7 | 1e89fd..1e88fc |
| segment_selected_pressed | 1e8aff | 9a9a9a | ff676b | f89136 | ffcc1e | 75c35c | 1e8aff | b065b1 | f864a9 | 1e8aff |
| focus_ring | 1da9ff7c/1aabff7f/24aeff85/196794ec/161616d9/161616d9/161616d9 | c3c3c37c/c5c5c57f/c7c7c785/757575ec/161616d9/161616d9/161616d9 | ff7b7f7c/ff7a7e7f/ff808485/944d4fec/161616d9/161616d9/161616d9 | ffb33a7c/ffb33a7f/ffb64385/946b2aec/161616d9/161616d9/161616d9 | fffb1d7c/fffb1a7f/fffb2485/949219ec/161616d9/161616d9/161616d9 | 8ef76b7c/8df76a7f/92f77185/569044ec/161616d9/161616d9/161616d9 | 1da9ff7c/1aabff7f/24aeff85/196794ec/161616d9/161616d9/161616d9 | dc79de7c/dd78df7f/de7fe085/824c83ec/161616d9/161616d9/161616d9 | ff77d67c/ff76d57f/ff7dd785/944b7dec/161616d9/161616d9/161616d9 | 1da9ff7c/1aabff7f/24aeff85/196794ec/161616d9/161616d9/161616d9 |
| selected_text | 3f638b | 696969 | 8b5759 | 896647 | 8b7a3f | 5c7654 | 3f638b | 705771 | 89576e | 8b5759 |
| menu_row_highlighted | 007aff | 8c8c8c | ff5257 | f7821b | ffc600 | 62ba46 | 007aff | a550a7 | f74f9e | 007aff |

### Counts

goal.md has 383 property rows in 46 parts: KNOWN in 212, OPEN-ENTRY in 117, UNKNOWN in 77 (23 rows carry two
statuses, one per generation or per piece; `tools/count_goal.py`, run twice, the same output). The rows above settle,
fully or in part, 31 goal rows: 19 that were KNOWN (confirmed, refuted or measured where a choice stood), 9 that were
OPEN-ENTRY and 8 that were UNKNOWN; G05.3 and G05.4 only by bounds. MAC-9, MAC-11, MAC-12 and MAC-13 settle none.
Still open after step 2: 108 OPEN-ENTRY and 69 UNKNOWN rows. The presets refuted: the focus ring's width 3 (MAC-3.1)
and `dialog.panel.min_size`'s width 320 (MAC-2.1); `icons.sizes.toolbar` 24 is not confirmed (MAC-6.1).

After MAC-16 and MAC-17 (2026-12-24): 33 goal rows name a settling draft row, 19 that were KNOWN, 10 OPEN-ENTRY
(G26.6 added) and 9 UNKNOWN (G07.9 added), both in part (`tools/count_goal.py`, run twice, the same output); their
goal.md status cells keep the step 1 word and say what step 2 measured. MAC-17 also reads G26.3's states (goal.md's
G26.3 row left as it is). Still open: 107 OPEN-ENTRY and 68 UNKNOWN rows.

After run C and run D (2026-12-27; `tools/runD_count_rows.py`, run twice, the same output; it reads the goal cells of
rows.md's MAC-20 on, while the paragraphs above read goal.md's rows column with `tools/count_goal.py`, which names no
MAC-20 on; goal.md is not changed). A draft row settles unless its verdict starts with "open", "not", "no " ("no
runner settles it") or "unchanged". MAC-20 to MAC-35 (37 rows) name 34 goal rows, 31 of them by a settling row: 14
KNOWN, 11 OPEN-ENTRY and 10 UNKNOWN (G34.3, G46.1 and G05.6 named only by rows that do not settle). MAC-36 to MAC-49
(29 rows) name 40, 35 by a settling row: 23 KNOWN, 8 OPEN-ENTRY and 12 UNKNOWN. Together MAC-20 to MAC-49 settle 60:
31 KNOWN, 19 OPEN-ENTRY and 19 UNKNOWN (a row with two statuses counts under each). With goal.md's own rows column
(the 107 OPEN-ENTRY and 68 UNKNOWN still open above, reproduced by the tool with no draft rows), still open: 90
OPEN-ENTRY and 52 UNKNOWN rows. MAC-50 to MAC-56 (run E) are not in these counts.

## macOS F2: the controls-contrast pass (P10a)

2026-12-26. Rows from the controls-contrast pass of run 51667813609 (run 3), jobs `macos-15 controls-contrast` and
`macos-26 controls-contrast` (artifacts `os-probe-macos-{15,26}-controls-contrast`, local copies under
`runs/51667813609/`), compared with the controls pass of run 51618929382 (`f2-controls-rows.md`). No new probe code and
no new run. Every value was read by `tools/f2_controls.py`, run twice (`out/f2_controls-run1.txt`, `-run2.txt`, `cmp`
identical); a row names its output lines by their first words. Short names as in `f2-controls-rows.md`.

**Set-up.** As the controls pass (macOS 15.8.3 / 24H241 and 26.7.3 / 25G342, scale 1, Reduce Motion on, Reduce
Transparency written false and read back 0), and the job writes `increaseContrast true` and reads back 1
(`settings.txt`); the probe reads `accessibilityDisplayShouldIncreaseContrast = true` on both images. The pass draws the
same two sheets; only what the run keeps is read (each `probe.toml`, the `normal` captures and layers of both sheets,
the overlay and indeterminate grabs). "Differs" = any channel of the two passes' layers more than 3 apart, counted over
the control's frame grown by 3 px.

| # | goal | element | measured (short) | settles |
|---|---|---|---|---|
| MAC-CTC-1 | G46.3 | which controls change | every control but the link, the overlay scroller at rest and (26) the source-list row and the box | yes |
| MAC-CTC-2 | G46.3 | 15 bezels under Increase Contrast | a 1 px dark rim (#000000a1 to #000000df, L) / light rim (#ffffffa6 to #ffffffcf, D) on fields, pop-up, check box, radio, switch, slider knob; segmented track and tabs turn opaque | yes (colours) |
| MAC-CTC-3 | G46.3 | 26 bezels under Increase Contrast | rim #000000d2 / #ffffffd3, body #0000002c / #ffffff2d (from #00000013 / #ffffff13); check box and radio body #00000059 / #ffffff4c; the accent #003bca (L), #297fdd (D) | yes (colours) |
| MAC-CTC-4 | G46.3 | table, box, bar track, scroll knobs | grid #a6a6a6 / #5f5f5f, header line #595959 / #828282; 15 box edge #00000069 / #ffffff80; 15 track #00000046 / #ffffff46 rims; legacy knobs and overlay knob darker | yes (colours) |
| MAC-CTC-5 | G46.3, G26.6 | hover | still nothing on any control; 15's toolbar button loses its hover look | yes |

### MAC-CTC-1: what changes (goal G46.3; FM r119)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTC-1.1 | G46.3 | main sheet, every target | differing pixels, contrast against normal | changes on both versions and appearances: check boxes, radios (disabled ones too), switch, push, push-disclosure, pop-up, text field, segment, slider knob, tab, disclosure, table row, source-list row (15 only), split divider (32 px), legacy scroller, the 15 box (424 / 432 px); no change: the link (0 px), the overlay scroller at rest (0); on 26 also the source-list row (0) and the box (0) | which pixels of the table rows change (39 levels at most) | runs 51618929382 and 51667813609, jobs `macos-{15,26} controls` and `… controls-contrast`, `button-pass-*/{aqua,darkAqua}/controls/normal-layer.png`; `contrast {15,26} … main` | new | Increase Contrast variants |
| MAC-CTC-1.2 | G46.3 | second sheet | differing pixels | every view changes but the overlay scroller at rest (0 px); 26's bars at value 0 only 32 px (the cap) and the titled box 136 / 152 px (not its fill or edge: MAC-CTC-4.2) | - | same, `controls_more/normal-layer.png`; `contrast … more` | new | same |

### MAC-CTC-2: macOS 15 under Increase Contrast (goal G46.3)

Set-up: the main sheet's layers, across each part's left edge at mid height and down a column, 3 px outside to 4 px
inside (`edge 15 …`, normal | contrast).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTC-2.1 | G46.3 | pop-up, text field | edge | L: pop-up's outer pixel #00000017 → #000000a8 (column #0000000a → #0000007e); text field #00000014 → #000000a6 on the side and top; D: pop-up #00000016 → #ffffffa6; text field → #ffffffcf (side), #eeeeeed2 (top); fills unchanged (#ffffff / #ffffff40 pop-up, #ffffff / #ffffff0d field) | the bottom edge | run 51667813609, job `macos-15 controls-contrast`, `controls/normal-layer.png`; run 51618929382 the same file of `macos-15 controls`; `edge 15 … popup`, `edge 15 … text_field` | new | `button`, `combo_box`, `input` border under contrast |
| MAC-CTC-2.2 | G46.3 | check box, radio (off) | edge, fill | L: grey edge #d1d1d1 / #cfcfcff8 → #000000a6 / #000000a1, inside #ffffff; D: edge → #ffffffbc / #ffffffb7, inside #ffffff36 → #ffffff40 | checked | same, `edge 15 … checkbox_off`, `… radio_off` | new | `checkbox.indicator`, `radio.indicator` |
| MAC-CTC-2.3 | G46.3 | switch (off), slider knob | edge | switch L #00000034 → #000000df (side), #00000026 → #000000af (top); D #ffffff3f → #ffffff8d (top); slider knob L → #00000073 / #0000009f, D knob #ffffff80 → #ffffff40 with rim #ffffff6f / #ffffff9e | - | same, `edge 15 … switch_off`, `… slider_knob` | new | `switch`, `slider.thumb` |
| MAC-CTC-2.4 | G46.3 | segmented control, tab | track, selected | L: segmented track #0000000d → opaque #bfbfbf with a #414141 edge; tab edge #0000002d → #414141; D: track #ffffff0d → #ffffff40, the selected segment #ffffff4a → #ffffffff, the selected tab #ffffff4a → #ffffffff | the selected label's colour on white (D) | same, `edge 15 … segment`, `… tab` | new | `segmented_control`, `tab` under contrast |

### MAC-CTC-3: macOS 26 under Increase Contrast (goal G46.3)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTC-3.1 | G46.3 | push, pop-up, unselected segment | rim, body | L rim #000000d2 (side), #000000bd (top), body #00000013 → #0000002c; D rim #ffffffd3 / #ffffffbd, body #ffffff13 → #ffffff2d | - | run 51667813609, job `macos-26 controls-contrast`, `controls/normal-layer.png`; run 51618929382 `macos-26 controls`; `edge 26 … push`, `… popup`, `… segment` | new | `button`, `combo_box`, `segmented_control` |
| MAC-CTC-3.2 | G46.3 | text field | edge, fill | L edge #0000000c → #000000a7, fill #ffffff; D edge #ffffff0b → #f2f2f2af, fill #1b1b1b → #1e1e1e | - | same, `edge 26 … text_field` | new | `input` |
| MAC-CTC-3.3 | G46.3 | check box, radio (off) | rim, body | L rim #000000f9 / #000000e6, body #00000019 → #00000059; D rim #ffffffec / #ffffffda, body → #ffffff4c | checked marks | same, `edge 26 … checkbox_off`, `… radio_off` | new | `checkbox.indicator`, `radio.indicator` |
| MAC-CTC-3.4 | G46.3 | switch (off) | rim | L #00000021 → #000000ee (side), #000000ff (top); D #adadad22 → #f3f3f3e2 | - | same, `edge 26 … switch_off` | new | `switch.track` |
| MAC-CTC-3.5 | G46.3 | accent fills: selected segment, selected tab, slider fill | colour | L #0077f9 → #003bca with a #000024 edge pixel; D #077dff → #297fdd with a #cfffff edge pixel; slider fill L #0039c6, D #287bd7; slider knob rim L #5a5d67 / #595959 | - | same, `edge 26 … segment`, `… tab`, `… slider_knob` | new: the accent darkens (L) / desaturates (D) under contrast | accent under contrast (reader) |

### MAC-CTC-4: table, box, bars, scroll knobs (goal G46.3)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTC-4.1 | G46.3 | table (15 and 26 alike) | header line, separators, grid, stripe | header line #e5e5e5 → #595959 (L), #353535 → #828282 (D); separator core → #595959 / #606060; grid over white #e6e6e6 → #a6a6a6, over a stripe → #999999; D #313131 → #5f5f5f, over a stripe #6e6e6e; stripe #f4f5f5 → #ebebeb (L), #262626 → #313131 (D); unemphasized selection #dcdcdc / #464646 unchanged; sort chevron's strongest pixel #6f6f6f (L, was #a0a0a0), #929292 (D, was #777777) | - | run 51667813609, jobs `macos-{15,26} controls-contrast`, `controls_more/normal-layer.png`; `table controls-contrast` | new | `list` under contrast |
| MAC-CTC-4.2 | G46.3 | titled box | edge, fill | 15: edge #00000013 → #00000069 (L), #ffffff26 → #ffffff80 (D); fill L #00000008 → #00000005, D #ffffff08; 26: no change (no edge) | - | same, `box controls-contrast` | new | `group_box` |
| MAC-CTC-4.3 | G46.3 | progress track | colour | 15: rims #00000046 / #ffffff46 top and bottom, middle #00000026 / #ffffff26; 26 unchanged (#0000000f / #ffffff14) | the fill under contrast (not read) | same, `bar controls-contrast … bar_0` | new | `progress_bar.track` |
| MAC-CTC-4.4 | G46.3 | legacy knobs | colour | 15: L knob #c2c2c2 → #909090, track lines #e8e8e8 → #c8c8c8; D knob #f7f7f75a → #c8c8c8 opaque, track #464646; 26: style dark #00000085 → #000000ca, style light #ffffff91 → #ffffffbe | - | same, `scroller controls-contrast` | new | `scrollbar.thumb` under contrast |
| MAC-CTC-4.5 | G46.3 | overlay knob during a scroll | colour, time | 15 #525252 over #eaeaea (L), #bebebe over #242424 (D); 26 #3e3e3e over #ffffff (L), #bababa over #1b1b1b (D); same width (7 / 6 px); back to rest 818 to 840 ms (probe's exact-rest times) | straight colour | same, `overlay controls-contrast` | new | `scrollbar.thumb` (overlay) under contrast |

### MAC-CTC-5: hover under Increase Contrast (goal G46.3, G12.18, G26.6)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTC-5.1 | G12.18 | every control but the toolbar button and the scrollers | hovered look | 15: 0 px; 26: 0 to 27 px with a largest difference of 1 or 2 levels (L), 0 to 2 px (D): no hover look | - | run 51667813609, jobs `macos-{15,26} controls-contrast`, `probe.toml` `hovered.*.diff_from_normal`; `diff controls-contrast` | as the controls pass: hover = rest | hover |
| MAC-CTC-5.2 | G26.6 | 15 toolbar button | hovered look | 0 px in L and D (the controls pass: 1014 / 1006 px), with `mouseEntered` 2 as in the controls pass | why | same, `hovered.toolbar_button` | new: under Increase Contrast 15's toolbar button draws no hover; 26's still does (1854 / 1776 px) | `toolbar.button` hover under contrast |

Open from this pass: straight colours of the overlay knob; the checked check box and radio and the progress fill under
contrast (not read here: the layers hold them, a further read of the same files settles them); every pressed capture
(not kept: the run's full artifact, P10d's download, settles them).

## macOS F2: the controls pass (P10a)

2026-12-26. Rows from the controls pass of run 51618929382 (run 2, head 317947f72), jobs `macos-15 controls` and
`macos-26 controls` (artifacts `os-probe-macos-15-controls`, `os-probe-macos-26-controls`, local copies under
`runs/51618929382/`). No new probe code and no new run. Every value was read by `tools/f2_controls.py`, run twice
(`out/f2_controls-run1.txt`, `out/f2_controls-run2.txt`, `cmp` identical); a row names the output line it rests on by
its first words (for example `table controls 15 aqua`). Short names: FM = the 0.8.3 fact file
`docs/todo_v0.8.3_correct-values-facts/macos.md` (branch `origin/v0.8.3-docs`), row r<n>; preset = `macos.rs` at
`origin/v0.8.3-core` (constants `MONTEREY`, `TAHOE`, `MONTEREY_LIGHT` … `TAHOE_DARK`); M = the pre-26 preset, measured
on 15; T = Tahoe, measured on 26; L / D = light / dark.

**Set-up.** macOS 15.8.3 (24H241), image 20261215.0602.1, and 26.7.3 (25G342), image 20261215.0569.1; scale 1, 1024 ×
768; Reduce Motion on (as the image ships); the job writes `reduceTransparency false` and reads back 0 (`settings.txt`);
Increase Contrast and Differentiate Without Colour off; `AppleAccentColor` absent (the default blue). Captures are of a
key window, 1 px = 1 pt. "Layer" = the probe's `*-layer.png`, colour and alpha solved from the black and white backdrops
(straight colour, #rrggbbaa). Coordinates are window pixels from the top left, as the toml's `*_from_top_left_xywh`.

**What the run keeps.** Each `probe.toml`; per appearance the `normal` captures (and layers) of the main sheet
(`<appearance>/controls/`) and of the second sheet (`<appearance>/controls_more/`), the indeterminate bar's 20 grabs and
the overlay knob's grabs, and the hovered and clicked captures of `switch_on`, `disclosure_triangle`, `link`. The other
captures (every hovered and pressed capture of the other targets, the toolbar states sheet's PNGs) are listed in
`CAPTURES.sha256` and not kept: for those only the toml's own measures exist (`diff_from_normal`, `layer.buttons.*`).

| # | goal | element | measured (short) | settles |
|---|---|---|---|---|
| MAC-CTL-1 | G12.18, G15.4, G30.6, G38.4 | hover on every control | 0 pixels change under the pointer on both versions and appearances, but the toolbar button, the scrollers | yes: hover draws nothing on these controls (backlog 55, 904, 1216) |
| MAC-CTL-2 | G15.6, G16.2 | disabled check box and radio, checked and not | 15: box #ffffff80 / about #ffffff1b, mark #00000040 / #ffffff40 composited; 26: accent at alpha 0x70, mark #ffffff80 | yes; FM r18 and the presets' marks confirmed |
| MAC-CTL-3 | G28.2 | disabled pop-up | 15 #ffffff80 / #ffffff20, corners 5.0 / 4.25; 26 #0000000a / #ffffff0a | yes: **refutes M `combo_disabled` #e8e8ed80 / #3a3a3c80**; FM r12 choice (b) measured |
| MAC-CTL-4 | G13.2, G13.18 | disabled and read-only text fields | 15 disabled #ffffff80 / #ffffff06, read-only = editable; 26 disabled #ffffff80 / rest fill, read-only L #ffffff80 | yes: **refutes M D `input_disabled` #2d2d2d80** |
| MAC-CTL-5 | G13.18, G13.14 | search, secure field, stepper | 15 search radius 5 / 4.5, height 22; 26 search a capsule 24 high; secure = text field; stepper 13 × 20 (15), 20 × 26 (26) | yes (sizes, radii) |
| MAC-CTL-6 | G41.1 | token field's pill | #b2d7ff / #2491ff56 (15), #b2dbff / #133e60 (26); 15 high, radius 4, 7 apart | yes |
| MAC-CTL-7 | G43.1 | path control | items in one grey, › separators 3 px wide, gaps 6 to 8 px | partly (window capture only) |
| MAC-CTL-8 | G44.2 | graphical date picker | 139 × 148 on both; row bands every 18 px; textual 93 × 24 (15), 94 × 22 (26) | partly (sizes) |
| MAC-CTL-9 | G19.1, G19.6 | progress bar track, fill, indeterminate | track 6 px (15), 8 px (26) with FM r100, r101's colours; fill #0a82ff / #177be5 (15), #007aff (26); value 0 still draws a cap | track yes; indeterminate period no |
| MAC-CTL-10 | G20.3, G05.7, G20.5, G20.6, G20.2 | scroll knobs | overlay knob during a scroll 7 px (15) / 6 px (26), faded out 800 to 850 ms after the wheel event; legacy knob 8 px (15), 11 px (26); least knob length 20 on both | yes: **refutes `scrollbar_min_thumb_length` 40** (both) |
| MAC-CTL-11 | G24.8, G24.10, G24.11 | table header, grid, stripes, sort arrow | header line at the header's last row, separators 16 px tall at column boundaries, grid #00000019 / #ffffff19, ascending arrow up | yes: **refutes D `list_grid` #1a1a1a** |
| MAC-CTL-12 | G24.15 | outline view parts | group row 28 high, rows 24; chevron 8 px, label 5 px after it; one level is 13 (MAC-60.70) | partly |
| MAC-CTL-13 | G39.1 | titled NSBox | 15: edge #00000013 / #ffffff26, fill #00000008 / #ffffff08, radius about 5, title above; 26: no edge, same fill, radius about 12 to 13 | partly (26 radius not exact) |
| MAC-CTL-14 | G26.6 | toolbar states sheet | the toml's measures only (rest, on, disabled); the pressed image-only unchecked button not captured | no new value (macOS 34 stays open) |

### MAC-CTL-1: hover (goal G12.18, G15.4, G30.6, G38.4; backlog 55, 904, 1216)

Set-up: for each target the probe warps the pointer onto it, posts one `mouseMoved` and captures the window
(`button_pass.controls.<appearance>.hovered.<target>`); `diff_from_normal` counts the pixels that differ from the rest
capture. The probe's own event counters show the move reached the window: `mouseMoved` 1 on every target, `mouseEntered`
1 on the link and 2 on the toolbar button.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-1.1 | G12.18, G15.4, G30.6, G38.4 | check box off and on, radio off and on, switch off and on, segment, disclosure button, push-disclosure, push button, pop-up, text field, slider knob, link, disclosure triangle, table row, source-list row, tab, split divider, box | hovered look | 0 differing pixels on 15 and 26, light and dark (largest byte difference 0) | the hovered captures themselves (not kept); a hover held longer than one move | run 51618929382, jobs `macos-15 controls`, `macos-26 controls`, `probe.toml` `[macos.button_pass.controls.{aqua,darkAqua}.hovered.*.diff_from_normal]`; `out/f2_controls-run1.txt` `diff controls` | confirms FM r8, r9 for the controls they name and settles the rest: hover = rest. Backlog 55 (checked check box hover): no change; 1216 (disclosure triangle hover): none; 904 (hovered controls rendered): rendered, and they draw nothing | every `hover` state of these controls inherits rest |
| MAC-CTL-1.2 | G26.6 | toolbar button | hovered look | changes: 1014 / 1006 px (15 L / D, largest 13), 1830 / 1832 px (26) | its colours (the captures not kept; MAC-17 measured them from run 1) | same, `hovered.toolbar_button` | consistent with MAC-17 | `toolbar.button` hover |
| MAC-CTL-1.3 | G20.2 | overlay scroller, legacy scroller | hovered look | overlay 1920 px (15), 1242 px (26); legacy 284 px on 15, 0 on 26. The same counts stand under `pressed`, so the change is the scroller's own showing, not a hover look this pass can separate | which part changes (captures not kept) | same, `hovered.scroller_knob_*`, `pressed.scroller_knob_*` | not settled here; FM r23 (11 px knob under the pointer) stands | `scrollbar` |

Settled: hover draws nothing on any control above. Not settled: the scrollers' hover (needs the kept captures: a
download of the run's full artifact, P10d's job, or one rerun of the controls pass).

### MAC-CTL-2: disabled check box and radio (goal G15.6, G16.2; FM r18; backlog 915, 6024)

Set-up: main sheet targets `checkbox_disabled_off`, `checkbox_disabled_on`, `radio_disabled_off`, `radio_disabled_on`
(`targets.<name>.part_in_window_from_top_left_xywh`), read in the `normal-layer.png`; the part's fill is its most
frequent layer colour inside the outer pixel ring, the mark the pixels of its middle row.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-2.1 | G15.6, G16.2 | 15, disabled box and circle, off and on | fill | L #ffffff80 (the enabled #ffffff at half alpha); D the inside reads #ffffff15 to #ffffff1b (enabled #ffffff27 to #ffffff36); outside the disabled box and circle nothing (L), black at 08 above, 15 then 03 below, 0b at the sides (D), half the enabled box's; outside the checked enabled box a blue glow (L: #0071ff09 above, #007dff37 then #0071ff09 below, #0080ff10 at the sides) or black at 1b, 32, 06, 20 (D), no layers fitted | - | run 51618929382, job `macos-15 controls`, `button-pass-controls/{aqua,darkAqua}/controls/normal-layer.png`, parts [22,289,14,14], [182,289,14,14], [342,289,14,14], [522,289,14,14]; `out/f2_controls-run1.txt` `part controls 15`, `row controls 15` | new: a disabled box is the enabled one at about half alpha, checked or not; a checked disabled box loses its accent | `checkbox.indicator` disabled |
| MAC-CTL-2.2 | G15.6, G16.2 | 15, the check mark and dot when disabled | colour | L the mark's core #999999a0 over the box's #ffffff80 = black at alpha 0x40 composited (0x80 + 0x40 × (1 − 0.5) = 0xa0, grey 0x98); D the dot's 4 px core #ffffff54 over #ffffff1b = white at alpha 0x40 composited; the check mark's row maxima the same | - | same | confirms FM r18 (#ffffff40, M D) and the preset's M L `checkbox_disabled_mark` #01010140; **the preset's M D `checkbox_disabled_mark` None is wrong** (FM r18 says so already) | `checkbox.checkmark`, `radio.dot` disabled checked |
| MAC-CTL-2.3 | G15.6, G16.2 | 26, disabled box and circle | fill | off: #0000000d / #ffffff0d (enabled #00000019 / #ffffff19); on: the accent at alpha 0x70, #0076f470 (L), #0982ff70 (D) (enabled #0077f9 / #077dff opaque) | - | run 51618929382, job `macos-26 controls`, same files, parts [20,306,16,16], [180,306,16,16], [340,306,16,16], [520,306,16,16]; `part controls 26` | new | `checkbox.indicator`, `radio.indicator` disabled |
| MAC-CTL-2.4 | G15.6, G16.2 | 26, the check mark and dot when disabled | colour | the dot's core #b1d5fbb8 (L), #b3d9ffb8 (D) over the 0x70 accent = white at alpha 0x80 composited ((0xb8 − 0x70) / (0xff − 0x70) = 0.50) | - | same, `row controls 26` | confirms the preset's T `checkbox_disabled_mark` #fefefe80 / #fdffff80 | `checkbox.checkmark`, `radio.dot` |

### MAC-CTL-3: the disabled pop-up (goal G28.2; FM r12)

Set-up: the second sheet's `popup_disabled` (an `NSPopUpButton`, `enabled = NO`); the probe's layer measures
(`controls_more.<appearance>.normal.layer.buttons.popup_disabled`), checked against the layer's pixels.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-3.1 | G28.2 | 15 disabled pop-up | fill, corners, text | body #ffffff80 (L), #ffffff20 (D); corner fits 5.0 (L, rms 0.026), 4.25 (D, rms 0.059); text #999999a0 (L); frame [20,64,108,25], intrinsic 73 × 20. The arrow (read 2027-01-01 from the same capture): no square behind it, the chevron black (L) or white (D) at alpha 40, disabledControlTextColor. Its shadow is half the enabled one's: above #00000009 (D 08), below #0000001f then #00000005 (D 15, 03), sides #0000000c (D 0b) | - | run 51618929382, job `macos-15 controls`, `probe.toml` `[macos.button_pass.controls.controls_more.{aqua,darkAqua}.normal.layer.buttons.popup_disabled]`, `controls_more/normal-layer.png`; `measure controls 15 … more popup_disabled` | **refutes the preset's M `combo_disabled` #e8e8ed80 (L) / #3a3a3c80 (D)**; measures FM r12's choice (b) (the push button's #ffffff80 / #ffffff20) | `combo_box.field` disabled fill |
| MAC-CTL-3.2 | G28.2 | 26 disabled pop-up | fill, corners | #0000000a (L), #ffffff0a (D), half the enabled #00000013 / #ffffff13; corners 6.25 (rms 0.13); intrinsic 89 × 24 | - | job `macos-26 controls`, same key | new: the preset's T `combo_disabled` None leaves the rest fill, which is twice as dark | `combo_box.field` disabled fill (T) |

### MAC-CTL-4: disabled and read-only text fields (goal G13.2, G13.18; FM r13)

Set-up: the second sheet's `text_field_disabled` (`enabled = NO`), `text_field_read_only` (`editable = NO`) and, as the
enabled reference, `stepper_field` (an editable `NSTextField`). Pixel runs across each field's middle row and down a
column 8 px in from its right (`out/f2_controls-run1.txt` lines `field <version> <appearance> <name>`).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-4.1 | G13.2 | 15 disabled text field | fill, edge, text | L fill #ffffff80, top edge #00000005 (enabled #00000014), bottom #0000001b (enabled #0000003d), text #999999a0; D fill #ffffff06 (enabled #ffffff0d), top edge rows #a1a1a11b, #7f7f7f0c, #dbdbdb07 (enabled #a0a0a03b, #7676761a, #cfcfcf10), bottom #ffffff1e (enabled #ffffff42), text peak #ffffff44. The sides (read 2027-01-01 from the same capture, the column beside the fill at mid height, 15 of 19 rows alike): L #00000005 (enabled #00000014), D #ededed0e (enabled #e6e6e61e) | - | run 51618929382, job `macos-15 controls`, `controls_more/normal-layer.png` [181,67,32,19] and [341,67,58,19]; `field 15`, `measure controls 15 … more text_field_disabled` | the whole field at about half alpha. L confirms the preset's M `input_disabled` #ffffff80; **refutes M D `input_disabled` #2d2d2d80** (measured #ffffff06) | `input.field` disabled |
| MAC-CTL-4.2 | G13.18 | 15 read-only text field | fill, text | the editable field's: #ffffff / #ffffff0d, text #272727 (L) | - | same, [21,123,32,19] | new: read-only draws as editable | `input` read-only = rest |
| MAC-CTL-4.3 | G13.2 | 26 disabled text field | fill, edge, text | L fill #ffffff80 (enabled #ffffff), edge #0000000c as enabled, text #999999a0; D fill #1b1b1b as enabled, edge #ffffff0b as enabled, text #545454 (enabled #dddddd) | - | job `macos-26 controls`, [180,68,38,24], [340,68,60,24]; `field 26` | new: in dark only the text dims; the preset's T `input_disabled` None is right for D, misses L's #ffffff80 | `input.field` disabled (T) |
| MAC-CTL-4.4 | G13.18 | 26 read-only text field | fill, text | L fill #ffffff80 (as disabled), text #161616ec (as enabled); D as enabled | why light differs from dark | same, [20,124,38,24] | new | `input` read-only (T) |

### MAC-CTL-5: search field, secure field, stepper (goal G13.14, G13.18)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-5.1 | G13.18 | search field | size, radius, fill | 15: frame 150 × 22 (intrinsic height 22), corners 5.0 (L, rms 0.024), 4.5 (D, rms 0.37), fill as a text field (#ffffff / #ffffff0d); 26: height 24, corners 12.25 (rms 0.3, a capsule of the 24 pt height), fill #ffffff / #1b1b1b | the magnifier and clear button glyphs | run 51618929382, jobs `macos-{15,26} controls`, `controls_more.controls.search_field`, `layer.buttons.search_field`; `control controls … search_field`, `measure controls … search_field` | new | `search_field` (or `input` with a radius) |
| MAC-CTL-5.2 | G13.18 | secure field | look | the text field's fill, edges and corners on both versions | the bullet glyphs | same, `secure_field` | new: secure = text field | `input` |
| MAC-CTL-5.3 | G13.14 | `NSStepper` | size | 15: intrinsic 13 × 20, frame 19 × 28, alignment insets 4, 3, 4, 3 (top, left, bottom, right); 26: 20 × 26, no insets | its arrow glyphs, fill (the layer measure mixes both halves) | same, `control controls … stepper` | new | `spinner` step column |

### MAC-CTL-6: token field (goal G41.1)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-6.1 | G41.1 | a token ("alpha", "beta") in an `NSTokenField` | fill, rim, size, radius, gap, text | 15: fill #b2d7ff (L), #2491ff56 (D); 26: #b2dbff with a 1 px rim #cae6ff top and bottom (L), #133e60 with rim #15324a (D); 15 px high on both (field 19 / 24 high); left end 7 px (15) / 10 px (26) inside the field; tokens 7 px apart; light: missing coverage per row from the top 2.22, 0.92, 0.31, 0.05 px, as a 4 pt circle (2.06, 0.88, 0.29, 0.03), on both (`tokenpill`; dark's translucent 15 fill not fitted); text #1b2126 (L), #f3f9ffe5 (15 D), #dce2e7 (26 D): **derived** (2027-01-01), labelColor (#000000d8 / #ffffffd8) at full coverage over each fill, which gives #1b2127, #f2f9ffe5 and #dbe1e6, within 1 level | the token's hovered and selected looks | run 51618929382, jobs `macos-{15,26} controls`, `controls_more/normal-layer.png` [180,122,150,21] (15), [180,124,150,24] (26); `token controls` | new | `tag` (container fill, radius 4, height 15, label colour) |

### MAC-CTL-7: path control (goal G43.1)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-7.1 | G43.1 | `NSPathControl` "Folder › Subfolder › File" | item text, separator, spacing | every item in one grey: #757575 over #eaeaea (15 L), #9c9c9c over #242424 (15 D), #7f7f7f over #ffffff (26 L), #989898 over #1b1b1b (26 D) (window capture, the darkest pixel); separator a › 3 px wide (x 380..382, 454..456); 7 to 8 px from an item's end to the separator, 6 px from it to the next item; the first item truncated with a fade; frame 150 × 22, intrinsic 160 × 22 | straight colour and alpha (the layer of this control is noisy: `fill_mode` #0000004e); the last item's colour against the others' (all equal here) | run 51618929382, jobs `macos-{15,26} controls`, `controls_more/normal.png`; `path controls`, `control controls … path_control` | new, partly | `breadcrumb` item label, arrow room |

### MAC-CTL-8: date pickers (goal G44.2)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-8.1 | G44.2 | `NSDatePicker`, graphical | size, rows | 139 × 148 on 15 and 26 (intrinsic = frame); ink row bands start every 18 px (15: y 466, 485, 503, 522, 540, 558, 576, 594; 26 the same 4 px lower); the weekday row's nine ink groups at the same x on both; most frequent layer colours #ffffff, #00000014, #dcdcdc, #e6e6e6 (L) | cell sizes as the model names them, the selected day's highlight (not separated from the counts), holidays, refused days; *2027-01-02, runs 53226310600 and 53226916437:* the cells and the chosen day are MAC-61.15's | run 51618929382, jobs `macos-{15,26} controls`, `controls_more/normal{,-layer}.png`; `datepicker controls` | partly | `date_picker` |
| MAC-CTL-8.2 | G44.2 | `NSDatePicker`, textual with stepper | size | 15: intrinsic 93 × 24, insets 4, 0, 0, 3; 26: 94 × 22, the same insets | its fields' fill (the layer measure: #ffffff / #ffffff0d on 15, #ffffff80 / #2e2e2e on 26, unchecked) | same, `control controls … date_picker_textual` | new (size) | `date_picker` |

### MAC-CTL-9: progress bars (goal G19.1, G19.6; FM r46, r74, r100, r101)

Set-up: the second sheet's bars at 0, 50, 100 and indeterminate (frame height 18 on 15, 20 on 26); columns through
them in the layer; the indeterminate bar grabbed 20 times (`controls_more.<appearance>.indeterminate_bar.frames`).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-9.1 | G19.1 | 15 track | height, colour | 6 px (rows 185 to 190): L top #00000014, middle #0000000d, bottom #00000012; D #ffffff1a in every row | - | run 51618929382, job `macos-15 controls`, `controls_more/normal-layer.png` column 57; `bar controls 15 … bar_0 column` | confirms the preset's M `progress_bar_track_height` 6 and FM r74, r100 | `progress_bar.track` |
| MAC-CTL-9.2 | G19.1 | 26 track | height, colour | 8 px (rows 188 to 195): L #0000000f, the last row #00000017; D #ffffff14, the last row #ffffff19 | - | job `macos-26 controls`, same column | confirms T 8 and FM r101's #0000000f / #ffffff14 (at scale 1 the edge row is the bottom one only) | `progress_bar.track` |
| MAC-CTL-9.3 | G19.1 | fill | colour | 15 L #0a82ff at 50 % and 100 %; 15 D #177be5 at 50 %, #176ae6 at 100 % (one capture each); 26 #007aff in both appearances | why 15 D's two fills differ (an animation is not excluded: the black and white backdrops are captured apart) | same, columns 217, 377, 452 | new, partly | `progress_bar.fill` |
| MAC-CTL-9.4 | G19.1 | bar at value 0 | what draws | a 6 px (15, x 20..25) / about 4 px (26, x 20..23 and a faint 24) accent cap at the left end | - | same, `bar … bar_0 row` | new: value 0 is not an empty track | `progress_bar.fill` min length |
| MAC-CTL-9.5 | G19.6 | indeterminate bar | motion | blue pixels on the middle row per grab, e.g. 15 D 4..9 at 0 ms, 38..83 at 501 ms, 131..153 at 1008 ms (a segment of about 35 to 45 px moving right about 0.12 px a ms); 26 L a wide segment sweeping (4..146 at 191 ms, 103..153 at 424 ms, 150..153 at 818 ms); grabs 12 to 165 ms apart | the period, the stripes (none seen: the segment is one fill), the curve; the layer of a moving bar is not a colour (its two backdrops differ in time) | same, `indeterminate controls` | not settled | `progress_bar` indeterminate |

Smallest run for MAC-CTL-9.5: grab the indeterminate bar at fixed 16 ms steps for 3 s (or record it) on both images.

### MAC-CTL-10: scroll knobs (goal G20.2, G20.3, G20.5, G20.6, G05.7; FM r21 to r24, r117)

Set-up: `overlay_scroll` (an overlay-style `NSScrollView`, scrolled by one posted wheel event with the pointer away
from the bar, then grabbed repeatedly, `controls_more.<appearance>.overlay_scroll`); `legacy_knob_dark`,
`legacy_knob_light` (legacy style, `scrollerKnobStyle` 1 and 2, a 100000 pt document so the knob takes its least
length). The overlay grabs are window captures (opaque): their colours are composites over the window.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-10.1 | G20.3 | overlay knob during a scroll, pointer away | width, length, colour | 15: 7 px wide (x 7..13 of the 16 px strip), 30 px long (API knob rect 12 × 32); #757575 over #eaeaea (L), #929292 over #242424 (D); 26: 6 px (x 8..13 of 17), 31 px; #808080 over #ffffff (L), #989898 over #1b1b1b (D). If the knob is black (L) / white (D): alpha 0.50 / 0.50 (15), 0.50 / 0.55 (26) | straight colour (one backdrop only) | run 51618929382, jobs `macos-{15,26} controls`, `probe.toml` `controls_more.{aqua,darkAqua}.overlay_scroll`, its `frames` grabs; `overlay controls` | settles FM r21's "not measured" for the width: 7 (15), 6 (26), FM r117's overlay widths confirmed; the preset's `scrollbar_thumb_width` 7 is right for 15's overlay only | `scrollbar.thumb` rest (overlay) |
| MAC-CTL-10.2 | G05.7 | overlay knob hide | time | shown at the first grab after the event (139 to 165 ms); unchanged up to the grab at 595 to 623 ms, fading at 678 to 690 ms (15 L #757575 to #9a9a9a; 26 L #808080 to #a6a6a6 to #dedede); back to rest by 802 to 850 ms (no pixel over 8 levels from rest); the probe's exact-rest times 989 (15 L), 802 (15 D), 850 (26 L), 828 ms (26 D) | the fade's start and curve (grabs 10 to 140 ms apart); Reduce Motion off (the run has it on) | same, `strip_back_to_rest_after_ms`, `frames` | new: the knob stays about 0.6 to 0.68 s, then fades out by 0.8 to 0.85 s (Reduce Motion on) | `scrollbar_auto_hide_ms` |
| MAC-CTL-10.3 | G20.6 | least knob length | length | 20 pt on 15 (knob rect 15 × 20 in a 200 pt slot) and 26 (11 × 20 in [3,3,11,194]); drawn 18 px (15, rows 499..516) and 20 px (26, rows 502..521) | - | same, `view controls … legacy_knob_*` `knob_rect_xywh`, `scroller` column reads | **refutes the preset's `scrollbar_min_thumb_length` 40 (M and T)**; settles L198 | `scrollbar.min_thumb_length` |
| MAC-CTL-10.4 | G20.2, G20.5 | 15 legacy knob | width, colour per style | 8 px (x 779..786); L #c2c2c2 opaque in a #fafafa track with a #e8e8e8 left line; D #f7f7f75a with a #3232323d rim in a #c9c9c913 track; **the same pixels under knob style 1 (dark) and 2 (light)** | why 15 ignores the style here | job `macos-15 controls`, `scroller controls 15` | confirms FM r22 (8); new: the knob style changes nothing on 15's legacy knob | `scrollbar.thumb` (M legacy) |
| MAC-CTL-10.5 | G20.2, G20.5 | 26 legacy knob | width, colour per style | 11 px (x 776..786); style dark #00000085, style light #ffffff91, both appearances alike; the track #0000000c / #ffffff0c by style | - | job `macos-26 controls`, `scroller controls 26` | confirms FM r24 (11); new: on 26 the style decides the colour, the appearance does not | `scrollbar.thumb` per knob style (T) |

### MAC-CTL-11: the table (goal G24.8, G24.10, G24.11; K721, b2530)

Set-up: the second sheet's `table` (`NSTableView`, three columns, `rowHeight` 24, `intercellSpacing` 17 × 0, header 28
high, `gridStyleMask` 3 and alternating rows set on by the probe, row 1 selected, the table not first responder); pixel
runs at x 300 and at the column boundaries. 15 and 26 draw identical pixels (26 four rows lower).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-11.1 | G24.8 | header | fill, bottom line, section separators | fill #ffffff / #1b1b1b; bottom line 1 px on the header's last row (top + 27) #e5e5e5 / #353535; separators 1 px at the column boundaries (x 314, 421; none at the first boundary, x 209), rows top + 6 to top + 21: ends #e8e8e8 / #3b3b3b, core #e5e5e5 / #3f3f3f | - | run 51618929382, jobs `macos-{15,26} controls`, `controls_more/normal-layer.png`; `table controls … column x 300`, `… header separator x 314` | settles K721 for macOS: line inside the header's last row; separators inset 6 top and bottom | `list.header` line, separators |
| MAC-CTL-11.2 | G24.11 | grid lines | colour, where | vertical at x 209, 314, 421: #e6e6e6 over white, #dcdddd over a stripe (= #00000019 both), #313131 over #1b1b1b, #3b3b3b over #262626 (= #ffffff19 both); horizontal only under rows 2, 3, 4 (none beside the selected row, none under the last row) | - | same, `… vertical grid` | **refutes the preset's D `list_grid` #1a1a1a** (drawn as white at alpha 0x19); L #e6e6e6 right over white only (drawn translucent, #dcdddd over stripes) | `list.grid_color` |
| MAC-CTL-11.3 | G24.11 | stripes, unemphasized selection | colour | stripe #f4f5f5 / #262626 (= #ffffff0c over #1b1b1b); selected row with the table not first responder #dcdcdc / #464646 | the emphasized selection (the table had no focus) | same | confirms the preset's `list_alternate` #f4f5f5 / #ffffff0c; the grid and stripe defaults (b2530) are not read: the probe set both on | `list.alternate_row_background`, selection inactive |
| MAC-CTL-11.4 | G24.10 | sort indicator, ascending | shape, place, colour | an up-pointing chevron 7 × 4 px at x 406..412, 8 px left of the separator at 421, rows top + 12 to top + 15; strongest pixel #a0a0a0 (L), #777777 (D) | descending (not set) | same, `… sort indicator` | settles ascending arrow up (spec §4.4) | `list.header` sort arrow, gap 8 |

The table's default grid and stripe settings for a new `NSTableView` stay open (spec §4.4 names run C for them).

### MAC-CTL-12: the outline view (goal G24.15)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-12.1 | G24.15 | `NSOutlineView` rows "Group" (group row), "Parent", "Child", "Item" | heights, indents, chevron | group row 28 high, others 24; chevron 8 px wide (x 535..542 group, 548..555 Parent), the label 5 px after it (547, 561); the child's label at 573 (one level is 13, MAC-60.70: the letters' own room makes it look like 12); the Parent row's chevron and the group label darkest #808080 (L), #989898 (D) | the drop target, the expanded chevron's rotation states | run 51618929382, jobs `macos-{15,26} controls`, `controls_more/normal-layer.png`, `views.outline.rows_from_top_left_xywh`; `outline controls` | new, partly | `list` outline parts |

### MAC-CTL-13: the titled box (goal G39.1; b829, exceptions 106)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-13.1 | G39.1 | 15 `NSBox` titled "Group" | edge, fill, radius, title | body x 523..876, y 292..383 inside the frame [520,278,360,110] (3 px in at the sides); edge 1 px #00000013 (L) / #ffffff26 (D); fill #00000008 / #ffffff08; corner: the edge's row 0 reads alpha 0, 0, 6, 14, 18, 19 from the corner, 3.0 px of coverage missing against its alpha 19, where a 5 pt circle misses 2.8 (`boxcorner 15 aqua`); title ink x 536..566, y 281..290, above the body, #242424 (L) / #dedede (D) darkest | the title's colour as a colour (glyph pixels only) | run 51618929382, job `macos-15 controls`, `controls_more/normal-layer.png`, `normal.png`; `box controls 15` | matches FM r109's tab box (same colours); new: radius about 5, title ink 13 px in from the body's left edge; *2027-01-02, runs 53226310600 and 53226916437:* its origin is 12 in (MAC-61.2) | `group_box` |
| MAC-CTL-13.2 | G39.1 | 26 `NSBox` titled | edge, fill, radius, title | no edge; fill #00000008 / #ffffff08 over x 520..879, y 294..391; a large continuous corner: fit 12.75 (rms 0.35) on alpha steps of 1/8; title x 531..562, y 285..294 | an exact radius (alpha 8 of 255 is too coarse); *2027-01-02, runs 53226310600 and 53226916437:* 27's box and title are as these (MAC-61.2) | job `macos-26 controls`, same; `box controls 26` | new, radius not exact | `group_box` (T) |

Smallest run for 26's box radius: the same box filled darker (e.g. a box with a custom fill colour of alpha 1) or
rendered at scale 2.

### MAC-CTL-14: the toolbar states sheet (goal G26.6; FM r34)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-CTL-14.1 | G26.6 | toolbar items: plain, disabled, toggle on and off, image-only on, off and disabled, titled image on and disabled | rest looks | the probe's measures again: 15 toggle on fill #dfdfdf / #414141 (bar #ececec / #343434); 26 toggle on draws accent #007aff ink; disabled ink #acacac (15 L), #bfbfbf (26 L); 26's `toolbar_titled_image_disabled` "unavailable: in no window" | the pressed image-only unchecked button (macOS 34): this sheet holds no pressed capture, and its PNGs are not kept | run 51618929382, jobs `macos-{15,26} controls`, `probe.toml` `controls.toolbar_states_sheet.*.normal.layer.buttons`; `measure controls … toolbar_states` | no new value; FM r34 stands | `toolbar.button` |

Open from this pass: the pressed image-only unchecked toolbar button (macOS 34; the controls pass must press it); the
scrollers' hover look (MAC-CTL-1.3); the indeterminate period (MAC-CTL-9.5); 26's box radius; the new-table defaults
(run C); the token's selected look; straight colours of the overlay knob.

## macOS F2: the dialogs pass turned into rows (P10c)

2026-12-26. Rows for the goal list `goal.md` from the dialogs passes already run; no new run. Row ids F2D-n (this
file's own). Form as rows.md's. rows.md's MAC-1, MAC-2 (one alert) and MAC-18 (sheet and popover panels) are not
repeated; these rows add the other alert cases, the alert panel, and the popover's motion.

**Runs read** (folder `runs/<run>/<job>/<pass>/`: `probe.toml`, `<appearance>/alert-<case>-{over-black,over-white,layer}.png`):
- 51709888734, job `os-probe-macos-15-dialogs` (macOS 15.8.3, 24H241), pass folder `dialogs/`: layers used.
- 51712932105, job `os-probe-macos-26-dialogs` (26.7.3, 25G342), `dialogs/`: layers used.
- 51707658674 (15), 51695951352 (15 and 26), 51618929382 (15 and 26): reads and polls only, to check repeatability.
  51618929382's layers fail ("the backdrops #000000ff and #000000ff do not differ"): not used.
- 51667813609, jobs `os-probe-macos-{15,26}-dialogs-reduce-motion-off` and `-dialogs-contrast`: one of the five
  layer sets taken before the backdrop fix, so **no layer value of them is used**; their reads (frames, fonts) and
  polls (timings, window alpha and frames) stand.

**Settings** (`settings.txt`): 51709888734 and 51712932105 Reduce Transparency turned off (read back 0), Reduce
Motion on (the image's); 51667813609 `-reduce-motion-off`: Reduce Transparency and Reduce Motion off; `-contrast`:
Reduce Transparency off, Increase Contrast on. Scale 1, wallpaper `Black.png`.

**Reading.** `tools/f2_dialogs.py` (alert window, buttons and views from the reads; the layer measures; message
and informative ink x range; popover and sheet polls as entrance and exit summaries with frames in time order),
run twice: `out/f2_dialogs-run1.txt` and `-run2.txt`, identical (`cmp`). Alert coordinates are points from the
window's top left unless "bottom-left" is said.

**Presets compared:** `native-theme/src/presets/macos.rs` at `origin/v0.8.3-core` 80c50b6d6 (`dialog()` builds
the panel from `dialog_min_width` 320, `dialog_max_width` 560, `dialog_min_height` 140, `dialog_max_height` 600,
`dialog_padding_vertical` / `_horizontal` 20 (monterey; tahoe None), `dialog_button_gap` 12, `dialog_icon_size`
64, the title label 13 pt weight 700, the body label the body text style, corners `corner_radius_lg` 10); FM at
`origin/v0.8.3-docs` 02889dc97.

### Summary

| row | goal rows | what | answer | settled? |
|---|---|---|---|---|
| F2D-1 | G33.3, G33.9 | alert sizes | 260 wide in every case on 15 (262 on 26 with a suppression check box); heights per case | yes; identical across 5 runs, aqua / darkAqua, Increase Contrast and Reduce Motion off |
| F2D-2 | G33.4, G33.5, G33.9 | alert inner layout | paddings top 20, sides 16, bottom 16; buttons 8 apart side by side; three buttons stacked | yes; **refutes** `dialog_button_gap` 12 and monterey's bottom / side padding 20 |
| F2D-3 | G33.8, G33.9 | alert text | message bold 13 on both; informative 11 (15) / 13 (26); 15 centred, 26 leading when informative text or a suppression box is shown | yes; **refutes** the body label's 13 pt on macOS 15 |
| F2D-4 | G33.1, G33.2 | alert panel | translucent under RT off: 15 L #d7d7d7a7 (0.655), radius 9.25; 26 L #f4f4f4bb (0.725), radius about 26 | L yes; dark radii no (outline); RT on not measured; **refutes** tahoe's 10 |
| F2D-5 | G32.5, G06.6, G06.7 | popover motion | RM on: 15 fades in about 0.19 to 0.29 s, out about 0.23 to 0.29 s; 26 no fade. RM off: scales from the arrow's tip with a fade, slight overshoot, about 0.5 s to settle | yes for the shape and durations at the poll's resolution |
| F2D-6 | G33.11 | sheet motion | not seen: every poll reads the sheet "gone" | no |

### F2D-1: alert sizes (goal G33.3, G33.9; FM r88)

Set-up: `NSAlert` per case (message only; informative text of 400 characters; two buttons; three buttons; a
suppression check box; an accessory view; the three styles), `layout` called and `[alert window]` frame read.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2D-1.1 | G33.3 | alert, macOS 15 | width, height | width 260 in every case; heights: message 180, informative_400 344, buttons_2 180, buttons_3 258, suppression 212, accessory 220, each style 204 | an informative text long enough to reach a maximum | run 51709888734, job os-probe-macos-15-dialogs, `dialogs/probe.toml`; `out/f2_dialogs-run1.txt` | **refutes** `dialog_min_width` 320 (both presets; MAC-2.1 already); `dialog_max_width` 560 not reached (no case wider than 262: neither confirmed nor refuted); `dialog_min_height` 140 not refuted (least 176) | `dialog.panel` min / max size |
| F2D-1.2 | G33.3 | alert, macOS 26 | width, height | width 260, **262** with the suppression box; heights 176, 378, 176, 244, 208, 216, 202 (same order) | as above | run 51712932105, job os-probe-macos-26-dialogs, same file | as F2D-1.1 | same |
| F2D-1.3 | G33.3 | alert | repeatability | layouts (frames of every view) identical in runs 51707658674, 51695951352, 51618929382 and 51667813609, aqua and darkAqua, under Increase Contrast and with Reduce Motion off (compared as hashes of the read frames) | - | those runs' `probe.toml` | the sizes hold across appearance and the two settings | - |

### F2D-2: alert inner layout (goal G33.4, G33.5, G33.9; FM r89, r90)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2D-2.1 | G33.9 | alert, macOS 15 | layout | icon 64 at [98, 20] (centred); message field [18, 104, 224, 16]; informative field from y 130; buttons: two side by side, each alignment rect 110 x 28 (frames 122 x 40 with 6 pt insets) in a stack [16, 136, 228, 28], Cancel left, OK right (key equivalents `\r`, `\x1b`); three buttons stacked full width (228): Save 136 to 164, Don't Save 170 to 198, Cancel 214 to 242 (gaps 6 and 16); suppression check box below the buttons [18, 179, 222, 18]; accessory [30, 136, 200, 24] | - | run 51709888734 15, `dialogs/probe.toml` | new: the layout | `dialog` |
| F2D-2.2 | G33.9 | alert, macOS 26 | layout | message field [20, 100, 220, 16]; buttons without insets: 228 x 28 (one) or 110 x 28 side by side, 8 apart; three stacked at y 132, 166, 200 (gaps 6 each, Cancel included); suppression box **above** the buttons [22, 132, 218, 16] | - | run 51712932105 26, same file | new | same |
| F2D-2.3 | G33.4 | alert | padding top, bottom, sides | top 20 (both); icon to message 20 (15), 16 (26); message to informative 10 (both); last text to buttons 16; buttons 16 from each side; bottom 16 (both) | - | both runs, same files | confirms the top 20 (FM r89's CHOICE, MAC-2); **refutes** monterey's `dialog_padding_vertical` 20 at the bottom (16) and `dialog_padding_horizontal` 20 (the buttons sit 16 from the sides; text fields 18 / 20 with their own inset); tahoe's None stays unrefuted (no value) | `dialog.panel` padding |
| F2D-2.4 | G33.5 | alert buttons | gap | 8 side by side (15 and 26); stacked 6 (and 16 before 15's Cancel) | - | same | **refutes** `dialog_button_gap` 12 (both presets; FM r90 NO SOURCE): 8 | `dialog.button_gap` |

**Settled:** alert paddings and gaps on 15 and 26. Not settled: whether 8 / 16 hold for an `NSPanel`-based dialog
other than `NSAlert` (no such case in the pass).

### F2D-3: alert text (goal G33.8, G33.9; FM r93)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2D-3.1 | G33.8 | message text | font | `.SFNS-Bold` 13 on 15 and 26 | - | both runs, `dialogs/probe.toml` (message field font) | confirms the presets' alert title 13 pt weight 700 (FM r93: "not measured on 11+": now measured) | `dialog` title label |
| F2D-3.2 | G33.8 | informative text | font | `.SFNS-Regular` **11** on 15, 13 on 26 | - | same | **refutes** the body label's 13 pt for macos-monterey's dialog (the body text style, `font_size_pt` 13; that `typography.body` takes it was not traced further here); confirms 13 for tahoe | `dialog` body label |
| F2D-3.3 | G33.9 | text alignment | across | 15: message ink x 102 to 158 (centre 130 = 260 / 2), informative centred, in every case (`alignment_raw` 1). 26: centred (icon at x 98) for message only, 2 or 3 buttons, accessory; **leading** (icon at [20, 20], message ink from x 23, `alignment_raw` 4) when informative text or the suppression box is shown | the rule's trigger beyond these cases | both runs; layers' ink | new: 26 switches between centred and leading alerts | `dialog` layout |

### F2D-4: the alert panel (goal G33.1, G33.2)

Set-up: the probe's layer from the over-black and over-white captures (body alpha, fill, corner fits, shadow).
In darkAqua the window's dark outline joins the fit (the bezel grows to 266 x (h + 20) on 15), so dark radii are
not used.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2D-4.1 | G33.1 | alert panel, macOS 15 | fill | body alpha 0.655, fill #d7d7d7a7 (L); 0.635, #2b2b2ba2 (D), every case (the same values MAC-18.4 has for the popover) | the panel with Reduce Transparency on (the image's setting; no valid layer of it) | run 51709888734 15, `<appearance>/alert-*-layer.png`, `dialogs/probe.toml` layer measures | bears on the presets' panel fill (`roles.dialog.background` or `background`, opaque): under RT off the alert is a translucent material; not refuted for RT on | `dialog.panel` fill |
| F2D-4.2 | G33.2 | alert panel, macOS 15 | corners | 9.25 (L, rms 0.11, both top corners, every case) | D (outline-affected: 13.5, rms 1.24) | same | consistent with `corner_radius_lg` 10 within the fitters' 0.5 difference (FM r48's fitter gives windows 10.25 where this one gives 9.75) | `dialog.panel` corners |
| F2D-4.3 | G33.1 | alert panel, macOS 26 | fill | body alpha 0.725, fill #f4f4f4bb (mode #f7f7f7b9) (L); 0.694, #161616b6 (mode #161616b1) (D) | RT on | run 51712932105 26, same files | as F2D-4.1 | same |
| F2D-4.4 | G33.2 | alert panel, macOS 26 | corners | 26.0 to 26.25 (L, rms 0.9 to 1.0); D 27.5 (rms 0.87, outline-affected) | the true continuous-corner radius (a circle fit runs large) | same | **refutes** macos-tahoe's `corner_radius_lg` 10 for the alert (about 26, like a toolbar window, F2W-6.2) | same |
| F2D-4.5 | G33.1 | alert panel | shadow | strongest outside #0000006d (15 L), #0000006e (26 L) | layers | both runs | new | `dialog.panel` shadow (G09.1) |
| F2D-4.6 | - | 26 accessory case | layer validity | the accessory case's layer has 516 alpha-out-of-range pixels (L) and a channel spread of 255 (D): the text field's focus ring and caret differ between the two captures | - | run 51712932105 26 | its panel values agree with the other cases'; its field region not used | - |

**Settled:** light panels under RT off. Not settled: the panel under Reduce Transparency on and the dark radii;
smallest: the dialogs pass once with Reduce Transparency left on, and a contour fit that ignores the outline.

### F2D-5: popover motion (goal G32.5, G06.6, G06.7)

Set-up: the probe shows an `NSPopover` (min-Y edge and max-X edge) and polls the probe's windows
(`CGWindowListCopyWindowInfo`: bounds and alpha) through entrance and exit. A poll is a sample, not a frame: the
values are bounds at the poll's resolution (about 5 to 100 ms between changes).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2D-5.1 | G32.5, G06.6 | popover, macOS 15, Reduce Motion on | entrance, exit | a window-alpha fade, no frame change (226 x 126 throughout): entrance from 0 (or 0.13) to 1.0 in 188 to 292 ms (e.g. 51709888734 aqua min-Y: 0.385 at 59 ms, 0.651 at 140, 0.918 at 193, 1.0 at 266); exit from 1.0 to gone in 231 to 288 ms; the same under Increase Contrast (51667813609 `-contrast`: 221 to 228 ms in, 283 to 290 ms out) | the curve (too few samples) | runs 51709888734 15, 51707658674 15, 51667813609 15 `-contrast`; `dialogs/probe.toml` popover polls; `out/f2_dialogs-run1.txt` | new: under Reduce Motion 15 replaces the popover's motion by a fade | `popover` show / exit transition |
| F2D-5.2 | G32.5, G06.6 | popover, macOS 26, Reduce Motion on | entrance, exit | listed at alpha 1.0 at once (13 to 17 ms after the call; the process's first popover after 456 ms); exit gone in 11 to 21 ms (the first min-Y exit 237 ms) with alpha 1.0 until then: **no fade** | whether the panel's content animates inside an opaque window (a window alpha poll cannot see it) | run 51712932105 26 | new: 26 under Reduce Motion shows no window-level motion | same |
| F2D-5.3 | G32.5, G06.7 | popover, macOS 15, Reduce Motion off | entrance, exit | grows from the arrow's tip with a fade: min-Y aqua frames 38 x 21 at 15 ms, 128 x 71 (54), 204 x 114 (132), 220 x 123 (154), an overshoot 230 x 128 (229), 228 x 127 (343), 226 x 126 (512); alpha 1.0 by 200 to 227 ms; exit shrinks to 2 x 1 or smaller at the tip in 215 to 259 ms across the four, alpha 0 at 259 to 315 ms, the window gone at 502 to 524 ms | the curve | run 51667813609, job os-probe-macos-15-dialogs-reduce-motion-off, `dialogs/probe.toml` polls | new: a scale-from-anchor with overshoot, about 0.2 s to full alpha and 0.5 s to rest | same; `motion` spring (G06.2) |
| F2D-5.4 | G32.5, G06.7 | popover, macOS 26, Reduce Motion off | entrance, exit | the same shape: from 1 x 2 or 2 x 2 at the tip to an overshoot 230 x 128, then 226 x 126; alpha 1.0 216 to 220 ms after listing, back at 226 x 126 483 to 495 ms after listing; exit to a few px at the tip in about 263 to 300 ms (the first aqua min-Y exit starts only after 193 ms and ends at about 441), alpha 0 at 295 to 306 ms (aqua min-Y 462) | the curve | job os-probe-macos-26-dialogs-reduce-motion-off, same | new | same |

**Settled:** the popover's motion kinds and rough durations with Reduce Motion on and off. Not settled: the curves;
smallest: the dialogs pass with `screencapture -v` (video) of the popover region, Reduce Motion off.

### F2D-6: sheet motion (goal G33.11)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2D-6.1 | G33.11 | sheet | entrance, exit | every poll on every run reads the sheet "gone" (the sheet's window is not in the CG list while it moves; frames read after: 15 [290, 304, 260, 180], 26 [290, 348, 260, 96] in a 600 pt parent, as MAC-18.1 / 18.6) | the motion | all dialogs runs above | not settled: PF §2.22 `entrance` ❓ stays | `dialog.entrance` |

**Not settled:** the sheet's slide; smallest: a `screencapture -v` recording of the parent window while the sheet
is begun and ended (run C in the look-through's list).

## macOS F2: the events pass turned into rows (P10b)

2026-12-26 (written 11:07 to 11:08 by the file times). Unit F2 of the 0.8.4 plan, pass `events`, for `goal.md`'s rows G05.1 to G05.6, G05.9
and G05.13 (timings: tooltip show, hide, reshow, linger, double click, drag start, key repeat, spring loading) and
G34.1 to G34.8 (tooltip; its pixels are not used, see below). Row ids `EVENTS-n.m` are this file's own; the
orchestrator renumbers them. `rows.md` MAC-5 holds an earlier run's tooltip rows (5.1 show delay, 5.2 linger at least
300 ms, 5.3 reshow under 1.9 s, 5.4 the 28 x 18 panel at the cursor's x); these rows repeat and extend them. Nothing
in the repo was changed.

**Run and jobs read.** Run 51618929382 (run 2), jobs `os-probe-macos-15-events` (macOS 15.8.3, 24H241, image
macos15 20261215.0602.1) and `os-probe-macos-26-events` (macOS 26.7.3, 25G342, image macos26 20261215.0569.1);
file `runs/51618929382/os-probe-macos-<v>-events/button-pass-events/probe.toml`, table
`[macos.button_pass.events]` (sub-tables named in the source column). Settings: no setting changed; Reduce Motion and
Reduce Transparency on (the images'), Increase Contrast off; scale 1 (`mainScreen_backingScaleFactor` 1.0); the
window key and the app active (`isKeyWindow`, `NSApp_isActive` true).

**Not used:** the tool tip captures of this run (`<appearance>/tool_tips/*`: taken before the backdrop fix, invalid;
run B retakes them, P10d), so no tooltip colour, corner, shadow or text inset is read here. The window frames, levels,
classes and times in the same tables come from the window list and the clock, not from the captures, and are used.
The pass's two screen recordings (typing-pointer, drag-over) belong to other goals and are not read here.

**Tool.** None new: the values are `probe.toml` reads, quoted as written (times rounded to 1 ms), read with
Python's `tomllib` in this session; the frame arithmetic is stated in each row.

### EVENTS-1: tooltip timing (goal G05.1 to G05.4, G34.6)

Set-up (`method`): a push button "Tip" with the tool tip "Tip", buttons "Next", "Long", "Lines" beside it; per trial
the cursor parked in the window, then warped and moved onto the button; the window list polled every 5 ms for a window
whose class holds ToolTip.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| EVENTS-1.1 | G05.1 | a tool tip | show delay | after the cursor rested 1000 ms (cold), 300 ms after a shown tip (warm, the park lasting 1832 / 2146 ms) and 5000 ms (rested): 1576 / 1516 / 1504 ms (15), 1577 / 1577 / 1583 ms (26); the per-appearance trials 1504 to 1579 (15), 1559 to 1591 (26); every other trial's first show 1504 to 1566 (15), 1576 to 1588 (26) | a shorter delay with `NSInitialToolTipDelay` set (absent on the images) | `tool_tip.<trial>.shown_after_ms`; `<appearance>.tool_tips.<tip>.shown_after_ms`; `tool_tip_more.*.shown_after_ms` | **confirms** G05.1's known value (FM r32, about 1500 to 1600) and repeats MAC-5.1; the presets state no tooltip delay (`UiTimings::default()`, all None): new for the model | `timings.tooltip_delay_ms` |
| EVENTS-1.2 | G05.2 | a shown tool tip, the pointer resting on it | hide | still shown 30000 ms after it appeared (the trial's end), on 15 and 26 | a hide after more than 30 s | `tool_tip_more.rest_on_tip.hidden_after_shown_ms` | new: no automatic hide within 30 s | `timings.tooltip_duration_ms` (none) |
| EVENTS-1.3 | G05.3, G05.4 | a shown tool tip, the pointer moved off to an empty point and back after 100, 300, 600, 1000, 1500 ms | linger, reshow | 15: last seen 106, 307, 612, 1022 ms after leaving (it stays up while the pointer is away, to the return), and in the 1500 ms trial hidden 1269 ms after leaving; 26: 117, 320, 617, 1018, 1501 ms (still up at every return); back after 100 or 300 ms: it stays shown (2 s watched); back after 600, 1000 or 1500 ms: it goes and shows again 1526, 1516, 1508 ms (15) and 1568, 1574, 1575 ms (26) after the return, the full delay, even where it was still up at the return (600 and 1000 ms) | the cut-off between 300 and 600 ms | `tool_tip_more.returns.away_<n>_ms` (`last_seen_after_leaving_ms`, `visible_at_return`, `reshown_after_return_ms`) | extends MAC-5.2 (lingers at least 1022 ms; 1269 ms on 15) and MAC-5.3 (a return after 600 ms or more waits the full delay again) | `tooltip` interaction |
| EVENTS-1.4 | G05.3, G34.6 | a shown tool tip, the pointer moved to the neighbour "Next" | change | the same panel (window 58 on 15, 63 on 26) moves to Next and shows its text 339 ms (15) and 327 ms (26) after the move, without the full delay | the time against the move's own length (the move is posted in steps) | `tool_tip_more.move_to_neighbour.changes` | new: a shown tip passes to the next tool without the delay | `tooltip` interaction |

### EVENTS-2: tooltip place and size (goal G34.1 to G34.4, G34.7)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| EVENTS-2.1 | G34.7 | the tool tip panel | place | left edge at the cursor's x floored (cursor Quartz x 487.0, 561.5, 632.0, 703.5 to panel 487, 561, 632, 703 on 15; 482.0, 556.5, 627.0, 698.5 to 482, 556, 627, 698 on 26), top 19 below the cursor (Quartz 301 against 282 on 15, 305 against 286 on 26), for every tip; an `NSToolTipPanel` at window level 103 | placement near a screen edge | `<appearance>.tool_tips.<tip>` (`cursor_quartz_xy`, `window_frame_quartz_xywh`, `window_level`, `window_class`) | repeats MAC-5.4; new: 19 pt below the pointer | `tooltip` placement |
| EVENTS-2.2 | G34.2 | the panel's height | padding vertical, line | 18 for one line ("Tip", "Next"), 32 for "First line\nSecond line", 102 for the 300-character tip (seven lines), on 15 and 26: height = 2 p + n L holds for n 1, 2, 7 only with L 14 and p 2 | the text's own place inside the panel (the captures are invalid) | `window_frame_quartz_xywh` of tip, next, lines, long | **refutes** the macos-monterey `tooltip_padding_vertical` 4 (it would give 22, 36, 106 with a 14 pt line): padding 2 top and bottom; settles FM r68 for 15 and 26; macos-tahoe states none: 2 measured | `tooltip` padding vertical |
| EVENTS-2.3 | G34.2 | the panel's width | padding horizontal | "Tip" 28 wide, "Next" 37, the two-line tip 74, on 15 and 26 | the text's width (no valid capture), so the side padding | same | open: run B's valid captures give the text's ink and so the padding; the presets' 4 neither confirmed nor refuted | `tooltip` padding horizontal |
| EVENTS-2.4 | G34.3 | the panel's greatest width | max width | the 300-character tip ("The quick brown fox jumps over the lazy dog. " repeated) wraps to a panel 253 wide on 15 and 26 | where each line breaks (no valid capture), so whether the next word would have fitted under a larger cap | same | not settled: the cap lies between 253 less the side padding and that plus the longest word that wrapped; the presets' `tooltip_max_width` 300 (uncited, FM r71) is neither confirmed nor refuted; the smallest run is a tip of many one-letter words ("a a a ..."), whose panel width is then the cap within one letter and a space | `tooltip` max width |
| EVENTS-2.5 | G34.1, G34.4, G34.8 | the panel's fill, outline, corners, shadow, text colour; its exit | look, exit | not read here (captures invalid) | all | - | open: run B | `tooltip` look |

### EVENTS-3: pointer timings and defaults (goal G05.5, G05.6, G05.9, G05.13)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| EVENTS-3.1 | G05.5 | dragging selected text in an `NSTextView` (a mouse-down on the selection, then one mouse-dragged event a point every 16 ms) | drag start distance | after an 800 ms hold, moves of 1, 2, 3 pt start no drag (the pasteboard unchanged; the selection becomes a caret or one character), 4, 5, 6, 8, 10 pt start one (the drag pasteboard changes once, the selection kept), on 15 and 26 | sub-point moves; another view than the text view; a move along both axes on 15 (26: MAC-62.5, run 53225646206, 2027-01-02) | `drag_start.distance_after_hold.<n> pt` (`drag_pasteboard_changes`, `selectedRange_after`) | **confirms** G05.5's known drag threshold 4 for this case | `timings.drag_threshold` |
| EVENTS-3.2 | G05.5 | the same, moved 12 pt after a hold of 0 to 800 ms | hold before the move | 15: a drag starts after every hold, 0 ms included; 26: no drag after 0 ms (the text selected instead, `1 +2`), a drag after 50 ms and longer | holds between 0 and 50 ms on 26 | `drag_start.hold_before_distance.<n> ms` | new: on 26 a drag of selected text needs the button held some time (at most 50 ms) before the move; no model field | none |
| EVENTS-3.3 | G05.5, G05.6 | two posted clicks | double click | not read: every trial's two mouse-downs have click count 1 and 1, at 0 pt and 100 ms apart included; posted events (`CGEventCreateMouseEvent` without a click state) do not form a double click | the double-click interval and distance | `double_click.<group>.<trial>.mouseDown_clickCounts` | open: the smallest run sets `kCGMouseEventClickState` 2 on the second pair, as a real mouse does, and lets AppKit decide by time and distance | `timings.double_click_ms`, distance |
| EVENTS-3.4 | G05.5, G05.9, G05.13 | the system defaults | values | `NSEvent.doubleClickInterval` 0.5 s, `keyRepeatDelay` 0.5 s; `com.apple.springing.enabled` 1, `.delay` 0.5; `NSInitialToolTipDelay`, `NSDragAndDropTextDelay`, `com.apple.mouse.doubleClickThreshold`, `NSTextInsertionPointBlinkPeriodOn` and `Off` absent; the same on 15 and 26 | the user's own values on a Mac (the images' are the defaults) | `NSEvent`, `defaults` | **confirms** G05.5's double click 500 ms, G05.9's key repeat delay 500 ms and G05.13's spring loading 500 ms (F080) as the images' values; the presets state no timing | `timings.double_click_ms`, `key_repeat_delay_ms`; spring loading: no field |

### What these rows settle and what they leave

Settled on 15 and 26: the tooltip's show delay (about 1500 to 1590 ms), no automatic hide within 30 s, its linger and
reshow rules, the move to a neighbour, its place (the cursor's x, 19 pt below), its vertical padding (2) and line
(14); the drag start distance (4) for selected text; the double-click interval as a system value (0.5 s).

Refuted preset values: `tooltip_padding_vertical` 4 (macos-monterey). Confirmed known values: G05.1's show delay, G05.5's drag threshold 4 and double click 500 ms, G05.9's key repeat delay 500 ms, G05.13's spring loading 500 ms. The
presets' timings are all None: the measured delays are new values, not refutations.

Open, each with its smallest run: the tooltip's look, side padding and text place (run B); the tooltip's greatest
width (a tip of one-letter words); the double click (posted clicks with a click state); a near-edge tooltip
placement (a tip at the screen's right edge); scale 2 (a Mac).

## macOS F2: the focus-rings pass turned into rows (P10c)

2026-12-26. Rows for the goal list `goal.md` from the focus-rings passes already run; no new run. Row ids F2F-n
(this file's own). Form as rows.md's. rows.md's MAC-3 (the ring round a plain view: 4 px, offset -1, colours),
MAC-16 (its motion) and MAC-19 (a link draws none) are not repeated; these rows add the ring per control, the
Tab order, and what a click does.

**Runs read** (folder `runs/<run>/os-probe-macos-<v>-focus-rings/button-pass-focus-rings-kbd-<0|2>/`:
`probe.toml`, `settings.txt`, `<appearance>/` captures):
- 51709888734, jobs `os-probe-macos-15-focus-rings` (15.8.3, 24H241) and `os-probe-macos-26-focus-rings`
  (26.7.3, 25G342): 0 error lines in all four passes. The values below are this run's.
- 51707658674 (15): Tab, click and ring reads identical to 51709888734's (compared as hashes of the printed lines).
- 51701084112 (15 and 26): rings identical; Tab and clicks identical except the link, which this run did not click
  (its error: "a click follows https://example.com into the browser ... the link's ring is read by Tab only").
- 51695951352 (15) and 51618929382 (15 and 26): **not used**: after the link's click Safari's window covered the
  probe's ("1 of 1 post points lie on another window ... owner Safari"; "the probe's application is not active:
  no key event is posted").

**Settings** (`settings.txt`): `AppleKeyboardUIMode` written 2 (Full Keyboard Access on; `isFullKeyboardAccessEnabled`
true) or 0 (off; false), read back, restored after; Reduce Motion and Reduce Transparency on (the image's);
scale 1.

**Method** (the pass's): a key window holding a push button, check box, radio button, switch, slider, segmented
control, pop-up button, text field, table and link; Tab posted repeatedly and each control's ring found as the
pixels differing from the rest capture by more than 8; then each control clicked. **Reading:**
`tools/f2_focus_rings.py` (Tab sequences, ring boxes relative to the control's frame, band width, outer-corner
circle fits, the strongest ring pixel, click results), run twice: `out/f2_focus_rings-run1.txt` and `-run2.txt`,
identical (`cmp`).

**Presets compared:** `native-theme/src/presets/macos.rs` at `origin/v0.8.3-core` 80c50b6d6 (`focus_ring_width`
3, `focus_ring_offset` -1, both presets); PF §2.1.5 (`focus_ring_keyboard_only` ❓).

### Summary

| row | goal rows | what | answer | settled? |
|---|---|---|---|---|
| F2F-1 | G07.7 | Tab order and trigger | Full Keyboard Access on: push, check box, radio, switch, slider, segmented, pop-up, text field, table, then wraps (the link never); off: text field and table only | yes |
| F2F-2 | G07.7 | what a click focuses | a click on a button-like control, slider or pop-up leaves the window first responder (no ring); on the text field it focuses it with its ring; on the table it focuses it and selects a row, no ring | yes, in both modes |
| F2F-3 | G07.2, G07.5, G07.6, G07.8 | ring per control | which part is ringed, box, band, corner radius per control on 15 and 26 | yes at scale 1; **refutes** `focus_ring_width` 3 again (band 4) |
| F2F-4 | G24.14 | a focused table | no ring and no row change on Tab with no row selected | yes for that case |

### F2F-1: Tab order and the keyboard rule (goal G07.7)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2F-1.1 | G07.7 | key view loop, FKA on | order | Tab makes first responder in turn: push, checkbox, radio, switch, slider, segmented, popup, text_field, table, then push again; the link is never reached (`canBecomeKeyView` false); the same on 15 and 26, aqua and darkAqua | Shift+Tab; what Space and Return do on 15 (26: MAC-63.17, run 53228675521, 2027-01-02) | run 51709888734, jobs os-probe-macos-{15,26}-focus-rings, `button-pass-focus-rings-kbd-2/probe.toml`; `out/f2_focus_rings-run1.txt` (`tabs`) | new: with Full Keyboard Access every control takes the focus by Tab | `focus_ring` trigger; keyboard model |
| F2F-1.2 | G07.7 | key view loop, FKA off | order | Tab alternates text_field and table only; buttons, check box, radio, switch, slider, segmented and pop-up are skipped; 15 and 26 | - | same run, `button-pass-focus-rings-kbd-0/probe.toml` | new: without it only text-entry and list views take the focus by Tab (PF §2.1.5 `focus_ring_keyboard_only` ❓ gets its rule: the ring follows the focus, and which controls can hold it depends on Full Keyboard Access) | same |

### F2F-2: what a click focuses (goal G07.7)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2F-2.1 | G07.7 | push, check box, radio, switch, slider, segmented, pop-up | click | first responder stays the window (`NSWindow`), no ring; the changed pixels are the control's own state change (check box 18 x 18 or 16 x 16 box, switch, segment), the push button, slider and pop-up none after the click; in mode 2 and mode 0 alike; 15 and 26 | - | run 51709888734, both modes' `probe.toml` (`click`) | new: a click never shows a ring on these controls, even with Full Keyboard Access | `focus_ring` trigger |
| F2F-2.2 | G07.7 | text field | click | first responder its field editor (`NSTextView`) and the ring drawn: box [-2, -2, 38, 25] for the 34 x 21 field (15), [-3, -3, 44, 30] for 38 x 24 (26), in both modes | - | same | new: a text field rings on a click too | same |
| F2F-2.3 | G07.7, G24.14 | table | click | first responder the table, row 1 selected; the change is the row's selection [10, 34, 180, 24], no ring; both modes | - | same | new | `list` focus |
| F2F-2.4 | G07.7 | link | click | first responder an `NSTextView`, link index 2; nothing drawn (MAC-19) | - | same | confirms MAC-19 | - |

### F2F-3: the ring per control (goal G07.2, G07.5, G07.6, G07.8)

Set-up: the ring after Tab in mode 2, its box relative to the control's frame (x, y, width, height), the band's
width across one side, the outer corner's circle fit (a threshold mask, about ±1 px), the colour where the ring
is strongest.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2F-3.1 | G07.8 | ringed part, macOS 15 | which part, box | push [4, 2, 67, 26] in its 75 x 32 frame (round the bezel, 3 px outside it); check box [-1, -1, 20, 20] round the box only, not the label; radio [-1, -1, 20, 20], a circle round the button only; switch [-1, -2, 44, 28] round the track; slider [57, -1, 26, 26] round the **knob only**; segmented [0, -1, 42, 26] round the **selected segment only**; pop-up [0, -2, 104, 26]; text field [-2, -2, 38, 25] | scale 2; other control sizes | run 51709888734 15, `button-pass-focus-rings-kbd-2/<appearance>/` captures; `out/f2_focus_rings-run1.txt` (`ring`) | new: answers G07.8 (check box and radio: the box, slider: the knob, segmented: the selected segment) | `focus_ring` per widget |
| F2F-3.2 | G07.8 | ringed part, macOS 26 | which part, box | push [-3, -3, 71, 30] (frame 65 x 24); check box, radio [-3, -3, 22, 22]; switch [-3, -3, 60, 30]; slider [57, -3, 26, 22] (knob); segmented [-3, -3, 51, 30] (selected segment); pop-up [-3, -3, 92, 30]; text field [-3, -3, 44, 30] | same | run 51709888734 26 | new; 26 rings the same parts | same |
| F2F-3.3 | G07.2 | band | width | 4 px on straight sides (5 where it crosses the radio's and switch's curves), 15 and 26 | scale 2 | same | **refutes** `focus_ring_width` 3 (both presets; MAC-3.1 already, now on every control) | `focus_ring.stroke.width` |
| F2F-3.4 | G07.6 | band | outer corner radius | 15: push, segmented, pop-up 7.0; check box 5.5; radio 9.0 (circle); switch 12.75; text field about 2.25 (square field). 26: push, check box, segmented, pop-up, text field 7.5; radio 10; switch 14 | the inner edge's radius | same | bears on G07.6 (`corners` follow the part): the outer radius runs 1.5 to 2 px above the part's own (15 push 5 to 7, check box 3.5 to 5.5, square text field 0 to about 2; 26 push 6 to 7.5; the parts' radii FM r1, r44, r45, r106), short of the 3 px a strictly concentric outer edge 3 px out would add; at ±1 px the fit does not decide | `focus_ring.corners` |
| F2F-3.5 | G07.3 | band | colour | 15 L #80b3fa over #ffffff, #7caef6 over #f6f6f6; 15 D #206892 / #216993 over #252525 / #282828; 26 L #80b3fa over #ffffff; 26 D #1c648e over #1e1e1e | alpha (one backdrop) | same | agrees with MAC-3.3 | `colors.focus_ring` |

**Settled:** ringed parts, band 4, colours at scale 1 under Reduce Transparency on. Not settled: scale 2; the
ring's inner edge per control; smallest: the focus-rings pass at a backing scale of 2 (offscreen render at 2x as the
button pass does).

### F2F-4: a focused table (goal G24.14)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2F-4.1 | G24.14 | table focused by Tab | ring | no pixel changes (no ring round the table, `selectedRow` -1), 15 and 26, both modes | a focused table with a selected row (the selection's emphasis change); a cell-based table | run 51709888734, `probe.toml` (`tabs`: table, changed 0) | new: AppKit's view-based table draws no focus ring when focused with no selection | `list` item_focus |

**Not settled:** what focus changes on a table with a selected row; smallest: the focus-rings pass with row 0
selected before Tab reaches the table, captured focused and unfocused.

## macOS F2: the interaction pass turned into rows (P10c)

2026-12-26. Rows for the goal list `goal.md` from the interaction pass already run; no new run. Row ids F2I-n (this
file's own). Form as rows.md's.

**Run read.** 51667813609, jobs `os-probe-macos-15-interaction` (15.8.3, 24H241) and
`os-probe-macos-26-interaction` (26.7.3, 25G342), file `button-pass-interaction/probe.toml` (no captures: the pass
reads state only). No `error` key on either; the window key and the application active
throughout (`isKeyWindow`, `NSApp_isActive` true), Full Keyboard Access off (`isFullKeyboardAccessEnabled` false).
**Settings** (`settings.txt`): nothing changed: Reduce Motion and Reduce Transparency on (the image's).

**Method** (the pass's `[macos.button_pass.interaction].method`, summarised): a key window 900 x 560 holding a text
field "The quick brown fox", a text view "The quick brown fox\njumps over the lazy dog", a list and a source-list
table of 24 rows (labels alpha, bravo, beta, charlie, ... in the probe's source
`tools/os-probe/src/macos/buttons/interaction.rs` on `origin/v0.8.4-probes`; multiple selection), an outline
(Parent with Child 1 and Child 2, then Item), a pop-up button, a combo box, a push button and a check box that count
their actions, a slider 0 to 100 at 50, a scroll view inside a scroll view. Every event a CGEvent posted at the HID
tap. Each list case starts from row 0 selected; each click case clicks row 1 first; each combo case sets its text
back to "Item 1" (the source, `list_table` and the popup/combo loop).

**Reading.** `tools/f2_interaction.py` (every key of the interaction table flattened, 15 and 26 side by side),
run twice: `out/f2_interaction-run1.txt` and `-run2.txt`, identical (`cmp`). Unless a row says otherwise, 15 and 26
read the same.

### Summary

| row | goal rows | what | answer | settled? |
|---|---|---|---|---|
| F2I-1 | G13.12 | text field keys | ⌘ and ⌥ arrows move to line and word ends; Home / End do nothing; ⇧Home / ⇧End extend to the start / end; Up / Down go to the start / end; Escape keeps the typed text | yes, except ⌘A (see F2I-1.6) |
| F2I-2 | G14.4 | text view keys | as the field; Down keeps the column on the next line; ⇧End extends to the document's end | yes, except ⌘A |
| F2I-3 | G24.13, G25.7 | list and sidebar | Down / Up move the selection; End scrolls without selecting; type-select is incremental; ⇧-click extends, ⌘-click adds | yes; the half-hidden row not measured |
| F2I-4 | G24.15 | outline keys | Right expands, Down enters the child, Left goes to the parent, Left again collapses | yes |
| F2I-5 | G28.10 | pop-up and combo box keys | pop-up opens on Space, Down, ⌥Down; combo opens on Down only; typing replaces the combo's selected text | yes |
| F2I-6 | G05.12 | long press | a press held 0.1 to 10 s still clicks once | yes |
| F2I-7 | G04.11 | context menu dismissal | a press outside closes the menu and is not delivered | yes |
| F2I-8 | G04.7, G05.14 | wheel | one line = 10 pt in a scroll view, 24 pt (one row) in the list; no chaining at an inner view's end | yes for a line (mouse) event |
| F2I-9 | G05.15 | slider keys | Right +5 (of 0 to 100); ⌥Right the same; Page Up to 100 | partly |
| F2I-10 | G05.6 | double-click distance | not measured: posted clicks never counted as a double click | no |
| F2I-11 | G22.14 | menu keys | Down stops at the last item (no wrap); a letter selects the first match; Right opens a submenu, Left closes it | yes |

### F2I-1: text field keys (goal G13.12)

Set-up: per key the text set back, the field made first responder, the caret at 4 (after "The "), the key posted,
the field editor's `selectedRange` [location, length] read.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-1.1 | G13.12 | text field | Home, End | caret stays [4, 0] for both | - | run 51667813609, jobs os-probe-macos-{15,26}-interaction, `button-pass-interaction/probe.toml` `[...interaction.text_field.home]`, `.end`; `out/f2_interaction-run1.txt` | new: Home and End do not move the caret in a text field | `input.interaction` |
| F2I-1.2 | G13.12 | text field | ⌘←, ⌘→, ⌥←, ⌥→ | [0, 0], [19, 0] (line start, end); [0, 0], [9, 0] (word start, end of "quick") | - | same, `.cmd_left`, `.cmd_right`, `.opt_left`, `.opt_right` | new | same |
| F2I-1.3 | G13.12 | text field | ⇧Home, ⇧End | [0, 4], [4, 15]: the selection extends to the start / end (where plain Home / End do nothing) | - | same, `.shift_home`, `.shift_end` | new | same |
| F2I-1.4 | G13.12 | text field | ⇧⌘←, ⇧⌘→, ⇧⌥←, ⇧⌥→ | [0, 4], [4, 15], [0, 4], [4, 5] | - | same | new | same |
| F2I-1.5 | G13.12 | text field | Up, Down | [0, 0], [19, 0]: to the start / end | - | same, `.up`, `.down` | new | same |
| F2I-1.6 | G13.12 | text field | ⌘A | [4, 0]: nothing selected | whether a real application selects all: ⌘A usually reaches `selectAll:` through the Edit menu's key equivalent, and the probe sets no main menu (no `setMainMenu` in `tools/os-probe/src` on `origin/v0.8.4-probes`); not verified that this is the cause | same, `.cmd_a` | not settled | same |
| F2I-1.7 | G13.12 | text field | Escape after typing | "x" typed: "The xquick brown fox", caret [5, 0]; Escape changes nothing (text and caret kept, still first responder) | - | same, `.escape_after_typing` | new: Escape does not revert an edit | same |

### F2I-2: text view keys (goal G14.4)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-2.1 | G14.4 | text view | Home, End | caret stays [4, 0] | whether it scrolls (no scroll read) | same run, `[...interaction.text_area.*]` | new | `text_area.interaction` |
| F2I-2.2 | G14.4 | text view | ⌘ / ⌥ arrows | ⌘← [0, 0], ⌘→ [19, 0] (end of the first line), ⌥← [0, 0], ⌥→ [9, 0] | - | same | new: as the field | same |
| F2I-2.3 | G14.4 | text view | ⇧ with each | ⇧Home [0, 4]; ⇧End [4, 39]: to the **document's** end (43); ⇧⌘← [0, 4]; ⇧⌘→ [4, 15] (the line's end); ⇧⌥← [0, 4]; ⇧⌥→ [4, 5] | - | same | new | same |
| F2I-2.4 | G14.4 | text view | Up, Down | Up [0, 0] (first line: to the start); Down [24, 0]: column 4 on the second line (it starts at 20) | - | same | new | same |
| F2I-2.5 | G14.4 | text view | ⌘A; Escape after typing | ⌘A nothing (as F2I-1.6); Escape keeps "x" and the caret [5, 0] | ⌘A in an application with an Edit menu | same | ⌘A not settled | same |

### F2I-3: list and sidebar (goal G24.13, G25.7)

Set-up: the list (default style) and the sidebar (source list) read the same in every case; row height 24.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-3.1 | G24.13, G25.7 | list, sidebar | Down, Up | from row 0: Down selects [1]; after two Downs Up selects [1] | Page Down, Home on 15 (26: MAC-63.19, run 53225646206, 2027-01-02) | same run, `[...interaction.list.*]`, `[...sidebar.*]` | new | `list.interaction`, `sidebar.interaction` |
| F2I-3.2 | G24.13, G25.7 | list, sidebar | End | selection stays [0]; the clip scrolls to the end (y 0 to 456) | - | same, `.end` | new: End scrolls without moving the selection | same |
| F2I-3.3 | G24.13, G25.7 | list, sidebar | type-select | "b" selects row 1 (bravo); "e" 200 ms later selects row 2 (beta): the typed letters build one prefix | the reset time on 15 and 27 (26: about 1.25 s, MAC-62.4, run 53225646206, 2027-01-02) | same, `.type_select_b_then_e` | new | same |
| F2I-3.4 | G24.13, G25.7 | list, sidebar | ⇧-click, ⌘-click | after a click on row 1: ⇧-click row 4 selects [1, 2, 3, 4]; ⌘-click row 3 selects [1, 3] | - | same, `.shift_click_row_4`, `.cmd_click_row_3` | new | same |
| F2I-3.5 | G24.13 | list, sidebar | ⌘A | selection stays [0] | as F2I-1.6 | same, `.cmd_a` | not settled | same |
| F2I-3.6 | G05.11 | list | a click on a half-shown row | not measured: "no row lies across the visible rectangle's bottom edge" (visible rect 165 x 130 on 15, 163 x 130 on 26) | the reveal scroll and its delay | same, `.click_half_hidden_row` | not settled | `row_reveal_extra_ms` |

**Not settled:** the half-shown row; smallest: the interaction pass with the list's scroll view a height that cuts
a row (e.g. 130 + 12 pt) or scrolled by half a row first.

### F2I-4: outline keys (goal G24.15)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-4.1 | G24.15 | outline | Down, Up, Right, Down, Left, Left from row 0 (Parent, collapsed) | Down: row 1, 2 rows; Up: row 0; Right: row 0, **4 rows** (expanded); Down: row 1 (Child 1); Left: row 0 (to the parent), 4 rows; Left: row 0, **2 rows** (collapsed) | ⌥Right (expand all) on 15 (26: MAC-63.19, run 53225646206, 2027-01-02) | same run, `[...interaction.outline.steps]` | new | `list` outline parts, interaction |

### F2I-5: pop-up button and combo box keys (goal G28.10)

Set-up: each made first responder, the key posted, the probe's other windows polled every 5 ms for 1500 ms,
Escape posted once a new window is listed.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-5.1 | G28.10 | pop-up button | keys that open the list | Space: list window after 71 ms (15) / 87 ms (26); Down: 26 / 31 ms; ⌥Down: 16 / 55 ms; "i" and "t": no window within 1500 ms, selection stays item 0 | the selected item's change while open; the other keys on 15 (26: MAC-63.24, run 53225646206, 2027-01-02) | same run, `[...interaction.popup_and_combo.popup_*]` | new: Space, Down and ⌥Down open the pop-up | `combo_box.interaction` |
| F2I-5.2 | G28.10 | combo box | keys | first responder its field editor; Space: no list, the text becomes " " (consistent with "Item 1" being all selected on focus and the key replacing it); Down: list after 27 ms (15) / 56 ms (26), text "Item 1", index 0; ⌥Down: no list within 1500 ms; "i", "t": the text becomes "i" / "t", index -1, no list | completion (off by default; not set) | same, `.combo_*` | new: only Down opens the combo box's list | same |

### F2I-6: long press (goal G05.12)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-6.1 | G05.12 | push button, check box | a press held 100, 1000, 3000, 10000 ms | one action each time (`actions` 1, `state_after` 1) | a press that leaves the control before release | same run, `[...interaction.long_press.*]` | new: a press held however long still clicks once at release, with no repeat | `long_press_clicks` |

### F2I-7: context menu dismissal (goal G04.11)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-7.1 | G04.11 | the list's context menu | a press outside | a right-click on row 1 opens one menu window (after 36 ms on 15, 108 ms on 26); a left press (60 ms) on the push button 600 ms later: the button gets **no** action (0) and no menu window is left | - | same run, `[...interaction.context_menu]` | new: the press that dismisses the menu is consumed | `context_menu_dismissal` |

### F2I-8: the wheel (goal G04.7, G05.14)

Set-up: one scroll-wheel CGEvent of one line (`kCGScrollEventUnitLine`, wheel1 -1 or +1). Each dispatched NSEvent:
`scrollingDeltaY` ±1, `deltaY` ±1, `hasPreciseScrollingDeltas` false (a mouse wheel, not a trackpad). The list's
document is flipped (y down), the inner scroll view's is not (y up), so the same direction shows as opposite signs.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-8.1 | G05.14 | list | one line | wheel -1: clip y 144 to 168; +1: 168 to 144 (24 pt = one row) | a real wheel's acceleration (several events) | same run, `[...interaction.wheel.list_down]`, `.list_up` | new: a line in a table is its row height | `scrolling` (no field) |
| F2I-8.2 | G05.14 | scroll view | one line | inner clip 0 to 10 (+1 at the bottom) and 280 to 270 (-1 at the top): 10 pt a line | as above | same, `.inner_at_y_*` | new: AppKit's line in a plain scroll view is 10 pt | same |
| F2I-8.3 | G04.7 | inner scroll view at its end | chaining | wheel -1 at the inner's end (y 0) and +1 at its other end (y 280): neither the inner nor the outer clip moves (outer stays 200) | a trackpad's precise deltas with momentum | same | new: a line wheel event at an inner view's end does not scroll the outer view | `scroll_chaining` |

**Not settled:** precise (trackpad) scrolling and acceleration; smallest: the same pass posting
`kCGScrollEventUnitPixel` events with a scroll phase (the probe cannot post momentum as a trackpad does; whether
AppKit then chains was not tested).

### F2I-9: slider keys (goal G05.15)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-9.1 | G05.15 | slider 0 to 100, from 50 | Right, ⌥Right, Page Up | 55, 55 (`altIncrementValue` 0, so ⌥ adds nothing), 100 | Page Up's step (100 is the maximum: the step is at least 50); Ctrl with an arrow; other ranges; Up, Down, Home and End on 15 (26: MAC-63.18, run 53228675521, 2027-01-02) | same run, `[...interaction.slider_keys]` | new: an arrow moves a twentieth of the range (on this one slider); the design run's "step 10" is not AppKit's | `slider` keys (no field) |

**Not settled:** Page Up's step and whether the arrow step is a fixed fraction; smallest: the same keys from 10 on a
0 to 1000 slider.

### F2I-10: double-click distance (goal G05.6)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-10.1 | G05.6 | content view | click count | two clicks 300 ms apart (interval 0.5 s) at 0, 2, 4, 6, 8 pt apart: every mouse-down's `clickCount` 1, **even at 0 pt** | the distance | same run, `[...interaction.double_click]` | not settled: the posted events (built by `CGEvent::new_mouse_event`, no click state set in the probe's `post_mouse`) are never counted as a double click, so the distance cannot be read this way | `double_click_distance_px` |

**Not settled:** the distance; no posted-event run can show it while the poster sets the click state itself. No
smaller run is known that reaches the window server's own counting.

### F2I-11: menu keys (goal G22.14)

Set-up: the menus pass's menu-keys script inside this pass: a menu ("Item 1", "More" with "Sub 1" to "Sub 3",
"Item 3") popped up, then Down four times, "i", Down until More is highlighted, Right, Left, Escape, each read 80 ms
after.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2I-11.1 | G22.14 | pop-up menu | Down past the last item | highlighted 0, 1, 2, 2: stops at the last (no wrap) | Up past the first on 15 (26: it stays, MAC-63.22, run 53225646206, 2027-01-02) | same run, `[...interaction.menu_keys]` `key_reads` | new | `menu.interaction` |
| F2I-11.2 | G22.14 | pop-up menu | a letter | "i" highlights item 0 (the first starting with i) | two letters | same | new | same |
| F2I-11.3 | G22.14 | pop-up menu | Right, Left on a submenu item | Right: two menu windows (the submenu open), More still highlighted; Left: one window, More highlighted | the submenu's first highlighted item on 15 (26: the first one, MAC-63.22, run 53225646206, 2027-01-02) | same | new | same |
| F2I-11.4 | G22.14 | pop-up menu | shown and closed | menus shown 29 ms (15) / 24 ms (26) after the pop-up; still listed 80 ms after Escape; the probe's `closed_after_ms` 150 (15) / 157 (26) | what `closed_after_ms` is measured from (the menus pass's method; P10b's) | same | new | same |

## macOS F2: the menus pass turned into rows (P10b)

2026-12-26 (written 11:01 to 11:08 by `date` and the file times). Unit F2 of the 0.8.4 plan, pass `menus`, for `goal.md`'s part
P22 (menu), G28.8 (the pop-up button's and the combo box's open list), G05.8 (submenu timing) and G09.1 (the menu's
shadow). Row ids `MENUS-n.m` are this file's own; the orchestrator renumbers them into `rows.md`'s MAC series. Nothing
in the repo was changed.

**Runs and jobs read.**
- Run 51695951352 (head as in `rows.md` MAC-18), jobs `os-probe-macos-15-menus` (macOS 15.8.3, 24H241, image
  macos15 20261215.0602.1) and `os-probe-macos-26-menus` (macOS 26.7.3, 25G342, image macos26 20261215.0569.1):
  folder `runs/51695951352/os-probe-macos-<v>-menus/menus/` (`probe.toml`, `<appearance>/<case>-<state>-*-layer.png`).
  66 layer files on each image; the job's 6 `error` entries are the disabled case's hover and key states (the
  disabled item 1 is never highlighted: what MENUS-4.7 reads) and the section-header case, in both appearances. Settings (`menus/settings.txt` and
  `probe.toml` `[macos.environment.accessibility]`): Reduce Transparency written false for the pass and restored to the
  image's 1 after; Reduce Motion on (the image's); Increase Contrast off; scale 1, screen 1024 x 768.
- Run 51618929382 (run 2), the same two jobs: its menus layers do not solve (72 errors each, taken before the
  backdrop fix f66f60e1e), so none of its pixels is used; its reads other than layers (menu sizes, scan rows, the
  submenu's delay, the pop-up's and the combo list's frames, the Down-key record) are printed beside run 51695951352's
  as the repeat, and agree except the submenu delays quoted below.
- Not used: run 51667813609's `menus-contrast` and `menus-reduce-motion-off` (invalid layers; run A reruns them,
  P10d).

**Tool.** `tools/f2_menus.py <runs-dir>` (new): every case's `probe.toml` reads, and from each solved layer
(straight colour and alpha, one pixel a point) the panel's measures as the probe wrote them, the rim (rows and
columns 0 to 2), the shadow's alpha straight out from the frame's middle, the accent box of a highlighted row (pixels
of alpha >= 150/255, blue >= 200, blue - red >= 80) with its corner fitted as the probe fits corners, and per item row
the ink clusters (premultiplied distance from the panel fill above 40; a second pass with gaps of 2 px, a third above
10 for faint ink). Run twice to `out/f2_menus-run1.txt` and `-run2.txt`: identical (`cmp`). Coordinates below are
points from the menu window's frame top left.

**Composite arithmetic** used in the verdicts: a colour (c_t, a_t) over the solved fill (c_f, a_f) gives
a = a_t + a_f (1 - a_t), c = (c_t a_t + c_f a_f (1 - a_t)) / a.

### MENUS-1: the panel (goal G22.1, G22.2, G09.1)

Set-up (`probe.toml` `[macos.menus]` `method`): an `NSMenu` popped up with `popUpMenuPositioningItem:nil
atLocation:inView:` over a key window, captured over a black and a white backdrop at the floating level, the layer
solved from the two. Ranges over the 25 menu windows of the nine cases' rest, hover and key states per image and
appearance (the submenu's two-window states left out).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MENUS-1.1 | G22.1 | the panel | fill | 15: #d8d8d8 at body alpha 0.749 to 0.800 (L), #292929 at 0.729 to 0.786 (D); 26: #f8f8f8 at 0.694 to 0.795 (L), #232323 to #262626 at 0.745 to 0.799 (D); alpha at most 0.957 to 0.969 at rest | Reduce Transparency on (the runners' default: the pass turned it off); the material's blur (uniform backdrops only) | `menus/probe.toml` `<case>.<state>.<state>.menu_windows.w0.layer.measures` (`fill`, `body_alpha`, `alpha_max`); `out/f2_menus-run1.txt` | **refutes**, with Reduce Transparency off, the presets' opaque panel in the window background (`menu()`: `fill(c.background)`, #ececec / #323232 / #ffffff / #1e1e1e): the panel is a translucent layer | `menu.panel` fill; `MaterialSpec` where a run gives the blur |
| MENUS-1.2 | G22.2 | the panel | rim | a 1 px rim inside the frame: 15 #dcdcdccc to #e0e0e0cb over the #d8d8d8c6 fill (L), #606060c7 (D); 26 #ffffffd7 then #fefefeb1 (L), #757575cb (D) | its colour as a stroke against the fill (the layer gives the composite) | `edge top rows 0..2`, `left cols 0..2` lines | new | `menu.panel` outline |
| MENUS-1.3 | G22.2 | the panel | corners | top corners fit 15: 5.0 / 5.5 pt (L, rms 0.03 to 0.09), 6.5 / 7.0 (D, rms 0.11 to 0.21); 26: 12.0 to 12.25 / 12.5 to 12.75 (L, rms 0.39 to 0.62), 13.75 to 14.0 / 13.75 (D, rms 0.29 to 0.41) | the bottom corners; whether 26's poorer fits are a continuous curve (rms above 0.3 everywhere); why D fits larger (its dark outline, MENUS-1.4, is inside the fit's rows) | `corner_top_left`, `corner_top_right` | new: the presets state no menu corners | `menu.panel` corners |
| MENUS-1.4 | G09.1, G22.2 | the panel | outline and shadow | the first pixel outside the frame #00000045 (15 L), #000000de to #000000e2 (D: a dark 1 px outline), #00000048 (26 L), #000000dd (26 D); then a soft shadow, alpha (of 255) straight down from the middle, from the second pixel out: 38, 38, 33, 27 ... 0 at 19 px (15 L), 48, 45, 41 ... 0 at 18 px (15 D), 40, 37, 33 ... 1 from 19 to 22 px, 0 at 23 (26 L), 51, 45, 40 ... 1 from 20 to 22 px, 0 at 23 (26 D); above (15 L) 17, 15, 12 ... 0 at 11 px; to the right (15 L) 28, 24, 20 ... still 1 to 5 at 12 to 15 px (the 16 samples read); pixels of alpha >= 8/255 reach 11 to 12 left, 7 to 8 above, 11 to 12 right, 15 to 16 below (15 L), 12 to 13 / 8 to 9 / 12 to 13 / 16 to 17 (15 D), 10 / 6 / 10 / 14 (26 L), 11 / 7 / 10 to 11 / 15 (26 D); strongest outside #00000046 (15 L), #000000e3 (15 D), #00000049 (26 L), #000000df (26 D) | a fit of the shadow to blur and offset (the shadow fixture's work, K4) | `shadow alpha` line (plain_3 rest); `outside_frame` | new | `menu.panel` shadow layers |

**Settled:** the panel's solved fill, rim, top corners and shadow on 15 and 26, Reduce Transparency off. **Not
settled:** the panel with Reduce Transparency on; the blur; Increase Contrast (run A); scale 2 (a Mac).

### MENUS-2: rows, padding, label (goal G22.3, G22.4, G22.6, G22.13)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MENUS-2.1 | G22.4 | an item | row height | 22 (15), 24 (26): the highlighted row's span in the scan (15: item 0 at 5.5 to 26.5, item 1 27.5 to 48.5; 26: 5.5 to 28.5, 29.5 to 52.5) and the accent box's height (22 / 24); `NSMenu.size` 67 x 76 / 98 (3 / 4 items, 15), 71 x 82 / 106 (26); the same in run 51618929382 | - | `hover.scan_rows`, `menu.size_wh`; `accent box` lines | **confirms** `menu_row_height` 22 (macos-monterey) and settles FM r80 (22, and 24 for 26); macos-tahoe states none: 24 measured | `menu.item` least and greatest height |
| MENUS-2.2 | G22.3 | the panel | padding top and bottom | 5 and 5 on both: the scan's rows above item 0 (0.5 to 4.5) and below the last (71.5 to 75.5 on 15, 77.5 to 81.5 on 26) | - | `scan_rows` | new: FM r81's question settled for the panel; the presets' `menu_padding_vertical` 3 is the item's own padding inside its 22 (16 for the text), which this neither confirms nor refutes | `menu.panel` padding |
| MENUS-2.3 | G22.6 | an item's label | font | `NSMenu.font` `.AppleSystemUIFont` 13 pt on 15 and 26 | the font's line metrics in the row | `menu.font_name`, `font_pointSize` | confirms the menu font 13 | `menu.item_label` font |
| MENUS-2.4 | G22.13 | an item's label | place | ink from x 15 (15) and 17 (26) in a plain menu ("Item", "New", "Save", "Info" all start there; the glyph's own side bearing, under 1 pt for these capitals, not subtracted); cap ink y 11 to 20 in the row 5 to 27 (15: 6 above, 6 below) and y 12 to 21 in 5 to 29 (26: 7 and 7): centred | the side bearing; label centring of an odd row | `row n` lines, rest states | new; the presets' `menu_padding_horizontal` 12 (macos-monterey) is not confirmed: the label stands 15 from the panel's side and about 10 inside the highlight (MENUS-3.1) | `menu.item` padding, `label_centring` |
| MENUS-2.5 | G22.6 | an item's label | colour, hover colour | at rest #1b1b1bf7 (15 L), #e6e6e6f5 (15 D), #1c1c1cf3 to f4 (26 L), #e4e4e4 to #e5e5e5 f5 to f7 (26 D), the composite where a glyph covers a pixel; hovered #ffffff (every image and appearance) | - | `far` of the row clusters; `ink in the box` | consistent with labelColor #000000d8 / #ffffffd8 (the presets' `foreground`) over the measured fill: the arithmetic gives #1b1b1bf6, #e6e6e6f5, #1c1c1cf3, #e4e4e4f6; **confirms** `menu_hover_foreground` #ffffff | `menu.item_label` colour |
| MENUS-2.6 | G22.16 | the menu | least width | not read: every case's width follows its content (67 for "Item 1" to "Item 3" on 15: ink 15 to 48, then 18 to the side; 71 on 26: 17 to 50, then 20); `minimumWidth` 0 | a menu of a one-letter item | `menu.size_wh`, `minimumWidth` | open: the smallest run is one case with an item "I" | `menu` least width |

### MENUS-3: the highlight (goal G22.5)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MENUS-3.1 | G22.5 | the hovered or key-selected item | fill, inset, height, corners | the box inset 5 from both sides of the panel, the row's full height (22 / 24); fill #0b82ff at alpha 0.75 (layer #0b82ffbf, L on 15 and 26), #177be4bf (15 D), #1769e6bf (26 D); corners fit 3.75 pt (15 L, rms 0.03), 4.0 (15 D), 6.75 (26 L), 7.0 (26 D); hover (a posted mouse-move) and key (Down) draw the same box | the accent's effect on it (red accent: run D) | `accent box` lines, hover and key states of every case | **refutes** the presets' hover fill (`roles.selection.background`, #0064e1ff L, #0059d1ff D): the drawn box is a 75 % layer of another blue; new: inset 5, radius 3.75 to 4 (15) and 6.75 to 7 (26); settles FM r30 (rounded, measured) | `menu.item` hover fill, corners, margin |

### MENUS-4: shortcut, state column, icon, submenu, separator, disabled (goal G22.7 to G22.11, G22.14)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MENUS-4.1 | G22.8 | key equivalents ⌘N, ⇧⌘S, ⌥⌘I | column, colour | the key's letter starts at x 113 (15, menu 134 wide) and 115 (26, 138 wide), the same in every row ("I" at 114 / 116 by its side bearing): a left-aligned key column; the modifier glyphs end at x 107 (15) and 110 (26) in every row: right-aligned against it, 5 to 6 from the key; the letter N ends 13 (15) and 15 (26) from the panel's right; colour #969696d4 (15 L), #6c6c6ccb (15 D), #a6a6a6c6 (26 L), #666666d0 (26 D) | the least gap between label and shortcut (the label "Save As" ends at 60, the shortcut starts at 85, but the menu's width is not set by the probe) | shortcuts `row n` lines (gap-2 clusters) | new: the shortcut is drawn in the disabled text's colour (MENUS-4.6's values within 2 levels) | `menu.accelerator` label |
| MENUS-4.2 | G22.9 | items in the on, mixed, off states | check column | the check mark ink x 10 to 18 (9 wide, y 12 to 20 on 15, 13 to 21 on 26), the mixed dash x 11 to 19, 2 px high (y 37 to 38 on 15, 40 to 41 on 26); with a state item in the menu every label moves to x 23 to 24 (from 15 / 17); hovered, both marks #ffffff | the off state draws nothing (Off at 23, no mark) | states `row n` (gap 2) | new: a check column of about 23 - 15 = 8 (15) and 23 - 17 = 6 (26) pt more inset, the marks left of the labels' usual place | `menu.check_column` |
| MENUS-4.3 | G22.7 | an item with a 16 pt symbol image ("star", `setSize:` 16 x 16) | icon, gap | 15: icon ink x 15 to 28, y 31 to 44 (14 x 14), its label "Star" at 38 while the other items keep x 15 (no column); 26: icon ink x 17 to 28, y 36 to 46 (12 x 11) and every label at 36 to 37 (a column for all rows) | the image view's frame (only ink read); why 26 draws the 16 pt image smaller | icon `row n` | **refutes** `menu_icon_text_gap` 4 on 15: a 16 pt box holding ink 15 to 28 ends at 28 to 30, the label's ink at 38: a gap of 7 to 9 less the label's side bearing; on 26 the gap is 3 to 7 by the same bounds: not settled; `menu_icon_size` 16: not confirmed on 26 (12 x 11 ink) | `menu.icon`, `icon_text_gap` |
| MENUS-4.4 | G22.10 | an item with a submenu | arrow | a chevron 6 x 9 (x 77 to 82, y 34 to 42 on 15 in a 98 wide menu; x 79 to 84, y 37 to 45 on 26 in 102), its right end 15 (15) and 17 (26) from the panel's side, the labels' own inset; in the label's colour at rest, #fefefe hovered | - | submenu `row 1`; `ink in the box` | new | `menu.submenu_arrow` |
| MENUS-4.5 | G22.10 | the open submenu | offset | 15: parent [80, 589, 98, 76], submenu [173, 567, 64, 76] (screen): the submenu overlaps the parent's right edge by 5 (178 - 173) and its top is 22 below the parent's, so its first item (5 below its top) lines up with the More row (27 below the parent's top); 26: parent [80, 583, 102, 82], submenu [177, 559, 68, 82]: overlap 5, top 24 lower, first item on the More row (29) | - | `submenu.submenu_open.submenu.menu_windows.w{0,1}.frame_screen_xywh`; `windows_when_open` | new: offset across -5, down so the first items align | `menu.submenu_offset` |
| MENUS-4.6 | G22.6 | a disabled item | colour | #969696d4 (15 L), #6c6c6ccb (15 D), #a7a7a7c5 (26 L), #676767d2 (26 D) | - | disabled `row -1` (the disabled row) | **confirms** the presets' `disabled_text` #0000003f / #ffffff3f over the measured fill within 2 levels (arithmetic: #989898d4, #6b6b6bcb, #a9a9a9c6, #676767d3) | `menu.item_label` disabled colour |
| MENUS-4.7 | G22.14 | a disabled item | keys, pointer | Down from nothing: highlighted 0, then 2 (the disabled item 1 skipped), then 2 at each of six more presses (no wrap at the end); a pointer over the disabled row highlights nothing (the scan reads -1 there); on 15 and 26, both appearances, both runs | Up, wrap from the top, typing | disabled `key.highlighted_after_each_down`, `hover.scan_rows` | new: Down skips a disabled item and stops at the last (K555's data for macOS, in part) | `menu.interaction` |
| MENUS-4.8 | G22.11 | a separator item | room, line | 11 high on both (scan: -1 from 49.5 to 59.5 on 15, 53.5 to 63.5 on 26); a 1 px line at its middle (y 54 / 58, 5 below the item's top), x 14 to 52 in 67 (15: 14 in from each side) and 16 to 54 in 71 (26: 16 each side); line #bbbbbbcc (15 L), #515151c4 (15 D), #d6d6d6ba (26 L), #4c4c4ccc (26 D), the faint ink's farthest pixel | the line's colour as a stroke (only the composite) | separator `row -1 y 50..59` / `54..63` faint lines | new: settles exceptions 189 for macOS; the presets' separator fill (`c.border`) is not compared (only the composite is read) | `menu.separator` |
| MENUS-4.9 | G22.12 | a section header (`sectionHeaderWithTitle:`) | all | not read: the case's API check answered NO on 15 and 26 (`unavailable: the case needs an API this macOS lacks`) | everything | `section_header.error` | open: run C checks the class method | `menu.section_label` |
| MENUS-4.10 | (no field) | an item with a subtitle, one with a badge | room | the item with the subtitle "Subtitle" is 36 high (scan 27.5 to 62.5 on 15, 29.5 to 64.5 on 26), the subtitle a second line under the label; the badge "3" ink at x 92 to 97 in a 119 wide menu (15), 96 to 101 in 125 (26), in a capsule (seen in the layer, not measured) | the capsule's size and fill | subtitle_badge `row n`; `scan_rows` | new, no model field | - |

### MENUS-5: the pop-up button's and the combo box's lists (goal G28.8)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MENUS-5.1 | G28.8 | the pop-up button's open menu (button [80, 420, 160, 24] screen, Item 2 selected, pressed by a posted mouse-down) | frame, rows, check | window (Quartz) [67, 295, 160, 76] (15), [68, 295, 160, 82] (26): as wide as the button (the menu alone is 76 wide), 13 (15) and 12 (26) left of it; the selected row (22 / 24) at Quartz 322 to 344 (15) against the button's 324 to 348, exactly 324 to 348 on 26; Item 2 highlighted, a check mark at x 10 to 18, labels at x 24; the panel as MENUS-1 (fill #d8d8d8c6 body 0.749 L, #292929ba D on 15; #f8f8f8b3, #232323c2 on 26), the highlight as MENUS-3 | the button's own title position (not read), so the label-over-title alignment | `popup_button.open.windows`, `.menu_windows.w0.layer`; `popup` lines | new | `combo_box.list` |
| MENUS-5.2 | G28.8 | the combo box's list (box [280, 360, 160, 24] screen, items 1 to 8) | frame, rows | window at the normal level (layer 0), Quartz [275, 407, 172, 100] (15): 5 left and 7 right of the box, its top 1 over the box's bottom (408); [270, 407, 167, 100] (26): 10 left, 3 short of the right; `numberOfVisibleItems` 5, `itemHeight` 18, `intercellSpacing` 17 x 0, `hasVerticalScroller` YES, on both | its pixels: a normal-level window lies under the floating backdrop, so the layer is empty (`alpha_max` 0, nothing drawn) | `combo_box.open.windows`, `[macos.menus.combo_box]` | new for the frame and rows; colours open: the smallest run puts the backdrop below the list window (orderWindow:relativeTo: the list) | `combo_box.list`, `row_padding` |

### MENUS-6: timings and the closing (goal G05.8, G22.15)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MENUS-6.1 | G05.8 | a submenu | open delay | the second menu window listed 214.0 / 216.8 ms (15, L / D) and 221.0 / 223.1 ms (26) after the pointer reached the More row (run 51695951352); 213.2 / 230.3 and 224.1 / 243.1 ms in run 51618929382; windows polled every 5 ms | the close delay (`menu_hover_close_ms`) on 15 (26: at once, MAC-63.23, run 53225646206, 2027-01-02) | `submenu.submenu_open.menu_hover_open_ms` | new: `menu_hover_open_ms` about 215 to 245 (the presets state none) | `timings.menu_hover_open_ms` |
| MENUS-6.2 | G22.15 | a menu after `cancelTracking` | exit | the polling starts only when the tracking returns, 238 to 315 ms after `cancelTracking`: on 15 the window is then still listed at alpha 0.000 and gone 6 to 20 ms later; on 26 it is already gone at the first poll; Reduce Motion on | whether it fades in the first 240 ms (not seen); with Reduce Motion off (run A's `menus-reduce-motion-off` has the same blind span) | `<case>.<state>.close_samples`, `closed_after_ms` | open: no fade can be read; the smallest run polls `CGWindowListCopyWindowInfo` from a second thread started at `cancelTracking`, or records the screen as the focus-transition pass does | `transition` of the menu panel |
| MENUS-6.3 | G22.15 | a click on an item | flash | not read: the click's record has `mouseDown_made` but no mouse-up and no `flash_after_mouseUp` (the tracking ended after the mouse-down, before the script posted the mouse-up; the watchdog posted Escape); its close samples count from the tracking's return (15: alpha 0 at 0.9 to 3.8 ms, gone 45 to 58 ms later) | the flash on 15 (26: MAC-63.23, run 53225646206, 2027-01-02) | `plain_4.click` | open: the smallest run posts the mouse-up from a second thread 40 ms after the down, outside the tracking loop | `menu` click flash |

### What these rows settle and what they leave

Settled (15 and 26, L and D, Reduce Transparency off): G22.1 and G22.2 (fill, rim, corners, outline, shadow), G22.3
(panel padding 5), G22.4 (22 / 24), G22.5 (highlight), G22.6 (font, colours, hovered, disabled), G22.8 (shortcut
column and colour), G22.9 (check column), G22.10 (arrow and offset), G22.11 (separator), G05.8 (open delay), G09.1
for the menu, G28.8 in part (the pop-up's list; the combo list's frame and rows).

Refuted preset values: the opaque panel in the window background (with Reduce Transparency off), the hover fill
`roles.selection.background` (#0064e1 / #0059d1), `menu_icon_text_gap` 4 (macos-monterey). Confirmed:
`menu_row_height` 22, `menu_hover_foreground` #ffffff, `disabled_text` over the panel. Not confirmed:
`menu_padding_horizontal` 12, `menu_icon_size` 16 on 26.

Open, each with its smallest run: G22.12 (run C); G22.15 exit and flash (probe change, MENUS-6.2, 6.3); G22.16 (one
case); G22.7's gap on 26 and the icon size (read the image view's frame); the combo list's pixels (backdrop below
the list); Increase Contrast and Reduce Motion off (run A); Reduce Transparency on (a variant with it left on);
scale 2 (a Mac); G22.13 centring of an odd row and G22.14 beyond the Down key (the interaction pass, P10c).

## macOS F2: the reads pass (P10a)

2026-12-26. Rows from the reads pass of run 51618929382 (run 2, head 317947f72), jobs `macos-15 reads` and `macos-26
reads` (artifacts `os-probe-macos-15-reads`, `os-probe-macos-26-reads`, local copies under `runs/51618929382/`, files
`reads/probe.toml` and `reads/controls/<appearance>-<size>-<case>-{1x,2x}.png`). No new probe code and no new run.
Every value was read by `tools/f2_reads.py`, run twice (`out/f2_reads-run1.txt`, `out/f2_reads-run2.txt`, `cmp`
identical); a row names its output lines by their first words. Short names as in `f2-controls-rows.md` (FM, preset, M,
T, L, D); MAC-n = `rows.md`.

**Set-up.** macOS 15.8.3 (24H241), image 20261215.0602.1, and 26.7.3 (25G342), image 20261215.0569.1; scale 1; this
job leaves the image's settings: Reduce Motion on, **Reduce Transparency on**, Increase Contrast and Differentiate
Without Colour off. Each control case is made at each `controlSize` (mini, small, regular, large), `sizeToFit`, and
rendered offscreen with `cacheDisplayInRect:` at 1 and 2 px a point, the frame grown by 8 pt, transparent where nothing
draws (not in a window; 15's pop-up still draws its accent arrow square, MAC-RDS-1.3). "Drawn" =
the bounds of the 2x render's pixels whose alpha is at least half its most frequent alpha (of those over 4), in pt from
the frame's top left. Corner radius: per pixel row from the drawn top, the coverage missing against a reference alpha
(the median alpha of the drawn left edge column over its middle half), fitted by a circle in 0.25 px steps, in pt.

| # | goal | element | measured (short) | settles |
|---|---|---|---|---|
| MAC-RDS-1 | G12.24, G17.9, G46.10 | control heights per control size | 15: push 13 / 16 / 20 / 28, text field 15 / 19 / 21 / 21, switch 15 / 18 / 22 / 22; 26: push, pop-up, segmented 16 / 20 / 24 / 28, text field 19 / 22 / 24 / 24, switch 16 / 20 / 24 / 28 | yes (L215): the presets' regular values confirmed |
| MAC-RDS-2 | G04.14 | corner radius per control size | 26: push family 4.125 / 5.25 / 6.125 / a capsule, segmented 3.875 / 4.875 / 5.875 / a capsule, text field 4.0 / 5.0 / 5.625 / 6.0; 15: rises about 1 pt a size (not exact) | yes on 26 (b3183); partly on 15 |
| MAC-RDS-3 | G10.2 | the mixed check box's dash per size | centred in the box on both versions, every size: 15 5 / 8 / 8.5 / 10 × 2 pt (L), 26 5 / 6 / 6 / 8 × 2 pt | yes: MAC-10.2's place settled (centred); the shapes: [fits.md](../fits.md) M10 (15), M13 (26) |
| MAC-RDS-4 | G06.7 | per-control animations | switch, segmented, disclosure: no animation for state, value or segment; the animator's frame keys default (duration 0, default curve) | no: AppKit states none to read |
| MAC-RDS-5 | G05.6, G04.8, G25.4 | double click, elasticity, sidebar | double-click interval 0.5 s; distance: no API; elasticity raw 0 (automatic) both axes; sidebar item min 140, max -1, fraction 0.15, collapsible, divider 1 pt | yes, as `specreads` read them (run 2 again) |
| MAC-RDS-6 | G06.1, G02.8, G02.10 | timing functions, fallbacks, text rendering | as MAC-4, MAC-7, MAC-8 (run 2's values equal run 42272240639's) | confirms MAC-4, 7, 8 |

### MAC-RDS-1: control sizes per control size (goal G12.24, G17.9, G46.10; L215)

The API values (`intrinsicContentSize`, frame after `sizeToFit`, `alignmentRectInsets`) are the same in light and dark
for every case and size on both versions (`size … API geometry … same in both appearances: True`, all 96 lines). The
drawn box adds 1 pt at the bottom in 15's dark push family (the dark bezel's lower rim): light below.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RDS-1.1 | G12.24 | push button, 15 | intrinsic size; drawn body | mini 44 × 13, small 51 × 16, regular 61 × 20, large 61 × 28; the drawn body equals the intrinsic size; alignment insets (t, l, b, r) 1, 2, 2, 2 / 4, 6, 7, 6 / 5, 7, 7, 7 / 6, 6, 6, 6 | - | run 51618929382, job `macos-15 reads`, `probe.toml` `[macos.reads.controls.aqua.<size>.push]`, `controls/aqua-<size>-push-2x.png`; `size 15 push` | confirms the preset's M `button_min_height` 20 (regular); new per size | `button` min height per control size |
| MAC-RDS-1.2 | G12.24 | push button, 26 | same | 46 × 16, 55 × 20, 65 × 24, 69 × 28; no alignment insets; drawn = frame | - | job `macos-26 reads`, same key; `size 26 push` | confirms T 24 (regular) | same |
| MAC-RDS-1.3 | G17.9, G28 | pop-up and pull-down, 15 | height | 13, 16, 20, 28 (pop-up intrinsic widths 106, 126, 150, 158 for its items); the accent arrow square drawn offscreen too; the accent square of 15 in the same renders (read 2027-01-01): 9, 12, 16, 24, each 2 from the top, the bottom and the trailing side; its corners by the covered area (light, to half a point) 2, 3, 4, 5; the chevron's stroke by its covered area 1, 1.1, 1.48, 1.43, and large the chevron is no longer the regular one's shape (ink 8 x 14 in 24, 7.5 x 11 in 16) | - | job `macos-15 reads`, `popup`, `pulldown`; `size 15 popup` | new per size | `combo_box` min height per size |
| MAC-RDS-1.4 | G17.9, G28 | pop-up, pull-down, push-disclosure, segmented, 26 | height | 16, 20, 24, 28 for each; push-disclosure 16 / 20 / 24 / 28 square | - | job `macos-26 reads`; `size 26 popup`, `… pulldown`, `… push_disclosure`, `… segmented` | new per size | `combo_box`, `segmented_control` per size |
| MAC-RDS-1.5 | G25, G46.10 | segmented, 15 | height | intrinsic 15, 18, 22, 30 | - | job `macos-15 reads`, `segmented` | new; regular confirms the preset's M `segment_height` 22 | `segmented_control` |
| MAC-RDS-1.6 | G13 | text field | height | 15: 15, 19, 21, 21 (large = regular); 26: 19, 22, 24, 24 (large = regular) | - | jobs `macos-{15,26} reads`, `text_field`; `size … text_field` | new per size | `input` min height per size |
| MAC-RDS-1.7 | G28 | combo box (`NSComboBox`) | height | 15: 13, 16, 20, 20; 26: 16, 20, 24, 28 (mini and small draw a 24 pt body outside their frame, so only regular and large are drawn as sized) | - (26 in a window, 2027-01-02, run 53225646206: 16, 20, 24, 28 and, extra large, 36, each drawn as sized, MAC-62.10) | same, `combobox` | new per size (26 mini, small: API only) | `combo_box` (editable) |
| MAC-RDS-1.8 | G15, G16 | check box, radio | box height | check box intrinsic heights 15: 11, 14, 16, 16; 26: 12, 14, 16, 18; radio the same heights; the image rect 10, 12, 14, 16 pt (15), 12, 14, 16, 18 pt (26) (`cell_imageRectForBounds`). Read on 2027-01-01 from the same renders (light and dark, 2x), the mark's stroke by its covered area over the length of fits.md M9 and M12's lines: 15 1.5, 1.7, 2, 2.4; 26 1.55, 1.85, 2, 2.25; the chosen radio's dot by its covered area: 15 4, 4.5, 6, 6 (to half a point, its edge is soft), 26 4, 5, 5, 5 | - | same, `checkbox_off`, `radio_off`, and the mixed case's image rect | new per size; regular confirms the presets' `checkbox_indicator_width` 14 (M), 16 (T) | `checkbox.indicator` size per control size |
| MAC-RDS-1.9 | G18 | switch | track size | intrinsic 15: 26 × 15, 32 × 18, 38 × 22, 38 × 22; 26: 36 × 16, 44 × 20, 54 × 24, 64 × 28. The knob of 15, by its covered area in the same renders (read 2027-01-01): 13, 16, 20, 20 | - (26, 2027-01-02, run 53225646206: the knobs 21 × 14, 26 × 16, 32 × 20, 38 × 24 and, extra large in a track of 80 × 36, 47 × 30, MAC-62.11; the frame stays 54 × 24 at each, the track is drawn in its own size round the frame's middle) | same, `switch_off`; `size … switch_off` | confirms FM r87 and the presets' 38 × 22 / 54 × 24 for regular; new per size | `switch.track` per size |
| MAC-RDS-1.10 | G19, G20 | slider, disclosure triangle | height | slider intrinsic height 15: 13, 16, 20, 20; 26: 12, 14, 16, 20 (knob widths 16, 18, 20, 24 on 26); the disclosure triangle 13 × 13 at every size on both (glyph 6 × 10 pt) | 15 slider renders (frame width 0 after `sizeToFit`: the knob alone draws) | same, `slider`, `disclosure` | new | `slider`, `expander.arrow` |

Smallest run for the rows not drawn as sized (26 switch, 26 combo box mini / small, 15 slider): the same cases with an
explicit frame of the intrinsic size before rendering.

### MAC-RDS-2: corner radius per control size (goal G04.14; b3183)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RDS-2.1 | G04.14 | 26 push, pop-up, pull-down, push-disclosure | radius | mini 4.125 (rms 0.067), small 5.25 (0.10), regular 6.125 (0.10), large 14.0 = half the 28 pt height (the fit's bound, rms 0.23 to 0.37: a capsule or close to one); the same in light and dark | the large size's exact curve | run 51618929382, job `macos-26 reads`, `controls/{aqua,darkAqua}-<size>-<case>-2x.png`; `size 26 push … corner` and the other cases | confirms the preset's T `corner_radius` 6 for regular; new: the radius follows the control size | `border.corner_radius` per control size |
| MAC-RDS-2.2 | G04.14 | 26 segmented | radius | 3.875, 4.875, 5.875, 14.0 (rms 0.024 to 0.05; large 0.19) | - | same, `size 26 segmented` | new | `segmented_control` |
| MAC-RDS-2.3 | G04.14, G13 | 26 text field | radius | 4.0, 5.0, 5.625, 6.0 (rms ≤ 0.074); the controls pass's 24 pt field in a window fits 6.0 / 6.25 (`f2-controls-rows.md` MAC-CTL-4) | which of 5.625 and 6 a regular field is (two methods, 0.4 apart) | same, `size 26 text_field` | **the preset's T `input_corner_radius` 5 is under every fit for regular (5.625 to 6.25)**; FM's T 6 within them | `input.corner_radius` |
| MAC-RDS-2.4 | G04.14, G28 | 26 combo box | radius | regular 5.625, large 7.125 (mini, small drawn at 24 pt: 6.125) | - | same, `size 26 combobox` | new | `combo_box` (editable) |
| MAC-RDS-2.5 | G04.14 | 15 push, pop-up, pull-down, push-disclosure | radius | 2.75, 3.625, 4.625, 5.625 (L), 1.875, 2.875, 3.75, 4.875 (D), rms 0.12 to 0.18; the same method gives regular 4.625 where FM r44's window fit gives 5.06 (rms 0.014), so these sit low by some 0.4 pt; steps of about 1 pt from small to large | exact per-size values | job `macos-15 reads`, `size 15 push … corner` and the others | partly: rises with the size; the regular 5 (FM r44) stays | `border.corner_radius` per size (M) |
| MAC-RDS-2.6 | G04.14, G28 | 15 combo box | radius | 3.0, 4.0, 5.0, 5.0 (L, rms ≤ 0.022); 2.75, 3.625, 4.75, 4.75 (D) | - | same, `size 15 combobox` | new | `combo_box` (editable, M) |

15's segmented control and 15's text field are not fitted: the segmented body (alpha 13 with an opaque selected segment)
breaks the method (rms 1 to 15), and the text field is square (FM r45). Smallest run for 15's exact per-size radii: the
same renders in a window and solved from black and white backdrops, as the controls pass does at regular.

### MAC-RDS-3: the mixed check box (goal G10.2; MAC-10)

Set-up: the `checkbox_mixed` case at each size; the light pixels (r, g, b each at least 0xc0) inside the cell's image
rect in the 2x render.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RDS-3.1 | G10.2 | 15 dash | size, place, colour | the box fills the image rect at every size (10, 12, 14, 16 pt); dash mini 5 × 1 pt (L), small 8 × 2, regular 8.5 × 2, large 10 × 2 (L); 7 × 2, 8 × 2, 10 × 2 (D small, regular, large); centred: offset 0 px but regular L, 0.5 px (0.25 pt); #ffffff (L, mini #c4e0ff), #dce8f9 (D) | dark mini (no pixel passes the light rule) | run 51618929382, job `macos-15 reads`, `controls/{aqua,darkAqua}-<size>-checkbox_mixed-2x.png`, `probe.toml` `checkbox_mixed.cell_imageRectForBounds_xywh`; `mixed 15` | settles MAC-10.2's open place: centred in the box; size and colour as MAC-10.2 | `marks.mixed` |
| MAC-RDS-3.2 | G10.2 | 26 dash | size, place | mini 5 × 2, small 6 × 2, regular 6 × 2, large 8 × 2 pt; centred (offset 0); #ffffff in light and dark | - | job `macos-26 reads`, same; `mixed 26` | confirms MAC-10.1; new per size | `marks.mixed` |

### MAC-RDS-4 to MAC-RDS-6: API reads

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RDS-4.1 | G06.7 | `NSSwitch`, `NSSegmentedControl`, the disclosure button | own animations | `animationForKey:` for `state`, `doubleValue`, `selectedSegment`: absent; for `alphaValue`, `frameOrigin`, `frameSize`, `frameRotation`: a `CABasicAnimation` of duration 0.0 with the default curve (0.25, 0.1), (0.25, 1) on both versions | the drawn motion (a recording of a click on each) | run 51618929382, jobs `macos-{15,26} reads`, `probe.toml` `[macos.reads.control_animations]`; `animations` | no value: AppKit exposes no per-control motion | motion tokens per control (stays open) |
| MAC-RDS-5.1 | G05.6 | double click | interval, distance | `NSEvent.doubleClickInterval` 0.5 s on both; distance: the probe knows no public API | the distance (the events pass) | same, `[macos.reads.misc]`; `misc` | confirms F080's 500 ms | `double_click_ms` |
| MAC-RDS-5.2 | G04.8 | `NSScrollView` elasticity | raw value | vertical and horizontal 0 (`NSScrollElasticityAutomatic`) on both | the rubber band's extent and curve | same | new: AppKit's default is automatic elasticity | `layout.overscroll` |
| MAC-RDS-5.3 | G25.4 | sidebar split item | sizes | `minimumThickness` 140, `maximumThickness` -1 (none), `preferredThicknessFraction` 0.15, `canCollapse` and `canCollapseFromWindowResize` true, `holdingPriority` 260; divider thickness 1, style raw 2 (thin), vertical | the drawn width at a window size | same, `[macos.reads.sidebar]`; `sidebar` | as spec §4.4 (`specreads`): min 140, fraction 0.15 | `sidebar.width` |
| MAC-RDS-6.1 | G06.1 | timing | `NSAnimationContext` | duration 0.25, `allowsImplicitAnimation` false, timing function nil, outside and inside a grouping; the five named functions' control points as MAC-4 | - | same, `timing` | confirms MAC-4 | motion |
| MAC-RDS-6.2 | G02.10 | text rendering defaults | defaults | `AppleFontSmoothing` absent, `CGFontRenderingFontSmoothingDisabled` absent, `AppleAntiAliasingThreshold` 4 | - | same, `text_rendering` | confirms MAC-7 | - |
| MAC-RDS-6.3 | G02.8 | fallbacks | substitutes | as MAC-8 (han `.PingFang UI Text SC` on 15, `.PingFang UI SC` on 26; devanagari `.Zither India` on 15, `.SF Devanagari` on 26, as `out/evidence-run1.txt` has them from run 42272240639) | - | same, `fallbacks` | confirms MAC-8 | font fallbacks |

Open from this pass: exact per-size radii on 15 and 26's large curve; renders of the cases `sizeToFit` did not size;
the per-control motions (no API: a recording); the double-click distance (the events pass).

## macOS F2: the reads-rtl pass (P10a)

2026-12-26. Rows from the reads-rtl pass of run 51618929382 (run 2, head 317947f72), jobs `macos-15 reads-rtl` and
`macos-26 reads-rtl` (artifacts `os-probe-macos-{15,26}-reads-rtl`, local copies under `runs/51618929382/`, files
`reads-rtl/probe.toml`, `reads-rtl/controls/*.png`, `reads-rtl/mirroring/*.png`), each compared with the same case of
the left-to-right reads pass of the same run (`f2-reads-rows.md`). No new probe code and no new run. Every value was read
by `tools/f2_reads.py`, run twice (`out/f2_reads-run1.txt`, `-run2.txt`, `cmp` identical); a row names its output lines
by their first words (`rtl …`, `rtlparts …`). MAC-n = `rows.md`.

**Set-up.** The probe is started with `-AppleLanguages (he) -AppleTextDirection YES -NSForceRightToLeftWritingDirection
YES` (`probe-passes.md`); macOS 15.8.3 (24H241) and 26.7.3 (25G342), scale 1, Reduce Motion and Reduce Transparency on
(the image's), light appearance for the comparisons. The application's `userInterfaceLayoutDirection` reads 1 (right to
left) with preferred languages `he` on both images (the left-to-right job: 0, `en-US`): MAC-9's obstacle is gone. The
controls are the reads pass's cases at regular size, rendered offscreen at 2 px a point; "equals the mirror" = the
right-to-left render equals the left-to-right render flipped left for right (largest channel difference near 0). Text
is not mirrored glyph by glyph, so a control with a label never equals its mirror exactly.

| # | goal | element | measured (short) | settles |
|---|---|---|---|---|
| MAC-RTL-1 | G03.8, G46.9 | direction reached | `userInterfaceLayoutDirection` 1 on 15 and 26; every symbol view's direction 1 | yes: MAC-9 now settled as reached |
| MAC-RTL-2 | G46.9 | controls that mirror | check box and radio (box to the right, label to the left), pop-up and pull-down (arrow to the left), combo box (button to the left), segmented (order reversed), switch (equals the mirror), disclosure triangle (points left), 26 slider | yes |
| MAC-RTL-3 | G46.9 | controls that do not | push button, text field (empty), 26 push-disclosure: unchanged; 15 push-disclosure equals its mirror | yes |
| MAC-RTL-4 | G03.8 | symbols | `chevron.forward`, `arrow.forward`, `arrow.uturn.backward`, `list.bullet` drawn mirrored; `text.alignleft`, `star` unchanged | yes |
| MAC-RTL-5 | G07, G46.9 | Full Keyboard Access differs between the two jobs | `isFullKeyboardAccessEnabled` true in the left-to-right job, false in this one | a job difference, not a direction rule |

### MAC-RTL-1: direction (goal G03.8, G46.9; MAC-9)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RTL-1.1 | G46.9 | the application | layout direction, languages | `userInterfaceLayoutDirection_raw` 1, `preferredLanguages` ['he'] on 15 and 26; the left-to-right job 0, ['en-US'] | - | run 51618929382, jobs `macos-{15,26} reads-rtl`, `probe.toml` `[macos.reads.mirroring]`; `rtl … app` | settles MAC-9's "not reached": the pass reaches right to left | `text_direction` |

### MAC-RTL-2: controls that mirror (goal G46.9)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RTL-2.1 | G46.9 | check box, radio (15, 26) | box and label place | the cell's image rect moves to the trailing end, the title rect to the leading end: 15 check box image [2,2,14,14] → [71,2,14,14], title [22,1,65,16] → [0,1,65,16]; radio [2,2,14,14] → [45,2,14,14]; 26 check box [0,0,16,16] → [67,0,16,16], title [22,0,61,16] → [0,0,61,16]; 15's alignment insets swap left for right (2, 0 → 0, 2); the gap box to label stays 6 pt | - | jobs `macos-{15,26} reads` and `… reads-rtl`, `probe.toml` `[macos.reads.controls.aqua.regular.{checkbox_off,checkbox_on,radio_on}]`; `rtl … checkbox_off`, `… radio_on` | new | `checkbox` layout under RTL |
| MAC-RTL-2.2 | G46.9 | pop-up, pull-down, pop-up with image (15) | arrow, title, image | the accent arrow square moves from x 342..373 to 28..59 (px of the 402 px render; pull-down 232..263 → 28..59 of 292), the title's ink from 40..88 to 313..361; the image rect's x 11 → 157; alignment insets swap (3, 4 → 4, 3) | - | same, `popup`, `pulldown`, `popup_image`, renders `controls/aqua-regular-popup-2x.png`; `rtlparts 15`, `rtl 15 popup` | new | `combo_box` arrow side under RTL |
| MAC-RTL-2.3 | G46.9 | pop-up, pull-down, pop-up with image (26) | chevron, title | the ink span (title and chevron) 50..327 → 37..313 of 364 px (pull-down 50..145 → 37..131 of 182): the mirror of the left-to-right span within a pixel; title rect 12 → 127 (pop-up), 12 → 36 (pull-down); image rect 12 → 137 | - | job `macos-26 …`, same keys; `rtlparts 26`, `rtl 26 popup` | new | same (T) |
| MAC-RTL-2.4 | G46.9 | combo box | button side | 15: the accent button 108..139 → 26..57 of 166 px, title rect 9 → 27, insets swap (1, 3 → 3, 1); 26: the ink span 30..127 → 40..138 of 170 px (mirrored), title rect 4 → 34 | *2027-01-02, runs 53226310600 and 53226916437:* 26 has a button behind the arrow too, at rest, faint (MAC-61.4) | same, `combobox`; `rtlparts … combobox` | new | `combo_box` (editable) under RTL |
| MAC-RTL-2.5 | G46.9 | segmented control | segment order | the selected segment moves to the trailing end (alpha centroid 39.9 → 86.6 pt of 127 on 15, 43.3 → 103.2 of 147 on 26) | - | same, `segmented`; `rtl … segmented` | new: segments run right to left | `segmented_control` order |
| MAC-RTL-2.6 | G46.9 | switch (off) | knob side | equals the mirror (largest difference 0 on 15, 8 on 26): the off knob sits at the right | - | same, `switch_off`; `rtl … switch_off` | new | `switch` under RTL |
| MAC-RTL-2.7 | G46.9 | disclosure triangle (collapsed) | direction | points left on both versions; its alpha centroid lies 1 pt (2 device px) from the exact mirror's (14.40 against 13.40 pt in the 58 px render: (57 − 30.2) / 2), so the render differs from the mirror (largest difference 255) though the shape is its mirror | - | same, `disclosure`, `controls/aqua-regular-disclosure-2x.png`; `rtl … disclosure` | new: the collapsed triangle points to the leading side | `expander.arrow` under RTL |
| MAC-RTL-2.8 | G46.9 | slider (26) | track fill | equals the mirror (largest difference 1), differs from left to right (62) | 15 (its render shows the knob alone, frame width 0) | job `macos-26 …`, `slider`; `rtl 26 slider` | new (26) | `slider` under RTL |

### MAC-RTL-3: controls that do not mirror (goal G46.9)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RTL-3.1 | G46.9 | push button | layout | 26 identical to left to right (difference 0); 15 differs (largest 203) with the same alpha centroid (45.25 pt) and no moved rect | what differs on 15 (not read) | same, `push`; `rtl … push` | new: nothing moves | `button` |
| MAC-RTL-3.2 | G46.9 | text field, empty | layout | identical to left to right on both (difference 0) | a field with text (alignment, caret side) | same, `text_field` | new, partly | `input` |
| MAC-RTL-3.3 | G46.9 | push-disclosure button | glyph | 26 identical to left to right; 15 equals the mirror (difference 0 to it, 151 to left to right) | - | same, `push_disclosure` | new | `expander` push-disclosure |

### MAC-RTL-4: symbols (goal G03.8)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RTL-4.1 | G03.8 | SF Symbols in an `NSImageView` | mirroring | `chevron.forward`, `arrow.forward`, `arrow.uturn.backward`, `list.bullet`: the right-to-left render equals the mirrored left-to-right one (difference 0) on 15 and 26; `text.alignleft`, `star`: identical to left to right (difference 0); each view's direction 1 | other symbols | jobs `macos-{15,26} reads-rtl`, `mirroring/<symbol>-2x.png` against the reads pass's; `rtl … symbol` | settles G03.8 for these: directional symbols mirror, the alignment glyph and the star do not | `token.icons.mirroring` (U318, U604) |

### MAC-RTL-5: a difference between the jobs (goal G07, G46.9)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-RTL-5.1 | G07 | `NSApp` focus | `isFullKeyboardAccessEnabled` | true in the reads job, false in the reads-rtl job, on both images | why the two jobs differ (not a right-to-left rule: a setting of the job) | same, `[macos.reads.focus_view]`; `rtl … app` | no direction value; a caution for comparing focus between the two jobs | - |

Open from this pass: a text field with text (alignment and caret side), 15's push button difference, 15's slider
(needs a rendered track), and the dark appearance (only light is compared here).

## macOS F2: run A turned into rows (P10d)

2026-12-26 (runs dispatched from 10:46, file written from 12:15, times by `date`). Unit F2 of the 0.8.4 plan, run A of
the look-through `prep/v084-spec-macos.md` (§5): the four Increase Contrast and Reduce Motion off variants of the
`menus` and `dialogs` passes made again after the backdrop fix, and the `focus-transition` pass five times. Goal rows:
G46.3 (Increase Contrast), G06.6 and G46.7 (Reduce Motion), G06.7 (popover motion), G07.9 (the focus ring's motion,
MAC-16); spec fields `dialog.entrance_*`, the panels' `transition`, the contrast rules of `Contrast::Increased` (M3).
Row ids `RUNA-n.m` are this file's own; the orchestrator renumbers them into `rows.md`'s MAC series. Nothing in the
repo was changed for run A (it needs no workflow edit).

**Runs.** All on branch `v0.8.4-probes` at b3fc82381 (`gh workflow run os-probe.yml --ref v0.8.4-probes -f jobs=probe
-f passes=… -f images=…`), images macos-15-arm64 20261215.0602.1 (macOS 15.8.3, 24H241) and macos-26-arm64
20261215.0569.1 (macOS 26.7.3, 25G342), the same images as the base runs below; screen 1024 x 768, scale 1. A pass
named twice in one dispatch would upload two artifacts of the same name (`os-probe-<image>-<pass>`), so the five
focus-transition repeats are five dispatches. GitHub's macOS arm64 capacity cancelled eleven jobs before they started
("The job was not acquired by Runner of type hosted even after multiple attempts"; no step ran), which made runs
51930202540, 51930212217, 51930221877, 51930240751, 51937975869 and 51940129663 red; the jobs were dispatched again,
all but a fifth focus-transition job on 26. Artifacts in
`runs/<run id>/os-probe-macos-<v>-<pass>/`.

| run | jobs used (all green) |
|---|---|
| 51930202540 | menus-contrast, dialogs-contrast, menus-reduce-motion-off on 15 and 26 (its dialogs-reduce-motion-off and focus-transition jobs were cancelled unstarted) |
| 51934081229 | dialogs-reduce-motion-off on 15 |
| 51936668253 | dialogs-reduce-motion-off on 26 |
| 51930231171, 51936679639, 51937290034 | focus-transition on 15 and 26 |
| 51930221877, 51937975869 | focus-transition on 15 (their 26 jobs were cancelled unstarted, as was run 51940129663's, a 26 job alone) |
| 51937987237 | focus-transition on 26 |

**Settings, as each job recorded them** (`<pass>/settings.txt`, `probe.toml` `[macos.environment.accessibility]`):
every variant wrote Reduce Transparency false (read back 0) as its base does; `-contrast` wrote increaseContrast true
(read back 1; the probe read `accessibilityDisplayShouldIncreaseContrast = true`), Reduce Motion stayed the image's
(on); `-reduce-motion-off` wrote reduceMotion false (read back 0; the probe read `ShouldReduceMotion = false`). Each
setting was restored after the pass.

**Bases compared.** menus: run 51695951352 `os-probe-macos-{15,26}-menus` (the base P10b reads); dialogs: 51709888734
`os-probe-macos-15-dialogs` and 51712932105 `os-probe-macos-26-dialogs` (MAC-18's runs). Same case list, same
capture method; every variant job solved all its layers (66 menus captures, 24 dialogs captures per job; the six
menus `error` keys are the base's own six, the disabled case's hover and key and the section header).

**Tools** (new, in `tools/`; each run twice, outputs compared with `cmp`, identical, see the end):
`runA_compare.py <variant probe.toml> <base probe.toml>` (every capture's layer measures and every poll, side by side:
`out/runA-<pass>-<v>.txt`), `runA_summary.py` (one line per capture: SAME or the fields that differ:
`out/runA-<pass>-<v>-summary.txt`), `edge_profile.py [--bezel]` (the solved layer's pixels across the window's left
and top edge on its middle row and column, variant beside base), `glass_spread.py` (whether a variant's fill is a
colour the base drew on the same panel), `menu_parts.py` (a menu's highlight, separator line and text colour),
`menu_polls.py` (close, show and submenu timings, `out/runA-menu_polls.txt`), `ft_digest.py` (the focus-transition
states of every recording, pooled). `focus_transition.py` (MAC-16's) was changed in four places and still prints
run 45489450935 byte for byte as `out/focus_transition-run1.txt` (`cmp`): the first zone comes from the last frame
instead of the first (one recording's first second changed: 51930231171, 15, Reduce Motion off, darkAqua,
regular-default), events less than 0.5 s apart group (was 1.0 s), only the last two groups are kept, and an image
without an artifact is skipped. Its outputs: `out/runA-focus_transition-<run id>.txt`.

### Increase Contrast: menus and dialogs (G46.3; M3)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| RUNA-1.1 | G46.3 | a menu, macOS 15 | panel fill, alpha | unchanged by Increase Contrast: fill #d8d8d8c6 (L) / #292929ba (D), body alpha 0.776 / 0.729 in plain_3 at rest, as in the base; the fill at the probe's fill point equals the base's in all 66 captures, fill mode and body alpha too in 53; the other 13 are the separator and states cases, where the darker separator line and marks enter the probe's body statistics (L separator body alpha 0.922 against 0.8, fill mode #f5f5f5ee against #d8d8d8c6), and two dark submenu windows by 0.003 | blur (uniform backdrops) | run 51930202540, job os-probe-macos-15-menus-contrast, `menus-contrast/probe.toml` `[macos.menus.<app>.<case>.<state>.<state>.menu_windows.w0.layer.measures]`; `out/runA-menus-contrast-15.txt` | new: on 15 the menu's material does not change with Increase Contrast | `menu` panel colours, `Contrast::Increased` |
| RUNA-1.2 | G46.3 | a menu, macOS 15 | edge | a 1 px line just outside the frame, black at alpha 0.72 to 0.74 (#000000bd on the left edge's middle row, #000000b7 on the top edge's middle column; base #0000003b / #0000002d, the shadow's), and inside the frame's first pixel a light line #f6f6f6ed / #f4f4f4ee (L; base #dcdcdccc) and #ccccccea / #cbcbcbeb (D; base #606060c8); in D the outside pixel is #000000bd / #000000b7 against the base's #000000dc / #000000dd | the line round the corners; whether the outer line is a stroke or the shadow's edge made darker | same file, `menus-contrast/<app>/plain_3-rest-rest-w0-layer.png`; `tools/edge_profile.py` | new | `menu` border under `Contrast::Increased` |
| RUNA-1.3 | G46.3 | a menu, macOS 15 | text, separator, highlight | text #000000ff (L) / #ffffffff (D), base #1b1b1bf7 / #e6e6e6f5; separator row 54 (pt from the frame's top) #404040eb (L) / #797979cf (D), base #bdbdbdcc / #515151c4; hover highlight unchanged: #0b82ffbf (L) / #177be4bf (D) on 978 px in a box [5, 27, 57, 22] of the 67 x 76 frame, as in the base | the disabled item's and the shortcut's text under Increase Contrast | `<app>/separator-rest-rest-w0-layer.png`, `plain_3-{rest-rest,hover-hover}-w0-layer.png`; `tools/menu_parts.py` | new | `menu` colours under `Contrast::Increased` |
| RUNA-1.4 | G46.3 | a menu, macOS 15 | corner fit | the top corners fit 7.0 and 7.25 pt (L and D; rms 0.07 to 0.14) against the base's 5.0 and 5.5 (L) and 6.5 and 7.0 (D) | whether the panel's radius changes: the light line inside the edge changes the alpha profile the fit reads, so the fit cannot tell a new radius from the line | `layer.measures.corner_top_{left,right}` | open | `menu` radius |
| RUNA-1.5 | G46.3 | a menu, macOS 26 | panel fill, alpha | the glass turns almost opaque: fill #f8f8f8f1 (L) / #151515f6 (D), body alpha 0.945 / 0.965 in plain_3 at rest, against the base's #f8f8f8b3 / #262626c4 and 0.698 / 0.771 | blur | run 51930202540, os-probe-macos-26-menus-contrast; `out/runA-menus-contrast-26.txt` | new: on 26 Increase Contrast makes the menu's glass nearly opaque | `menu` panel colours, `Contrast::Increased` |
| RUNA-1.6 | G46.3 | a menu, macOS 26 | edge | outside the frame a 1 px black line at alpha 0.71 to 0.73 (#000000b9 / #000000b5 L, #000000bb / #000000b6 D; base #0000003e / #00000034 L, #000000db / #000000d9 D), and the frame's first pixel an opaque grey line #b6b6b6ff (L; base #ffffffd7) or #f8f8f8ff (D; base #767676c9) | as RUNA-1.2 | `menus-contrast/<app>/plain_3-rest-rest-w0-layer.png`; `tools/edge_profile.py` | new | `menu` border |
| RUNA-1.7 | G46.3 | a menu, macOS 26 | text, separator, highlight | text #000000ff (L) / #ffffffff (D), base #1c1c1cf3 / #e5e5e5f6; separator row 58 #545454fa (L) / #5d5d5df8 (D), base #d7d7d7b9 / #4c4c4ccc; hover highlight unchanged: #0b82ffbf (L) / #1769e6bf (D) on 1147 px in a box [5, 29, 61, 24] of the 71 x 82 frame | as RUNA-1.3 | `tools/menu_parts.py`; the base's separator read on the frame's middle column | new | `menu` colours |
| RUNA-1.8 | G46.3 | a menu, macOS 26 | corner fit | 14.25 pt (L and D, rms 0.29, plain_3 at rest) against the base's 12.0 and 12.5 (L) and 13.75 (D) | as RUNA-1.4 | `layer.measures.corner_top_*` | open | `menu` radius |
| RUNA-1.9 | G46.3 | an alert and the sheet, macOS 15 | fill, alpha | unchanged: alerts #d7d7d7a7 (L) / #2b2b2ba2 (D), body alpha 0.655 / 0.635; the sheet #dfdfdfe9 / #272727d3, 0.912 / 0.828; the same in all nine alert cases (fill mode; one dark case's fill point fell on the blue default button, #1279e6ff, its fill mode is #2b2b2ba2) | blur | run 51930202540, os-probe-macos-15-dialogs-contrast, `dialogs-contrast/probe.toml` `[macos.dialogs.<app>.{alerts.<case>,sheet}.capture.layer.measures]`; `out/runA-dialogs-contrast-15.txt` | new | `dialog` colours, `Contrast::Increased` |
| RUNA-1.10 | G46.3 | an alert and the sheet, macOS 15 | edge | alerts: outside the frame #000000c1 / #000000b8 (L; base #0000004e / #00000031), #000000ce / #000000be (D; base #000000f6 / #000000f5); the frame's first pixel #f6f6f6e4 / #f8f8f8eb (L; base #e0e0e0af / #e9e9e9c4), #d2d2d2e2 / #dcdcdceb (D; base #676767b5 / #7b7b7bbd). The sheet: outside #010101bc / #000000b7 (L; base #0404043f / #0000002b), #000000c4 / #000000b9 (D; base #010101f5); first pixel #f7f7f7f7 / #f5f5f5f7 (L; base #e1e1e1eb / #e3e3e3eb), #c6c6c6f2 / #c5c5c5f2 (D; base #595959db). Left edge's middle row / top edge's middle column | as RUNA-1.2 | `dialogs-contrast/<app>/*-layer.png`; `tools/edge_profile.py` | new | `dialog` border |
| RUNA-1.11 | G46.3 | the popover, macOS 15 | fill, edge | fill unchanged (#d7d7d7a7 / #2b2b2ba2, body alpha 0.655 / 0.635); at the body's edge (bezel) a black pixel #000000bc / #000000b6 (L; base none: #dfdfdfaf / #dcdcdcb0, light) and #000000bc / #000000b8 (D; base #000000df / #000000dd), then a light line #f5f5f5e5 / #f8f8f8e4 (L) and #d1d1d1e3 / #d2d2d2e2 (D; base #676767b4 / #676767b5): min Y's left and top edges and max X's top edge (max X's left edge is the arrow's side) | the arrow's edge under Increase Contrast | `[macos.dialogs.<app>.popover_{min_y,max_x}.capture]`; `tools/edge_profile.py --bezel` | new | `popover` border |
| RUNA-1.12 | G46.3 | an alert, the sheet and the popover, macOS 26 | fill, alpha | the glass turns almost opaque: alerts #f6f6f6ed (L, alpha 0.929) / #0e0e0ebc (D, 0.741; fill mode #0c0c0cbc), base #f4f4f4bb (0.725) / #161616b6 (0.694); the sheet #f7f7f7f0 (0.941) / #131313e5 (0.899), base #f9f9f9b4 (0.706) / #232323bf (0.727); the popover #f8f8f8ef (0.937) / #111111db (0.859, min Y) and #131313e3 (0.89, max X), base #f9f9f9b4 (0.706) / #2b2b2bbc (0.733) | blur; why dark alerts stay at 0.741 while the dark sheet reaches 0.899 | run 51930202540, os-probe-macos-26-dialogs-contrast; `out/runA-dialogs-contrast-26.txt` | new | `dialog`, `popover` colours, `Contrast::Increased` |
| RUNA-1.13 | G46.3 | an alert, the sheet and the popover, macOS 26 | edge | outside the frame a black line at alpha 0.69 to 0.78: alerts #000000bc / #000000b2 (L), #000000c8 / #000000b6 (D); sheet #010101b7 / #000000af (L), #000000bc / #010101b4 (D) (bases #00000032 to #00000052 in L, #000000ea to #000000f0 in D); the frame's first pixel opaque: #b6b6b6ff (L, alert and sheet), #fafafafd (D alert), #f8f8f8ff (D sheet) (bases #fefefede, #ffffffd7, #707070b9, #747474c4). The popover's body edge: #000000bc / #000000b8 then #b9b9b9ff (L; base #0000005d then #ffffffd6), #000000be / #000000b9 then #f6f6f6fe (D; base #000000de then #717171bf) | as RUNA-1.2 | `tools/edge_profile.py` (`--bezel` for the popover) | new | `dialog`, `popover` border |
| RUNA-1.14 | G46.3 | dialogs, macOS 15 and 26 | corner fit | alerts 11.0 pt (L) and 14.0 (D) on 15, base 9.25 and 13.5; 28.5 (L) and 26.75 (D) on 26, base 26.0 to 26.25 and 27.5; the sheet 11.75 / 11.25 on 15 (base 9.75 / 11.0), 28.75 / 28.25 on 26 (base 26.25 to 26.75 / 26.75) | as RUNA-1.4 | `layer.measures.corner_top_*` | open | `dialog` radius |
| RUNA-1.15 | G46.3 | menus and dialogs | motion under Increase Contrast | as in the base (Reduce Motion on in both): no menu close sample holds an alpha between 0 and 1 (closes 241 to 345 ms after `cancelTracking`, base 244 to 315); the popover fades at full size on 15 (alpha 1.0 at 221 to 282 ms, gone 248 to 270 ms after `close`) and appears and goes in one step on 26, as RUNA-2.3 and 2.4 give for the base | | `out/runA-menu_polls.txt`; `out/runA-dialogs-contrast-{15,26}.txt` == polls | none | |

### Reduce Motion off: menus and dialogs (G06.6, G06.7, G46.7; `dialog.entrance_*`, panel `transition`)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| RUNA-2.1 | G46.7, G06.6 | a menu, macOS 15 and 26 | close | no fade seen with Reduce Motion off or on: after `cancelTracking` the menu window is gone 241 to 284 ms later (RM off) against 244 to 315 (base) over 28 closes per appearance; on 15 the first close sample (238 to 261 ms) already reads alpha 0.000, on 26 the window is gone before the first sample; no sample of any close holds an alpha between 0 and 1 | the close before the first sample: the probe's 5 ms poll starts 238 ms or more after `cancelTracking` on 15 (the call returns late), so a fade shorter than that is not seen in either setting | runs 51930202540 (os-probe-macos-{15,26}-menus-reduce-motion-off) and 51695951352; `menu_polls.py` → `out/runA-menu_polls.txt` | partly: no change with the setting is seen; the close's own motion stays unread | panel `transition` (menu) |
| RUNA-2.2 | G46.7 | a menu, macOS 15 and 26 | pixels, open timing | on 15, 61 of 66 captures match the base in fill, fill mode, body alpha and corner fit, the other five by at most 0.004 in body alpha or 0.25 pt in a fit; on 26 the glass reads one colour over the panel (#fbfbfbb1 L, #262626c3 D, plain_3 at rest) where the base's shades from #f8f8f8b3 to #fbfbfbb1 (L) and #262626c3 to #252525c6 (D), the variant's colour being one the base drew on 1590 px (L) and its commonest (D); the hover highlight is the same colour and box. Submenu opens 216 / 255 ms (15, L / D) and 217 / 240 (26) after the pointer reaches its row, base 214 / 217 and 221 / 223 | whether the flatter 26 glass (fill within 3 levels in a channel of the base's; body alpha within 0.029) comes from the setting or from the run: the 26 alerts and sheet with Reduce Motion off are flatter too (RUNA-2.5), and no second base run exists to compare; the click's flash: in every run and setting the click state's watchdog posted Escape and no `flash_after_mouseUp` was recorded | `out/runA-menus-reduce-motion-off-{15,26}-summary.txt`, `out/runA-menus-reduce-motion-off-26-spread.txt`; `[...submenu.submenu_open] menu_hover_open_ms`; `[...plain_4.click]` | new: on 15 Reduce Motion changes no pixel of a menu at rest, hover or key; on 26 nothing but the glass's shading within 3 levels | `menu` |
| RUNA-2.3 | G06.7, G46.7 | the popover, macOS 15 | entrance and exit | **Reduce Motion on** (base): a fade at full size: the first sample with the window at 7 to 45 ms (alpha 0.000 to 0.138), alpha 1.0 at 233 to 274 ms; exit to gone 236 to 262 ms, the frame unchanged. **Reduce Motion off**: it grows from the arrow's tip and fades together: max X [391, 381, 35, 20] alpha 0.151 at 11 ms, [391, 356, 125, 70] 0.551 at 62, [391, 338, 189, 106] 0.836 at 104, alpha 1.0 at 221 ms with the frame overshooting to 230 x 128 (from 226 x 126), back to 226 x 126 at 489 ms; min Y alike (alpha 1.0 at 251 ms (L) and 225 (D), 226 x 126 again at 510); the scale's progress (width / 226) equals the alpha at every sample before alpha 1 (0.155 / 0.151, 0.553 / 0.551, 0.836 / 0.836, L max X). Exit: shrinks to 2 x 2 pt at the arrow's tip and fades: alpha 0 at 246 to 314 ms, the window gone 505 to 528 ms | the curve's shape between samples (polled every 5 ms, but the window list changes only every 10 to 80 ms); the first sample of L min Y reads a frame [589, 618, 32, 18] away from the anchor (once) | run 51934081229, os-probe-macos-15-dialogs-reduce-motion-off, `[macos.dialogs.<app>.popover_{min_y,max_x}] entrance, exit`; base 51709888734; `out/runA-dialogs-reduce-motion-off-15.txt` | new: with Reduce Motion off the popover zooms from its arrow and fades, ending in a small overshoot; Reduce Motion on keeps the fade alone | `popover` / `dialog.entrance_transition`, `entrance_distance` |
| RUNA-2.4 | G06.7, G46.7 | the popover, macOS 26 | entrance and exit | **Reduce Motion on** (base 51712932105 and the Increase Contrast run): no motion: the first sample with the window already reads alpha 1.000 at full size (13 to 22 ms after `showRelativeToRect:`; 353 and 456 ms in two L min Y polls whose first sample came late), and the window is gone at the next sample after `close` (11 to 26 ms; 159 and 237 in the same two). **Reduce Motion off**: zoom from the arrow's tip with a fade, the scale's progress equal to the alpha (L max X: 21 x 12 at 0.089, 79 x 44 at 0.347, 137 x 78 at 0.605, 196 x 110 at 0.865, 222 x 124 at 0.980); alpha 1.0 at 229 to 236 ms (L max X, D max X, D min Y; samples every 11 to 26 ms), the frame overshooting to 230 x 128 at 253 to 284 ms and back to 226 x 126 at 504 to 512 ms; the zoom's fixed point is the arrow's tip (max X: x 388, the frame's middle height 396 throughout; min Y: the bottom edge 384 and the middle 354 throughout). Exit: shrinks to the tip and fades, alpha 0.000 at 287 to 294 ms, the window gone 529 to 553 ms. L min Y's polls started late (entrance first sample 422 ms, exit 197 ms) and show the same path | the curve's shape between samples; whether the overshoot is a spring (two samples above 226 only) | run 51936668253, os-probe-macos-26-dialogs-reduce-motion-off; `out/runA-dialogs-reduce-motion-off-26.txt` | new: on 26, Reduce Motion on removes the popover's motion entirely; off, it zooms and fades as on 15 | `popover` / `dialog.entrance_*` |
| RUNA-2.5 | G46.7 | alerts, the sheet, the popover | pixels | 15: all 24 captures match the base but one dark fill point on the blue default button (#177be5ff; fill mode #2b2b2ba2) and one dark max X fill #474747aa against #464646ab; 26: popovers match, alerts and the sheet differ only in the fill point, the commonest body colour being the base's (#f7f7f7b9 L alert, #161616b1 D alert, #fbfbfbb4 L sheet, #222222b9 D sheet) | | `out/runA-dialogs-reduce-motion-off-{15,26}-summary.txt`; `tools/glass_spread.py` | new: Reduce Motion changes no dialog pixel at rest | `dialog` |
| RUNA-2.6 | `dialog.entrance_*` | the sheet, macOS 15 and 26 | entrance and exit | not read in either setting: its window polled by number reads only "gone" in entrance and exit (15 and 26, Reduce Motion on and off), as in the base | the sheet's motion | `[macos.dialogs.<app>.sheet] entrance, exit` | open: the look-through's run C (the sheet's opening recorded with `screencapture -v`) | `dialog.entrance_*` |

### The focus ring's appear motion, five repeats (G07.9; MAC-16)

Set-up as MAC-16 (the push sheet's regular plain and default push buttons made first responder about 3000 ms into a
whole-screen `screencapture -v` recording and resigned about 6000 ms in, aqua and darkAqua, with the image's Reduce
Motion (on) and in the `-reduce-motion-off` variant, Full Keyboard Access on by `AppleKeyboardUIMode` 2), now five
dispatches on 15 (40 recordings) and four on 26 (32 recordings; the fifth 26 job was cancelled unstarted three times,
see the report). The pass now also records a `transition-caret` movie per appearance; it is not read here. Times are
after `makeFirstResponder:`, taken as MAC-16 takes them: the disappearance's frame time minus (unfocus_at_ms -
focus_at_ms), an assumption (the same latency for both calls).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| RUNA-3.1 | G07.9 | the focus ring of a regular push button | appear: steps and timing | every recording but the first of each pass (aqua regular-plain: 5 + 5 on 15, 4 + 4 on 26, drawn at once in one frame, as MAC-16 found) draws three states (four in 4 of the 30 on 15) before the static ring. First state 73 to 117 ms after the call on 15, 83 to 133 on 26; the static ring 233 to 317 ms on 15, 275 to 374 on 26; first to static 133 to 233 ms (15), 150 to 267 (26). Reduce Motion on and off alike (15: first 75 to 117 / 73 to 107 ms, static 241 to 317 / 233 to 312; 26: 97 to 133 / 83 to 125, 297 to 374 / 275 to 322) | the curve (RUNA-3.3); the start before the first drawn state | runs 51930221877, 51930231171, 51936679639, 51937290034, 51937975869 (15), 51930231171, 51936679639, 51937290034, 51937987237 (26), jobs os-probe-macos-{15,26}-focus-transition, `button-pass-focus-transition{,-reduce-motion-off}/<app>/transition-regular-{plain,default}.mov`, `-frames.csv`, `probe.toml` `[macos.button_pass.focus_transition.*]`; `out/runA-focus_transition-<run id>.txt`, `out/runA-ft_digest.txt` | MAC-16.1 confirmed over 72 recordings: about 0.07 to 0.13 s to the first drawn state, 0.23 to 0.37 s to the static ring; Reduce Motion does not stop it | `focus_ring` (no transition field) |
| RUNA-3.2 | G07.9 | the same | appear: the states pooled | by time after the call, all recordings together: a wash 12 to 17 px out from the bezel (left and top extents; one recording reads 5, 51930231171 15 Reduce Motion off darkAqua regular-default) at a max 0.04 to 0.09 (73 to 133 ms); in five recordings a state between, 7 to 12 px out at 0.12 to 0.20 (117 to 175 ms); a band 3 to 6 px out at 0.23 to 0.38 (183 to 235 ms); then the static ring 2 to 3 px out (MAC-3) at 0.45 to 0.47 (darkAqua) and 0.55 to 0.56 (aqua). A moving state's alpha is at most 0.71 of its recording's static ring's; the static ring comes 17 to 150 ms after the last moving state | the inner edge of each state; the alpha against another backdrop | `out/runA-ft_digest.txt` (the pooled list) | new: the ring is drawn in a few steps about 100 ms apart on these runners, MAC-16.2's wash and band in every moving recording | `focus_ring` |
| RUNA-3.3 | G07.9 | the same | appear: curve | no curve is settled: fitting p = f((t - t0) / D) to the moving states (p the state's a max over the static ring's, or its extent's progress from the widest wash to the static ring), for f Core Animation's five named timing functions (MAC-4.2: linear, easeInEaseOut (0.42, 0, 0.58, 1), easeOut, easeIn, default (0.25, 0.1, 0.25, 1)), every curve fits the alpha within rms 0.023 to 0.065 with its own t0 and D (15 aqua: linear t0 54 ms D 236 ms rms 0.026; ease-in-out t0 0, D 346, rms 0.023; ease-in t0 4, D 260, rms 0.023); the same curve's best t0 and D for the extent differ from those for the alpha (15 aqua linear: D 116 against 236), and on 15 darkAqua no curve fits the extent better than rms 0.13; the default function's alpha fits run to the search's end (D 400), 26 aqua's extent fits to t0 120 | the curve and the duration: the runners draw the states 17 to 150 ms apart, mostly about 100 ms, so each recording gives three or four samples and the pooled samples cluster at a few times | `tools/ft_fit.py` → `out/runA-ft_fit.txt` | open: `[unknown]` with this trial (the look-through's rule); the smallest step that could settle it is a recording at the display's own rate, which no runner gives (a Mac with a display, or a probe that reads the ring's layer itself, not known to exist) | `focus_ring` |
| RUNA-3.4 | G07.9 | the same | disappear | in one frame in all 72 recordings, Reduce Motion on and off, 15 and 26 | the same at a real display's rate | `out/runA-focus_transition-<run id>.txt` (each `disappear frame` line) | MAC-16.3 confirmed | `focus_ring` |

### Rows not settled by run A, and the smallest run for each

- The Increase Contrast corner radii (RUNA-1.4, 1.8, 1.14): a capture of the corners alone does not separate the light
  line from the shape; the smallest step is analysis, not a run: fit the corner on the outer black line's pixels
  (alpha at or above half the line's) instead of the body's alpha, in the existing layers.
- The menu's close and the click's flash (RUNA-2.1, 2.2): the probe's close poll starts at least 238 ms late and the
  click never recorded its flash; a probe change (start the poll on a thread, or record the close with
  `screencapture -v` as the focus-transition pass records), then `menus` and `menus-reduce-motion-off` again.
- The sheet's motion (RUNA-2.6): run C.
- Blur and saturation of the glass under Increase Contrast: a capture over a patterned backdrop (C5), as for the
  normal level.

### Repeat readings

`tools/runA_all.sh <folder>` makes every reading above (per variant: `runA-<pass>-<v>.txt`, `-summary.txt`,
`-edges.txt`, `-edges-bezel.txt` (empty for menus, which have no popover), `-spread.txt`; `runA-menu_parts.txt`,
`runA-menu_polls.txt`, `runA-focus_transition-<run id>.txt` for the six runs, `runA-ft_digest.txt`, `runA-ft_fit.txt`).
It was run twice into two folders of the session's scratchpad and the two compared with `diff -rq`: identical (50
files); the first copy is `out/runA-*`. `menu_parts.py` then gained the separator case's middle column and was run
twice more (`cmp`, identical) into `out/runA-menu_parts.txt`. `focus_transition.py` as changed still prints run
45489450935 byte for byte as `out/focus_transition-run1.txt`.

## macOS F2: the text-contrast pass turned into rows (P10b)

2026-12-26 (written 11:05 by the file time). Unit F2 of the 0.8.4 plan, pass `text-contrast`: the text pass
(`f2-text-rows.md`, same set-up, same captures) with Increase Contrast on, for `goal.md`'s G46.3 (Increase Contrast,
every colour) on the text view, its link, marked text and find indicator. Row ids `TEXTC-n.m` are this file's own; the
orchestrator renumbers them. Nothing in the repo was changed.

**Run and jobs read.** Run 51667813609 (run 3), jobs `os-probe-macos-15-text-contrast` (macOS 15.8.3, 24H241, image
macos15 20261215.0602.1) and `os-probe-macos-26-text-contrast` (macOS 26.7.3, 25G342, image macos26
20261215.0569.1); folder `runs/51667813609/os-probe-macos-<v>-text-contrast/text-contrast/` (`probe.toml`,
`<appearance>/text-*.png`), 0 errors. Settings (`settings.txt`): `increaseContrast` written true, read back 1;
`probe.toml` accessibility: Increase Contrast true, Reduce Motion and Reduce Transparency true (the images'). The
pass's captures are of an opaque view, so the backdrop fix (which invalidated run 3's menus and dialogs contrast
layers) has no bearing on them.

**Tool.** `tools/f2_text.py` as in `f2-text-rows.md`; `out/f2_text-run1.txt` and `-run2.txt` identical (`cmp`). The
scroller strip's colours below were read from `text-rest-plain.png` at capture row 100 and column 480 of both passes
(a one-off read, printed in this session, not kept in the tool).

### TEXTC-1: what Increase Contrast changes and keeps

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| TEXTC-1.1 | G46.3 | the text view | reads | the same as without Increase Contrast on 15 and 26: `textContainerInset` (0, 0), `lineFragmentPadding` 5, `borderType` 0, `linkTextAttributes` (linkColor, underline 1, cursor), `markedTextAttributes` (systemYellowColor with an effect modifier, textColor) | - | `text-contrast/probe.toml` `reads` | no change | - |
| TEXTC-1.2 | G46.3 | the text view | fill | #ffffff (L, unchanged); #202020 (D) against #1e1e1e without, on 15 and 26 | - | `ground` lines, both runs | new: the dark text area fill under Increase Contrast; the presets do not vary with Increase Contrast | `text_area` fill (Increase Contrast) |
| TEXTC-1.3 | G46.3 | a link | colour, underline, hover | glyphs #0068da (L), #419cff (D), the 1 px underline on capture row 22, hover changes 0 pixels: all as without Increase Contrast | - | `rest-link`, `link-hover` lines | no change: the presets' `link` colours hold under Increase Contrast | `link` |
| TEXTC-1.4 | G46.3, G02.11 | marked text | fill | L #dec6a6 (15), #decba6 (26) against #ffeda6 without; D #8f7a23 (15), #8f8031 (26) against #8e7a14 / #8e7a0f; no underline (the row below the box is the ground) | - | `marked` lines | new: the marked text fill darkens (L) or lightens (D) under Increase Contrast; no model field for the fill (TEXT-3.1) | none |
| TEXTC-1.5 | G46.3, G01.5 | the find indicator | look, motion | pure #ffff00, 27 x 20 at rest; first yellow at 23 to 32 ms, largest 31 to 33 x 22 to 25 at 73 to 107 ms, last pure yellow 324 to 368 ms, last yellow 457 to 485 ms, plain again 607 to 683 ms: as without Increase Contrast | - | `find summary` lines | no change | (as TEXT-3.3) |
| TEXTC-1.6 | G46.3 | the scroll view's vertical scroller track (no knob) | colours | 15: the track #fafafa (L, unchanged) with its edge lines #e8e8e8 / #ededed becoming #c8c8c8 / #c8c8c8; #343434 (D) becoming #464646, edges #464646 / #363636 becoming #545454 / #4d4d4d; 26: #f3f3f3 becoming #d9d9d9 (L), #292929 becoming #404040 (D) | the knob (the text fits: none drawn) | `text-rest-plain.png` both runs, row 100, column 480 | new, for the scroll bar rows (not this pass's goal) | `scrollbar` track (Increase Contrast) |
| TEXTC-1.7 | G46.3, G01.6 | a misspelled word | mark | not read: no spelling state within 5000 ms, 0 pixels changed (as without) | everything | `spelling` lines | open: run C | `colors.spelling_error` |

### What these rows settle and what they leave

Settled on 15 and 26: under Increase Contrast the text view's reads, its link (colour, underline, hover) and the find
indicator are unchanged; the dark text area fill turns #202020; the marked text fill and the scroller track change
(values above).

Refuted preset values: none. The presets have no Increase Contrast variant, so TEXTC-1.2's #202020 is a value they
cannot give (the G46.3 work decides how a contrast variant is carried).

Open: spelling (run C); the area round the scroll view (the window's own ground in the 8 pt margin reads #f6f6f6 L /
#282828 D on 15 and #ffffff / #1e1e1e on 26 in both passes; which view draws it is not recorded by the probe, so it is
not compared with any preset value); scale 2 (a Mac).

## macOS F2: the text pass turned into rows (P10b)

2026-12-26 (written 11:04 to 11:08 by the file times). Unit F2 of the 0.8.4 plan, pass `text`, for `goal.md`'s rows G01.5
(find_highlight), G01.6 (spelling_error), G02.11 (composition_underline), G14.2 and G14.3 (text area padding and
border), G38.2 to G38.4 (link underline, backgrounds, hover). Row ids `TEXT-n.m` are this file's own; the orchestrator
renumbers them. Nothing in the repo was changed.

**Run and jobs read.** Run 51618929382 (run 2), jobs `os-probe-macos-15-text` (macOS 15.8.3, 24H241, image macos15
20261215.0602.1) and `os-probe-macos-26-text` (macOS 26.7.3, 25G342, image macos26 20261215.0569.1); folder
`runs/51618929382/os-probe-macos-<v>-text/text/` (`probe.toml`, `<appearance>/text-*.png`). 0 errors in either job.
Settings (`text/settings.txt`, "no setting changed"; `probe.toml` accessibility): Reduce Motion and Reduce Transparency
on (the images'), Increase Contrast off, light and dark appearance set on the window, scale 1.

Set-up (`[macos.text]` `method`): a titled window, `+[NSTextView scrollableTextView]` framed [20, 20, 480, 160] with
"The quick brwon fox jumps https://example.com" in the 13 pt system font; reads of the view; captures of the screen
region over the scroll view grown by 8 pt (`CGWindowListCreateImage`, scale 1): rest-plain; rest-link (an
`NSLinkAttributeName` over the URL); link-hover (a posted mouse-move onto the link, 400 ms); spelling (continuous
checking on, `checkTextInDocument:`, the spelling state polled 5 s); marked (`setMarkedText:"marked"` at the end, as an
input method sends it); find (`showFindIndicatorForRange:` over "fox", captured every 20 ms for 1500 ms).

**Tool.** `tools/f2_text.py <runs-dir>` (new): the reads, and from the captures the ground (the commonest pixel of
the text band), ink (RGB distance above 60 from it), the link's glyph colour and underline rows (rows with 80 % of the
link box inked), pixel differences between captures (above 8), the marked run's box and its per-row colours, and per
find frame the yellow pixels (r, g > 200, b < 100) against rest-plain. Screen rectangles are mapped into the capture
with the region's origin (screen 768 high). Run twice to `out/f2_text-run1.txt` and `-run2.txt`: identical (`cmp`).
The same tool reads the text-contrast jobs (`f2-text-contrast-rows.md`).

### TEXT-1: the text view's reads (goal G14.2, G14.3)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| TEXT-1.1 | G14.2 | `NSTextView` (scrollableTextView) | padding | `textContainerInset` (0, 0), `textContainerOrigin` (0, 0), `lineFragmentPadding` 5, on 15 and 26, both appearances; the text's ink starts 5 pt inside the scroll view (capture x 13, the region starting 8 outside) | a view made in Interface Builder (its inset may differ); TextKit 2 (the read of `layoutManager` moved the view to TextKit 1: `textLayoutManager` true before, false after) | `text/probe.toml` `[macos.text.<appearance>.reads]`; `rest-plain ink` line | new: settles backlog 812 / MAC-13: padding 5 left and right, 0 top and bottom; the presets state no text area padding | `text_area` padding |
| TEXT-1.2 | G14.3 | its scroll view | border | `borderType` raw 0 (no border) for the factory's scroll view, `drawsBackground` YES, on 15 and 26 | a scroll view made otherwise (bezel or line border are app choices) | same | new: the factory's text area has no border of its own; the scroll view shows a vertical scroller track with no knob (the text fits) at its right side, 15 wide with 1 px edge lines on 15 (capture x 473 to 487, #fafafa L, #343434 D), 11 wide with rounded ends on 26 (x 474 to 484, #f3f3f3 L, #292929 D): the runners' legacy scrollers, left to the scroll bar rows | `text_area` outline |
| TEXT-1.3 | G14.1 | the text's ground and colour | colours | ground #ffffff (L), #1e1e1e (D); text ink at full coverage #000000 (L), #ffffff (D); on 15 and 26 | - | `ground`, `rest-plain ink` | **confirms** the presets' `input_background` (the text area's fill) #ffffff / #1e1e1e on both generations | `text_area` fill, text |

### TEXT-2: the link (goal G38.2, G38.3, G38.4)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| TEXT-2.1 | G38.1, G38.2 | a link run in an `NSTextView` | attributes | `linkTextAttributes`: `NSColor` linkColor, `NSUnderline` 1, `NSCursor` a cursor object, on 15 and 26 | - | `reads.linkTextAttributes` | settles FM r64: **confirms** `link_underline` true | `link` underline |
| TEXT-2.2 | G38.1, G38.2 | the drawn link | colour, underline | glyphs #0068da (L), #419cff (D) where a glyph covers a pixel; a 1 px underline in the same colour on capture row 22 (two rows below the glyphs' baseline row 20), 119 of the box's 122 columns, on 15 and 26 | the underline's thickness at scale 2 | `rest-link` lines | **confirms** the presets' `link` #0068da / #419cff on 15 and 26 | `link` colour, underline |
| TEXT-2.3 | G38.3 | the link | background | none: the link box differs from rest-plain only in the glyph and underline pixels (767 L / 896 D changed, all ink) | pressed | same | confirms FM r65 (no fill): transparent and unstated draw the same | `link` background |
| TEXT-2.4 | G38.4 | the hovered link | colours | 0 pixels change in the link box grown by 4 pt when the pointer rests on it 400 ms (`link_hover_move_made` true), on 15 and 26, both appearances: no hover colour, no hover underline change, no fill (the cursor, an attribute, is not in the capture) | pressed, visited, disabled | `link-hover vs rest-link` | new: hover draws the link as at rest; confirms `link_hover_background` transparent | `link` hover |

### TEXT-3: marks (goal G01.5, G01.6, G02.11)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| TEXT-3.1 | G02.11 | marked text of an input method ("marked", 6 characters) | look | `markedTextAttributes`: `NSBackgroundColor` systemYellowColor with an effect modifier, `NSColor` textColor; drawn as a box 45 to 48 wide and 16 high (capture y 8 to 23, the line's height) filled #ffeda6 (L) / #8e7a14 (15 D), #8e7a0f (26 D), the text in textColor; no underline: the two rows under the glyphs (22, 23) are pure fill and the row below the box is the ground | a selected part inside marked text (the probe's selection is at 6, its end); clause segments | `reads.markedTextAttributes`; `marked`, `marked rows` lines | new: settles L97 for macOS: AppKit marks composing text with a background, not an underline; the presets' `composition_underline` None (no underline) is right for the line, the fill has no field | `typography.composition_underline`; the fill: no field |
| TEXT-3.2 | G01.6 | a misspelled word ("brwon") | mark | not read: no spelling state over the word within 5000 ms on 15 and 26, and 0 pixels change round it against rest-link | everything | `spelling` lines | open: run C asks the checker directly | `colors.spelling_error` |
| TEXT-3.3 | G01.5 | `showFindIndicatorForRange:` over "fox" | look, motion | a #ffff00 box round the word, at rest 27 x 20 (capture x 113 to 139 against the word's 117.1 to 135.5: 4 left, 3.5 right; y 6 to 25 against the line's 8 to 24: 2 above, 1 below), the word's text drawn over it; it first shows at 28 to 42 ms (79 ms in the 26 light job, whose frames are sparse), grows to 29 to 32 x 20 to 24 (its largest frame at 67 to 92 ms; the 26 light job catches only 28 x 21 at 79 ms), returns to 27 x 20, stays pure #ffff00 to 319 to 398 ms, then fades toward the ground (#ffff5c and #ffff51 over white, #d2d25d and #cfcf63 over dark in the last yellow frames), the last yellow frame at 464 to 501 ms, and the capture equals rest-plain again from 603 to 689 ms; the same on 15 and 26, light and dark (Increase Contrast: `f2-text-contrast-rows.md` TEXTC-1.5); no window of its own is listed at the first frame (only the probe's) | its corners and shadow; the persistent highlight of a find bar's matches (`NSTextFinder`), which is what `find_highlight` names | `find` lines and `find summary`; `find_indicator.frames` | new: the find indicator measured; it is a transient bounce, not the steady match emphasis of G01.5, which stays open (a run with `NSTextFinder` incremental search shows the steady one) | `colors.find_highlight` (not settled) |

### What these rows settle and what they leave

Settled on 15 and 26: G14.2 (padding 5 / 0), G14.3 (no border on the factory view), G38.2 (underline 1 px, link
colour), G38.3 (no background), G38.4 for hover (unchanged), G02.11 (a background, no underline).

Confirmed preset values: `link_underline` true, `link` #0068da / #419cff, `link_background` and
`link_hover_background` transparent, `composition_underline` None. Refuted: none.

Open: G01.6 (run C); G01.5's steady highlight (a find-bar run); the link pressed, visited and disabled; marked text's
selected clause; Reduce Transparency off has no bearing here (an opaque view); scale 2 (a Mac).

## macOS F2: the window pass turned into rows (P10c)

2026-12-26. Rows for the goal list `goal.md` from the window pass already run; no new run. Row ids F2W-n (this
file's own, so as not to collide with rows.md's MAC-n or the other F2 files). Form as rows.md's.

**Run read.** 51695951352, jobs `os-probe-macos-15-window` (macOS 15.8.3, 24H241) and `os-probe-macos-26-window`
(26.7.3, 25G342), folder `runs/51695951352/os-probe-macos-<v>-window/window/`: `probe.toml` and
`<appearance>/window-<case>-<key|not_key>-{over-black,over-white,layer}.png`. Both jobs: 0 error lines.

**Settings** (`window/settings.txt`, `environment/wallpaper.txt`): Reduce Motion on (the image's), Reduce
Transparency turned **off** by the workflow for this pass (read back 0, restored after), Increase Contrast absent,
wallpaper `Black.png`, `AppleReduceDesktopTinting` absent, screen 1024 x 768 at scale 1. Every colour below holds
for Reduce Transparency off over a black desktop picture; none was read with it on or over another picture.

**Cases** (each in aqua and darkAqua, key and not key; a titled window "Window Title" 480 pt wide): plain;
toolbar unified, unified compact, expanded (an NSToolbar with one push button "Item"); separator line and
separator shadow (unified, `titlebarSeparatorStyle` 2 and 3); tab group (a second window "Second Tab" added with
`addTabbedWindow:ordered:`, the first selected).

**Reading.** `tools/f2_window.py` (reads, subviews, the layer measures the probe wrote, colour runs down columns
x 300 and x 100, traffic-light drawn boxes and colours, the title's ink, edge and shadow profiles), run twice:
`out/f2_window-run1.txt` and `-run2.txt`, identical (`cmp`). Pixel positions are window pixels from the frame's
top left (1 px = 1 pt).

**Presets compared:** `native-theme/src/presets/macos.rs` at `origin/v0.8.3-core` 80c50b6d6; the fact file
`docs/todo_v0.8.3_correct-values-facts/macos.md` (FM) at `origin/v0.8.3-docs` 02889dc97; `docs/platform-facts.md`
(PF) at `origin/v0.8.3-rc1`.

### Summary

| row | goal rows | what | answer | settled? |
|---|---|---|---|---|
| F2W-1 | G11.6 | title bar heights per toolbar style | 15: 28 / 52 / 38 / 56 (plain / unified / compact / expanded), tab group 56; 26: 32 / 52 or 66 / 40 / 68, tab group 68 | yes for the reads; 26's unified 66 vs 52 not explained |
| F2W-2 | G11.6, G11.9 | traffic lights | 15: 12 px circles 20 px apart, first at x 8; 26: 14 px circles 23 px apart, first at x 9; per style offsets; key and not-key colours | yes (geometry and colours at scale 1) |
| F2W-3 | G11.4, G11.5, G11.6 | the title | 15 centred, 26 leading (13 pt after the zoom button); key / not-key ink colours | yes for placement; ink colours as captured |
| F2W-4 | G11.3, G11.7, G11.11 | title bar and content fills, separator | 15 L #ececec / #e4e4e4 (key / not), D #343434 / #242424, line #c4c4c4 / #000000; 26 #ffffff / #1b1b1b key and not key, line #e6e6e6 / #232323 | yes under RT off on a black picture; RT on is PF's |
| F2W-5 | G11.12 | the window tab bar | 15: flat tabs 240 wide, divider, selected = title bar colour; 26: a pill on a track | yes (colours at scale 1) |
| F2W-6 | G11.1, G11.8 | corners, outline, shadow | 15 L radius 9.75 (circle fit); 26 by toolbar style 16.5 / 20.5 / 26.5 (L); outline and shadow profiles | radius yes for 15 L and 26 L (fit bias noted); dark radii and shadow layers no |

### F2W-1: title bar heights (goal G11.6; PF §1.1, NSToolbar bar height)

Set-up: `probe.toml` per case `titlebar_height` (frame height minus `contentLayoutRect` height) and the window's
subviews; the captures' line under the bar (column x 300).

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2W-1.1 | G11.6 | title bar, macOS 15 | height | plain 28; toolbar unified 52; unified compact 38; expanded 56 (title bar 28 over a toolbar 28); tab group 56 (28 + NSTabBar 28); the same in aqua and darkAqua, key and not key | a toolbar with labels shown (none drawn on 15) | run 51695951352, job os-probe-macos-15-window, `window/probe.toml` (`titlebar_height`, `contentLayout`); `out/f2_window-run1.txt` | confirms FM r111's 52 for the default (unified) style; **the presets' `toolbar_bar_height` 38 (monterey; PF "NSToolbar bar height 38px ❓") is the unified compact style's whole bar, not the default's**: FM r111's WRONG stands for the default style, and 38 now has a record for compact | `toolbar.bar` height, `window.title_bar` height |
| F2W-1.2 | G11.6 | title bar, macOS 26 | height | plain 32; unified 52 in darkAqua and in both separator cases, **66** in the aqua unified case (an `NSToolbarLabelStack` shown under the item; the darkAqua case has none); unified compact 40; expanded 68; tab group 68 (32 + a 36 pt accessory holding an NSTabBar 28, its track [8, 32, 464, 28]) | why the aqua unified window shows labels and the others not (the probe set no display mode) | job os-probe-macos-26-window, same file | new: 26's heights (PF "macOS 26: ❓"); macos-tahoe's `toolbar_bar_height` None stays unrefuted (no value stated) | same |
| F2W-1.3 | G11.6 | title bar, macOS 15 darkAqua expanded | drawn vs read height | reads 56, but the capture draws the bar's line at row 80; the darkAqua toolbar button is 53 x 40 where aqua's is 43 x 25 | which is right at rest: the toolbar was laid out again between the read and the capture | same | not settled | - |

**Settled:** the heights per toolbar style on 15 and 26 (reads). Not settled: 26's 66 vs 52 for the unified style
and 15 darkAqua expanded; smallest run: the window pass with `NSToolbar.displayMode` set explicitly (icon only,
then icon and label) and the reads taken after the capture.

### F2W-2: traffic lights (goal G11.6, G11.9)

Set-up: the three standard buttons' frames from `probe.toml` (`standardWindowButton:` frames), their drawn circles
found in the layer (alpha above half) and the colour at the circle's centre and edge.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2W-2.1 | G11.6 | traffic lights, macOS 15 | geometry | button frames 14 x 16; plain at x 7 / 27 / 47, y 6; drawn circles 12 x 12 at [8, 8], [28, 8], [48, 8] (20 px apart, 8 gap); unified frames at x 19 / 39 / 59, y 18 (circles from [20, 20]); compact x 12 / 32 / 52, y 11 (circles from [13, 13]) | scale 2 | job os-probe-macos-15-window, `window/probe.toml`, `<appearance>/window-<case>-key-layer.png`; `out/f2_window-run1.txt` | new (goal: "UNKNOWN (traffic-light geometry)") | `window.caption_buttons` (no field yet) |
| F2W-2.2 | G11.6 | traffic lights, macOS 26 | geometry | frames and drawn circles 14 x 14; plain at x 9 / 32 / 55, y 9 (23 px apart, 9 gap); unified x 19 / 42 / 65, y 19; compact x 12 / 35 / 58, y 13 | scale 2 | job os-probe-macos-26-window, same files | new | same |
| F2W-2.3 | G11.9 | traffic lights, macOS 15 | colours | key: close #ff5f57, minimize #febc2e, zoom #28c840; edge (L) #df3d35, #df9b0b, #06a61d, (D) barely darker than the fill; not key: all three #cacaca, edge #a6a6a6 (L), #484848 (D) | hover glyphs; pressed | same as F2W-2.1 | new | same |
| F2W-2.4 | G11.9 | traffic lights, macOS 26 | colours | key: #ff5c5f, #fac800, #34c759; edges (L) #ff3337, #f8ba00, #01b930, (D) #ec2124, #e6a800, #00a61d; not key #dcdcdc, edge #d3d3d3 (L), #3e3e3e, edge #474747 (D) | hover glyphs; pressed | same as F2W-2.2 | new | same |

**Settled:** the traffic lights' places, sizes and colours at rest, key and not key. Not settled: hover and pressed
looks (the pass posts no pointer); smallest run: the window pass with the cursor moved onto the close button.

### F2W-3: the title (goal G11.4, G11.5, G11.6)

Set-up: the title text field's frame and font from `probe.toml`; its ink (the pixels farthest from the bar's fill)
in the over-black capture.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2W-3.1 | G11.6 | title, macOS 15 plain | placement, font | field [196, 5, 88, 16], centred across (480 - 88) / 2 = 196; `.AppleSystemUIFaceHeadline` 13; ink [198, 8, 84, 11] | - | job os-probe-macos-15-window, `window/probe.toml`, `aqua/window-plain-key-over-black.png` | confirms PF §2.2's 13 pt title font (FM r39, r72); new: centred | `window.title_bar` title alignment |
| F2W-3.2 | G11.6 | title, macOS 26 plain | placement | field [82, 8, 88, 16]: **leading**, 13 px after the zoom button's right edge (55 + 14 = 69); ink [84, 11, 84, 11] | a long title (truncation, whether it ever centres) | job os-probe-macos-26-window, same file | new: 26 puts the title at the leading side | same |
| F2W-3.3 | G11.6 | title in a toolbar window | placement | inside an `NSToolbarTitleView` stack: 15 unified [91, 16, 93, 19], compact [80, 9, ·]; 26 unified [108, 16, ·], compact [93, 10, ·]; ink 93 x 13 (larger than the plain title's 84 x 11) | the font size (not read) | both jobs, same files | new: the toolbar's title is leading on both versions and drawn larger | same |
| F2W-3.4 | G11.5 | title ink | colour | the darkest (L) or lightest (D) pixel, plain: 15 key #464646 on #ececec, not key #a4a4a4 on #e4e4e4; D key #b0b0b0 on #343434, not key #656565 on #242424. 26 L key #595959, not key #b8b8b8; D key #979797, not key #5c5c5c. Toolbar title: 15 #474747 / #eaeaea, 26 #4d4d4d / #e8e8e8 (L / D, key) | the text colour itself (anti-aliased ink only shows its extreme pixel) | both jobs | bears on PF §2.2 `inactive_title_bar_text_color` "(none)": the not-key title is visibly lighter (L) / darker (D); a value needs a text read, not ink. **Derived** (2027-01-01): the key title is labelColor (black / white at 216 of 255), so its strongest pixel shows the coverage c = (ground - ink) / (ground - text): 15 L (236 - 70) / (236 - 36.1) = 0.830, 15 D (176 - 52) / (223.9 - 52) = 0.721, 26 L (255 - 89) / (255 - 39) = 0.769, 26 D (151 - 27) / (220.1 - 27) = 0.642; the same title at the same place in the window that is not key then has the colour ground - (ground - ink) / c: **15 #979797 / #7e7e7e, 26 #a3a3a3 / #808080** (L / D), composited over that window's own title bar (#e4e4e4 / #242424, #ffffff / #1b1b1b, Reduce Transparency off). Check: a line fitted through all 490 or so covered pixels of the two captures (`window-plain-{key,not_key}-over-black.png`) gives 148, 124, 163, 126 against 151, 126, 163, 128, with a scatter of 0.3 to 3.2 levels: the error is at most 4 levels | `window.title_bar` inactive text |

**Settled:** title placement (15 centred, 26 leading) and font on 15. Not settled: the title colours as colours
(not ink extremes); smallest: read `NSWindow`'s title text field `textColor` key and not key.

### F2W-4: title bar, content and separator fills (goal G11.3, G11.7, G11.11)

Set-up: colour runs down column x 300 (and x 100) in the over-black capture; the layer shows the window opaque
(body alpha 1.0, spread 0) in every case, so over-white gives the same colours.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2W-4.1 | G11.3 | title bar, macOS 15 | fill | key #ececec (L) / #343434 (D); not key #e4e4e4 / #242424; a 1 px top highlight #f2f2f2 (L), #6d6d6d (D key) / #5d5d5d (D not key) | the same with Reduce Transparency on (PF has it: #ffffff / #262626, not key #ececec / #141414); another desktop picture | job os-probe-macos-15-window, `<appearance>/window-plain-<key,not_key>-over-black.png` | new for Reduce Transparency off; does not refute the presets' RT-on values (monterey `title_bar_background` #ffffff / #262626, inactive #ececec / #141414, PF §2.2) | `window.title_bar` fill, active / inactive |
| F2W-4.2 | G11.11 | content, macOS 15 | fill | #eaeaea (L) / #242424 (D), key and not key | as F2W-4.1 | same | bears on monterey `background` #ececec / #323232: 2 levels (L) and 14 (D) off under RT off on a black picture; desktop tinting is the likely cause, not settled | `window.background` |
| F2W-4.3 | G11.3, G11.11 | title bar and content, macOS 26 | fill | #ffffff (L) / #1b1b1b (D), title bar and content alike, key and not key the same | RT on | job os-probe-macos-26-window, same files | confirms tahoe `title_bar_background` #ffffff (L) and `title_bar_inactive_background` None (not key = key); D #1b1b1b vs tahoe's #1e1e1e: 3 levels, under RT off (not refuted: another setting) | same |
| F2W-4.4 | G11.7 | line under the title bar | colour, styles | 15: #c4c4c4 (L) / #000000 (D), key and not key; automatic (0) and line (2) draw the same; shadow (3) in L key adds rows #c7c7c7, #dddddd, #e7e7e7, #e9e9e9 under it, not key and D the line only. 26: a 1 px line #e6e6e6 / #232323 at the bar's bottom (an `NSLayerBasedFillColorView` of the scroll pocket) even with no toolbar; the three styles identical | RT on | both jobs, `window-separator_{line,shadow}-*.png`, `window-toolbar_unified-*.png` | new (goal "UNKNOWN") | `window.title_bar` separator / `toolbar.bar` border |

**Settled:** under RT off on a black picture. Not settled: desktop tinting, and whether `screencapture -l` of one
window includes the behind-window blending a title bar shows over other windows; smallest: the window pass over a
second solid picture (white) and once with Reduce Transparency on.

### F2W-5: the window tab bar (goal G11.12)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2W-5.1 | G11.12 | tab bar, macOS 15 | layout, fills | two tabs 240 wide each, a divider at x 239 (#cdcdcd L, #454545 D); selected tab = the title bar's colour (#ececec / #343434 key, #e4e4e4 / #242424 not key); unselected #dfdfdf / #1d1d1d key, #d7d7d7 / #141414 not key; top inner shadow in L (#bcbcbc, #d2d2d2, #dcdcdc, #dedede); selected label ink #434343 (L) / #ffffff (D) | hover, close button | job os-probe-macos-15-window, `<appearance>/window-tab_group-*-over-black.png` (columns x 100, x 300) | new (goal "UNKNOWN") | `window` tab bar (no field) |
| F2W-5.2 | G11.12 | tab bar, macOS 26 | layout, fills | a track #e5e5e5 (L) / #484848 (D); the selected tab a pill #f8f8f8 / #5e5e5e (key), #f1f1f1 / #525252 (not key), spanning x about 10 to 235 on row 54; labels #4d4d4d / #efefef | the pill's radius | job os-probe-macos-26-window, same files | new | same |

**Settled:** the tab bar's fills at rest. Not settled: hover and close-button looks; smallest: the window pass with
the cursor over the unselected tab.

### F2W-6: corners, outline, shadow (goal G11.1, G11.8)

Set-up: the probe's layer measures (`corner_top_left/right`: circle fit to the top rows' missing coverage,
`fit_rms_px`; `outside_frame` strongest pixel and box); the edge and shadow profiles from the layer. A circle fit
overestimates a continuous (squircle) corner (FM's note on 26), and in darkAqua the dark outline inflates the fit.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| F2W-6.1 | G11.1 | frame, macOS 15 | corner radius | aqua 9.75 (rms about 0.1) in every case, key and not key; darkAqua 11.25 (key) / 11.5 (not key), rms 0.09 to 0.15 | darkAqua without the outline's effect | job os-probe-macos-15-window, `window/probe.toml` layer measures; `out/f2_window-run1.txt` | consistent with the presets' `corner_radius_lg` 10 (FM r48's other fitter gives 10.25); dark not used (outline) | `defaults.corner_radius_lg`, `window.frame` corners |
| F2W-6.2 | G11.1 | frame, macOS 26 | corner radius by toolbar style | aqua: plain, expanded, tab group 16.5 (rms 0.47); unified compact 20.5 to 20.75 (rms 0.5 to 0.6); unified and both separator cases 26.5 to 26.75 (rms 0.73 to 0.82). darkAqua 18.0 to 18.25 / 22.0 to 22.25 / 28.0 to 28.5 | the true continuous-corner shape | job os-probe-macos-26-window, same | **refutes** macos-tahoe's `corner_radius_lg` 10 for windows (FM r49 already WRONG: 16 / 27.1); new: compact windows sit between (about 20), as PF §1.1.3's third-party values say (VS Code 20 compact / 24 standard; Zed 26) | same; the model has one radius for all styles |
| F2W-6.3 | G11.8 | outline | lines | 15 L: a 1 px dark line just outside the frame, alpha about 0x4d at the sides (shadow 0x30 beyond), 0x32 at the top; inside, a 1 px rim #ededed. 15 D: a black outer line, alpha about 0xf9 (key) / 0xe3 (not key), and a light inner rim #505050 at the sides, #6d6d6d at the top. 26 L 0x52 at the side; 26 D 0xf3 outer, rim #494949 (side) / #5b5b5b (top) | - | both jobs, `out/f2_window-run1.txt` (edge profiles) | new: the window's own outline and the dark inner rim (goal G11.8 cites FM r42, which is the controls' 1 px border width, not this line) | `window.frame` outline |
| F2W-6.4 | G11.8 | shadow | extent, alpha | 15 L key: strongest outside #0000006d; alpha below the frame 82 at 2 px, about 64 at 10, 47 at 20, 28 at 30, 12 at 40 (the capture region's edge, not its end); left side 48 to 1 over 40 px; above 16 to 0 over about 25 px; box [8, 25, 544, 363] for the frame at [40, 40]. Not key smaller: below 46 to 0 by about 31 px, left 29 to 0 by about 25. 26 L strongest #0000006d / #0000004d (key / not key). Dark: the outline dominates (#000000fb, #000000f7) | the shadow's full extent below (the region ends at 40 px); layers | both jobs | new; a shadow model needs layers fitted to these profiles | `window.frame` shadow (G09.1) |

**Settled:** 15 L radius consistent with 10; 26 radius per toolbar style; outline. Not settled: the dark radii, the
shadow's end and its layers; smallest: the window pass with a larger capture margin (80 px) and a contour fit
for continuous corners.

## MAC-58: run G (0.8.4), macOS 27 against macOS 26: windows, dialogs, menus, tooltips, text, the offscreen sheets

Added 2027-01-01. What macOS 27 draws otherwise than macOS 26, from finished runs; nothing was measured anew.

**27** is run 53051111562 (27.0.1 26A434, image `macos27` 20261216.0451.1), artifacts `os-probe-xcode-27-<pass>`, for every
row. **26** is 26.7.3 (25G342, image `macos26` 20261215.0569.1), artifacts `os-probe-macos-26-<pass>`:

| passes | run of 26 |
|---|---|
| dialogs, dialogs-reduce-motion-off, dialogs-rt-on, events, menus, reads, reads-rtl, text, window | 52070988181 |
| dialogs-contrast, menus-contrast, menus-reduce-motion-off | 51930202540 |
| menus-rt-on, window-rt-on, probe | 52053201519 |
| text-contrast | 51667813609 |
| probe-contrast, probe-rt-off | none in December: October's 40348854007, which is **26.6.2**; the rows say so |

**Settings.** Read back in both runs before anything was compared, and the same in each pair: Reduce Transparency (RT) off in
`dialogs`, `menus`, `window`, `events` and their `-contrast` and `-reduce-motion-off` passes but `text-contrast`; on in the
`-rt-on` passes, `reads`, `reads-rtl`, `text`, `text-contrast`, `probe`, `probe-contrast`. Reduce Motion is on but in
`-reduce-motion-off`. Increase Contrast (IC) is on in the `-contrast` passes alone. So no row below is a setting's doing.

**Reading.** L is aqua, D darkAqua; scale 1 unless a row says 2x; coordinates from the window's or control's top left. `a / b`
after "over black / white" are the two colours captured; eight digits are the layer solved from the two (straight colour and
alpha). On 27 the glass is not one layer (in dark it brightens over white more than any one layer would), so there the pair is the reading and
the layer only its solution. "->" goes from 26 to 27. Radii are circles fitted by `runD_radii.py` to both alike, body / outer
contour where two are given; the same script read the rows MAC-36 to MAC-49.

**Scripts**, in `platform-measure/macos/tools`: `runG_all.sh` runs all of them, twice with the same bytes (`out/runG-run1`, `out/runG-run2`).
First every number and every picture of the two runs against each other (`runG_compare.py`, for the two passes without a December 26
`runG_folders.py`), then the values of what differed. In the sources below `X` stands for the file `out/runG-run1/X-{26,27}.txt`
where a script reads one run, and `out/runG-run1/X.txt` where it reads both. The renders of `probe`, `probe-contrast` and `probe-rt-off` on
27 are pixel for pixel those of October's 27 run (100 of 100 in each), so these readings stand twice; every other row stands
on one run of 27.

**Parts of the controls' passes** are MAC-57's; what is here of controls comes from the offscreen sheets (`probe`, `reads`), a key
window under RT on.

### Alerts, sheets, popovers

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-58.1 | RM10 | alert, RT off | panel fill | over black / white: L #b3b3b3 / #f9f9f9 -> #888888 / #fefefe (layer #f7f7f7b9 -> #fdfdfd89); D #0f0f0f / #5d5d5d -> #202020 / #797979 (#161616b1 -> #313131a6). Body alpha 0.725 -> 0.537 (L), 0.694 -> 0.651 (D) | another backdrop than black, white and stripes | dialogs `alert-message`; `runG_panels`, `f2_dialogs` | differs: more of the backdrop shows | `dialog.panel` fill, translucent look |
| MAC-58.2 | RM10 | sheet, RT off | panel fill | L #cfcfcf / #ededed -> #b9b9b9 / #e9e9e9 (#fbfbfbb4 -> #ffffff87); D #1c1c1c / #373737 -> #2b2b2b / #717171 (#222222b9 -> #7676764b). Body alpha 0.706 -> 0.529 (L), 0.727 -> 0.293 (D) | - | dialogs `sheet`; the same scripts | differs | the same (26 has one field for alert and sheet; their fills differ on both) |
| MAC-58.3 | RM10 | popover, RT off | panel fill | at the lower edge (min Y): L #b0b0b0 / #fbfbfb -> #868686 / #fefefe (#f9f9f9b4 -> #fdfdfd87); D #171717 / #5b5b5b -> #202020 / #797979 (#1f1f1fbb -> #313131a6). At the right (max X): L #afafaf / #fbfbfb -> #868686 / #fefefe (#f9f9f9b3 -> #fdfdfd87); D #181818 / #5b5b5b -> #202020 / #808080 (#212121bc -> #3333339f) | - | dialogs `popover-min_y`, `popover-max_x`; the same | differs | `popover.panel` fill, translucent look |
| MAC-58.4 | RM10 | alert, sheet, popover, RT off | the light line inside the edge | first pixel inside, left / top. Alert L #fefefede / #ffffffdd -> #f2f2f29a / #ffffffaf; D #707070b9 / #717171b6 -> #505050aa / #808080b5, then #3f3f3fa5, #3a3a3aa4 (26: the fill from the second pixel). Sheet L #ffffffd7 / #ffffffd5 -> #f3f3f39b / #ffffffa3; D #747474c4 / #767676c1 -> #8585856a / #cecece72. Popover (min Y) L #ffffffd6 / #ffffffd6 -> #f6f6f695 / #ffffffaa; D #717171bf / #717171bf -> #4d4d4daf / #7b7b7bb7 | the lower edge | dialogs; `runG_panels` | differs: in dark the top is lit and runs out over some four pixels, the sides are darker than on 26 | `dialog.panel`, `popover.panel` stroke: one colour on all sides; the lit top no field holds |
| MAC-58.5 | RM10 | alert, sheet, popover, RT on | fill and line | L 26: opaque #f2f2f2, line #fcfcfc then #f6f6f6; 27: #fffffffa (over black #fafafa, the sheet #fdfdfd; over white #ffffff), line at the top alone, #ffffff then #fffffffb. D fill #141414 on both; line, left / top: #555555 / #555555 (sheet and popover #545454) -> #2b2b2b / #515151, then at the top #1d1d1d, #191919, #171717, #161616 (popover #4f4f4f, #222222) | - | dialogs-rt-on; `runG_panels` | differs: L white instead of #f2f2f2, D the line alone | `dialog.panel`, `popover.panel` fill and stroke, opaque look |
| MAC-58.6 | RM10 | alert, sheet, popover, IC on (RT off) | fill | L alert #f7f7f7ed -> #ffffffbf (over black / white #e6e6e6 / #f8f8f8 -> #bfbfbf / #ffffff), sheet #f7f7f7f0 -> #ffffffbc (#eeeeee / #f4f4f4 -> #d8d8d8 / #f2f2f2), popover #f8f8f8ef -> #ffffffbc (min Y), #ffffffbb (max X). D alert #0b0b0bbd -> #242424d3 (#080808 / #4a4a4a -> #1e1e1e / #4a4a4a), sheet #131313e5 -> #202020e0 (#121212 / #1c1c1c -> #1e1e1e / #2a2a2a), popover #111111db -> #202020e4 (min Y), #131313e3 -> #1f1f1fe6 (max X) | IC and RT on together | dialogs-contrast; `runG_panels` | differs | the same fields, contrast scheme |
| MAC-58.7 | RM10 | alert, sheet, popover, IC on | the contrast line | 26 draws a 1 px line at the edge, L #b6b6b6 inside #000000bc, D #fafafafd inside #000000c8 (alert, left). 27 has none: there the glass line stands, L #fdfdfded (top #fffffff3) inside #0000004b, D #565656dc (top #7b7b7bdf) inside #0000006b. Sheet and popover the same | whether the switch "Show borders" (MAC-56.4) is what draws such a line on 27: IC was written as a user default, as on 26 | dialogs-contrast; `runG_panels` | differs: no contrast line | `dialog.panel`, `popover.panel` stroke, contrast scheme |
| MAC-58.8 | RM10 | alert | icon and texts: centred or leading | A short alert with a second text (styles warning, informational, critical): icon at x 20, "Message" ink centred on 50.5 of 260, text leading -> icon at x 98, ink on 130.0, the second text on 129.0: **centred**. An alert with an accessory field: centred (icon x 98) -> leading (icon x 20, ink on 50.5). The same on both: centred with a message alone, with two or three buttons and the destructive one; leading with the long second text (400 characters, 192 high) and with the suppression box. L and D, and every dialogs pass | at which length of the second text 27 changes over (one line is centred, twelve lines lead) | every dialogs pass, `dialogs/probe.toml` views; `f2_dialogs` | differs | `dialog.text_align`. `center` is right for 27 with a short alert only (told 2027-01-01); decided for 27: at the leading edge with a control of the application's, with the suppression box or with a body text of 12 lines or more, else centred |
| MAC-58.9 | RM10 | alert, RT off | Cancel (a button that is not the default) | fill over white / black: L #e6e6e6 / #a6a6a6 -> #eaeaea / #7e7e7e, D #6a6a6a / #212121 -> #848484 / #303030; label L #232323 / #191919 -> #242424 / #131313, D #e8e8e8 / #dddddd -> #ececec / #dfdfdf | its own layer over the panel | dialogs `alert-buttons_2`; `runC_destructive` | differs as the panel under it does | none of its own: a translucent fill over `dialog.panel` |
| MAC-58.10 | RM10 | alert, RT off | destructive button | fill over white / black: L #fbc9ca / #c69495 -> #fecccd / #a67475, D #865657 / #4b1c1d -> #9b6c6d / #582929; label #ff383c (L), #f01e14 (D) on both | - | dialogs `alert-destructive`; `runC_destructive` | differs as the panel does | the same |
| MAC-58.11 | RM10 | alert, RT on | Cancel, destructive | L Cancel #e0e0e0 -> #ececec over white, #e7e7e7 over black; destructive #f5c3c4 -> #ffcdce, #fbc9ca. D the same (#262626, #4f2020) | - | dialogs-rt-on; `runC_destructive` | L differs as the panel does | the same |

### Menus

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-58.12 | RM10 | menu, RT off | panel fill | over black / white: L #aeaeae / #fbfbfb -> #858585 / #fdfdfd (#f9f9f9b2 -> #fbfbfb87). D, by the menu's width: 71 wide #1d1d1d / #595959 -> #202020 / #adadad (#262626c3 -> #48484872); the submenu, 102 wide, #1b1b1b / #5a5a5a -> #202020 / #9c9c9c (#242424c0 -> #3e3e3e83) | why the width matters in dark (so on both, far more on 27) | menus `plain_3-rest`, `submenu-submenu_open`; `runG_panels` | differs | `menu.panel` fill, translucent look |
| MAC-58.13 | RM10 | menu, RT off | the light line inside the edge | left / top: L #ffffffd7 / #ffffffd7 -> #f3f3f395 / #ffffffab; D #767676c9 / #757575cb -> #67676783 / #a2a2a28f, then at the top #59595976, #50505076, #4c4c4c75 | the lower edge | the same | differs | `menu.panel` stroke; the lit top no field holds |
| MAC-58.14 | RM10 | menu, RT on | fill and line | L #f2f2f2 with #fcfcfc, #f6f6f6 at the edge -> #fffffffa (over black #fafafa), #ffffff at the top alone. D fill #141414 on both; line, left / top: #545454 -> #2b2b2b / #515151, then #1d1d1d, #191919, #171717, #161616 | - | menus-rt-on; `runG_panels` | differs | `menu.panel` fill and stroke, opaque look |
| MAC-58.15 | RM10 | menu, IC on (RT off) | fill; the contrast line | L #f8f8f8f1 -> #ffffffb9 (#eaeaea / #f8f8f8 -> #b9b9b9 / #ffffff), D #151515f6 -> #1e1e1eec (#141414 / #1d1d1d -> #1c1c1c / #2f2f2f). The line of 26 (L #b6b6b6 inside #000000b9, D #f8f8f8 inside #000000bb) is not drawn: L #fdfdfdeb inside #0000003a, D #4e4e4ef0 (top #707070f1) inside #00000040 | as MAC-58.7 | menus-contrast; `runG_panels` | differs | the same, contrast scheme |
| MAC-58.16 | RM10 | menu, highlighted row | fill | RT off L #0b82ffbf, D #1769e6bf -> #007aff opaque in both; RT on L #0064e1, D #0052d2 -> #007aff; IC (RT off) L #0b82ffbf, D #1769e6bf (26 does not change them) -> #0040dd, #1774da opaque. By hover and by keys the same | under other accents: MAC-56.2 | menus, menus-rt-on, menus-contrast `plain_3-key`, `-hover`; `menu_parts`, `runG_menus` | differs: always the reported accent, opaque | `menu.item(HOVER)` fill |
| MAC-58.17 | RM10 | menu | label | RT off L #1c1c1cf3 -> #161616ed, D #e5e5e5f6 -> #f1f1f1ea; RT on L #252525 -> #262626fe, D #dbdbdb on both; IC #000000, #ffffff on both; highlighted #ffffff on both | - | `menu_parts`, `runG_menus` | differs with the panel | `menu.item_label` colour |
| MAC-58.18 | RM10 | menu, RT off | disabled label; key shortcut; section header | disabled L #a7a7a7c5 -> #989898a6, D #676767d2 -> #95959595; shortcut L #a6a6a6c6 -> #959595a8, D #666666d0 -> #888888a3; section header L #a7a7a7c5 -> #959595a8, D #676767d1 -> #91919199 | the same under RT and IC | menus `disabled`, `shortcuts`, `section_header`; `runG_menus`, `runD_menus` | differs with the panel; the three stay one colour each scheme but for the panel under them | `menu.item_label(DISABLED)`, `menu.shortcut`, `menu.section_label` colour |
| MAC-58.19 | RM10 | menu, separator | colour | RT off L #d7d7d7b9 -> #cecece93, D #4c4c4ccc -> #7a7a7a86; RT on L #d9d9d9 -> #e4e4e4fa, D #353535 on both; IC L #545454fa -> #484848e7, D #5d5d5df8 -> #666666f2. Place and size the same: row 58, 1 px, x 16 to 54 of 71 | - | menus `separator`; `menu_parts` | differs | `menu.separator` fill |
| MAC-58.20 | RM10 | menu with a checked item | the mark's column | menu 76 -> 82 wide; labels begin at x 29 (30 for "Item 2") after 23; the check mark is at x 13 to 21, the mixed dash at 14 to 22 (26: from x 10, 11). D the same within 1 | - | menus `states`; `runG_menus` | differs: 6 more for the mark | `menu.icon_text_gap` or a width of the mark's column: no field of its own |
| MAC-58.21 | RM10 | menu item with an image | whether it is drawn | 26 draws the symbol: menu 91 wide, label at x 37. 27 does not: 71 wide, label at x 17, the item's image view reads `isHidden` true | an `NSMenuItem` with another image than the probe's symbol (read: a folder's picture is not drawn either, MAC-63.28, run 53230257929, 2027-01-02) | menus `icon`; `runG_menus`, `runG_compare` | differs; by rule and not for this symbol alone (MAC-63.28, run 53230257929, 2027-01-02) | `menu.icon`: whether a menu shows icons has no field |
| MAC-58.22 | RM10 | menu | places at the right edge | submenu arrow x 79 to 84 -> 76 to 81 of 102; shortcut letters x 101 to 122 -> 100 to 119 of 138; badge x 96 to 101 -> 95 to 100 | - | menus `submenu`, `shortcuts`, badge case; `runG_menus` | differs by 1 to 3 | none |
| MAC-58.23 | RM10 | combo box, its list, RT off | highlighted row; item text; edge; scroller | row L #0064e1 -> #0070f5, D #0059d1 -> #007aff (the reported `selectedContentBackgroundColor` is the same on both); text begins 4 further right (x 57 -> 61 of the capture); line outside the edge L #0000005c -> #0000003d, D inside #606060c9, #363636be -> #464646c1; scroller L #808080 -> #636363, D #7c7c7c on both | RT on and IC on 26 (its list is not in those captures); 27 there: RT on fill #ececec (L), #323232 (D), row #0070f5, #007aff; IC row #0040dd, #1774da | menus `combo_box`; `runG_panels`, `runG_pair.py` | differs; fill #dadadac6, #2a2a2abb, size 167 x 100 and rows of 18 the same | none: an `NSComboBox`'s list is not modelled (R15) |

### Windows

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-58.24 | RM10 | window | corner | L 17.00 for every window on 27; 26: 17.00 plain, tab group and expanded, 21.00 unified compact, 27.25 unified and both separator cases. D 17.75 for every window; 26: 17.75, 21.75, 27.75. In L the contour of every window of 27 is that of 26's plain one, line by line (insets 14.96, 9.59, 7.55, 6.10, 4.97, 4.00, ...) | - | window, `window-*-layer.png`; `runD_radii` | differs for windows with a unified tool bar; the plain window's is the same | `window.frame` corners: one value now holds for every style |
| MAC-58.25 | RM10 | title bar and tool bar, RT off, D | fill | #1b1b1b -> **#232323**, key and not key, every style; the content below stays #1b1b1b; L #ffffff on both | - | window; `f2_window`, `runG_window`; probe-rt-off `key_window` samples `titleBar`, `listHeader` (26.6.2: #1b1b1b), `runG_samples-rt-off` | differs; **confirms October's note** | `window.title_bar` fill (`title_bar_background`, and inactive), `toolbar.bar` fill |
| MAC-58.26 | RM10 | line under the title bar | place | one row lower: 31 -> 32 plain, 39 -> 40 compact, 51 -> 52 unified, 65 -> 66 unified with a label, 67 -> 68 expanded and tab group. The bar's height reads the same (32, 40, 52, 66, 68): on 26 the line is the bar's last row, on 27 the first below it | - | window, window-rt-on; `f2_window`, `runG_window` | differs | `window.title_bar` stroke |
| MAC-58.27 | RM10 | line under the title bar | colour | L #e6e6e6 -> #e5e5e5, RT off and on; D RT off #232323 -> #2b2b2b, RT on #232323 -> #2e2e2e | - | the same | differs | the same |
| MAC-58.28 | RM10 | expanded tool bar, D | height | both read 68; on 27 the bar's fill runs to row 83 and the line is at 84, and its frame is 364 high (26: 348) with the content 296 (280) | whether the 16 rows are there at rest: macOS 15 showed the same once (F2W-1.3). L draws the line at 68 | window, window-rt-on `toolbar_expanded`; `f2_window`, `runG_window` | not settled | - |
| MAC-58.29 | RM10 | window, D | the light line inside the edge | RT off, top / left: key #5b5b5b / #494949 -> #393939 / #323232; not key #575757 / #444444 -> #353535 / #2d2d2d. RT on: key #5d5d5d / #4b4b4b -> #353535 / #353535; not key #595959 / #474747 -> #303030 / #303030. L has none on either | - | window, window-rt-on; `f2_window`, `runG_window` | differs: darker | `window.frame` stroke |
| MAC-58.30 | RM10 | window, not key | shadow | smaller on 27: strongest pixel L #0000004d -> #0000004b, D #000000e2 -> #000000e4; the shadow's box in the plain window's capture [85, 93, 510, 342] -> [91, 98, 498, 330]; left of the frame L #0000001b, #0000001d, #0000003e -> #00000015, #00000018, #0000003b. The key window's is the same, pixel for pixel, at the sides | layers fitted to it | window; `f2_window`, `runG_window` | differs | `window.frame` shadow, inactive: the two states share one shadow today |
| MAC-58.31 | RM10 | traffic lights, key | colours | 26: flat #ff5c5f, #fac800, #34c759 inside a 1 px edge. 27: shaded from top to bottom. Row 16, side edge / centre, then the top and bottom pixel of the middle column. L: close #de4f48 / #fa7f78, #fa6c62, #f2837c; minimize #d08d06 / #feca3a, #f4b228, #f7c93f; zoom #509f32 / #86d960, #5ac724, #8fd36f; a pale ring outside (#fff5f3, #fff9f3, #f6fbf4). D: close #ee544a / #f26056, #fbb1a7, #fbaea5; minimize #f9b901 / #fdc101, #fbee59, #fbfa69; zoom #01b901 / #39c101, #95fb79, #8bfb77; no ring | hover glyphs, pressed | window `plain`, RT off; `runG_window`, `f2_window` | differs; places and sizes the same (14, at x 9, 32, 55, y 9) | `window` buttons: a flat colour cannot hold the shading |
| MAC-58.32 | RM10 | traffic lights, not key | colours | L #dcdcdc, edge #d3d3d3 -> #f3f4f5 at the centre, edge #c9c9cd; D #3e3e3e, edge #474747 -> #484848 with #979797 at the top row and #8f8f8f at the bottom row | - | the same | differs | the same |
| MAC-58.33 | RM10 | tool bar item (text, no image), RT off | its shape | wider: unified 43 -> 51 x 36, compact 39 -> 43 x 24, expanded 42 -> 47 x 28; the heights are the same. Key L: 26 #ffffff with a soft shadow on the bar; 27 #f8f8f8 (middle) to #fdfdfd with a 1 px edge, #c1c1c1 at the sides, no soft shadow. Key D: #252525, line #3c3c3c -> #3f3f3f to #474747, edge #0d0d0d outside, light row at the top (#565656) and bottom (#505050). Not key: L #f7f7f7 -> #f0f0f0, edge #c1c1c1; D #272727 -> #373737, edge #121212 | hover, pressed: the controls' passes | window `toolbar_*`; `runG_window`, `f2_window` | differs | `toolbar.button` fill, stroke, shadow, padding |
| MAC-58.34 | RM10 | tool bar item, RT on | its shape | key L #f2f2f2, line #fcfcfc -> #ffffff, edge #d5d5d5; D #141414 on both, line #282828 -> edge #0d0d0d. Not key L #fafafa -> #ffffff, edge #dbdbdb; D #141414 on both, edge #0d0d0d | - | window-rt-on `toolbar_unified`; `runG_window` | differs | the same, opaque look |
| MAC-58.35 | RM10 | tool bar item, key, RT off | label | L 26 #4d4d4d at its darkest, 27 #000000; D #e9e9e9 -> #ffffff; not key L #b7b7b7 -> #a4a4a4, D #686868 -> #6a6a6a | the text colour itself (the glyphs' extreme pixel) | the same | differs: nearer to black and white | `toolbar.button_label` colour (`toolbar_label`) |
| MAC-58.36 | RM10 | window tabs, RT off | track and its edge | track L #e5e5e5 -> #e8e8e8, D #484848 -> #353535; 27 adds a 1 px edge above and below, L #dcdcdc, D #454545. RT on: L #e6e6e6 -> #e8e8e8, edge #dcdcdc; D #464646 -> #383838, edge #484848 | - | window, window-rt-on `tab_group`; `runG_window` | differs | `tab.bar` fill and stroke, were it the window's bar; no part of its own |
| MAC-58.37 | RM10 | window tabs, RT off | the selected tab | key L #f8f8f8 -> #fefdfe, D #606060 -> #3b3b3b (its middle; the upper and lower row #7c7c7c -> #666666); not key L #f1f1f1 -> #f0f0f0, D #525252 -> #303030; 27 x 14 to 233, 26 x 13 to 234 | - | the same | differs | `tab.tab(SELECTED)` as above |
| MAC-58.38 | RM10 | window title | ink | D plain title #979797 -> #9f9f9f, tool bar title #e8e8e8 -> #e9e9e9; L the same | the text colour itself | window; `f2_window` | differs by what the bar's fill does | `window.title` colour |

### Tooltips (RT off)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-58.39 | RM10 | tooltip | size | 2 higher, 1 above and 1 below the text: 28 x 18 -> 28 x 20, 37 x 18 -> 37 x 20, two lines 74 x 32 -> 74 x 34, the long tip 253 x 102 -> 253 x 104, one-letter words 263 x 88 -> 263 x 90. The top stays 19 below the pointer | - | events `tool_tips`; `runC_tooltip`, `runD_tooltip` | differs, as with RT on (MAC-56.6) | `tooltip` padding, vertical (`tooltip_padding_vertical`) |
| MAC-58.40 | RM10 | tooltip | corners | L square (fit 0.25) -> round, 5.0 (rms 0.06); D 1.25 to 1.5 -> 6.75 (rms 0.40; in D the dark outline enlarges a fit, MAC-43.2: L's is the one to state). With RT on, L: 4.75 (MAC-56.6) | - | the same | differs | `tooltip.panel` corners |
| MAC-58.41 | RM10 | tooltip, D | the lines inside the edge | #4f4f4fd9 then #313131d4 -> #3e3e3ed6 then #2e2e2ed3; fill #292929d2 on both | - | events `tip-long-layer.png`, column 60; `runG_pair.py` | differs | `tooltip.panel` stroke |

### Controls in the offscreen sheets

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-58.42 | RM10 | text field, combo box, search field | fill | L #ffffff -> **#fffffff9**, D #1e1e1e -> **#171717f9**; under IC L #ffffff -> #fffffff9, D #1e1e1e -> #0d0d0df9 (26.6.2) | disabled | probe, probe-contrast, renders 1x and 2x; `runG_compare-probe`, `runG_pair.py`; `reads` in all four sizes the same | differs; **confirms October's note** | `input.field` fill (`input_background`) |
| MAC-58.43 | RM10 | text field, combo box, search field | outline | L #00000017 -> #00000026; D text field and combo box #80808016 -> #ffffff17, search field #ffffff16 -> #ffffff17 | - | the same | differs: L stronger | `input.field` stroke |
| MAC-58.44 | RM10 | text field, combo box | text | farthest pixel L #262626 -> #212121, D #dddddd -> #e1e1e1; search field's placeholder and glass L #808080 -> #767676fd, D #9a9a9a -> #9f9f9ffe | the colour itself: `textColor` reads the same on both | the same | follows the fill under a translucent text | none: the same translucent text colour |
| MAC-58.45 | RM10 | combo box | the arrow's part | L #ebebeb -> #e9e9e9fa, D #303030 -> #2c2c2cfa; under IC L #d2d2d2 -> #ccccccfb, D #464646 -> #3d3d3dfb (26.6.2) | - | the same | differs | `combo_box` is the pop-up button (R15): none |
| MAC-58.46 | RM10 | segmented control | width | 3 segments of `reads`, mini / small / regular / large: 94 / 116 / 131 / 143 -> 98 / 120 / 141 / 153; 2 segments of `probe`: 65 / 81 / 91 / 99 -> 68 / 84 / 98 / 106. The same by size and number: mini and small 1.3 to 1.5 more per segment, regular and large 3.3 to 3.5; heights and fills the same | - | reads, reads-rtl, probe, each `intrinsicContentSize`; `runG_compare` | differs; agrees with October's 98 (91) | the segment's horizontal padding: `segmented_control` states a vertical one alone |
| MAC-58.47 | RM10 | stepper | height | mini / small / regular / large: 20 / 22 / 26 / 30 -> 16 / 20 / 24 / 28; widths the same | - | probe, reads; `runG_compare` | differs; agrees with October's 24 (26) | none: no stepper part |
| MAC-58.48 | RM10 | search field | width by `sizeToFit` | 67 / 78 / 94 / 100 -> 55 / 63 / 75 / 79; heights the same; its text may use 12 to 21 more (113 -> 132 of 160, regular) | why | probe; `runG_compare-probe` | differs; no drawn part moves | none |
| MAC-58.49 | RM10 | pop-up button, stepper | the arrows' strokes (2x) | pop-up: 26 a stroke whose core is #000000db (58 px), 27 none above #000000cc and softer (185 px of ink against 134), box x 160 to 175, y 30 to 51 on both within 1. Stepper: 26 core #00000089 (124 px), box 23 x 40; 27 #00000034 to #00000088, box 28 x 38. D the same in white. The button with a disclosure arrow (`push_disclosure`) changes likewise. The combo box's arrow and the check mark are unchanged | the glyph's outline | probe renders `@2x`, `runG_glyphs`; reads, `runG_compare-reads` | differs: lighter and softer strokes | `combo_box.arrow` (a shape of `marks`), strength |
| MAC-58.50 | RM10 | switch, on and disabled | track | L #8ec0f9 -> #4b9df5, D #164880 -> #1162ba (RT on); RT off L the same pair, D #14467e -> #1061ba (26.6.2); IC L #849ede -> #4169cb, D #284d77 -> #2e69aa (26.6.2). Knob D #dce4ec -> #dbe7f4 | - | probe, probe-rt-off, probe-contrast, `key_window` samples; `runG_samples` | differs; agrees with October and with MAC-56.2's alpha b4 | `switch.track(CHECKED and DISABLED)` (`switch_disabled_checked_alpha`) |
| MAC-58.51 | RM10 | slider, disabled | filled part | L #dedede -> #d8d8d8, D #383838 -> #3c3c3c; RT off L #dfdfdf -> #d8d8d8, D #363636 -> #393939; IC L #979797 -> #878787, D #6c6c6c -> #767676 (RT off and IC: 26.6.2) | - | the same | differs; agrees with October within 1 | `slider.active_track(DISABLED)` (`slider_disabled_fill`) |
| MAC-58.52 | RM10 | table header | fill and line | D RT off #1b1b1b -> #232323 as the title bar; under it 1 px -> 2 px: RT on L #e5e5e5 (1 row -> 2 rows), D #383838 -> #383838, #2e2e2e; RT off D #353535 -> #3d3d3d, #2b2b2b; IC L #595959 (1 -> 2 rows), D #838383 -> #858585, #b0b0b0 (RT off and IC: 26.6.2) | - | probe, probe-rt-off, probe-contrast `key_window`; `runG_samples`, `runG_folders` | differs | `list.header` fill (`list_header_background`) and its lower stroke |
| MAC-58.53 | RM10 | controls, IC on | the contrast outline | 26.6.2 draws 1 px round each control: push button, pop-up, stepper and segments #000000d3 (L), #ffffffd3 (D), the selected segment and the check box #000000, #ffffff, the slider #000000f4, #fffffff2, the switch #000000d0, #fefefec8. 27 draws none: the fill runs to the edge (push button #0000002d, #ffffff2d; check box #00000059, #ffffff4c). The outline of fields: L #000000ac -> #00000046, D #ecececb3 -> #ffffff30; search field L #000000e1 -> #00000046, D #f2f2f2e6 -> #ffffff30 | 26.7.3 in this pass; "Show borders" (MAC-56.4), as MAC-58.7 | probe-contrast renders; `runG_folders-contrast`, `runG_pair.py` | differs: no contrast outline | strokes of `button`, `checkbox`, `radio`, `switch`, `slider`, `segmented_control`, `input`, contrast scheme |
| MAC-58.54 | RM10 | window, IC on | line under the title bar | L #a6a6a6 in row 31 -> #595959 in row 32; D #616161 -> #b0b0b0 | 26.7.3 | probe-contrast `key_window`; `runG_folders-contrast` | differs | `window.title_bar` stroke, contrast scheme |
| MAC-58.55 | RM10 | reported `NSColor`s | values | 68 read per scheme. `underPageBackgroundColor` L #969696e5 -> #f6f6f6 (RT on and off), under IC #969696 -> #f6f6f6; under IC also `systemFillColor` L #0000007f -> #00000033, D #ffffff7f -> #ffffff33. Nothing else | - | probe, probe-rt-off, probe-contrast; `runG_samples` | differs; confirms October | none read from them |
| MAC-58.56 | RM10 | font cascade | Thai | entry 15 of each of the eleven languages' lists: `.ThonburiUI-Regular` -> `.AppleThaiFont-Regular`; the other entries the same | - | reads, reads-rtl; `runG_compare-reads` | differs | none |
| MAC-58.57 | RM10 | route picker (AVKit) | size | 34 x 26 -> 41 x 23, and another picture | - | reads; `runG_compare-reads` | differs | none |

### What this run leaves open on 27

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-58.58 | RM10 | tooltip, D, RT on | panel | `[unknown]`: none of these passes shows it; `events`, the only one with tooltips, ran with RT off | - | MAC-56.6 stays as it is | open | `tooltip` (reduced transparency), 27 |
| MAC-58.59 | RM10 | text view | when a drag starts | `[unknown]`: in both series the trials of 27 give 2 and 0 changes of the drag's pasteboard by turns, whatever the distance (1 to 10 pt) or the hold (0 to 800 ms), and need 4 to 16 steps of the event loop where 26 needs 1: a trial runs into the next. 26 begins at 4 pt, after any hold | - | events `drag_start`; `runG_compare-events` | not settled: the probe, not the system; a second run gives the same trial for trial (MAC-63.33, run 53230269449, 2027-01-02) | none |
| MAC-58.60 | RM10 | text field | whether typing hides the pointer | D yes, as on 26. L: no change is seen in the recording, where 26 hides it at about 3.1 s (three recordings). One recording | read: MAC-63.34, run 53230269449, 2027-01-02 | events `typing-pointer`; `runG_compare-events` | settled: 27 hides it as 26 does; in light no typed letter had arrived (MAC-63.34, run 53230269449, 2027-01-02) | none |
| MAC-58.61 | RM10 | list, a drag over it | what is drawn | D: 2 changes recorded; L: the drag did not start | - | events `drag-over`; `runG_compare-events` | in dark 27 draws what 26 does (MAC-63.35, run 53230269449, 2027-01-02); light is not read on 27 | none |

### What was compared and is the same on 27

A preset for 27 may take these from 26's, each with the pass named. "The same" is: equal numbers, and pictures equal but for
the softened edges of letters (1 to 2 px wide runs; macOS 27 smooths text a little otherwise), or within 1 level of 255 where said.

| part | state | the same | pass |
|---|---|---|---|
| alert | every case, L and D | window sizes, paddings, icon 64, text fields, fonts, button frames and their order, gaps; the shadow | dialogs, dialogs-contrast, dialogs-rt-on |
| alert's default button | RT off, RT on | #007aff, text #ffffff; destructive text #ff383c, #f01e14 | the same |
| alert, sheet, popover | RT off | corners within the fit: alert L 26.5 / 27.5 -> 26.5 / 27.75, D 26.5 / 27.75 -> 26.25 / 27.75; sheet L 26.5 / 27.25 -> 26.5 / 27.5, D 27.0 / 28.0 -> 25.5 / 28.0; popover 19.0 / 19.75 -> 20.0 / 21.25 (L), 20.75 / 21.25 -> 20.5 / 21.25 (D). The fainter glass makes a popover's fit in L looser (rms 0.19 -> 0.47) | dialogs; `runD_radii` |
| sheet, popover | RT off | frames, arrows, shadows | dialogs |
| dark panels | RT on, D | fill #141414 | dialogs-rt-on, menus-rt-on |
| sheet | Reduce Motion on | no animation: one frame in, one out | dialogs |
| sheet | Reduce Motion off | the scale's course (overshoot to 1.02, then 1.0; out to 0.92) within a frame or two: in 233 / 183 -> 200 / 167 ms, out 300 / 250 -> 267 / 217 ms (L / D) | dialogs-reduce-motion-off; `runC_sheet_motion`, `runD_sheet_scale` |
| popover | Reduce Motion on, off | no step of its alpha seen on either | dialogs, dialogs-reduce-motion-off |
| panels | what shows through | still strongly blurred: 8 px stripes of contrast 166.6 come through with 1.4 to 5.8 (26: 0.8 to 6.1) under popovers, Reduce Motion on | dialogs; `runC_stripes` |
| menu | every case but those of the rows | row 24, padding 5, widths, font 13, the highlighted row's box (5 from each side, 24 high, radius 7.0), separator's place, shadow, section header's row, corners L 12.25 / 13.0 -> 12.25 / 13.25 (D 13.25 / 13.5 -> 12.0 / 13.5) | menus and its three variants |
| menu | motion | fade out to 0 at about 220 to 240 ms, gone at 244 to 271, single ones at 512 to 529 (26 had one at 525, MAC-23.3); submenu opens after 214 to 304 -> 220 to 265 ms; the flash on a click | menus, menus-reduce-motion-off; `menu_polls`, `runC_menus` |
| menu | Reduce Motion off | panel, highlight, separator as with it on | menus-reduce-motion-off |
| combo box list | RT off | fill, size 167 x 100, rows of 18 | menus |
| window | key and not key | the plain, expanded and tab windows' corners; title bar heights; places of the traffic lights, title, tool bar items' height; L fills; content #1b1b1b (RT off), #1e1e1e (RT on) in D; the three separator styles alike | window, window-rt-on |
| window | RT on, D | title bar #1e1e1e, as the content | window-rt-on, probe |
| window | key | shadow | window |
| tooltip | RT off | fill, text colour, font, shadow, side padding, widths, wrapping; shown after 1505 to 1593 ms; place against the pointer and the screen's edges; the wait again after 600 ms away and not after 300; stays 30 s and more | events; `runC_tooltip`, `runD_tooltip` |
| tooltip | to a neighbour | 327 to 330 -> 305 ms, within the recording | events |
| pointer | - | double click time and distance data, every default read | events |
| text view | RT on, and with IC | link #0068da (L), #419cff (D) and its underline; marked text's ground #ffeda6, #8e7a0f (IC #decba6, #8f8031); spelling mark; match highlight; find indicator #ffff00 and its course within the recording | text, text-contrast; `f2_text`, `runD_match`, `runC_spelling` |
| carets | LTR, RTL | colour, width, place | reads, reads-rtl; `runD_caret` |
| push button, check box, radio button, progress bar, spinner | at rest, disabled | fills, sizes, marks | probe, reads, reads-rtl |
| switch, slider, selected segment | enabled | fills within 1 level, sizes | probe |
| pop-up button, disclosure, titled box | at rest | fills, sizes (the arrows: MAC-58.49) | probe, reads |
| fonts | - | names, sizes, line heights of every named font (the monospaced one's descriptor says otherwise, its metrics do not); the cascades but for Thai | probe, reads |
| `NSColor`s | L, D; RT on and off; IC | all but the two of MAC-58.55 | probe, probe-rt-off, probe-contrast |

### Rows of macOS 26 against this run

None was found wrong. The 26 side was read again with the scripts of the December rows; the values of MAC-18.8, 18.9, 25.1,
F2D-4.3, F2W-2.4, F2W-4.3, F2W-4.4, F2W-5.2, F2W-6.3, RUNA-1.7 and RUNA-1.12 came out as written. Two differ by method
alone: F2W-6.2's radii are 0.5 to 0.75 smaller than `runD_radii.py`'s (MAC-43.2 used the latter), and F2D-2.2 gives an alert's
layout without saying that a short second text makes it leading on 26 (MAC-58.8).

## MAC-57: run F (0.8.4), macOS 27 against 26, the control passes

Added 2027-01-01. What macOS 27 draws or does otherwise than macOS 26 in twelve passes: `button`, `button-contrast`,
`button-not-key`, `colors`, `controls`, `controls-accent`, `controls-contrast`, `focus-rings`, `focus-transition`,
`interaction`, `motion`, `motion-reduce-motion-off`. The accents, the settings and the tooltip with reduced transparency are
MAC-50 to MAC-56. No new run.

- **27** is run 53051111562: macOS 27.0.1 (26A434), image `xcode-27`, runner image 20261216.0451.1; folders
  `runs/53051111562/os-probe-xcode-27-<pass>/`.
- **26** is the newest run of the pass that kept its captures:

| pass | 26's run | macOS | where |
|---|---|---|---|
| button | 45541327663 (numbers), 42272240639 and 41006842699 (layers) | 26.7.2, 26.7.2, 26.6.2 | `docs/evidence/os-probe/`; the layers on `origin/v0.8.0-tools-probe-m2` and `facts-macos-m1b4` |
| button-contrast, button-not-key | 41006842699 | 26.6.2 | `facts-macos-m1b4` |
| colors | 42328425189 | 26.7.2 | `origin/v0.8.0-tools-probe-m2` |
| controls | 52070988181; 52053201519 for the noise | 26.7.3 | `runs/` |
| controls-accent (red) | 45663039135 (numbers), 45456990497 (captures) | 26.7.2 | `docs/evidence/os-probe/`; `origin/m2-fs4c` |
| controls-contrast | 51667813609 | 26.7.3 | `runs/` |
| focus-rings, motion | 52053201519 | 26.7.3 | `runs/` |
| focus-transition | 51930231171, 51936679639, 51937290034, 51937987237 | 26.7.3 | `runs/` |
| interaction | 52070988181, 51667813609 | 26.7.3 | `runs/` |
| motion-reduce-motion-off | 52059484392 | 26.7.3 | `runs/` |

**The settings are the same in every pair** (read from both `probe.toml`), so each difference below is the
generation's. Reduce Transparency is off in the three `controls` passes and on in the others; Reduce Motion is on, but
for `motion-reduce-motion-off` and the second half of `focus-transition`; Increase Contrast is on in the two
`-contrast` passes alone; the accent is the default blue but for `controls-accent`.

**Method.** First every specimen in the same state and appearance was compared by machine, its pixels and the probe's own
readings; then the values of those that differ were read. Two runs of 26's `controls` differ from each other in no pixel
but the indeterminate bar's and by 1 level under the toolbar's glass, so a difference of more than 2 levels counts. Scale 1,
1 px is 1 pt. L is aqua, D darkAqua. `#rrggbbaa` is a layer (straight colour and alpha, solved from the captures over
black and over white); `#rrggbb` is a capture over the window's own background. "a → b" is 26 → 27. Scripts, in
`tools/`: `runF_all.sh` runs them all into `out/runF-run1/` and `-run2/` (identical, `diff -r`); the source column names the
output file, without the folder, and the capture under the pass's folder.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-57.1 | RM10 | text field, search field, secure field, token field, a stepper's field: enabled | fill | L #ffffff → #ffffffd9; D #1b1b1b → #161616d9 (RT off). With RT on the focused field over a #1e1e1e window reads #1e1e1e → #171717, over white #ffffff on both | the layer with RT on: no capture of these passes solves it (the offscreen sheets do, MAC-58.42) | controls, `controls/normal-layer.png`, `controls_more/normal-layer.png`; `read-controls.txt`; focus-rings, `rings.txt` | new: no longer opaque | `input.field` fill (`input_background`) |
| MAC-57.2 | RM10 | text field, disabled and read-only | fill | L #ffffff80 → #ffffffd9; D #1b1b1b → #161616d9: on 27 in both the enabled fill | - | controls, `controls_more/normal-layer.png`, `text_field_disabled`, `text_field_read_only`; `read-controls.txt` | new: 26's lighter disabled fill in light (MAC-CTL-4.3, 4.4) is gone | `input.field` disabled (`input_disabled`: None is right for 27); read-only has no state in the model |
| MAC-57.3 | RM10 | the fields of 57.1 and 57.2 | the 1 pt line outside the frame | L #0000000c → #00000014; D #ffffff0b → #ffffff0c | - | controls, `controls/normal-layer.png`; `read-controls.txt` | new | `input.field` stroke (the builder draws `border` there) |
| MAC-57.4 | RM10 | token in a token field | fill | L #b2dbff → #aad6ffe5; D #133e60 → #0f3f65e4; 15 pt high, corners and places the same | hovered, selected | controls, `controls_more/normal-layer.png`, `token_field`; `read-controls.txt` | new | `tag` container fill |
| MAC-57.5 | RM10 | segmented control | width | three segments set to 60 pt: 182 x 24 → 180 x 24, as 26 leaves 1 pt between two segments and 27 none. Sized to fit ("One", "Two", "Six"): 131 x 24 → 141 x 24; its first segment with the ring 51 → 55 wide | other sizes | controls, `segmented`; focus-rings, `segmented`; `numbers-controls.txt`, `numbers-focus-rings-2.txt` | confirms October's wider control for a control sized to fit alone | `segmented_control.segment` padding (not stated today), `separator_width` (`segment_separator_width`), `segment_gap` |
| MAC-57.6 | RM10 | segmented control | line between two unselected segments | L #0000002a → #0000004a; D #ffffff2a → #ffffff4a; 1 x 14 pt on both; on 27 inside the segment, not in a gap | - | controls, `controls/normal-layer.png`, columns 120 and 121 of the control; `read-controls.txt` | new | `segmented_control.separator` fill |
| MAC-57.7 | RM10 | segmented control | a pressed unselected segment | L #0000003f → #0000003a; D #ffffff3f → #ffffff3a | - | controls, `controls/clicked-segment-layer.png`; `read-controls.txt` | new | `segment_pressed` |
| MAC-57.8 | RM10 | tab view ("One", "Two", "Three") | the strip | 160 x 24 → 172 x 24, both centred over the pane; the trough's fill is the same, #00000013 / #ffffff13; 26's line between the two unselected tabs (#0000002a / #ffffff2a) is not drawn on 27 | other numbers of tabs | controls, `controls/normal-layer.png`; `views.txt` | new | `tab.tab` padding; the line has no field that held it |
| MAC-57.9 | RM10 | tab view | the selected tab | 26: the accent (#0077f9 / #077dff), white label, flat. 27: no accent: a raised neutral shape, 49 pt wide between its side lines. L body #ededed90, its edge rows #e0e0e05a, then #f5f5f594, side lines 1 pt #00000057 outside it, label at most #181818ec (26: #ffffff). D body #6c6c6c78, its edge rows #a8a8a849, then #7f7f7f7c, side lines #09090993, label #f3f3f3eb. Below it a faint shadow, from #00000020 (L), #dcdcdc16 (D). The same neutral shape under the red accent (26: #db373c / #ff575b) | in a window that is not key; the shape's exact corners | controls, `controls/normal-layer.png`; controls-accent, the same; `views.txt` | new: the selected tab takes no accent | `tab.tab` SELECTED fill, stroke and shadow (`tab_selected`, `tab_selected_on_accent` false, `tab_selected_off_accent`) |
| MAC-57.10 | RM10 | tab view | an unselected tab, held down | 26: the tab's own rectangle fills #0000003f / #ffffff3f. 27: a clear lens larger than the strip, 68 pt wide between its side lines (x 550 and 617) and about 35 high (y 416 to 450; the strip is 24 high, from y 422.5), side lines L #0000004d, D #23232341, its first row #0000001a, the inside L #0000001d, D #a4a4a41c, a shadow under it of at most #00000014 (L); while it is held the selected tab loses its shape | its motion; how the lens bends what lies under it | controls, `controls/clicked-tab-layer.png`; `views.txt` | new | `tab_pressed` holds a fill alone: a shape larger than the tab and the other tab's change have no field |
| MAC-57.11 | RM10 | stepper | size, line, arrows | 20 x 26 → 20 x 24; the line between the halves L #0000002a → #00000033, D #ffffff2a → #ffffff33, 14 pt wide on both; arrows D #ffffffdb → #ffffffe7, L #000000db on both; body the same #00000013 / #ffffff13 | pressed | controls, `controls_more/normal-layer.png`, `stepper`; `read-controls.txt` | confirms October's 24 (26: MAC-CTL-5.3) | `input.step_column`, `step_arrow` colour; the body and the line have no field |
| MAC-57.12 | RM10 | date picker, textual with a stepper | size, fill, its stepper | intrinsic 94 x 22 → 94 x 20 (frame 97 x 26 → 97 x 24); the field 73 x 24 → 77 x 21; its fill L #ffffff80 → #ffffffd9, D #2e2e2e → #161616d9; the stepper 12 x 20 → 12 x 19, its line of 10 pt → two dots of 2 x 2 pt at the ends | the selected element | controls, `controls_more/normal-layer.png`, `date_picker_textual`; `numbers-controls.txt`, `read-controls.txt` | new | `calendar` has no part for the field |
| MAC-57.13 | RM10 | title bar, RT off, window key | fill, dark | #1b1b1b → #232323, where the title bar is opaque; a transparent title bar shows the window's #1b1b1b on both. L #ffffff on both | not key | controls, `controls`, `controls_more`, `controls_toolbar_states`, `normal.png`; `lines.txt` | confirms October | `title_bar_background` (dark) |
| MAC-57.14 | RM10 | title bar, RT off | its lines | under it: L #e6e6e6 → #e5e5e5, D #232323 → #2b2b2b, and 1 pt lower (row 31 → 32, with a toolbar 65 → 66). The window's first row, D: #323232 → #232323, no light line any more | other windows (the windows' own passes) | controls, `controls`, `controls_more`, `normal.png`; `lines.txt` | new | `window.title_bar` stroke, bottom side |
| MAC-57.15 | RM10 | table header, outline group row | fill, lines | header D fill #1b1b1b → #232323, L #ffffff on both. Line under it: L one row #e5e5e5 → two rows #e5e5e5; D #353535 → #3d3d3d, then #2b2b2b. Group row D fill #1b1b1b → #232323; its line L #e6e6e6 → #e6e6e6, #e5e5e5; D #333333 → #3b3b3b, #2b2b2b | sorted, pressed | controls, `controls_more/normal-layer.png`; `views.txt` | confirms October's header | `list_header_background` (dark); `list.header` line |
| MAC-57.16 | RM10, G26.6 | toolbar button (`NSButton` in an `NSToolbarItem`) | size and distance | with a title 57 x 36 → 65 x 36, image and title 82 x 36 → 90 x 36, image alone 39 x 36 → 36 x 36 (a circle); from one to the next 16 → 8 pt. So 4 pt more on each side of a title and half the distance. The same with RT on (`view_toolbar`, `view_push` of the button pass, the two of focus-rings) | the small size; **the gap of two neighbours** (told 2027-01-01): the sheet has a flexible space item (`NSToolbarFlexibleSpaceItemIdentifier`) between every two buttons, so 16 on 26, 8 on 27 and 15 on 15 may be two gaps, or the least width of such a space. Two buttons side by side: **8 on all three** (MAC-61.11, 2027-01-02) | controls, `controls_toolbar_states`; `numbers-controls.txt`, `numbers-button.txt`, `numbers-focus-rings-2.txt` | new | `toolbar.button` padding, `toolbar_item_gap` |
| MAC-57.17 | RM10, G26.6 | toolbar button, at rest | body, over the toolbar states sheet, RT off | L #ffffff flat → #fdfdfd at the top and bottom to #f9f9f9 in the middle, the row outside #ededed above and #eaeaea below, the side line #c1c1c1. D #252525 with a rim #3c3c3c → #404040, first and last rows #5d5d5d, #4a4a4a, #464646, side line #0d0d0d. In the sheet with a transparent title bar: L #fdfdfd → #f9f9f9 to #fdfdfd, D #1a1a1a → #393939 | over other backgrounds: on 26 it is no fixed layer (MAC-51.3) | controls, `controls_toolbar_states/normal.png`, `controls_toolbar/normal.png`; `read-controls.txt` | new | `toolbar_button_rest`; the gradient fits `Paint`, the shade outside a shadow |
| MAC-57.18 | RM10, G26.6 | toolbar button, hovered and held down | body, the same sheet with a transparent title bar | hovered L #f1f1f1 → #efefef to #f6f6f6, D #252525 → #4d4d4d; held L #e4e4e4 → #e5e5e5 to #ededed, D #303030 → #4d4d4d: in dark the held button is the hovered one. Image alone, in the states sheet: hovered L #f2f2f2 → #efefef, D #393939 → #545454; held L #e6e6e6 → #e5e5e5, D #484848 → #545454 | - | controls, `controls_toolbar/{hovered,clicked}-toolbar_button.png`, `controls_toolbar_states/{hovered,clicked}-toolbar_image.png`; `read-controls.txt` | new | `toolbar_button_hover`, `toolbar_button_pressed` |
| MAC-57.19 | RM10, G26.6 | toolbar button | label and icon | the strongest pixel, label and icon alike: L #4d4d4d → #000000, D #e9e9e9 → #ffffff. Disabled: L #bfbfbf → #aeaeae (label), #adadad (icon), D #666666 → #747474. The image button's icon hovered L #494949 → #000000, D #ebebeb → #ffffff; held L #454545 → #000000, D #ececec → #ffffff. On 27 the strokes of a letter are uneven (L #2d2d2d beside #000000), on 26 they are of one colour | the straight colour and alpha (the glass is no fixed layer) | controls, `controls_toolbar_states/{normal,hovered-toolbar_image,clicked-toolbar_image}.png`; `labels.txt`, `read-controls.txt` | new: black and white | `toolbar_label`, `toolbar_icon`, `toolbar_label_disabled`, `toolbar_icon_disabled` |
| MAC-57.20 | RM10, G26.6 | toolbar button switched on | body | at rest #007aff on both, its first and last row L #1886ff → #37acff then #0382ff, D #0674ed → #188dfe then #0382ff. Hovered L #006df2 → #0070f5, D #148eff on both; held L #0061e6 → #0066eb, D #239dff → #148eff, the hovered one. Its label #ffffff → at most #efffff | - | controls, `controls_toolbar_states/{normal,hovered-toolbar_toggle_on,clicked-toolbar_toggle_on}.png`; `read-controls.txt`, `labels.txt` | the held value as MAC-56.2; the hovered and the rows new | `toolbar_checked_on_accent` |
| MAC-57.21 | RM10, G26.6 | toolbar item chosen (preference style, icon over text) | its shape | L #fcfcfc with a wide soft shadow over the item beside it → #f9f9f9 to #fdfdfd, a side line #bcbbbc, no wide shadow. D #1a1a1a with a line of #313131 to #353535 → #393939, first and last row #414141, side line #080808. Size 65 x 66 and the blue label the same; the items not chosen and the disabled one are the same but for the neighbour's shadow | held down | controls, `controls_toolbar_items/normal.png`; `pixels-controls.txt`, `items.txt` | new | `toolbar.button` CHECKED under a preference style: no field tells the two styles apart |
| MAC-57.22 | RM10 | table row, source-list row, not selected | held down | 26: drawn selected at the mouse-down (4288 px of it change). 27: nothing changes while it is held, 0 px, L and D, in both the controls and the contrast pass, and in the focus-rings pass's table; after the click it is selected, as on 26 | the moment it turns selected: no capture between the down and the up | controls, `controls/clicked-{table_row,source_list_row}.png`; focus-rings, `pressed-table.png`, `clicked-table.png`; `hover-controls.txt`, `hover-controls-contrast.txt`, `rings.txt` | new | `sidebar_pressed`: none on 27; `list.row` PRESSED as at rest |
| MAC-57.23 | RM10 | push button switched on and the button tinted with the accent (`primary`), disabled | body, label | switched on L #0076f470 → #0075f5b3, D #0982ff70 → #0b80ffb4; `primary` L #007aff6d → #007affb0, D the same; all five sizes. In a window that is not key no accent and no difference; under Increase Contrast: 57.28 | - | button, `disabled-layer.png`, `styles_b/disabled-layer.png`; `button.txt`, `read-button-key.txt` | new: the same change of alpha, 70 to b3, as the disabled switch of MAC-56.2 | `button.body` CHECKED and DISABLED (`BUTTON_CHECKED_DISABLED_ALPHA` 0.44 → 0.70), `button_checked_disabled_foreground` |
| MAC-57.24 | RM10 | glass button (`NSBezelStyleGlass`), RT on, key | at rest | L body #f2f2f2 with two lighter rows (#fcfcfc, #f6f6f6) and a soft shadow (#00000011 at most) → #fffffffa, a line outside it: side #00000041, top #00000014, bottom #00000017. D #141414 with a 1 pt rim #292929 → #141414 in the middle to #1d1d1d, first and last row #3e3e3e, a side line #000000f9 outside. Disabled the same body. Size the same, 65 x 24 | with RT off (the pass has it on) | button, `styles_b/normal-layer.png`; `read-button-key.txt` | new | `ButtonVariant::Glass` of `button.body`; the preset states no rule for it |
| MAC-57.25 | RM10 | glass button | held down, hovered, label | held L #dedede → #ebebebfa, D #272727 → #282828. Hovering changes it on both, by at most 10 levels in L and 23 (26) or 20 (27) in D. Label D #f3f3f3 → #ffffff; disabled L #a6a6a6 → #b1b1b1fa, D #565656 → #474747. Not key: L #fafafa → #fffffffa with a line #00000020 to #00000030, D #141414 on both | the hovered colours as layers (no such capture) | button, `styles_b/{pressed,disabled}-layer.png`; button-not-key, the same; `read-button-key.txt`, `read-button-not-key.txt`, `hover-button.txt` | new | the same |
| MAC-57.26 | RM10 | combo button (`NSComboButton`) | intrinsic width, mini, small, regular, large, extra large | split 62, 71, 79, 83, 91 → 63, 77, 89, 97, 117; unified 44, 53, 61, 65, 73 → 46, 55, 65, 69, 77; with an image: split 70, 86, 98, 99, 107 → 77, 94, 108, 116, 136, unified 58, 70, 80, 84, 92 → 60, 72, 84, 88, 96. Heights and fill (#00000013 / #ffffff13) the same; the split one's line L #0000002a → #0000004a, D #ffffff2a → #ffffff4a | - | button, button-not-key; `numbers-button.txt`, `read-button-key.txt` | new; every other button style has the same intrinsic size | no part for a split button |
| MAC-57.27 | RM10, G46.3 | Increase Contrast: bordered buttons, pop-up, segments, check box, radio button, switch, stepper, date picker, slider knob | the 1 pt rim | 26 draws one: #000000d2 / #ffffffd3 on the buttons, pop-up and segments (disabled #0000006a / #ffffff6a), #000000f9 / #ffffffec on an empty check box, dark blue #000024 / light blue #cfffff on what holds the accent. 27 draws none: the body reaches the edge. Every size, enabled, held and disabled. Without a rim on both: shadowless square, the toolbar style, badge | with "Show borders" on (MAC-56.4): not read, so whether it brings the rims back is `[unknown]` | controls-contrast, `controls/normal-layer.png`, `controls_more/normal-layer.png`; button-contrast, all layers; `read-controls-contrast.txt`, `read-button-contrast.txt`, `button-contrast.txt` | new | the contrast variants of `button`, `combo_box`, `segmented_control`, `checkbox`, `radio`, `switch`: no stroke on 27 |
| MAC-57.28 | RM10, G46.3 | Increase Contrast | the bodies | the same: #0000002c / #ffffff2d, disabled #00000017 / #ffffff17, held #00000076 / #ffffff6c; empty check box #00000059 / #ffffff4c, disabled #0000002d / #ffffff26; the accent #003bca → #003aca, D #297fdd → #287fdd (one level); default button #0040dd / #1774da. Different: the disabled button switched on L #0036bd7a → #0036bebe, D #3586df78 → #3585debc; the disabled check box and radio button that are on L #0036bd7a → #0000003d, D #3586df78 → #ffffff36; a held segment on 27 #0000008d / #ffffff85 | - (the held segment on 26, whose capture was not kept, is read: #000000a6 / #ffffff98, MAC-62.14, run 53225627532, 2027-01-02) | controls-contrast, `controls/{normal,clicked-segment}-layer.png`; button-contrast, `push/{normal,pressed,disabled}-layer.png`; `read-controls-contrast.txt`, `read-button-contrast.txt` | partly new | the same, fills under contrast |
| MAC-57.29 | RM10, G46.3 | Increase Contrast: text, secure, search, token field | line, fill | the line outside L #000000a7 → #00000026, D #f2f2f2af → #ffffff19; fill L #ffffff → #ffffffd9, D #1e1e1e → #0d0d0dd9; disabled L #ffffff80 → #ffffffd9, D #1e1e1e → #0d0d0dd9; token L #bbd3fb → #b2cefbe5, D #314c62 → #28465fe5 | - | controls-contrast, `controls/normal-layer.png`, `controls_more/normal-layer.png`; `read-controls-contrast.txt` | new: much weaker lines than on 26 (MAC-CTC-3.2) | `input` stroke and fill under contrast |
| MAC-57.30 | RM10, G46.3 | Increase Contrast: segments, stepper, selected tab | lines, shape | line between two segments L #000000b5 → #000000ff, D #ffffffb6 → #ffffffff, 14 pt high. Stepper line #000000e2, edge to edge → #000000d2, 14 wide; D #ffffffe0 → #ffffffd3. Selected tab #003bca with a rim #000024 → L #ffffffeb, side lines #00000073; D #297fdd → #444444c8, side lines #111111dc | - | controls-contrast, `controls{,_more}/normal-layer.png`; `read-controls-contrast.txt`, `views.txt` | new | `segmented_control.separator`, `tab.tab` SELECTED under contrast |
| MAC-57.31 | RM10, G46.3 | Increase Contrast: title bar, table header, group row | lines, dark fill | under the title bar L #a6a6a6 → #595959, D #5f5f5f → #afafaf; the window's first row D #535353 → the fill. Under the header L one row #595959 → two; D #828282 → #868686, #afafaf. Under the group row L #7f7f7f → #7f7f7f, #595959; D #828282 → #868686, #afafaf. D fills #1b1b1b → #232323 | - | controls-contrast, `controls{,_more}/normal.png`, `controls_more/normal-layer.png`; `lines.txt`, `views.txt` | new | `window.title_bar` and `list.header` lines under contrast |
| MAC-57.32 | RM10, G46.3 | Increase Contrast: toolbar button | at rest | L #f8f8f8 with a rim #0d0d0d → #fafafa to #ffffff without one, a side line #c3c3c3; D #151515 with a rim #e8e8e8 → #1f1f1f, first row #3f3f3f. Hovering and holding change less: at most 37 and 88 levels (L), 35 and 70 (D) → 11 and 21, 20 and 20 | - (26 switched on, disabled, and as an image alone, and its fills hovered and held: MAC-62.16, run 53225627532, 2027-01-02) | controls-contrast, `controls/normal.png`; `read-controls-contrast.txt`, `hover-controls-contrast.txt` | new | `toolbar.button` under contrast |
| MAC-57.33 | RM10, MAC-3 | focus ring of a toolbar button | place | 3 → 3.5 pt outside the button, 1 → 0.5 inside it: `focusRingMaskBounds` 0, 0, 43 x 36 → -0.5, -0.5, 52 x 37 for a button of 51 x 36. Colour and width the same | - | focus-rings, `focus_rings_toolbar/tab-0{2,3}.png`; `rings.txt`, `numbers-focus-rings-2.txt` | new: that one control alone | the ring's offset of `toolbar.button` (-1 → -0.5) |
| MAC-57.34 | RM10 | `underPageBackgroundColor`, L | reported colour | #969696e5 → #f6f6f6; D the same | - | colors, `probe.toml`; `numbers-colors.txt` | confirms October | no field holds it |
| MAC-57.35 | RM10 | what holds the accent, D | fill | #077dff → #067dff: the selected segment, check box, radio button, slider (one level); the switch #077bfb → #067bfa; held #1f8aff → #1e8aff. L the same. Default push button #007aff on both | - | controls, `controls/{normal,clicked-*}-layer.png`; `read-controls.txt` | one level, as MAC-56.2 | `tab_selected` and the accent's mix: inside the fit's 1 |
| MAC-57.36 | RM10 | every label, and the corners of what holds the accent | rendering | letters differ in some pixels (a regular push button's label: 14 px by at most 43 levels in L, 61 px by at most 85 in D) at the same size, place and colour; the corner pixels of accent-filled buttons by at most 11 levels at the same radius | the cause | button, controls, every layer and the 2x renders; `button.txt`, `button-renders.txt`, `pixels-controls.txt` | not a value of the theme | - |
| MAC-57.37 | RM10, G05.11 | list, source list | a click on a half-shown row | selects the row on both; 26 scrolls it whole (clip y 12 to 24, seen after 662 and 443 ms), 27 leaves the clip at y 12 (the one change recorded, after 697 and 425 ms, is to 12) | a row hidden by more than half | interaction, `probe.toml` `[macos.button_pass.interaction.list.click_half_hidden_row]` and `.sidebar`; `interaction.txt` | new (26: MAC-48.1); confirmed by a second run (MAC-63.36, run 53230269449, 2027-01-02) | `row_reveal_extra_ms`: no reveal on 27 |
| MAC-57.38 | RM10 | check box and radio button, on and disabled | the mark | its fill is MAC-56.2's #00000013 / #ffffff13; the mark over it the layer's strongest pixels, mark and fill together, L #b1d5fbb8 → #00000050, D #b3d9ffb8 → #ffffff4d: 26's mark is white, 27's black in light and white in dark | the mark's own colour apart from the fill | controls, `controls/normal-layer.png`, row 8 of the check box and the radio button; `read-controls.txt` | new | `checkbox_checked_disabled`, `checkbox_checked_disabled_off_accent`, `checkbox_disabled_mark` |
| MAC-57.39 | RM10, G46.3 | Increase Contrast: glass button | body, rim | at rest L #fefefe with a rim #0d0d0d → #ffffffe5 without one (edge row #fffffff9); D #151515 with a rim #e7e7e7 → #1e1e1eed (edge row #4a4a4aef). Held L #eaeaea → #e9e9e9e5, D #282828 → #343434ed. Disabled as at rest | - | button-contrast, `styles_b/{normal,pressed,disabled}-layer.png`; `read-button-contrast.txt` | new | `ButtonVariant::Glass`, contrast |

### What stayed the same (MAC-57): a preset for 27 may take 26's value

"Same" means, where the row names no exception: no pixel more than 2 levels away outside the letters, and the probe's
numbers equal. The source is the pass and its output; 26's own rows give the values.

| part | states compared, L and D | source |
|---|---|---|
| push button: plain, default, switched off; flexible, accessory bar, accessory bar action, capsule, rounded rectangle, circular, circle, help, destructive, tinted, toolbar style, shadowless square, badge, with an icon, icon alone | at rest, held, disabled, disabled and held; mini, small, regular, large, extra large; key and not key; size, fill, radius; those filled with the accent but for 11 levels in the corner pixels | `button.txt`, `button-not-key.txt` |
| small square and flat button | the same; the label reaches the edge, and only it differs | the same |
| push button switched on, `primary` | at rest and held; not key: every state | the same |
| combo button | height, fill, corners | the same |
| push, pop-up, push-disclosure, disclosure button (RT off) | fill, size, corners (the pop-up's arrows differ as letters do; MAC-58.49): at rest, held (#0000002a / #ffffff2a); pop-up disabled (#0000000a / #ffffff0a) | `read-controls.txt`, `pixels-controls.txt` |
| check box, radio button, off | at rest, held, disabled; on: at rest and held but for MAC-57.35 | the same |
| switch | off and on, at rest and held (D within one level) | the same |
| slider | track, filled part, knob, at rest and held (2 px of the knob's shadow differ in D) | the same |
| segmented control | trough, selected segment, radius, height | the same |
| disclosure triangle, split view's line, plain box, titled box, tab view's pane | at rest; the triangle held | the same |
| scrollers, legacy and overlay | at rest, hovered, held; both knob styles | the same, `hover-controls.txt` |
| progress bar | 0, 50, 100 %; indeterminate: the same sweep, period 1900 and 1904 ms → 1898 and 1904 ms | `pixels-controls.txt`, `bar.txt` |
| path control, link, graphical date picker | at rest: size and colour; letters differ | `pixels-controls.txt` |
| table, outline | rows, stripes (#f4f5f5 / #262626), grid, selection in a table without the focus, heights | the same, `views.txt` |
| hovering | changes nothing on any control but the toolbar button, the glass button and the overlay scroller, as on 26 | `hover-button.txt`, `hover-controls.txt`, `hover-controls-contrast.txt` |
| Increase Contrast | disclosure triangle, scrollers, split view's line, box, progress bars, the bodies of MAC-57.28 | `pixels-controls-contrast.txt` |
| red accent | the parts that differ, and by how many pixels, are those under blue | `pixels-controls-accent.txt` |
| system colours | all but `underPageBackgroundColor`; `scrubberTexturedBackgroundColor` is a pattern whose printed address changes | `numbers-colors.txt` |
| focus ring | colour and width (3 pt outside, 1 inside) on push button, check box, radio button, switch, slider, segments, pop-up, text field; the order of Tab, what a click focuses, `AppleKeyboardUIMode` 0 and 2, no end after 10 s, the selected row with and without focus (#0064e1 / #0059d1, #dcdcdc / #464646) | `rings.txt`, `focus-{26,27}.txt`, `numbers-focus-rings-{0,2}.txt` |
| focus ring's appearance | three states 100 ms apart, 16, 5 and 3 to 4 pt wide, the first 84 to 117 ms after the call (26: 83 to 133), the last 284 to 317 (26: 275 to 374); one state for the first button in L, as in a quarter of 26's recordings | `ft_digest-27.txt`; 26: `out/runA-ft_digest.txt` |
| caret's blink | period 1067 to 1083 ms, then 1000; full 533 to 617, gone 233 to 250 ms; the ramps 100 to 133 | `caret-27.txt`; 26: `out/runC_caret-run1.txt` |
| check box, switch, segmented control, spinner in motion, Reduce Motion on and off | within 26's spread: check box 100 to 367 ms with the press, switch 400 to 583 ms; spinner one turn in 800 ms, drawn 32 x 32 pt | `motion-*-{26,27}.txt`, `spinner_room-{26,27}.txt` |
| keys and pointer | every reading of the interaction pass but MAC-57.37 and the times at which menus open and close, which differ between two runs of 26 by as much | `numbers-interaction.txt`, `numbers-interaction-26-26.txt` |

Not compared, as 26 has no capture: under Increase Contrast and not key, the default and image sheets of the button pass
(`default_*`, `image_*`); under Increase Contrast, the toolbar sheets; under the red accent, the sheets `controls_more`,
`controls_toolbar_items` and `controls_toolbar_states`; the disabled toolbar button with image and title (on 26 the item
did not fit into the window). On 27 they were read and the rows name what they show; 26's value is `[unknown]`. Of the motion
pass, the recordings of 27 that the scripts do not read (`press-glass`, `press-push`, `search-cancel`, `radio`, `focus-*`,
`caret-*`) were not compared. The menu that `focus-rings` shows under a held pop-up button (`pressed-popup.png`) differs; it
belongs to the menus' passes, not to these.

### The October notes, for these passes

| note | verdict |
|---|---|
| a disabled switch that is on | not in these passes: no sheet holds one. MAC-56.2 has it (alpha b4, 26: 71); the disabled button switched on changes alike (MAC-57.23) |
| a disabled slider's fill | `[unknown]` here: no sheet of these passes holds a disabled slider |
| a field's fill | confirmed, and it is a layer: #ffffffd9 / #161616d9, enabled, disabled and read-only (MAC-57.1, 57.2); under Increase Contrast D #0d0d0dd9 |
| the dark title bar without reduced transparency | confirmed: #232323, the table header too (MAC-57.13, 57.15) |
| the segmented control's width | confirmed for a control sized to fit, 131 → 141; with a width set per segment it is 2 narrower, 182 → 180 (MAC-57.5) |
| the stepper's height | confirmed: 24 (MAC-57.11) |

### What no field of the model can hold (MAC-57)

The lens of a held tab and the loss of the selected tab's shape meanwhile (57.10); the stepper's body and line, whose 27 value
is a line of its own colour (57.11); the field of a textual date picker (57.12); a preference-style toolbar item apart from a
toolbar button (57.21); the line of a split button (57.26); `underPageBackgroundColor` (57.34); a read-only field as a state
(57.2); the variants under Increase Contrast, which the builder states nowhere (57.27 to 57.32, 57.39).

The constants of the macOS preset's builder that would change for 27: `input_background`, `title_bar_background` and
`list_header_background` (dark), `segment_pressed`, `tab_selected`, `tab_selected_on_accent`, `tab_selected_off_accent`,
`tab_pressed`, `sidebar_pressed`, `toolbar_label`, `toolbar_label_hover`, `toolbar_label_pressed`, `toolbar_label_disabled`,
`toolbar_icon`, `toolbar_icon_disabled`, `toolbar_button_rest`, `toolbar_button_hover`, `toolbar_button_pressed`,
`toolbar_item_gap`, `toolbar_checked_on_accent`, `checkbox_checked_disabled`, `checkbox_disabled_mark` and
`BUTTON_CHECKED_DISABLED_ALPHA`.

### Rows of 26 found wrong

- **MAC-CTL-6.1**: the token of 26 has no "1 px rim #cae6ff top and bottom" (D #15324a). Its first and last row are #b2dbff / #133e60
  as the rest, from the fifth column on; #cae6ff and #15324a are the corner's part-covered pixel in the third column. Runs
  51618929382 and 52070988181, `controls_more/normal-layer.png`, rows 129 to 143 from column 190.
- **MAC-CTC-3.1**: the rim's top, "#000000bd" and D "#ffffffbd", was read 6 px in, inside the corner's curve. In the straight
  part, from 12 px in, it is #000000d2 / #ffffffd3, as the sides. Run 51667813609, `controls/normal-layer.png`.

## MAC-59: read while the macOS presets of 0.8.4 were written

Added 2027-01-01, from captures of finished runs; no new run. Each line names the first opaque pixel inside the edge, in the middle of
each side, in the `-layer` capture of the plain window with Reduce Transparency on, as the presets state the fills. 15 and 26 are run
52053201519 (15.8.3, 26.7.3), 27 is run 53051111562, each `window-rt-on`, `window-plain-key` and `window-plain-not_key`.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-59.1 | G11.8 | window, 15, D | the light line inside the edge, RT on | top / left / right / bottom: key #636363 / #535353 / #535353 / #535353; not key #525252 / #4f4f4f / #4f4f4f / #4f4f4f. One pixel wide, the fill from the next | 2x | run 52053201519, macos-15, darkAqua | completes F2W-6.3, whose #6d6d6d and #505050 are RT off | `window.frame` stroke, active and not |
| MAC-59.2 | G11.8 | window, 15, L | the same | no line of its own, the edge lies near the fill: key top #ffffff on #ffffff, left #fafafa, right #f8f8f8 and bottom #f5f5f5 to #f7f7f7 on #f6f6f6; not key the same three, the top #f2f2f2 on #ececec, 6 levels above | 2x | the same, aqua | F2W-6.3's #ededed is RT off | `window.frame` stroke: none |
| MAC-59.3 | G11.8, RM10 | window, 26 and 27, D | the same | the right and the bottom line are the left one's: 26 key #4b4b4b, not key #474747; 27 key #353535, not key #303030. L: every edge pixel is the fill, #ffffff, key and not key, on both | 2x | runs 52053201519, macos-26, and 53051111562, xcode-27 | completes MAC-58.29, which read the top and the left | `window.frame` stroke |
| MAC-59.4 | RM10 | menu, alert, popover, 27 | the same | D the bottom line is the top one's, the right the left one's: menu, alert, sheet top and bottom #515151, sides #2b2b2b; popover top and bottom #4f4f4f, sides #2b2b2b; the rows inside the top and the bottom alike (#1d1d1d, #191919, #171717, #161616; popover #222222 first). L: top and bottom #ffffff on the fill #fffffffa, 5 levels of alpha apart, no line at the sides | 2x | run 53051111562, xcode-27, `menus-rt-on` `plain_3-rest`, `dialogs-rt-on` `alert-message`, `popover-min_y`, `sheet` | completes MAC-58.5 and MAC-58.14, which read the top and the left | `menu.panel`, `dialog.panel`, `popover.panel` stroke |
| MAC-59.5 | RM10 | window, 27, not key | shadow, Reduce Transparency off | fitted by `fit_shadows_desktops.py` with the box of 26's window: L black at 0.214, blur 15.5, 7.0 down, the line outside the edge at 0.14 (rms 0.20, at most 1.9 of 255); D 0.465, blur 15.7, 6.6 down, the line at 0.83 (rms 0.39, at most 3.8) | 2x | run 53051111562, xcode-27, `window` `window-plain-not_key` | gives the layers MAC-58.30 left open | `window.frame` shadow, inactive |

## MAC-60: read while the open cases of the macOS presets were closed

Added 2027-01-01, from captures and values of finished runs; no new run. Colours are straight, #rrggbbaa, read from the `-layer`
captures (the same window over black and over white) or from the probe's layer values, scale 1. The `controls.toml`, `styles_b.toml` and
`plain_*` names are the files of each run's own output.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-60.1 | - | borderless push button (`isBordered` off), key window | label, fill, line, shadow | 15: L rest #00000080, pressed #000000d9, disabled #00000040; D #ffffff8c, #ffffffd9, #ffffff40. 26 the same, but L disabled is #00000041 at the regular, large and extra large size and #00000040 at mini and small: one level of 255 apart; the preset states #00000040 for all. No fill, no line, no shadow in any of the three | 27 | run 41006842699, macos-15 and macos-26, `layers-key-styles_b.toml` `{mini,small,regular,large,extraLarge}-flat` (15 has no extra large; corrected 2027-01-01: the row read `regular-flat` alone and gave #00000041 for 26 without the two smaller sizes) | the label at rest is the platform's own half-strength text | `button.label` of a borderless button |
| MAC-60.2 | - | unselected tab, held | fill, label | 15: L fill #f0f0f0, label #242424; D #ffffff64, #ffffffe8. 26: L #0000003f, #000000e2; D #ffffff3f, #ffffffe2. Every label but 15's in light is its ink with the fill under it: the label's own layer there is the one at rest, #000000d8 and #ffffffd8 | 27 | runs 45198750893 and 45231684209, `controls.toml` `*.pressed.tab` | both colours of the pair | `tab.tab`, `tab.label` pressed |
| MAC-60.3 | - | source-list row, held | fill, label, inset | 15: L #0064e1, D #0059d1; 26: L #0076fb, D #1c96ff; the label #ffffff. 10 px in from each side of the list, whose ground shows beside it (#f6f6f6, #383838) | 27 (MAC-57.22 reads it: as at rest) | the same runs, `*.pressed.source_list_row` | both colours of the pair | `sidebar.item`, `sidebar.item_label` pressed |
| MAC-60.4 | - | push button with `hasDestructiveAction` in a plain window | fill, label | drawn as the plain button at rest, held and disabled: 15 L #ffffff, #f0f0f0, #ffffff80, D #ffffff40, #ffffff5c, #ffffff20; 26 L #00000013, #0000002a, #0000000a, D the same alphas of white; the label is the plain button's. On 26 the same for a posted press, as the default button (the accent) and with Reduce Transparency on (MAC-62.2, run 53225646206, 2027-01-02) | the held button of an alert | run 41006842699, `layers-key-styles_b.toml` `regular-destructive` | the red is the alert's alone | `button.body` destructive |
| MAC-60.5 | G29.1 | highlighted menu row, 15, Reduce Transparency on | fill | L #0064e1, D #0059d1, opaque, on the panel's #ececec and #323232; by the keys and by the pointer alike. 26 in the same pass reads #0064e1 and #0052d2, as MAC-58.16 | the other seven accents | run 52053201519, macos-15, `menus-rt-on`, `plain_3-key-key-w0-layer.png`, `plain_4-hover-hover-w0-layer.png`, aqua and darkAqua; `settings.txt` reads `reduceTransparency` 1 | completes the row read with Reduce Transparency off, whose #0b82ffbf and #177be4bf lie over the blur | `menu.item` hover, `combo_box.item` hover |
| MAC-60.6 | - | the UI font, the monospaced font and the text styles, 15, 26 and 27 alike | the line's height, the baseline below its top, the distance to the next line's top | `NSLayoutManager` `defaultLineHeightForFont` / `defaultBaselineOffsetForFont` / laid-out line advance: 10 pt `caption1` 13 / 10 / 13; 11 pt `subheadline` 14 / 11 / 14; 13 pt body, `headline`, monospaced 16 / 13 / 16; 22 pt `title1` 26 / 21 / 26. `NSTextField` one and two lines high: 11 pt 14 and 28, 13 pt 16 and 32, 22 pt 26 and 52: nothing between two lines. The baseline lies below the line's middle by 3.5, 4, 5 and 8 | 26 pt: `largeTitle` has a line of 32 in the layout manager, its baseline 25 below the top, and the next line 32 on; the text field is 31 high with one line and 63 with two, so there too the next line is 32 on, and only the field's height is 1 less. The line is 32 |  runs 52053201519, macos-15 and macos-26, and 53051111562, xcode-27, `probe.toml` `macos.line_height` | the same numbers on the three systems | `centre_baseline`, `line_gap` of `typography` and of every text in these fonts |
| MAC-60.7 | - | the same texts where they are drawn, 15, 26, 27 | the baseline below the middle of the control's box | 26 and 27: 5 in the push button, the check box's, the radio's and the link's label, the path control, the segment and the tab (24 high), the toolbar button, the text field (24 high), the menu's item and its key, the window's title. 15: 5 in the check box's, the radio's and the link's label, the path control, the menu's item and its key, and in the push and the pop-up button about the middle of their padded box (padding 1 above, 3 below); 4 in the segment and the tab (22 high), the toolbar button (22 high) and the title (28 high); the text field (21 high) has it 15 below its top, so 4.5. All three: the tooltip's 11 pt text 4, the token's text 4.5 (15 high, its baseline 12 below the top). The menu's heading, in its row: 5 on 15, 6 on 26 and 27 | 2x | runs 52053201519 `controls` (15, 26), 53051111562 `controls` (27), 52070988181 and 53051111562 `menus`, `events`, `window`, the `-layer` captures: the last ink row of letters without a descender | the font's own place (MAC-60.6) but in the bars, the field and the token | `centre_baseline` of the texts named |
| MAC-60.8 | - | a column's title in a table's header, 15, 26, 27 | size | 11 pt: "Name" is 8 rows high above its baseline where the rows' 13 pt "Name" is 9, and 0.855 as wide; its baseline 4 below the middle of the header, as an 11 pt line's (MAC-60.6) | the sorted column's title, which is heavier | the same runs, `controls_more/normal-layer.png`, the table's first column | the preset had the body's 13 | `list.header_label` size |
| MAC-60.9 | G18.1, A4 | push button, 15, 26 and 27 | the change of its look at a press and at a release | whole in one frame (the frames 16.7 ms apart), light and dark, with Reduce Motion on and with it off; on 27 the glass button alone (`press-glass`) changes over several frames | the glass button's curve on 27 | runs 52053201519 (os-probe-macos-15-motion, -26-motion), 52059484392 (the two with Reduce Motion off), 53051111562 (os-probe-xcode-27-motion, and with Reduce Motion off), `motion/press-push-frames`, `press-glass` | new | `button.body.transition`: none |
| MAC-60.10 | G18.2, A4 | check box, radio button, segment, 15, 26 and 27 | the change of their look at a press and at a release | in the one or two frames that follow the press and the one that follows the release, the mark whole at once, nothing between; on 26 and 27 in light a remainder of 16 to 60 pixels changes in one more frame 150 to 200 ms after the release | what that remainder is | the runs of MAC-60.9, `motion`, the recordings `checkbox`, `radio`, `segmented` | refines MAC-33.1, MAC-33.3 and MAC-38.3 | `checkbox.indicator.transition`, `radio.indicator.transition`, `radio.dot.transition`, `segmented_control.segment.transition`: none; `check_reveal`, `dot_reveal` |
| MAC-60.11 | G11, A4 | caret of a text field | shape, width, in a field that is read only | a bar 2 px wide, #007aff in light, #027bff and #017afe in dark (26); in the recordings of 15, 26 and 27 the same two columns blink, 14 to 17 rows of them; in a field that is not editable, made first responder (the call gave true), nothing blinks on 15, 26 or 27 in either appearance | - | run 51709888734 os-probe-macos-26-focus-rings `{aqua,darkAqua}/focus_rings/clicked-text_field.png`; the runs of MAC-60.9, `motion`, `caret-long`, `caret-read-only` | new | `caret.width`, `caret.shape`, `caret.shown_in_read_only` |
| MAC-60.12 | RM10, A4 | line under the title bar, Reduce Transparency on, 15 and 26 | colour, place | 15: #d0d0d0 in light and #000000 in dark, key or not, the first row below the 28 high bar; 26: #e6e6e6 and #232323, the bar's last row, key or not | - | run 52053201519 window-rt-on, `window-plain-{key,not_key}-layer.png` | completes F2W-4.4 (RT off) and MAC-58.27 (27) | `window.title_bar.stroke` |
| MAC-60.13 | G16, A4 | help tag, 26 and 27 | side room | the panel 28 wide about "Tip" (ink 6 to 21) and 37 about "Next" (ink 6 or 7 to 29), as wide as on 15 about the same texts, whose room is 4 left and right | - | runs 52070988181 and 53051111562, events, `tool_tips/tip-{tip,next}-layer.png` | new for 26 and 27 | `tooltip.panel.padding` |
| MAC-60.14 | G24, A4 | a list without a header and a source list, 15, 26 and 27 | the rows' place, the selection's shape in the source list | the first row 10 below the top, each 24 high where the last ended, in both (the second source-list row's top at 34; clicks on row n land at 10 + 24n); a table under a header begins 5 below it; the pressed source-list row's fill x 250 to 429 in a list x 240 to 439, 24 high, no line, corners by their missing area 6.1 and 5.1 (15), 8.4 and 7.7 (26), as the table's 5 and 8 (macos.md 110), the label's ink 9 from the fill's left as the table's; outside its rows the list draws nothing round itself. 27: the rows stand at the same places (the list's from y 498, its second row's from 532; the outline's first at 10); its capture of the pressed row shows no selection | the room below the last row (0 in a list, 10 in a source list: MAC-61.7, 2027-01-02); the selection in the source list of 27 (#0070f5, #007aff: MAC-61.8) | run 53051111562 (27) controls, `targets.source_list_row`, `views.outline`; run 52070988181 controls `clicked-source_list_row-layer.png`, interaction `list`, `sidebar`; run 51618929382 controls, `controls_more` `views.table`, `views.outline` | new | `list.container.padding`, `sidebar.container.padding`, `sidebar.item` margin, corners, stroke, padding, min_size, `sidebar.item_gap` |
| MAC-60.15 | G22.5, A4 | a menu item's template image, 15, 26 and 27 | colour | at rest the label's: 15 #222222f4 by the label's #1b1b1bf7 in light, #dededef2 by #e6e6e6f5 in dark, 26 #1c1c1cf3 and #e5e5e5f5, 27 #161616ec and #f1f1f1ea, all the label's; highlighted white, as the label | disabled | runs 52053201519 (15, 26) and 53051111562 (27) menus, `icon-{rest,hover,key}-w0-layer.png` | new | `menu.icon` colour, opacity, rendering_mode |
| MAC-60.16 | G17, A4 | slider | the bar's ends and lines, the tick marks | 15: the bar 4 high, its ends and the filled part's of radius 2; 26 and 27: the empty part 6 high of radius 3, the filled part's end about 2.5; no line round the bar or the knob. Tick marks: 15 #00000026 in light, #ffffff33 in dark, 2 wide, through the bar; 26 and 27 #00000042 and #ffffff3f, round dots of 2, 3 below the bar | the knob's shadow as a fit | docs/evidence/os-probe/2026-10-11-run-38129819806 os-probe-macos-15 and -26, run 53051111562 os-probe-xcode-27-probe, `renders/{aqua,darkAqua}/slider-regular@2x.png`, `slider_ticks-regular@2x.png` | new | `slider.track`, `slider.active_track`, `slider.thumb`, `slider.tick` |
| MAC-60.17 | G19.1, A4 | progress bar | the filled part's ends | round at both ends, at any value: 15, the bar 6 high, the missing area at scale 2 that of radius 2.98; 26 and 27, the bar 8 high, the insets of the four rows of a circle of radius 4 (2 and a part, 0.8, 0.3, 0); no line round it | - | docs/evidence/os-probe/2026-10-11-run-38129819806 os-probe-macos-15 `renders/aqua/progress_bar-regular@2x.png`; runs 51618929382 and 53051111562 controls, `controls_more/normal-layer.png` | new | `progress_bar.fill` corners, stroke |
| MAC-60.18 | RM7, A4 | popover, 15, 26 and 27 | the arrow; the room round the content | fill, line and shadow run on from the panel into the arrow without a break (15 #d7d7d7a7, 26 #f9f9f9b4, 27 #fcfcfc87 in light); the content's view is 200 x 100, the panel's body the same, so no room is left round it | - | runs 52053201519 (15, 26) and 53051111562 (27) dialogs, `popover-{min_y,max_x}-layer.png`, `content_screen_xywh`, `window_frame_xywh` | new | `popover.arrow` fill, stroke, `popover.panel.padding` |
| MAC-60.19 | G20, G21, A4 | segmented control and tab view, 15 and 26 | shape of the selected part, of the others | the selected tab and the selected segment are drawn alike, pixel for pixel but for a few levels: on 15 corners of 5.1 by their missing area with the same rows of shadow round them, on 26 5.5 by area, whose fit in MAC-RDS-2.2 is 5.875; the first segment and the first tab begin where the control does, each next one where the one before ends, on 26 after the line of 1 between two segments (MAC-57.5); the others have no fill, line or shadow of their own over the track's | 27's selected tab, whose glass has a shadow and a rim of its own | run 52070988181 controls, `controls/normal-layer.png`, `tabs`, `targets.segment` | new | `segmented_control.segment` fill, stroke, corners, shadows, margin, `segmented_control.track.padding`, `tab.tab` stroke, corners, shadows |
| MAC-60.20 | G39.1, G43.1, A4 | box and path control, 15, 26 and 27 | what is drawn outside them | the box casts no shadow: outside its line (15) or its fill (26, 27) every pixel is empty; of the path control nothing but its texts and chevrons is drawn, no fill, line or shadow in its 150 x 22 frame or round it | - | run 51618929382 (15, 26) and 53051111562 (27) controls, `controls_more/normal-layer.png`, `normal.png` | new | `card.container.shadows`, `group_box.container.shadows`, `breadcrumb.container`, `breadcrumb.item` |
| MAC-60.21 | G43.1, A4 | path control and token field, 15, 26 and 27 | font | the system UI font at 13 pt, regular (weight trait 0), as the controls beside them (`NSControl.font`) | the font of a box's title, which the run did not read: 11 pt regular (MAC-61.2, 2027-01-02) | runs 51618929382 (15, 26) and 53051111562 (27) controls, probe.toml `controls_more.controls.{path_control,token_field}.font` | new | `breadcrumb.item_label`, `tag.label`: family, size, weight |
| MAC-60.22 | A4 | menu, the highlighted item's shortcut, 15, 26 and 27 | its colour | #ffffff, opaque, light and dark: the strongest pixels of "⌘" and its letter are #ffffff over the white backdrop and over the black one, as the item's label beside it (the row under them #48a1ff and #0861bf on 15 and 26 in light, #007aff on 27) | the shortcut's colour under Increase Contrast | runs 52070988181 (macos-15 and macos-26) and 53051111562 (xcode-27), `menus/<appearance>/shortcuts-hover-hover-w0-over-{white,black}.png`, the highlighted row | new: the disabled item's colour is the shortcut's at rest alone | `menu.shortcut(HOVER)` |
| MAC-60.23 | A4 | titled box, 15, 26 and 27 | the title's colour | labelColor: the strongest pixels of "Group" in the layer are #000000d8 (15 L), #000000d7 (26 and 27 L), #ffffffd8 (D on all three) | the title's font: its ink alone is read here; 11 pt regular (MAC-61.2, 2027-01-02) | runs 51618929382 (macos-15 and macos-26) and 53051111562 (xcode-27), `controls_more/normal-layer.png`, x 522..572 above the body of MAC-CTL-13 | settles MAC-CTL-13.1's open colour | `group_box.title` |
| MAC-60.24 | G21, A4 | tab view, the selected tab, 27 | what lies above and below it, at 1x | beside an unselected tab of the same rows, in black: L 11 of 255 in the row above its body (y 423), 14 in the row below (y 445), then 3, 3, 3, 2, 2, 2, 1, 1, 1 and nothing from y 455; D nothing above, 3 in y 445, then 3, 3, 3, 3, 2, 2, 1, 1, 1 and nothing from y 455; outside its side line 1 for one or two columns; the row two above it nothing in either. The same under a second column of the tab and, value for value, under Increase Contrast. So L has a line above and below it, #0000000b and #0000000e, fainter than its side lines (MAC-57.9), D none, and both have one shadow below: black at 3 of 255, blur 5, spread 0, down 6.25 gives every row of D and every row of L but one, that one by 1. Several neighbours fit as well (alpha 2.7 to 3.5 of 255, blur 4 to 6, down 6.25 to 7) | the corners; a window that is not key | run 53051111562 (xcode-27) controls and controls-contrast, `controls/normal-layer.png`, x 515 and 530 against 580 and 620, y 418 to 460 | completes MAC-57.9 and MAC-60.19 | `tab.tab(SELECTED).stroke`, `.shadows` |
| MAC-60.25 | G46.3, A4 | window, Increase Contrast, macOS 15 | line under the title bar | the first row below the 28 high bar (row 28): in the layer #000000ff in light and #ffffff83 in dark, drawn #000000 over #eaeaea and #959595 over #242424; the normal level draws #00000026 and #000000ff there. 26 and 27 from the same captures as MAC-57.31: #a6a6a6 and #5f5f5f in row 31, #595959 and #afafaf in row 32 | on 27 a window that is not key (15 and 26: the same line, MAC-63.29, run 53230257929, 2027-01-02) | run 51667813609 (macos-15, macos-26) and 53051111562 (xcode-27) controls-contrast, `controls_more/{normal-layer,normal}.png`, x 400 | new for 15; agrees with MAC-57.31 | `window.title_bar` stroke, contrast scheme |
| MAC-60.26 | G46.3, A4 | slider, Increase Contrast | the groove, the knob, each enabled and disabled | the groove's empty part: 15 #00000080 (#0000008d in its first row, #00000089 in its last) / #ffffff80, disabled #00000040 / #ffffff40, over which the disabled filled part adds nothing; 26 #00000059 / #ffffff4c with a line in its first and last rows, #000000ff / #fffffff2, disabled the same, its filled part's line then #000000 / #fdfdfd in the key window too; 27 #00000059 / #ffffff4c without a line, disabled the same. The filled part's line on 26: #000023 / #cfffff. The knob's line: 15 at scale 2 #000000a2 and #000000a6 in the two rows above, #000000b2 and #000000ac below, in dark #ffffffa2 and #fdfdfda6, disabled #00000051 and #00000053 / #ffffff51 and #ffffff53; 26 #595959 / #ffffff, opaque, disabled the same; 27 none | how the filled part is painted on 15: #001f97 in one capture, #0057ad in the other, in light | runs 51667813609 (macos-15, macos-26) and 53051111562 (xcode-27) controls-contrast, `controls/normal-layer.png`, 1x; run 40348854007, `increase-contrast-on/renders/{aqua,darkAqua}/slider-regular{,-disabled}@2x.png` and its `key_window` samples | new; MAC-58.53's #000000f4 / #fffffff2 is the filled part's line, drawn without the accent in a window that is not key, not the knob's | `slider.track`, `slider.active_track`, `slider.thumb`, contrast scheme |
| MAC-60.27 | G46.3, A4 | check box, radio button, buttons, text field, Increase Contrast, disabled | the line, and the mark | box, off: 15 #ffffff80 / #ffffff20 in #00000053 / #ffffff53, 26 #0000002d / #ffffff26 in #0000007d / #ffffff77, 27 no line. Box, on: 15 as off, the mark #555555c0 / #ffffff90 over the fill; 26 in #00005c8b / #80ceff7f, the mark #adbeeabc / #bed8f5bc over the fill; 27 no line, the mark #000000a9 / #ffffff9a over the fill. Circle, off and on: 15 #0000004f to #00000052 / #ffffff4f to #ffffff52; 26 off #00000073 / #ffffff6d, on #00005e83 / #7dcbff78. Pop-up button: 15 #00000053 above, #00000054 at the sides, #00000058 below, #ffffff53 all round in dark; 26 #0000006a / #ffffff6a. At rest on 15, push button and pop-up button alike: #000000a6 above, #000000a8 at the sides, #000000af below / #ffffffa6. Text field: 15 #00000053 all round, in dark #efefef5f above, #ffffff5d at the sides, #ffffff5f below; 26 and 27 as enabled | a disabled button that is on, and a disabled segmented control on 15 | runs 51667813609 (macos-15, macos-26) and 53051111562 (xcode-27) controls-contrast, `controls/normal-layer.png` and `controls_more/normal-layer.png`, 1x | new; agrees with MAC-57.27, MAC-57.28 | `checkbox.indicator`, `radio.indicator`, `checkbox.checkmark`, `radio.dot`, `button.body`, `combo_box.field`, `input.field`, contrast scheme |
| MAC-60.28 | G46.3, A4 | switch, Increase Contrast | track, knob and their lines, at rest, held and disabled | off: 15 #0000001a / #ffffff1a in #000000ab / #ffffff8a at the end away from the knob; 26 #00000059 / #ffffff4c in #000000ee / #ffffffe1 there; 27 the same fill, no line; held on 27 #00000093 / #fdfdfd81. On: 26 #003ac8 / #297edb, 27 #0039c8 / #287eda, held on both #002682 / #68a4e5; on 15 the line is #00203f over #0055ab in light and #86b8ec over #1274da in dark, the same share of black and white as off. Disabled, off: 15 #00000007 / #ffffff07 in #a3a3a3 over the window's #f6f6f6, #616161 over #282828 (#00000056 / #ffffff44); on and disabled 15 has the 1 px line too (run 40348854007 macos-15, `increase-contrast-on/renders/key_window/{aqua,darkAqua}.png`, row 319: light #54718f beside the knob and #597691 at the far end over the track's #7ba5d1, dark #54799e and #53779c over #1d4e82); 26 #0000002d / #ffffff26 in #888888 over #ffffff, #8b8b8b over #1e1e1e at the end (#00000077 / #ffffff7b), #9a9a9a above and #9b9b9b below / #767676 both (#00000065, #00000064 / #ffffff64); 27 the same fill, no line. The knob: 15 #ffffff / #ffffff, disabled #ffffff80 / #ffffff20, with no track under it (MAC-60.30); 26 and 27, its track's fill in it, #ffffff / #ffffffe4, on #dfecfa, disabled #ffffff / #ffffffdf, on #dce2e8 (26) and #dfe8f2 (27). The knob's line: 15 in light #b7b7b7e7 above, #000000ae at the side in the track, #bababaec below, in dark none apart from its white; disabled #a1a1a1 over #f6f6f6 at that side (#00000058), above and below within 3 levels of its fill, in dark #6c6c6c over #282828 (#ffffff51); 26 #595959 / #ffffff, opaque, in every state; 27 none | the off switch held on 15 (on 26: #00000093 / #fdfdfd81, as on 27, MAC-62.14, run 53225627532, 2027-01-02) | runs 51667813609 (macos-15, macos-26) and 53051111562 (xcode-27) controls-contrast, `controls/{normal,clicked-switch_off,clicked-switch_on}-layer.png`, 1x; run 40348854007 (15, 26) and run 53051111562 (27) probe-contrast, `renders/key_window/<appearance>.png`, the row of the samples `switch_{on,off}_disabled`; the knob of 26 at scale 2, `renders/<appearance>/switch-regular-{off,on,disabled-off,disabled-on}@2x.png` | new; MAC-CTC-2.3's #000000df and #000000af hold the knob's line beside the track's | `switch.track`, `switch.thumb`, contrast scheme |
| MAC-60.29 | G46, A4 | switch, dark | the knob, off and on | 15: MAC-60.30. 26 and 27: #ffffffdd off, over a track of #ffffff1a; on, #daecff over a track of #077cfd: white at 217 of 255, #ffffffd9, over the track gives both | the disabled knob that is on, in a window that is key | runs 51618929382 (macos-15, macos-26) and 53051111562 (xcode-27) controls, `controls/normal-layer.png` and `normal.png`, the middle row of `switch_on` and `switch_off` | agrees with platform-facts.md §2.21, which has the knob off | `switch.thumb` |
| MAC-60.30 | G46, G46.3, A4 | switch, macOS 15 | the knob at rest, held and disabled, off and on | no track lies under it: in every look it has the same pixels off and on, and none of the accent's colour (blue and red alike). L: #ffffff at rest, #f0f0f0 held, #ffffff80 disabled. D: #ffffffbf at rest, #ffffffde held, #ffffff40 disabled; drawn #c8c8c8 and #e3e3e3 over the window's #242424, #c9c9c9 and disabled #5e5e5e over #282828. Increase Contrast: L #ffffff, held #d9d9d9, disabled #ffffff80, drawn #fbfbfb over #f6f6f6; D #ffffff, held #e6e6e6, disabled #ffffff20, drawn #434343 over #282828. The model lays the knob over the track, so a preset states it opaque, in the colour these layers have over its own window, windowBackgroundColor: D #323232 gives #cccccc at rest, #e4e4e4 held, #656565 disabled and under Increase Contrast #4c4c4c; L #ececec gives #f6f6f6 disabled, and #f6f6f6 #fbfbfb under Increase Contrast. Exact over that window; over another ground AppKit's knob takes that ground's colour and the stated one does not | held while off under Increase Contrast | off: run 45208260830 `controls.toml`, `*.{normal,pressed}.switch_off`; on: run 53052267363 (macos-15) accents, `accents/{blue,red}/<appearance>/specimens/{normal,clicked-switch_on}{,-layer}.png`; run 51667813609 (macos-15) controls-contrast, `clicked-switch_on-layer.png`; disabled: run 40348854007 (macos-15) probe.toml and `increase-contrast-on/probe.toml`, `key_window` samples `switch_{on,off}_disabled_knob` | new; with MAC-60.29 | `switch.thumb` of 15 |
| MAC-60.31 | G42, A4 | segmented control, 15, 26 and 27, both contrasts | the line between the selected segment and its neighbour | none. Between two unselected segments a column of 12 (15) or 14 (26, 27) rows stands out of the track; at the boundary of the selected one there is no such column: on 26 and 27 the track's plain colour follows the selected fill in all 24 rows (L #00000013, D #ffffff13; Increase Contrast #0000002c, #ffffff2d); on 15 the next column has the selected segment's shadow, which fades with its corners (L #00000023, D #5a5a5a22 in the middle, Increase Contrast L #414141), and in dark under Increase Contrast the plain #ffffff40 | - | runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27) controls, runs 51667813609 and 53051111562 controls-contrast, `controls/normal-layer.png`, the columns 62 to 66 and 117 to 130 of the control | agrees with macos.md E28, E30 | `segmented_control.separator(SELECTED).fill` |
| MAC-60.32 | G22.15, G06.7, A4 | menu and the pop-up button's list, 15, 26 and 27 | the close: duration, delay, curve | the window's alpha falls from 1 to 0 on Core Animation's default function (0.25, 0.1, 0.25, 1) in **236 ms**, without a delay: after `cancelTracking` 198 of 198 closes on 15, 189 of 195 on 26 and 249 of 260 on 27 follow it within 0.0015, rms 0.0003, greatest 0.0006, 0.0008 and 0.0007, which is the rounding of the alphas; close by close 235.8 to 236.2 ms (5 to 95 %). 235 and 237 ms leave rms 0.0007 to 0.0008, 240 ms 0.003, 250 ms 0.010; a free cubic Bezier comes to (0.249, 0.104, 0.251, 1.000) in 235.7 ms; the other named functions leave 0.010 and more. The other 17 closes have one alpha off the 16.7 ms grid of the display. After a click on an item (4, 5 and 7 closes) the same fade, begun 118 ms (103 to 131), 116 (107 to 133) and 125 (117 to 132) after the mouse goes up. Reduce Motion, Reduce Transparency and Increase Contrast change nothing. An open submenu goes at once; an `NSComboBox`'s list is gone at the first poll (0.5 to 8 ms, 44 closes) | - | runs 52053201519, 52070988181 (15.8.3, 26.7.3) and 53051111562 (27.0.1), menus and its contrast, Reduce Motion off and Reduce Transparency on jobs, `watch_thread` of every case; `mac-fits/menu_exit_{read,fit,check}` | completes MAC-23.3, whose curve was open; the model has no place for the wait after a click | `menu.exit_transition`, `combo_box.list_exit_transition`: 236 ms, (0.25, 0.1, 0.25, 1), all three presets |
| MAC-60.33 | G22.15, G06.7, A4 | submenu, 15, 26 and 27 | the opening | at its first listing the submenu's window has alpha 1 and its last frame, in all 44 openings (18, 18 and 8) | the opening of a menu itself, of the pop-up button's list and of an `NSComboBox`'s: their first listing has no alpha and the next reading, 1, comes 400 ms later | runs 52053201519, 52070988181 (15.8.3, 26.7.3) and 53051111562 (27.0.1), menus and its contrast, Reduce Motion off and Reduce Transparency on jobs; `mac-fits/menu_entrance` | new for the submenu; to be read: the alpha and the frame from a thread begun before the menu opens | `menu.panel.transition`, `combo_box.list.transition`: not settled |
| MAC-60.34 | G32.5, G06.6, A4 | popover, 15, 26 and 27, Reduce Motion on | entrance and exit: duration, curve | 15: the alpha alone, **linear, 250 ms**, in and out, no delay: rms 0.0003 and 0.0002, greatest 0.0005, over 33 entrance and 27 exit polls; 26 and 27: none, there and gone at once | - | every kept run's dialogs jobs with Reduce Motion on, dialogs `probe.toml`, the popover polls of F2D-5.1 to 5.4, RUNA-2.3 and RUNA-2.4; `mac-fits/popover_fit` | completes F2D-5.1, F2D-5.2, RUNA-2.3, RUNA-2.4, whose curve was open | `popover.panel.transition`, `popover.exit_transition` under Reduce Motion: monterey linear 250 ms, tahoe and golden-gate none |
| MAC-60.35 | G32.5, G06.7, A4 | popover, 15, 26 and 27, Reduce Motion off | entrance and exit: curve | the zoom from the arrow's tip runs on a damped **spring** and the alpha is the zoom's progress cut at 1. Entrance: response 0.32 s, damping 0.8 (angular frequency 19.627, 19.628, 19.614 by 0.7999, 0.7998, 0.7993 on 15, 26, 27; 10 of 10, 17 of 20, 2 of 4 polls; rms 0.0002 to 0.0003, greatest 0.0006; 0.31 and 0.33 s leave 0.006): mass 1, stiffness 385.5, damping 31.42; the alpha is first 1 at 212 ms, the zoom's peak 1.0152 at 267 ms, within 0.0005 of rest from 449 ms on. Exit: response 0.35 s, damping 0.85 (17.951, 17.956, 17.964 by 0.8500, 0.8501, 0.8503; 18 of 18, 18 of 20, 3 of 4 polls; rms 0.0003, greatest 0.0006): stiffness 322.3, damping 30.52; the alpha is 0 from 274 ms on, the window listed until 500 to 560 ms. Best cubic Bezier for the alpha: entrance 242 ms (0.257, 0.291, 0.369, 1.068), rms 0.0004 on 15, 221 ms (0.230, 0.124, 0.385, 1.001), rms 0.0038 on 26; exit 273 ms, rms 0.0006 and 0.0030 | the polls left out began late or have one alpha off the grid | runs 51667813609, 51934081229 (15), 51936668253 (26), 52053201519, 52059484392, 52070988181, 53051111562 (27), dialogs `probe.toml`, the popover polls of F2D-5.1 to 5.4, RUNA-2.3 and RUNA-2.4; `mac-fits/popover_spring` | completes F2D-5.3, F2D-5.4, RUNA-2.3, RUNA-2.4; MAC-28.3, which the list of open fits names for it, is the sheet. The model has no zoom from the arrow | `popover.panel.transition`: `Timing::Spring` 1, 385.5, 31.42; `popover.exit_transition`: 1, 322.3, 30.52; all three presets |
| MAC-60.36 | G33.11, G06.7, G06.1, A4 | sheet, 15, 26 and 27, Reduce Motion off | entrance: scale and distance | the sheet grows about its own middle from **0.900** of its size (the frames with an alpha below 0.1: 0.8987 to 0.9013) on 15, 26 and 27 alike, passes 1 (read 1.007 to 1.020) and comes back; its middle moves by no more than 0.5 px, the window's rounding, so there is no distance | - | dialogs-reduce-motion-off `sheet-motion` of runs 52053201519 (15), 52059484392, 52070988181 (15, 26) and 53051111562 (27), 12 recordings in all, L and D; the scale by least squares against the rest picture, to 0.002 of the size; `mac-fits/sheet_read2` | **refutes** MAC-28.2 (on 15 it is a fade in place: it scales as on 26) and the 0.84 of MAC-28.3, which is the OK button's width in two blended frames | `dialog.entrance_scale` 0.90 and `dialog.entrance_style` ScaleFade, all three; `dialog.entrance_distance` none |
| MAC-60.37 | G33.11, G06.7, G06.1, A4 | sheet, 15, 26 and 27, Reduce Motion off | entrance: curve | two motions. The scale, as the share p of its way from 0.9 to 1: the best cubic Bezier over the 12 recordings is **(0.921, 0.711, 0.381, 1.513) in 183 ms**, rms 0.034 and greatest 0.122 of the way (0.0034 and 0.012 of the size): 0.042 on 15, 0.033 on 26, 0.021 on 27, where a frame's own error is 0.02, so **no cubic Bezier fits within it**; a spring leaves 0.069 to 0.077, every named function 0.067 and more. The fade runs ahead: linear in 133 ms (126, 133 and 139 on 15, 26, 27), rms 0.024; 120 ms leaves 0.030, 150 ms 0.034. One curve for both: the scale's leaves 0.110 on the scale and 0.146 on the fade (greatest 0.294), the fade's 0.137 and 0.104, the best of all 0.111 and 0.109. The parent's dimming begins with the sheet, linear in 241, 271 and 251 ms, rms 0.016 to 0.026 | the true curve: 6 to 11 frames hold it, on 15 one in 50 to 80 ms (a shape of three keys, 0.9, about 1.02 after 150 ms, 1 some 75 ms later, looks like it, not fitted) | dialogs-reduce-motion-off `sheet-motion` of runs 52053201519 (15), 52059484392, 52070988181 (15, 26) and 53051111562 (27), 12 recordings in all, L and D; `mac-fits/sheet_fit`, `sheet_fit2`, `sheet_fit3` | refines MAC-37.2; the model lacks a transition of the fade apart from the scale's | `dialog.entrance_transition`: the scale's curve, which keeps the overshoot, in 183 ms; all three |
| MAC-60.38 | G33.11, G06.7, A4 | sheet, 15, 26 and 27, Reduce Motion off | exit: curve | the scale goes from 1 to 0.9 and the alpha from 1 to 0 on one progress, **linear in 260 ms**: the scale's own fits 267, 260 and 256 ms on 15, 26 and 27, rms 0.027, 0.019 and 0.019 of the way, the alpha on 15 in dark 281 ms, rms 0.023, the parent's dimming 268, 262 and 258 ms, rms 0.020, 0.011 and 0.009. 250 to 270 ms are hardly told apart (rms 0.0248, 0.0219 at 260, 0.0234); easeInEaseOut leaves 0.025 to 0.031 at 385 to 394 ms, the default function 0.041 to 0.046 | the alpha on 26 and 27: the glass is taken away in the first frame, the sheet then begins at 0.57 | dialogs-reduce-motion-off `sheet-motion` of runs 52053201519 (15), 52059484392, 52070988181 (15, 26) and 53051111562 (27), 12 recordings in all, L and D; `mac-fits/sheet_fit2`, `sheet_fit3` | refines MAC-37.1: the scale ends at 0.90; with Reduce Motion on at once (MAC-28.1) | `dialog.exit_transition`: linear, 260 ms; all three |
| MAC-60.39 | G17.5, G06.7, G06.1, A4 | switch, 15 | the knob's and the track's curve | the knob: the default function (0.25, 0.1, 0.25, 1) in **311 ms**, rms 0.0157 and greatest 0.054 of the way over 6 moves and 98 frames; 300 ms leaves 0.0169 and 320 ms 0.0165, not told apart; the two dark moves alone 290 to 300 ms, rms 0.0085; a free Bezier (0.255, 0.454, 0.281, 1.0) in 321 ms 0.0130, a spring 0.0136, easeOut 0.028, easeInEaseOut 0.044, linear 0.050. The track's colour: **linear in 296 ms**, rms 0.0136, greatest 0.061 (300 ms: 0.0140, not told apart), from the pressed colour. Reduce Motion on and off alike | - | motion `switch` of runs 52053201519 (Reduce Motion on), 52059484392 (off) and 53051111562 (27), frames 16.7 ms apart, scale 1; two dark moves of 52053201519, whose frames repeat, left out; the knob's place by the covered part of its edge; `mac-fits/switch_{read,fit,fit2,fit3,fit4}` | completes MAC-33.2, refines MAC-38.1 (268 to 338 ms) | `switch.thumb.transition`: 311 ms, default; `switch.track.transition`: linear, 296 ms; monterey |
| MAC-60.40 | G17.5, G06.7, G06.1, A4 | switch, 26 and 27 | the knob's and the track's curve | the knob: a **spring** of response 0.45 s and damping 0.72 (fitted 13.975 +- 0.07 and 0.720 +- 0.003), mass 1, stiffness 194.96, damping 20.11, rms 0.0015 to 0.0030, greatest 0.006 over 5 moves and 79 frames, the same on both; it passes its rest by 3 % (0.6 px) and is set on it in one frame, 278 to 294 ms after it began: the run ends there. The best cubic Bezier, (0.232, 0.277, 0.402, 1.217) in 341 ms, rms 0.0017, runs on past that; the default function leaves 0.0226. The track does not run as one curve on and off: on a spring of 22.5 to 26 by 0.90 to 0.94, or the default in 227 to 248 ms, rms 0.012; off easeInEaseOut in 258 to 268 ms, rms 0.007 to 0.018. One for both: the default in **259 ms**, rms 0.029, greatest 0.087, not within the recording's error (0.005) | with Reduce Motion off the held knob grows into a lens first: its tail (p above 0.6) is the same spring, rms 0.004 to 0.017, its head is not read | motion `switch` of runs 52053201519 (Reduce Motion on), 52059484392 (off) and 53051111562 (27), frames 16.7 ms apart, scale 1; the spring from the Reduce Motion on recordings; `mac-fits/switch_fit3`, `switch_fit4` | settles MAC-38.2; completes MAC-33.2; the model lacks a track transition by direction, and its one transition also runs at the press, which macOS draws in one frame | `switch.thumb.transition`: `Timing::Spring` 1, 194.96, 20.11, `duration_ms` 283; `switch.track.transition`: 259 ms, default; tahoe and golden-gate |
| MAC-60.41 | G07.9, G06.1, A4 | focus ring, 15, 26 and 27 | the coming and the going | the coming: three states about 100 ms apart (alpha 0.11, 0.55 and 1 of the static ring's), on 27 too, where every 16.7 ms frame is there, so the system itself draws it in steps; the curve through them is easeIn (0.42, 0, 1, 1) in **230 ms**, rms 0.021, greatest 0.131 over 84 recordings (15 227 ms, 0.026; 26 236 ms, 0.014; 27 236 ms, 0.003); 225 to 240 ms not told apart; linear 0.033, easeInEaseOut 0.037, easeOut 0.059, the default 0.074. Meanwhile its outer edge comes in from about 15 px outside: 15.2 (1 - alpha)^2.69 px (15, 59 states). The going: in one frame, in every recording | the curve between the three states | `focus-transition` recordings of the runs of MAC-16, RUNA-3, MAC-33.6 and 53051111562, 104; `mac-fits/focus_{read,fit}` | settles RUNA-3.3 as far as three states can; the model lacks a transition of the going apart from the coming's and a ring that comes in from outside | `focus_ring.transition`: easeIn, 230 ms, all three, where the going may be left at once; else none |
| MAC-60.42 | G17.3, G17.5, A4 | slider's knob and switch's knob, 26 and 27 | shadow | on the screen two black layers, spread 0. L, 26 and 27 pixel for pixel alike: **0.10, blur 4, down 1 and 0.10, blur 24, down 3**: rms 0.48 and greatest 2.6 of 255 round the slider's knob, 0.61 and 3.9 round the switch's (off), 0.92 and 5.9 (on); the free fit, 0.100, 4.03, 0.97 and 0.097, 24.64, 3.35, leaves 0.47 and 0.60, so the two are not told apart. D, 26: 0.10, 4, 1 and **0.08, 20, 3**: 0.27 and 1.4, 0.43 and 2.5, 0.69 and 4.0 (free: 0.089, 3.57, 1.03 and 0.086, 20.61, 3.07: 0.27 and 0.39). D, 27: 0.10, 4, 1 and **0.12, 24, 3**: 0.45 and 2.0, 0.53 and 2.7, 0.89 and 5.0 (free: 0.109, 3.81, 0.95 and 0.121, 23.71, 3.04: 0.43 and 0.54). Without a shadow: rms 1.9 to 2.8, greatest 10 to 19. One layer leaves 0.5 to 0.9, greatest 6 to 9 | on 27 the disabled and the held knob (26: both cast the same shadow, MAC-63.9, run 53228675521, 2027-01-02) | `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); 51618929382 and 52053201519 hold the same pixels on 15 and 26, `slider_knob`, `switch_off`, `switch_on`; `mac-fits/knob_{screen,joint,stated}`, `repeats` | new. The renders at scale 2 (run 38129819806, 53051111562 probe) are not used: the slider's in light has its shadow above the knob, where the screen has it below, and none has the wide layer in light (`knob_shadow.txt`) | `slider.thumb.shadows`, `switch.thumb.shadows`: tahoe and golden-gate |
| MAC-60.43 | G17.3, A4 | slider's knob, 15 | shadow | two black layers, spread 0. L: **0.086, blur 0.48, down 0.67 and 0.228, blur 1.72, down 0.27**: rms 0.16, greatest 3.6 of 255 at scale 2, where the shadow reaches 37; on the screen at scale 1 rms 0.27, greatest 7.1 (without 0.88, 21). D: **0.120, blur 0.69, down 1.05 and 0.671, blur 0.63, down 0**: 0.11 and 2.0 of 32; on the screen 0.12 and 3.3 (without 0.57, 16). In dark a ring of half a point serves as well: 0.112, blur 0.68, down 1.08 and 0.050, blur 0.08, spread 0.63: 0.10 and 1.6. One layer leaves 0.21 and 0.33, greatest 3.4 and 5.3 | the numbers one by one: several pairs fit alike, the shadow is two or three pixels wide | run 38129819806 os-probe-macos-15 `renders/{aqua,darkAqua}/slider-regular@2x.png`, clear of the bar's rows; `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); 51618929382 and 52053201519 hold the same pixels on 15 and 26; `mac-fits/knob_{shadow,joint,stated}` | completes MAC-60.16's open shadow; 15 and no later system | `slider.thumb.shadows`: monterey |
| MAC-60.44 | G17.5, A4 | switch's knob, 15 | shadow | stronger beside the knob than the slider's: 42, 17, 4 and 2 of 255 over the track in the four half points beside it (slider: 21, 7, 3, 1). D: black **0.523, blur 1.27, down 0.20**, rms 0.5, greatest 10 (off) and 8 (on) where the shadow reaches 31; a second layer gains 0.05. L: **not settled**: the best, 0.604, blur 1.38, down 0.35 with 1.0, blur 0.68, down -0.11, leaves rms 1.1, greatest 25 of 84; one layer, 1.0, blur 1.21, down 0.14, 1.2 and 28; the slider's two layers leave 2.5 and 64 | the light shadow: the track ends 1 pt above and below the knob, and its edge, its line and the shadow share those pixels; to be read: the knob's own layer, or a render at scale 4 | run 38129819806 os-probe-macos-15 `renders/{aqua,darkAqua}/switch-regular-{off,on}@2x.png`, the track's edge rows left out; `mac-fits/knob_sw15` | new; L goes back to the measuring run | `switch.thumb.shadows`: monterey, dark |
| MAC-60.45 | G20.2, G20.5, A4 | scroll bar's handle, 15 | corners, line, shadow | both bars: the ends of a circle of half the width, radius 4.00 at 8 wide (legacy, L; rms 0.23 and greatest 1.1 of 255) and 3.95 (D; 0.58, 10.9), 5.48 and 5.50 at 11 wide (overlay, hovered; 0.54 and 2.5, 0.80 and 12.1), so a **pill**; the continuous curve leaves the same or more. Round the handle, outside it, a line of **1 px**: in dark black at **0.18** (legacy 0.180, overlay 0.185), on the overlay in light white at **0.146**; without it the rms is 5.2, 5.6 and 2.7. On the legacy bar in light none shows: white at 0.14 over the groove's #fafafa would be one level. No shadow: one pixel past the line the groove is as elsewhere, to 0.0. Alone, over its groove, the overlay's handle is black at 0.50 and white at 0.50, the dark legacy one white at 0.30; MAC-34.5's and MAC-CTL-10.4's colours have the groove in them | the overlay's handle at 7 wide, not hovered, in a layer of its own | `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); 51618929382 and 52053201519 hold the same pixels on 15 and 26 (legacy), `controls/hovered-scroller_knob_overlay-layer.png` of 52070988181 and 52053201519 (overlay); `mac-fits/scroller_fit` | completes MAC-CTL-10.4, MAC-34.4, MAC-34.5 | `scrollbar.thumb` corners `Pill`, shadows none, stroke 1 px outside the handle: dark #0000002e, light #ffffff25 on the overlay, none on the legacy bar; monterey |
| MAC-60.46 | G20.2, G20.5, A4 | scroll bar's handle, 26 and 27 | corners, line, shadow | legacy and overlay (hovered), L and D, 26 and 27: the same picture, 11 wide, to 0.008 of the covered part. A **pill**: radius 5.5 leaves rms 0.047, greatest 0.14 of the covered part over the two ends (17 of 255 in light), the continuous curve of 5.5 0.040 and 0.14, not told apart; radius 5 0.059, 4.5 0.11, 6 0.074. The remainder is the platform's own: its ends are not symmetric (the first row 0.25, 0.58, 0.87, 1, 0.82, 0.60, 0.27). No line (a fitted one comes to 0.001 and 0.004) and no shadow (0.0) | - | `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); 51618929382 and 52053201519 hold the same pixels on 15 and 26 (legacy), `controls/hovered-scroller_knob_overlay-layer.png` (overlay); `mac-fits/scroller_{fit,pill}` | completes MAC-CTL-10.5 | `scrollbar.thumb` corners `Pill`, stroke none, shadows none; tahoe and golden-gate |
| MAC-60.47 | G20.2, A4 | scroll bar's groove, 15, 26 and 27 | its lines | 15, a bar that stands upright at the right of its view: the legacy groove, 15 wide, ends in a column of 1 px on either side, L #e8e8e8 towards the content and #ededed at the far side, opaque, between them #f8f8f8, #f9f9f9, then #fafafa; D #dbdbdb2b and #c5c5c516 as the layer has them, the first over the groove's #c9c9c913 white (#e7e7e7) at 0.10. The overlay's, hovered: L #d9d9d9c7 and #f3f3f3c0 by a groove of #fafafabf, D #e6e6e633 towards the content alone, the far side as the groove #c9c9c926. 26 and 27: no line, legacy or overlay, L or D: every column has the groove's own colour | a bar that lies flat | `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); 51618929382 and 52053201519 hold the same pixels on 15 and 26 (legacy), `controls/hovered-scroller_knob_overlay-layer.png` (overlay); `mac-fits/scroller_fit` | completes MAC-CTL-10.4, which has the first line alone | `scrollbar.track.stroke`: monterey 1 px at the content's side (legacy L #e8e8e8, D #dbdbdb2b as drawn) and at the far side; tahoe and golden-gate none |
| MAC-60.48 | G21, A4 | tab view, 27 | the selected tab's corners | radius **4**: a box of 49 x 20 (y 424.5 to 444.5 of the window), its body, a lit line of 1 px and a softening all free, over the four corners; rms by radius 3.5: 2.7, 3.75: 1.9, 4: 1.55, 4.25: 1.7, 4.5: 2.4, 5: 4.2 of 255, greatest 12 at 4; the continuous curve the same, 1.4 at 4, not told apart; the edge is softened by 0.35 px. | dark: the track, as bright as the tab's edge, leaves 6.3 at any radius from 4 to 5 | run 53051111562 os-probe-xcode-27-controls `aqua/controls/normal-layer.png`, target `tab`, one capture; `mac-fits/tab27` | settles the 4.4 by area, which has the softening in it; 26's is MAC-60.19's | `tab.tab.corners`: 4, golden-gate |
| MAC-60.49 | G33.9, G04.14, A4 | alert's buttons, 15 | corners | the buttons of 110 x 28: radius **5.8**: 5.88 and 5.81 (L, the default one and Cancel, rms 3.7, greatest 23 of 255 of the covered part), 5.69 and 5.98 (D, 3.8 and 6.5); one corner at a time 5.57 to 6.13. 6 leaves 4.7, 5.7, 7.8 and 6.5, 5.5 leaves 9.3, 7.8, 5.6 and 13.0, 5 16 to 24. A circle; the continuous curve leaves more in every one | - | runs 51709888734, 52053201519 and 52070988181 macos-15 dialogs, `dialogs/{aqua,darkAqua}/alert-buttons_2-layer.png`, the same pixels at the corners; `mac-fits/alert_button15` | agrees with MAC-RDS-2.5's large size, 5.625, which sits low by some 0.4 | `dialog.button.corners`: 5.8, circular; monterey |
| MAC-60.50 | G28, A4 | combo box's arrow, 15 | shape | pointing down, in the button's square of 16: **(0.328, 0.434), (0.504, 0.612), (0.679, 0.434)**, round ends, round corner, stroke **1.55**: rms 3.7, greatest 24 of 255, the same to 0.001 in L and D, in the blue button of the reads and in the white one of the off-screen renders. With a mitred corner (0.327, 0.435), (0.504, 0.609), (0.680, 0.435), 1.55: rms 6.2, greatest 79, at the corner | - | run 51618929382 macos-15 reads `controls/{aqua,darkAqua}-regular-combobox-2x.png`; run 38129819806 os-probe-macos-15 `renders/{aqua,darkAqua}/combo_box-regular@2x.png`; `mac-fits/arrow15` | new; as fits.md M14 has it for 26 | `marks.arrow`: monterey |
| MAC-60.51 | G20.2, A4 | scroll bar's groove, 15 | width, ends, height | the legacy groove is 15 wide and fills its view's whole height (rows 0 to 119 of 120, x 205 to 219 of a view that ends at 219), the overlay's, with the pointer on the bar, 16 wide (424 to 439) and as high; both end square, the fill and the lines of MAC-60.47 in the first and the last row as in every other. Held, either bar is pixel for pixel as hovered | a bar that lies flat | `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27) for the legacy bar, `controls/{hovered,clicked}-scroller_knob_{legacy,overlay}-layer.png` of 52070988181 (macos-15); read twice | completes MAC-60.47 | `scrollbar.track` corners none, `scrollbar.track_painted_width` unstated, no margin: monterey |
| MAC-60.52 | G20.2, A4 | scroll bar's groove, 26 and 27 | width, ends, its place | 26 and 27 pixel for pixel alike, legacy and overlay (with the pointer on the bar), L #0000000c, D #ffffff0c: **11** wide in the middle of the scroller's 17, 3 from either side, and **3 short of the view at either end** (rows 3 to 116 of 120), its ends half circles (the alphas of the first row, of 12 at most: 3, 7, 10, 12, 10, 7, 3). It is the slot [3, 3, 11, 194] AppKit gives its 200 high scroller (MAC-CTL-10.3), in which the knob runs. Held, as hovered; at rest the overlay's draws nothing (alpha 0) | a bar that lies flat | `controls/normal-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27) for the legacy bar, `controls/{hovered,clicked}-scroller_knob_{legacy,overlay}-layer.png` of the same; read twice | completes MAC-60.47; the groove does not reach the ends of its view, as 15's does (MAC-60.51) | `scrollbar.track` corners `Pill`, margin 3 at both ends; `scrollbar.track_painted_width` 11; tahoe and golden-gate |
| MAC-60.53 | G17.3, A4 | slider's knob, held, 15, 26 and 27 | shadow | the same as at rest: of the pixels round the knob none differs between the two captures, L or D. What the press changes is the knob itself and, on 26 and 27, the filled part left of it (the accent pressed), in D seen through the translucent knob too. Hovered, a slider and a switch are pixel for pixel as at rest | the disabled knob | `controls/{normal,hovered-slider_knob,clicked-slider_knob}-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); read twice | completes MAC-60.42 and MAC-60.43 | `slider.thumb(PRESSED).shadows` as at rest: all three |
| MAC-60.54 | G17.5, A4 | switch, held, 15, 26 and 27 | colours, shadow, the press on 15 | Off. 15: the knob L #ffffff → #f0f0f0, in D its alpha 191 → 222; the track's alpha 26 → 41, L black and D white. 26 and 27: the track's alpha 26 → 49, in D the knob's alpha 221 → 224, in L the knob is unchanged. The knob's shadow beside it keeps its part of the track's colour (0.083 on 15, 0.061 on 26, at rest and held), and so does that of a switch that is on. On 15 the press is drawn in one frame, as on 26 (MAC-60.40): the next frame of the recording has the held colour whole | the disabled knob; 15's shadow in light (MAC-60.44) | `controls/{normal,clicked-switch_off,clicked-switch_on}-layer.png` of runs 52070988181 (macos-15, macos-26) and 53051111562 (xcode-27); the press: motion `switch` of 52053201519 and 52059484392 (macos-15), frames 16.7 ms apart; read twice | completes MAC-60.39, MAC-60.42 and MAC-60.44 | `switch.thumb(PRESSED).shadows` as at rest; `switch.{thumb,track}(PRESSED).transition` 0 ms: all three |
| MAC-60.55 | G17.5, G06.7, A4 | switch's track, 26 and 27 | the way to on and to off apart, and whether 27 differs from 26 | read at a patch of bare track the knob never covers. To on, the default function: 26 in 248 (L) and 263 ms (D), 27 in 229 ms (L); to off, easeInEaseOut: 26 in 258 (D), 27 in 272 ms (D). The two versions' order turns round between the two ways, and two recordings of 26 alone lie 15 ms apart: **no difference between 26 and 27 is shown**. Fitted together: to on **245 ms**, rms 0.0135 (240 to 250 not told apart; 248 leaves 0.0137), to off **265 ms**, 0.0137 (258 to 270; 268 leaves 0.0139). An earlier fit, over the whole track, gave 27 apart, 227 and 258 ms | two recordings of 27 in which the recorder repeats pictures (290 and 282 ms, left out) | motion `switch` of runs 52053201519, 52059484392 (macos-26) and 53051111562 (xcode-27), frames 16.7 ms apart; `mac-fits/switch_fit3` for the earlier fit | splits MAC-60.40's track by direction | `switch.track.transition`: to on 248 ms, default, to off 268 ms, easeInEaseOut; tahoe and golden-gate alike |
| MAC-60.56 | G46.3, A4 | scroll bar, Increase Contrast, 15, 26 and 27 | groove, knob, line | 26 and 27, legacy: groove L #00000026, D **#ffffff26**, the knob with the groove in it #000000ca and #ffffffbe, so alone black at 0.757 (#000000c1) and white at 0.70 (#ffffffb3); on 27 hovered and held as at rest. 27, overlay, hovered and held: the same picture as the legacy bar. 15, legacy: L groove #fafafa, its lines #c8c8c8, knob #909090, no line round it; D groove #464646, lines #545454 and #4d4d4d, knob #c8c8c8 and round it a line of 1 px, #3f3f3f, which over the groove is black at **0.10** (#0000001a), where at the normal level it is 0.18 (MAC-60.45) | the overlay bar of 15 and 26, and their legacy bar hovered and held: no such capture; a bar that lies flat | run 51667813609 controls-contrast (macos-15, macos-26) and 53051111562 controls-contrast (xcode-27), `controls/normal-layer.png`, on 27 `controls/{hovered,clicked}-scroller_knob_{legacy,overlay}-layer.png` too; read once | completes MAC-CTC-4.4 and TEXTC-1.6, whose edge lines it confirms | `scrollbar.{track,thumb}` under `Contrast::Increased`; the overlay's of tahoe from 27's |
| MAC-60.57 | G46.3, A4 | accented parts, 15, Increase Contrast, the default accent | fills | straight gradients over the part's height, top to bottom, the rows of its line left out; each of two readings within 1 of 255 of the other. L: box and circle **#0162c5 → #004b96**, held #013b76 → #002d5a, switch **#004a95 → #0061c1**, held #002d59 → #003a74. D: box, circle and the pop-up button's square **#127deb → #106dcd**, held box #218ef8 → #1981e6, switch **#106ccb → #127ce9**, held #1a81e5 → #1f8df7; the filled part of the slider and of the progress bar **#127be7** | L: the filled part is #001f98 in the slider and one bar and #0057ad in the other, and the pop-up button's square runs from #0022a7 to #001b86: three blues, not settled; any other accent; the default button, a toggle, the disabled switch | run 51667813609 (macos-15) controls-contrast, `controls/{normal,highlighted,clicked-switch_on}-layer.png`, a second progress bar in `controls_more/normal-layer.png` | new | `checkbox.indicator`, `radio.indicator`, `switch.track`, `combo_box.arrow_area`, `slider.active_track`, `progress_bar.fill` under `Contrast::Increased`: monterey |

**MAC-60.32 to MAC-60.50** were fitted on 2027-01-01 from recordings, polls and renders of finished runs; no new run. `mac-fits/` is the
folder of their scripts, each with its printed output beside it, in the maintainer's kept scratch of the 0.8.4 work. Durations are
in ms, a curve's four numbers are a cubic Bezier's, `rms` and `greatest` are differences between the fit and the frames: of the way for a
motion, of 255 for a picture.

**MAC-60.51 to MAC-60.57** were read on 2027-01-01 from the same finished runs; no new run. Where a row says it was read twice, a
second reading with a script of its own, made before the first one's numbers were looked at, gave the same numbers.

### The ends of an alternate row's fill (MAC-60.58; read 2027-01-01 by `date`, no new run)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-60.58 | G24.11, A5 | table with alternate rows, 15, 26 and 27 | the ends of the stripe's fill | **square, from the table's own edge**: the stripe of row 3 (0-based) begins at the table's first column, x 200, in its first row of pixels as in its last, one colour in all 24 (L #f4f5f5, D #262626), and runs to the scroller without a break, the same on 15, 26 and 27. The table has the default style, the grid's lines and a header. **Its selected row, without the focus, is square and as wide too** (#dcdcdc from x 200 in its first row of pixels), where the table without stripes and grid draws it 10 in and round (macos.md 110) | stripes without the grid's lines; whether the stripes or the lines make the selection square; the right end beyond the scroller; stripes in a table set to the inset style. On 26 neither stripes nor grid lines make it square in a table of one column without a header (MAC-63.6, run 53228675521, 2027-01-02): which of this table's other traits does is open | `controls_more/normal-layer.png`, light and dark, of runs 51618929382 (macos-15, macos-26 controls) and 53051111562 (xcode-27 controls), the set-up of MAC-CTL-11 | completes MAC-CTL-11.3 | `list.row.corners` none |

### The room beside a tool button's title (MAC-60.59; read 2027-01-01 by `date`, no new run)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-60.59 | G26.6 | toolbar button (`NSButton`, `NSBezelStyleToolbar`, the view of an `NSToolbarItem`), 15, 26 and 27 | the room round its content | the title "Button", **41 x 16** in the cell of 26. 26: the button 57 x 36, the title's rectangle [8, 10, 41, 16], so **8 on either side** and 10 above and below; an image alone, 23 x 20 in a button of 39 x 36, lies at [8, 8], 8 on every side. 27: the button 65 wide (MAC-57.16), so **12 on either side**; with an image alone it is 36 wide, whatever the image. 15: the button 55 x 22, its ink, 39 wide as on 26, 8 from either side where 26's is 9 (MAC-17.4, MAC-17.5), so **7 on either side**; an image alone of 17 in a button of 40 x 22 has 12 and 11 | the image's width on 27; the room between an image and a title; the small size; on 26 a narrower image alone: the button is at least 36 wide (MAC-63.4, run 53228675521, 2027-01-02) | run 45634379188, `button-pass-controls/probe.toml` `[macos.button_pass.controls.toolbar_states_sheet.controls.{toolbar_button,toolbar_image}]` `cell_titleRectForBounds_xywh`, `cell_imageRectForBounds_xywh`, `intrinsicContentSize_wh`, macos-15 and macos-26; MAC-17.1, MAC-17.4, MAC-17.5, MAC-57.16 | completes MAC-57.16 | `toolbar.button.padding`, left and right: 7 (monterey), 8 (tahoe), 12 (golden-gate); above and below 0, as the button has one height whatever it holds (`min_size`) with its content in the middle of it. `toolbar.image_button_width`, for an image alone: 40 (monterey), 36 (golden-gate), unstated on tahoe, where the 8 hold round an image too |

### The room at the trailing end of a tool bar (MAC-60.60; read 2027-01-01, no new run)

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-60.60 | G26.6 | tool bar of `NSButton`s in `NSToolbarItem`s, window 900 wide, 15, 26 and 27 | the room from the last button to the window's trailing edge | **15: 12.** The button's view ends at 889 and its body, 1 in from the view at that side (alignment insets 1, 1, 2, 1; drawn box 833 to 888), at 888. **26: 8. 27: 8.** The view ends at 892 and the body fills it. The same with one button in the bar, with five and with nine, light and dark and under the red accent. The bar's own items, images without a button (`NSToolbarItemViewer`), stand side by side with no room between, each as high as the bar, and the last ends at 892 on 15 and 896 on 26 and 27, which leaves the button 3 and 4 inside its item | the leading end: the window's buttons and the title stand there; *2027-01-02, runs 53226310600 and 53226916437:* MAC-61.11 has it | `[macos.button_pass.controls.{toolbar_sheet,toolbar_items_sheet,toolbar_states_sheet}]` `window_frame_xywh`, `targets.*.view_in_window_from_top_left_xywh`, `controls.*.alignmentRectInsets_tlbr`, of `button-pass-controls/probe.toml`: runs 45634379188 and 45663039135 (macos-15, macos-26; the second with the accent pass), 53051111562 (xcode-27); 15's body: `toolbar_bezel_fitted-controls.toml` `box` [833, 10, 55, 22] | new; **against** platform-facts.md §2.13's "NSToolbar 8 (measured)" for 15 at this end | `toolbar.bar.padding`, right: 12 (monterey), 8 (tahoe, golden-gate) |

### Values the presets state, in the runs' dumps alone until now (MAC-60.61 to MAC-60.69; read 2027-01-01, no new run)

Each value stood in the macOS presets with its run and in no row. Read again from the kept dumps in
`docs/evidence/os-probe/`. "Controls" is a run's `os-probe-macos-<15 or 26>-controls/controls.toml`, "toolbar states"
`controls-toolbar_states_sheet.toml` beside it. The colours are the solved layer, #rrggbbaa (without an alpha where it
is 255), L aqua and D darkAqua, scale 1. 27 is in none of these runs; its rows are MAC-57 and MAC-58.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-60.61 | G15.5, G15.6, G15.7 | check box, 15 | held, not checked: fill and edge; disabled: edge | **Held:** L fill #f2f2f2 (at rest #ffffff), the edge #c7c7c7 at the sides and the foot and #b3b3b3 above (at rest #d1d1d1, #bcbcbc); D #ffffff5c (at rest #ffffff29 in the middle), #ffffff62 above and else no line of its own. **Disabled, checked or not:** L the edge #d1d1d180, above #bbbbbb80, the fill #ffffff80; D fill #ffffff15, the edge #ffffff1b at the sides, #ffffff17 above, #ffffff24 below, each within 3 levels of the pixel inside it, so no line | - | held: controls of runs 45198750893 and 45208260830, `*.{normal,pressed}.checkbox_off`, the same in both; disabled: controls of run 45345116763, `*.normal.checkbox_disabled_{off,on}` | the held look is new; the disabled edge completes MAC-CTL-2.1 | `checkbox.indicator` PRESSED and DISABLED |
| MAC-60.62 | G16.2, G16.3, G16.7 | radio button, 15 | held, not chosen, and disabled: fill and edge | **Held:** L fill #f2f2f2, the edge left #c5c5c5f8, right #c5c5c5f3, above #b2b2b2f8, below #c6c6c6f4 (at rest #ffffff; #cfcfcff8, #cfcfcff3, #bbbbbbf8, #d0d0d0f4); D fill #ffffff5c, the edge #f9f9f95b, #f7f7f75b, above #fcfcfc62: no line. **Disabled, chosen or not:** L fill #ffffff80, the edge left #d0d0d07c, right #cfcfcf7a, above #bbbbbb7c, below #d1d1d17a; D fill #ffffff15, no line, as the check box | - | controls of run 45345116763, `*.{normal,pressed}.radio_off`, `*.normal.radio_disabled_{off,on}`; the held one the same in the pass with the red accent | the held look is new; the disabled edge completes MAC-CTL-2.1 | `radio.indicator` PRESSED and DISABLED |
| MAC-60.63 | G15.5, G16.7 | check box and radio button, off, 26 | held: fill | L #00000030, D #ffffff30 (at rest #00000019, #ffffff19). No line: the outermost pixels are 1 (box) and 4 levels (circle) of alpha below the fill | - | controls: runs 45198750893 and 45217592058, `*.pressed.checkbox_off`; run 45345116763, `*.pressed.radio_off` | new | `checkbox.indicator`, `radio.indicator` PRESSED fill |
| MAC-60.64 | G18.4 | slider's knob, 15 and 26 | held: fill | 15: L #f0f0f0 (at rest #ffffff), D #ffffff9e (at rest #ffffff80). 26: as at rest, L #ffffff, D #ffffffd9 | - | controls, `*.{normal,pressed}.slider_knob`: runs 45198750893 and 45208260830 (15), 45217592058 (26) | new; MAC-60.53 says that the knob changes, without the colours | `slider.thumb` PRESSED fill |
| MAC-60.65 | G17.8 | switch, off, 15 and 26 | held: the track's fill | 15: L #00000029 (at rest #0000001a), D #ffffff29 (at rest #ffffff1a). 26: L #00000031 and #00000032 in near equal parts (106 and 110 pixels in the one run, 109 and 104 in the other; at rest #0000001a), the preset states #00000032; D #fafafa31 (at rest #f5f5f51a) | the colours of the switch that is on: not read again here | controls, `*.{normal,pressed}.switch_off` `common`: runs 45198750893 and 45208260830 (15), 45198750893 and 45217592058 (26) | agrees with MAC-60.54 (alpha 41 and 49); the second value of 26 is new | `switch.track` PRESSED fill |
| MAC-60.66 | G28.1 | pop-up button, 15 and 26 | held: fill | 15: L #f0f0f0 (at rest #ffffff), D #ffffff5c (at rest #ffffff40), read with `highlight`, since the mouse-down opens the menu over the button. 26: L #0000002a, D #ffffff2a (at rest #00000013, #ffffff13), the same with `highlight` and, with the mouse held, on the part the open menu leaves free | - | controls: run 45208260830, `*.highlighted.popup` (15); run 45217592058, `*.highlighted.popup`, and run 45198750893, `*.pressed.popup` `common` (26). In run 45198750893 the `highlighted` pop-up is the one at rest, on both: the highlight did not take there | new | `combo_box.field` PRESSED fill |
| MAC-60.67 | G20.2, G20.5 | scroll bar's handle, legacy, 15, D | hovered and held | the layer over the groove reads #fbfbfb89, hovered and held alike, at rest #f7f7f75a; the groove #c9c9c913. **Derived:** the handle alone is white at **0.50**, (0x89 - 0x13) / (255 - 0x13); by the same rule 0.30 at rest, which MAC-60.45 has | the handle without its groove | controls of run 45252258079, `darkAqua.{normal,hovered,pressed}.scroller_knob_legacy` | agrees with MAC-34.4, which has the drawn #989898; the part's own colour is new | `scrollbar.thumb` HOVER and PRESSED fill |
| MAC-60.68 | G26.3, G26.6, G26.7 | tool button that is on (`NSButtonTypePushOnPushOff`), 15 and 26, and one that is disabled, 15 | fill, label, icon | **15, on,** at rest, hovered, held: fill L #dfdfdf, #c6c6c6, #b9b9b9, D #414141, #5a5a5a, #676767; label L #424242, #343434, #343434, D #ececec, #efefef, #f0f0f0; icon L #4b4b4b, #3b3b3b, #3b3b3b, D #e3e3e3, #e7e7e7, #e9e9e9, an image alone and one beside a title alike. **15, disabled:** label L #acacac, D #585858; icon L #afafaf, D #565656. **26, on:** label and icon #ffffff at rest, hovered and held, L and D. With the red accent the same, but for 26's fill | - | toolbar states of runs 45634379188 and 45663039135, `*.{normal,hovered,pressed}.toolbar_toggle_on`; of 45663039135, `*.toolbar_{image,titled_image}_on` and `*.normal.toolbar_{button,image,titled_image}_disabled` | completes MAC-CTL-14.1, which has the fills at rest and two of the labels | `toolbar.button`, `toolbar.button_label`, `toolbar.button_icon` CHECKED and DISABLED |
| MAC-60.69 | G12.14, G17.6 | push button that is on, disabled; a switch's label, 15 and 26 | the label's colour; the gap | **The label.** 26: L #ffffff20 at every size, D #fefffe20 and, at the small size, #fdfffe20, for which the preset states #ffffff20. 15: L #00000040, D #ffffff40, as any disabled label. **From the label to the switch: 8** on both, on and off, enabled and disabled (SwiftUI's `Toggle`): the label stands from 20 to 53, the switch from 61 | - | run 41006842699, `os-probe-macos-{15,26}/layers-key-push.toml`, `key.push.*.disabled.*-toggle_on` `label` (that run left the tree with commit 47b3f8c11; read at its parent); run 45210835145, `switch-label-macos-{15,26}/switch-label.toml`, `fitting_size_pt` and `switch_frame_pt`, and 15's `measure.toml`, `layout_gap_host_pt` 8.0 | new | `button.label` CHECKED and DISABLED; `switch.label_gap` |

One level apart between two runs, and left as they are: MAC-CTC-2.4 gives the selected tab of 15 in D #ffffff4a, run
45252258079 and with it the preset #ffffff49.

### A tree's look in the kept captures (MAC-60.70 to MAC-60.72; read 2027-01-01, no new run)

What they hold is one `NSOutlineView` of the default style at rest, every folder open, left to right, and its keys. They hold no
`NSOutlineView` as a source list and none with a selected, hovered or disabled row, a closed folder, an icon, a press on an arrow,
right to left, or a folder while it opens: asked of run F, item M-12.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-60.70 | G24.15 | `NSOutlineView` with its default style, 15, 26 and 27 alike (rows Group, Parent, Child, Item, all open) | indentation, where the text begins, lines | **13 for each level**: the arrows of Group and Parent are the same picture 13 apart, and a new outline's `indentationPerLevel` reads 13 on all three. Rows 24, the group row 28. **From the arrow's ink to the label's 5** (ink from the view's left: Parent's arrow 27 to 35, its P from 41). **A leaf begins where a folder of its depth does** (Item's I from 41). No branch lines. Under the group row's label a line across the view, 17 below the row's top, #e6e6e6 / #333333 | on 15 and 27 a source list and the arrow's box (26: MAC-63.12, run 53228675521, 2027-01-02); why label and arrow stand some 4 below the row's middle in this capture (ink rows 11 to 21 of 24) | runs 51618929382 (15, 26) and 53051111562 (27), controls, `controls_more/normal.png`, `views.outline`; probe, `NSOutlineView` `indentationPerLevel`; `reports/kde-tree/mac_outline.py` | corrects MAC-CTL-12.1's 12; the rest new | none: the model has no tree |
| MAC-60.71 | G24.15 | the same, its open arrow | shape, size, line, colour | **Two lines with round ends, no fill: 6.7 wide and 3.5 high from end to end, 1.45 thick** (fitted in light, rms 0.009 of full ink; in dark 1.36, rms 0.012), the ink 9 x 6 pixels at 1x, rows 15 to 20 where the label's letters have 11 to 21. **The colour is `secondaryLabelColor`**: the strongest pixel #808080 on #ffffff and #989898 on #1b1b1b, black at 0.50 and white at 0.55; the label beside it #272727 / #dcdcdc. With the red accent the same (27). Under Increase Contrast the strongest pixel #6c6c6c / #8b8b8b on all three | the closed arrow in a tree; hovered, pressed, on a selected row, disabled; whether it turns in steps (26: MAC-63.13, run 53228675521, 2027-01-02) | runs 51618929382 (15, 26) and 53051111562 (27), controls, `controls_more/normal.png`; 51667813609 and 53051111562 controls-contrast, 53051111562 controls-accent; `reports/kde-tree/mac_arrow.py` | new; the stroke as the disclosure triangle's 1.44 (fits.md M11) | none: the model has no tree |
| MAC-60.72 | G24.15 | `NSOutlineView`, 27 | keys | Right opens, Down enters the child, Left goes to the parent, Left again closes: 27 as 15 and 26 (F2I-4.1) | ⌥Right (26: MAC-63.19, run 53225646206, 2027-01-02) | run 53051111562, interaction, `[macos.button_pass.interaction.outline.steps]` | confirms F2I-4.1 on 27 | none: the model has no tree |

## MAC-61: the AppKit host's run

Added 2027-01-02, from GitHub runs 53226310600 (branch `v0.8.4-probes-mac2` at b0ee9411f: macOS 26, artifact `appkit-host-macos-26`) and
53226916437 (macOS 15, `appkit-host-macos-15`; its second attempt: macOS 27.0.1, `appkit-host-xcode-27`), all of 2027-01-02. A Swift
program of native controls draws each and reads its pixels; the 19 cases gave a value on each of the three, and its known colours
came back exact. The source column names the table, `[macos.appkit_host.<case>]`. Scale 1 with checks at 2, the default accent, Reduce
Transparency and Reduce Motion on, Increase Contrast and Full Keyboard Access off. Colours are straight, #rrggbbaa. A text's origin is
where its first letter's advance begins, not its ink.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-61.1 | A4 | push button with an image, `NSImageLeading`, and with an image alone | the image's size, its colour, the rooms | the symbol (`star`, `square.fill`) is drawn at 13 pt, in an image box of **17 x 16 and 16 x 14** on all three. Its colour is the label's in every state: at rest, pressed, disabled and as the default button. From the image's box to the title's origin: 15: **4**; 26 and 27: **2**. From the body's edge: 15: a title's origin 10, an image's box 8, alone or with a title; 26 and 27: 12 in every case | an image that is no symbol; the sizes but the regular one | `button_icon` | 26 and 27 as the presets have them; 15's gap, and its room beside a title, 10 against 8, are new | `button.icon`, `button.icon_text_gap`, `button.body.padding` |
| MAC-61.2 | G39.1, A4 | titled `NSBox` | the title's font and place, 27's title | `titleFont` is the system font at **11 pt, regular**, on all three; the colour is labelColor. The title stands above the body on 27 as on 15 and 26. Its origin from the body's leading edge: 15: **12**; 26 and 27: **11**. Its line of 14 ends 2 below the body's top on 26 and 27. 27's body: no edge, fill #00000008 and #ffffff08, over the box's whole width, as 26's. `contentViewMargins` 5 x 5 | - | `box_title` | closes what MAC-60.21 and MAC-60.23 left; 15's 13 (MAC-CTL-13.1) was the ink, not the origin | `group_box.title`, `title_padding`, `title_align`, `title_placement` |
| MAC-61.3 | A4 | pop-up button (not editable) | the arrow's square, the text's room | 15: as wide as the text's width, rounded up, and 32; the title's origin at 8, so **24** after the text; the blue square is **16** wide and ends **2** from the edge; a title too long is cut 1 before the square. 26 and 27: the text and 48; the origin at 12, so **36** after the text; the arrow's square of **16** ends **5** from the edge; a title too long ends about 36.5 from the edge, 15 before the square | the sizes but the regular one | `pop_up_room` | new | `combo_box.arrow_area_width`, `arrow_inset`, `text_end_room`, `field.padding.right` |
| MAC-61.4 | G16, A4 | editable combo box, its arrow | the button behind it, the arrow's colour | **15**: the accent square, 16 x 16, 2 from the field's edge; the arrow on it #ffffff (L), #ffffffd8 (D), disabled #0000003f, #ffffff3f. Held: every channel of the gradient is 20 lower in light (#2790ff to #037cff becomes #137ceb to #0068eb), lighter in dark (#177ae5 to #156ece becomes #24a0f3 to #2094e6), the arrow #def0fc there. Disabled: a push button's disabled body behind the arrow, #ffffff80 and #ffffff20. **26 and 27: a button of its own, at rest too**: 24 wide and 19 high, 4 from the field's trailing edge, 2 below its top, 3 above its foot (the field is 24 high), corners 4.5 on the continuous curve (4.6 as a circle), fill #00000014 (L) and #ffffff14 (D) over the field; held the same; disabled #0000000a and #ffffff0a (between 9 and 10 of 255). The arrow in it #000000d8 and #ffffffd8, disabled #0000003f (to 42) and #ffffff3f, 7.34 wide. `NSControl.isHighlighted` changes nothing on any | the button's look with the pointer over it | `combo_arrow` | new; **against** MAC-RTL-2.4's "the ink" for 26: the button is there, its fill is 20 of 255 | `combo_box.edit_chevron`, `edit_arrow_button` (`edit_arrow_area` before 0.8.4), `edit_arrow_inset` |
| MAC-61.5 | A4 | combo box and text field, empty | the placeholder's colour | the same in both: placeholderTextColor, 15: #0000003f (L), #ffffff3f (D); 26 and 27: #0000007f, #ffffff8c. Disabled: no change | - | `placeholder` | confirms `input.placeholder`; the combo box's is new | `combo_box.placeholder` |
| MAC-61.6 | A4 | segmented control | the room in a segment | a segment is as wide as its text, rounded up, and 15: **12**; 26: **20**; 27: **24**, so 6, 10 and 12 on a side; 15 and 26 put a line of 1 between two segments, 27 none. Height: 15: 22 (3, the line of 16, 3); 26 and 27: 24 (4, 16, 4) | the sizes but the regular one | `segment_room` | new | `segmented_control.segment.padding` |
| MAC-61.7 | G24, A4 | `NSTableView` in every style, source list | the room below the last row | a table: **0** in every style on all three, where the first row stands 10 below the top in the automatic, inset and source-list styles. An `NSOutlineView` as a source list, alone and as a split view's side bar: **10** | - | `list_end` | settles what MAC-60.14 left open | `list.container.padding.bottom`, `sidebar.container.padding.bottom` |
| MAC-61.8 | G24, A4 | row with an image, list and source list, default row size (`rowSizeStyle` `default`, medium) | the image's size, place and colour; the chosen row with and without the focus | **List**, all three: the symbol at 13 pt, its box 16 x 14, 18 (15) or 21 (26, 27) from the list's side; the text's origin at 40 or 46, so **6** or **9** after the box. secondaryLabelColor, #0000007f and #ffffff8c, in a chosen row without the focus too; #ffffff in a focused chosen row. **Source list**: 15 as its list; 26 and 27 a larger symbol, its box 20 x 18, 19 from the side, the text **7** after it at 46. Its image at rest 15: #0a7aff (L), #1a94ff (D); 26: #191919, #f5f5f5; 27: #006ef2, #229cff. **The chosen row with the focus**: 15: #0064e1, #0059d1; 26: **#0076fb, #1c96ff**; 27: **#0070f5, #007aff**; text and image #ffffff. **Without the focus**: fill 15: #dddddd, #515151; 26: #ececec, #454545; 27: #dfdfdf, #545454; text 15: #424242, #eeeeee; 26: #0070f5, #007aff; 27: #000000, #ffffff; image 15: #006df2, #27a1ff; 26: #0066eb, #229dff; 27: #0068ea, #33adff. **No ring**: with and without the focus nothing differs but inside the row. Rows are 28 high in the source list on 15 and 32 on 26 and 27 at this row size, 24 at `custom`; a list's 24 | which row size an application's side bar has; a row with the pointer on it; the source list's chosen row of 26 drawn with Reduce Transparency off (#0069ee / #219bff with the focus, #d4d4d4 / #4e4e4e without, run 53228675521, 2027-01-02) follows what lies under it | `row_icon`, the source list's colours from `layer_1x` and `window_1x` | new; the source list's chosen row on 26 and 27 is not the menu's blue, which stood there; 15's confirms it | `list.item_icon`, `icon_size`, `icon_text_gap`, `icon_inset`; `sidebar.item`, `item_label`, `item_icon`, `icon_text_gap`, `item.focus` |
| MAC-61.9 | G24, A4 | table header, sorted column | the title's place, the arrow, the title's weight | on all three alike: 28 high; the title's origin 10 from its column's left, 8 in the first column of the automatic style, where it stands over the rows' text; the arrow ends **8** from the column's right, 6.7 x 3.8 of ink in a rectangle of 9 x 9, about 1.07 thick by its area, secondaryLabelColor: #0000007f (L), #ffffff91 (D) as read. Ascending points up. **The sorted column's title is semibold** (weight trait 0.3), the others' regular, 11 pt. An indicator image the application sets is drawn and no arrow with it | the arrow's stroke as a fit: the 1.07 is its area over its length | `header_sort` | confirms `sort_arrow`'s 7; the rest new | `list.header.padding`, `list.sort_arrow`; the sorted title's weight has no field |
| MAC-61.10 | A4 | source list, group row | the heading's font, colour and room | 19 high with 13 above it after other rows; the text's origin 16 from the list's side, an item's 18; AppKit sets its own font, whatever the label was given: **11 pt**, drawn semibold, though `NSTextField.font` reads the regular face: an H of the heading is as wide and as heavy as the sorted header's `.SFNS-Semibold`. Colour 15: #b6b6b6 (L), #797979 (D); 26 and 27: #777777, #b4b4b4 | the weight by name | `source_group`, row_3: the first group row floats over the list, darker and on a ground of its own | new | `sidebar.section_header`; its height, its room and its place have no field |
| MAC-61.11 | G26.6, A4 | tool bar with `NSButton`s in its items, unified, compact and expanded | the leading end, the gap of two neighbours, the line, the title's room | **The gap between two bodies is 8 on all three**, in every style (15's views overlap by 4 with insets of 6). **No line**: AppKit drops `NSToolbarSeparatorItem`, which the bar's own list of items no longer names. Leading end: unified, the first body begins at 91 (15) and 96 (26, 27), 18 and 17 after the window's last button; expanded, with nothing before it: 15: 6; 26 and 27: **8**, where a short title's button stands centred in a place of 36, at 12 and 11. Trailing end: unified 12, 8, 8; expanded 6, 8, 8. Unified, the bar is 52 high and its buttons 28 (15) or 36 (26, 27), so 12 or **8** above and below. Room beside a title in unified: 7, 8, 12, the presets' own | 15's leading end in a unified bar without window buttons | `toolbar_room` | settles MAC-57.16's gap: 26's 16 there was the flexible space's, not two neighbours'; confirms MAC-60.60 | `toolbar.item_gap`: 8 on tahoe; `toolbar.bar.padding`; `toolbar.separator`: none |
| MAC-61.12 | A4 | token in an `NSTokenField` | the room beside the text | a token is as wide as its text, rounded up, and **31**, the text's origin 15.6 from its left; 15 high; all three alike | - | `token_room` | new | `tag.container.padding` |
| MAC-61.13 | A4 | `NSBox` separator; slider's tick marks | the line in its frame; the marks' distance | the line is 1 thick over the whole length of its box, no inset; the box is 5 across with alignment insets of 2, so a stack's spacing runs from the line itself: the separator adds no room. #00000019, #ffffff19. Tick marks: 15: 2 x 8 with round ends, through the bar of 4, 2 beyond it at each side, #00000026 (L); 26 and 27: dots of 2, **3** from the bar of 6, also with the marks above, #00000042 | - | `separator_ticks` | confirms MAC-60.16; the separator's room is new | `separator.inset`, `separator.margin`, `slider.tick.margin` |
| MAC-61.14 | G43, A4 | SwiftUI `DisclosureGroup` | the room round the header and the content, the focus | all three alike: the header is the label and 8, 4 above and 4 below; the arrow's ink from 0 to 7.8, the label's origin at 12; the content has **no indent** and stands centred in the group's whole width. By Tab, with every control in the key loop, the usual ring of 4 lies round **the arrow**, 25 beyond it at either side and 5 above and below, so it runs across the label: #7caef6 on #f6f6f6 (15 L), #80b3fa on #ffffff (26 and 27 L), #216993 (15) and #1c648e (26, 27) in dark | AppKit has no expander of its own | `expander` | new | `expander.header.padding`, `content_indent`; the ring round the arrow has no field |
| MAC-61.15 | G44.2 | `NSDatePicker`, graphical, 139 x 148, all three alike | the cells | ground #ffffff (L), #ffffff0d (D), disabled #ffffff80, #ffffff06. Title ("Jan 2027") labelColor, digits 10 high, about 13 pt; the arrows and the dot for today secondaryLabelColor; the weekday letters secondaryLabelColor, drawn heavier than regular; a line of 1 under them, #00000019, #ffffff19, 37 below the top, x 7 to 131. Days labelColor, 11 pt by their height; the other months' #00000042, #ffffff3f; today's #0060e5, #26a0ff, no fill, the same while it is chosen. **The chosen day**: fill #dcdcdc, #464646, 19 x 16, corners 3, its text labelColor. Rows 18 apart, columns 18.5. Disabled: the title and the arrows in the disabled colour, the days as before | the chosen day while the picker has the focus; holidays; a day out of range; the title's weight; the panel of `presentsCalendarOverlay` on 15, on 27 and in dark (26 in light: MAC-63.2, run 53228675521, 2027-01-02) | `calendar_cells` | completes MAC-CTL-8.1 | `calendar.container`, `title`, `weekday_label`, `day`, `day_label`, `cell_min_height` |
| MAC-61.16 | A4 | `NSColorList`s and `NSColor`'s named colours | names for a helper text and for states | `NSColorList.availableColorLists`: Apple (11 colours), System (51, the same names on 15, 26 and 27), Crayons, Web Safe. **None is named for a helper text, an error, an information, a success or a warning.** textColor #000000, #ffffff stands beside textBackgroundColor #ffffff, #1e1e1e; labelColor #000000d8, #ffffffd8; secondaryLabelColor #0000007f, #ffffff8c | - | `color_names` | new | `{input,text_area}.helper_text`, `colors.{error,info,success,warning}.standalone`: AppKit has none; `colors.view.foreground`, `foreground_muted` |
| MAC-61.17 | A4 | `NSCursor.arrow` | its image | 15: image 17 x 23, hot spot (4, 4), ink x 2.4 to 14.1, y 1.9 to 20.1; 26 and 27: image 28 x 40, hot spot (5, 5), ink x 3.9 to 14.7, y 3.3 to 21.6. No call names a pointer theme or a nominal size | the pointer enlarged in System Settings | `pointer` | new | `layout.cursor_size_px`, `cursor_theme`: none is named |
| MAC-61.18 | A4 | text drawn by Core Text and AppKit, scale 1 | sizes, place and weight of a glyph | **Sizes are not rounded**: a text's width over its size is 7.4805 at 11 pt, 7.4658 at 11.25, 7.4512 at 11.5, 7.4365 at 11.75, 7.4219 at 12. **Nothing is fitted to the pixels but the place**: a stem is as wide as its outline at 11, 11.25 and 13 pt with smoothing off (0.933, 0.957 and 1.106 of a pixel against 0.935, 0.956 and 1.105), its height too; along the line a glyph stands at thirds of a pixel, its baseline on a whole one. **Smoothing off, a pixel's ink is the outline's cover of it. As AppKit draws, with smoothing, the glyph is heavier**, and by the text's own brightness: the 13 pt stem 1.255 in black on white, 1.514 in white on black. The three the same to 1 of 255 | scale 2 | `text_rendering` | new | `typography.font_whole_pixels`: false; `rendering.hinting`: none; `rendering.coverage`: neither `Linear` nor `DirectWrite` says the smoothing |

## MAC-62: what macOS 26 still owed, and Increase Contrast held

Added 2027-01-02, from two GitHub runs of that day on macOS 26.7.3 (25G342), **macOS 26 alone: nothing here is said of 15 or 27**. Run
53225646206 (branch `v0.8.4-probes-keys` at 9769bacea, artifact `os-probe-macos-26-remaining`): MAC-62.1 to MAC-62.13. Run 53225627532
(branch `v0.8.4-probes-mac1` at 6e5e68a18, artifact `os-probe-macos-26-controls-contrast`, Increase Contrast on): MAC-62.14 to MAC-62.17.
No case failed. Scale 1, the default accent, Reduce Motion on, Reduce Transparency off but where a row says on. Each control was captured
over black and over white, and its layer solved from the two: colours are straight, #rrggbbaa, light / dark.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-62.1 | G34.1, RM1's rest | tooltip | the text's colour | a tip whose text is full blocks (U+2588), so that its pixels are wholly covered: the ink is **#000000b2 in light and #ffffffe5 in dark**. With Reduce Transparency on #4a4a4a over #f6f6f6 and #ebebeb over #383838; with it off, over black and over white, #3c3c3c and #444444 over #c7c7c7 and #e0e0e0, #e9e9e9 and #ededed over #232323 and #505050. The dark tip the same twice, and with the application's own appearance set to dark. Shown 1547 to 1600 ms after the pointer came | the name of the colour: the tip's view has no text colour that can be read | `remaining/{rt-on,rt-off}/tooltip/probe.toml`, `*.blocks.colours` | corrects MAC-52.1's derived #000000d8; the dark colour is new | `tooltip.text`, `colors.tooltip.foreground` |
| MAC-62.2 | G12.21 | push button with `hasDestructiveAction`, in a plain window | held | by a posted press and by `highlight:` alike, with Reduce Transparency on and off: the plain button's, #0000002a / #ffffff2a from #00000013 / #ffffff13, and its label. As the default button: the accent #007aff, held #006ee6 / #1987ff, a white label. With the glass bezel: as the glass button without it. The pointer on it changes nothing | the held destructive button of an alert, which alone is red (MAC-27.1) | `remaining/{rt-off,rt-on}/destructive/probe.toml` | confirms MAC-60.4 | `button.body`, `button.label` destructive |
| MAC-62.3 | G24.13 | `NSTableView`, several rows selectable | a second Command+click on the same row | it turns the row over again, quick (211 ms after the first) or slow, on a row that was chosen and on one that was not, with the click count posted as 1 and 2 and as 1 and 1; AppKit hands the quick one on with a count of 2. A double click without Command leaves the row chosen | whether the double action runs | `remaining/rt-off/cmd-click/probe.toml` | new; completes F2I-3.4 | `list.interaction` |
| MAC-62.4 | G24.13 | `NSTableView` | how long a pause ends a typed word | a second letter 1214 ms after the first still lengthened the word, after 1256 ms it began a new one (11 pauses from 200 to 4000 ms twice, then halvings). Between them one pause each way: 1257 ms held once. So **about 1.25 s** | the exact limit, to 50 ms; other views and the menu: MAC-63.21, run 53225646206 | `remaining/rt-off/type-select/probe.toml`, `longest_held_ms`, `shortest_new_word_ms` | new; answers F2I-3.3's open part on 26 | no field |
| MAC-62.5 | G05.5, E36 | dragging selected text in an `NSTextView` | how a move along both axes counts | 21 moves in whole points, none failed. A drag starts at (4, 0), (5, 0), (6, 0), (0, 4), (0, 5), (0, 6), (4, 4), (5, 5); none at (3, 3), (3, 2), (2, 3), (3, 1), (1, 3), (2, 2) and the shorter ones. So **the larger of the two counts, and 4 starts it**: not their sum ((3, 3) is 6) and not the straight line ((3, 3) is 4.24) | moves of a part of a point | `remaining/rt-off/drag-axes/probe.toml`, `starts` | new; agrees with EVENTS-3.1 along one axis | `timings.drag_rule`, `timings.drag_threshold_px` |
| MAC-62.6 | G24 | `NSTableView` disabled (`setEnabled: NO`), its rows `NSTableCellView`s | the chosen row and the texts | the chosen row is filled **#dcdcdc / #464646**, as in a view without the focus, its text in the labelColor (at most #222222 / #e3e3e3 over it); the other rows' texts stay at #000000d8 / #ffffffd8: nothing is dimmed | a cell-based table; an outline view | `remaining/rt-off/cmd-click/probe.toml`, `disabled` | new | `list.highlight`, `list.item_label` disabled |
| MAC-62.7 | G28 | segmented control, disabled | track, selected segment, labels | the track as enabled, #00000013 / #ffffff13; the selected segment the accent's fill at about 0x70 of 255, with the track under it #006cdd7b / #218bff7b; the labels the tertiary label's, #00000042 and about #ffffff40, the selected one white at about 0x80 | the exact alpha of the labels in dark (#ffffff3f to #ffffff42) | `remaining/rt-off/disabled/probe.toml` | new | `segmented_control.segment`, `.label` disabled |
| MAC-62.8 | G05 | disabled scroller, text view, field, search field, combo box, pop-up, stepper | what changes | legacy scroller: **no handle is drawn**, the groove stays (#0000000c / #ffffff0c). Text view, neither editable nor selectable: nothing changes. An empty disabled field's placeholder keeps its colour. The field, the search field, the combo box, the pop-up button and the stepper (#0000000a / #ffffff0a) as the enabled-against-disabled rows before this one have them | a disabled overlay scroller | `remaining/rt-off/disabled/probe.toml` | new: the handle; else agrees | `scrollbar.thumb` disabled; `text_area` disabled |
| MAC-62.9 | E48 | push button, pop-up button, every control size | font, height, rooms | in the order mini, small, regular, large, extra large. Font **9, 11, 13, 13, 13 pt**, regular, on every control of the sheet. Height 16, 20, 24, 28, **36**. The title begins **8, 10, 12, 14, 18** from either side, 3, 3, 4, 6, 10 from the top, in a line of 11, 14, 16, 16, 16. The pop-up button is wider than its title by 32, 40, 48, 56, 70, so 24, 30, 36, 42, 52 after it. Corners by the area they leave out: 4.1, 5.2, 6.2 and, large and extra large, half the height | the arrow's size in the other sizes | `remaining/rt-off/sizes/probe.toml`, `cell_titleRectForBounds_xywh`; `aqua` captures over black and white | new: the fonts, the rooms, extra large; the heights confirm MAC-RDS-1 | `button.body`, `button.label`, `combo_box.field` per size |
| MAC-62.10 | E48 | the other controls, every control size | sizes | the same order. Check box and radio button: 12, 14, 16, 18, **18**, the label 4, 4, 6, 6, 6 from the box. Combo box and search field, as drawn: 16, 20, 24, 28, **36**. Text field 19, 22, 24, 24, **24**. Segmented control 16, 20, 24, 28, **36**, its ends half circles from large on. Stepper 13 x 20, 17 x 22, 20 x 26, 23 x 30, 30 x 38. Slider's frame 12, 14, 16, 20, 20 high | the rooms in a field and in a segment; the slider's knob and groove in the other sizes | `remaining/rt-off/sizes/probe.toml` and captures | closes MAC-RDS-1.7's open part; new: extra large, the gap 4 of mini and small | `checkbox`, `radio`, `input`, `combo_box`, `segmented_control` per size |
| MAC-62.11 | G18, E48 | switch, every control size | track and knob | track 36 x 16, 44 x 20, 54 x 24, 64 x 28, **80 x 36**; the knob, a capsule, **21 x 14, 26 x 16, 32 x 20, 38 x 24, 47 x 30**, so 1, 2, 2, 2, 3 inside the track | - | `remaining/rt-off/sizes/probe.toml`, `switch_on.subviews` (`LiftPortalView`); the middle row and column of the captures agree | new; closes MAC-RDS-1.9's open part | `switch.track`, `switch.thumb` per size; `switch.thumb_inset` is one number |
| MAC-62.12 | limits L21, MAC-CTL-10 | overlay scroll handle, flashed | width, place, colour | 6 wide, 3 from the edge. The default and the dark style #0000007f in light, the default and the light style #ffffff8c in dark. Over black and the window in dark the handle had begun to fade at 287 and 322 ms (0.78 and 0.68 of it left), so the value there is the one over grey | the moment the fade begins | `remaining/rt-off/overlay-handle/probe.toml` | confirms the preset | `scrollbar.thumb` |
| MAC-62.13 | G25 | the side bar of an `NSSplitViewController`, Reduce Transparency off | its edge | no divider is drawn: `NSSplitDividerView` is 0 wide (`dividerThickness` 1, style thin). The side bar is a panel that floats **8** from the window's left and lower edge and from the title bar, 192 x 284, its corners about 8 (fit 7.75, rms 0.31), a line of 1 inside its edge #ffffff / #363636, its fill here #fafafa / #1a1a1a over the window's #ffffff / #1b1b1b, and a soft shadow outside it (#f4f4f4 beside it in light, gone about 30 on; #191919 in dark) | the panel with Reduce Transparency on; its own layer; the shadow's fit | `remaining/rt-off/sidebar-divider/probe.toml`, `across`, and its two pictures | new | `sidebar.container` stroke, margin, corners, shadow |
| MAC-62.14 | G46.3 | Increase Contrast, held: push button, segment, check box, radio button, switch, slider | fills and lines | every line becomes **opaque black in light and white in dark**, those of what holds the accent too (#000000 / #fdfdfd to #ffffff). Push button #00000076 / #ffffff6c. An unselected segment **#000000a6 / #ffffff98** with the track under it, and the line between it and its neighbour goes. Check box and radio button off **#00000093 / #ffffff81**; on **#002683 / #69a5e7**. Switch off #00000093 / #fdfdfd81, on #002682 / #69a4e6. The slider's filled part **#002682 / #68a3e4**; its knob and groove as at rest | the selected segment held; a toggle button that is on, held | `button-pass-controls-contrast/probe.toml`, `{aqua,darkAqua}.pressed`, captures over black and white | new; the push button and the switch agree with MAC-57.28 and 27's in MAC-60.28 | `segmented_control.segment`, `checkbox.indicator`, `radio.indicator`, `slider.active_track`, strokes, pressed, contrast scheme |
| MAC-62.15 | G46.3 | Increase Contrast: an unselected tab | at rest, held | at rest the segment's: **#0000002c / #ffffff2d** with a line #000000d2 / #ffffffd3 above and #000000d9 / #ffffffd9 below; held #000000a6 / #ffffff98 with the opaque line on all four sides | - | the same, target `tab` | new | `tab.tab` rest and pressed, contrast scheme |
| MAC-62.16 | G26.6, G46.3 | Increase Contrast: tool button | every state | fill at rest #f8f8f8 / #151515, hovered **#d3d3d3 / #383838**, held **#a1a1a1 / #5b5b5b**; its line #0d0d0d, #0b0b0b, #090909 / #e8e8e8, #ebebeb, #efefef; the label and the image **#000000 / #ffffff** in each. Disabled: the fill and the line of rest, the label and the image **#6e6e6e / #8a8a8a**. On: the accent #0040dd / #1774da, hovered **#0036bc / #3a89df**, held **#002a90 / #5c9ee5**, without a line, the label white. With a title, with an image and with both alike | on and disabled | the same, `toolbar_states_sheet`, the window's captures | closes MAC-57.32's open part | `toolbar.button`, `toolbar.button_label`, `toolbar.button_icon`, contrast scheme |
| MAC-62.17 | G46.3 | Increase Contrast: table row and source list row, pressed | fill | table #0040dd / #1774da, the selection's; source list **#002fcc / #3895fb**, not the selection's | the source list's chosen row once released | the same, targets `table_row`, `source_list_row` | new | `list.highlight`, `sidebar.item` pressed, contrast scheme |

## MAC-63: tables, trees, tool bars, alerts and the keys of macOS 26; menus and Increase Contrast again; the events of 27

Added 2027-01-02, from five GitHub runs of that day, macOS 15.8.3, 26.7.3 (25G342) and 27.0.1. A row names the versions it was read on
and **says nothing of the others**. Run 53228675521 (branch `v0.8.4-probes-keys`, pass `last`, artifact `os-probe-macos-26-last`, 26
alone): MAC-63.1 to MAC-63.18. Run 53225646206 (the same branch, pass `keys`, artifact `os-probe-macos-26-keys`, 26 alone): MAC-63.19 to
MAC-63.26. Run 53230257929 (passes `menus` on 15, 26 and 27, `window-contrast` on 15 and 26): MAC-63.27 to MAC-63.30. Run 53230269449
(passes `events` and `interaction`, artifacts `os-probe-xcode-27-*`, 27 alone): MAC-63.31 to MAC-63.36; MAC-63.35 reads besides the
pictures of run 52070988181 (15, 26) that no row had read. Of `last` two cases failed: the tooltips (no first tooltip within 8 s in any
trial) and the calendar's panel in dark (no window after three presses); `keys-fields` ended by the watchdog's Escape in six trials.
Scale 1 but where a row says 2, the default accent, Reduce Motion on but for MAC-63.15, Reduce Transparency off but where a row says on.
Colours are straight, #rrggbbaa, light / dark; "the focus" is the keyboard's.

| # | goal | element | property | measured | not measured | source | verdict | model part |
|---|---|---|---|---|---|---|---|---|
| MAC-63.1 | G35, M-8 | `NSProgressIndicator`, spinning, 26 | its size per control size | mini **10**, small **16**, regular **32**, large and extra large **32** | the strokes' size in the small ones | `last/still/last-spinners/probe.toml` | confirms the preset's 32 and its least 10; new: 16 at small | `spinner.diameter`, one number: a size per control size has no field |
| MAC-63.2 | G44.2, E38, M-9 | `NSDatePicker` with `presentsCalendarOverlay`, open, 26, **light alone** | the panel | a window of its own, `_NSDatePickerOverlayPanel`, at the normal level, 139 x 174: the field, 98 x 26, keeps its place at the top and the graphical calendar, 139 x 148, lies under it, one outline round both. Fill **#ffffff**. Line and shadow are `popover.panel`'s to the pixel: 1 px outside of black at 0.27, a shadow of black at 0.25, blur 16, down 4. Corners **5 to 5.5** (fit 5.0 on the body, 6.0 on the line, rms 0.016). The cells as MAC-61.15: the chosen day #dcdcdc, 19 x 16, corners 3; today blue | dark (the panel did not open there in three presses); 15 and 27; whether it comes with a motion | `last/still/last-calendar/` `probe.toml`, captures over black and white | closes E38's open part, in light on 26 | `calendar.popup` fill, stroke, corners, shadows; that the field stands in the panel has no field |
| MAC-63.3 | G26.6, M-6 | tool bar, unified, compact, expanded, 26 | the leading end and the gap | the first button begins at 96 in a unified bar (17 after the zoom button), at 89 in a compact one (17 after the zoom button's 72; the bar 40 high, the button 53 x 24) and at **8** in an expanded one (the button 56 x 28). Two titled buttons side by side: **8** | 15, 27 | `last/still/last-toolbar/probe.toml` | confirms MAC-61.11 | `toolbar.item_gap`, `toolbar.bar.padding` |
| MAC-63.4 | G26.6, A5 | tool bar item that is an image, 26 | width; neighbours; colour | **An `NSButton` with an image alone**: 8 on either side and at least **36** wide, 36 high: images 8 and 16 wide give 36, 24 gives 40, 32 gives 48, 48 gives 64. Its symbol #4d4d4d / #e9e9e9. **Two image buttons side by side, and bordered `NSToolbarItem`s with an image, are drawn as one capsule**, no gap between them. An `NSToolbarItem`'s own image: #808080 / #9d9d9d on a body #ffffff / #252525; images 8, 16, 24, 32 and 48 wide give bodies about 14, 28, 42, 56 and 84 wide | 15, 27; the small size | `last/still/last-toolbar/probe.toml`, captures | confirms MAC-60.59's 8; new: the least width 36 and the joined capsule | `toolbar.button.min_size` width, or `toolbar.image_button_width`: 36; at the preset's symbol of 20 the padding gives 36 already. The joined capsule has no field |
| MAC-63.5 | G33, M-4, M-14 | `NSAlert` with a body text of 1, 2, 3, 5 and 8 lines, 26 | the text's start, distances | **at the leading edge in every one**, 20 from it, one line included. 260 wide; the icon 64 x 64 at [20, 20], the title 100 and the body 126 from the top, 16 from the last line to the buttons, 16 from the buttons to the edges; 202, 218, 234, 266 and 314 high. Two buttons 110 x 28, 8 apart; three stacked, 228 wide, 6 apart | 27, where the change from centred to leading lies between 1 and 12 lines (MAC-58.8) | `last/still/last-alerts/probe.toml` | confirms F2D-3.3 and the preset | `dialog.text_align` |
| MAC-63.6 | G24.11, M-5, A6 | `NSTableView` of one column without a header, its style automatic (its effective style reads inset): with stripes alone, with grid lines alone, with both, 26 | the chosen row, the stripe | **in all three the chosen row keeps its margins of 10 and its corners of 8**, with the focus (#0064e1 / #0059d1) and without (#dcdcdc / #464646). **The stripe is inset by 10 too and round** (fit 8.3 / 8.1), #f4f5f5 / #262626. The grid: an upright line of 1 px, #e6e6e6 / #313131, just before the row's fill, and none across | whether the header, the three columns or the scroll view's border makes the chosen row of MAC-60.58's table square and as wide as the table; 15, 27 | `last/still/last-tables/` `probe.toml`, captures | **limits MAC-60.58**: stripes do not make a chosen row square, nor do grid lines | `list.striped_highlight_fills_row`, one value for a list and a table |
| MAC-63.7 | G46, E47, A6 | window, zoomed, 26 | its frame | it fills the visible frame of the screen with the corners, the line, the title bar's height, the line under it and the places of the buttons of a window at rest | its shadow; a tiled and a full-screen window; 15, 27 | `last/still/last-zoomed/probe.toml`, captures | confirms the preset | `window.frame_maximized`, `window.title_bar_maximized` |
| MAC-63.8 | G18, M-3, E46 | `NSSwitch` with Differentiate Without Color, scale 2, 26 | the two marks | **the ring of a switch that is off: 6 x 6, its line 1.5 wide, inside that size, #00000042 / #ffffff3f**, 9 from the trailing end of the track, in the middle of its height; disabled the same. **The bar of one that is on: #ffffff / #fefefe**, 2 x 8 with round ends, 11 from the leading end, at full strength when disabled | 15, 27 | `last/differentiate/last-knobs/`, captures over black and white | completes MAC-53.3 (the line's width, the disabled switch); corrects MAC-53.2's #fcfcfc, read at scale 1, on 26 | `switch.off_mark`, `switch.on_mark` |
| MAC-63.9 | G17.3, G17.5, A5 | the knobs of a switch and a slider, disabled and held, 26 | shadow, fill | **a disabled knob casts the shadow of an enabled one**, switch and slider; its fill #ffffff in light, in dark #e0e0e0 and, the slider's, #dddddd as drawn, as enabled. Held: the same shadow | 15, 27 | `last/still/last-knobs/`, captures | completes MAC-60.42 | `switch.thumb.shadows`, `slider.thumb.shadows` disabled |
| MAC-63.10 | G20, A5 | scroll bars, 26 | the lying bar; the pointer on a legacy bar | **a lying legacy bar is the upright one laid flat**: groove 11 high, handle 11, no line, the groove #f3f3f3 over #ffffff and #262626 over #1b1b1b, the handle #7a7a7a and #9d9d9d. **The pointer on the handle, or on the groove beside it, changes nothing** | the overlay bar: in every capture it had gone or was fading (#eeeeee), its frame reads 6 wide; 15, 27 | `last/still/last-scrollers/` | confirms the preset | `scrollbar.track`, `scrollbar.thumb` |
| MAC-63.11 | G07, G21, A5 | `NSTabView` with Full Keyboard Access, 26 | the focus | Tab goes from a button to the tab view, and **the usual ring lies round the chosen tab**, 74 x 24: 4 wide, 1 outside its body above and below, the colour of every other ring (over white #83b5fa). At the sides it is drawn 1 px to the right | the ring's motion; 15, 27 | `last/full-keyboard/last-tab-focus/` | new | `tab.tab.focus` |
| MAC-63.12 | G24.15, M-12 | `NSOutlineView`, its style plain, and a source list, 26 | geometry | **Plain**: 13 a level, rows 24. On the first level the arrow's box, **12 x 24**, lies at 2 and the content begins at 26, **12 after the box**: an image, 16 x 16, at its start, and the text's view directly after that, its letters 2 in. **Source list**: 12 a level, the box **13 x 24** at 12 and the content at 25, **directly after the box**. A row without children has no box and its content begins where a folder's does. Right to left all of it is mirrored | the box in the default style, which MAC-60.70 and the preset have; 15, 27 | `last/{ltr,rtl}/last-tree/probe.toml`, `outline_cell_xywh`, `cell_xywh` | completes MAC-60.70, whose 13 and whose order it confirms | `tree.arrow_button.min_size` 12 or 13 x 24, `tree.arrow_gap`; `tree.indent` |
| MAC-63.13 | G24.15, M-12 | a tree's arrow, 26 | its shape closed, its colour by state | closed it is the open one turned (ink 5 to 6 x 9 against 9 x 6, as much of it within 3 %). Colour: **the secondaryLabelColor, #808080 on #ffffff and #989898 on #1b1b1b, at rest, with the pointer on it, held and in a disabled tree alike, and on a chosen row without the focus. On a chosen row with the focus #ffffff**, light and dark, plain and source list. **A row's highlight begins at the row's own margin, so that the arrow lies in it** | 15, 27 | `last/still/last-tree/` captures | completes MAC-60.71 | `tree.arrow` selected; `tree.highlight_after_arrow` `false` |
| MAC-63.14 | G24.15, M-12 | a tree's arrow, 26 | when a press on it counts | **at the release**: let go beside the box it does nothing, led off and back onto it, it counts. The box is 12 wide (13 in a source list) and as high as the row; a press anywhere else on the row chooses the row. The arrow leaves the selection as it is. Option+click opens and closes every level under it; a folder in a closed one is open again as it was. Left to right and right to left alike | a double click on the row; 15, 27 | `last/{ltr,rtl}/last-tree/probe.toml` | new | `tree.toggles_at_press` `false` |
| MAC-63.15 | G24.15, G06.7, M-12 | a tree, opened and closed by its arrow, Reduce Motion off, 26, light | the rows' motion | **200 ms, cubic Bezier (0, 0, 0.58, 1)**: four fits, 195 to 205 ms, rms 0.16 to 0.34 px over 48; the other named curves leave 0.4 to 1.8. The rows slide out from under the folder's row, the last of them first, and back the same way, without a fade. The arrow takes its new direction at once. Plain and source list alike | dark; 15, 27 | `last/motion/last-tree-motion/`, frames | new | `tree.rows_transition` |
| MAC-63.16 | G24.13, M-13 | `NSTableView` with a header, 26 | a press on a header; keys | where columns can be chosen the press chooses the column and **drops the chosen rows**; where they cannot, the chosen row stays. Page Up and Page Down scroll by the visible height less 10 (182) and leave the selection; Left and Right do nothing | a sorting header's press; 15, 27 | `last/ltr/keys-columns/probe.toml` | new | `list.interaction` |
| MAC-63.17 | G07.7, M-1 | push button, check box, radio button, switch, segmented control, Full Keyboard Access on, 26 | Space and Return | **Space acts at the key's press** on each, drawn held for about 110 to 150 ms whenever the key goes up; on the chosen radio button it does nothing. **Return does nothing on any.** In a segmented control Left and Right move the focus alone and Space chooses the focused segment | arrows among radio buttons (the one in the case stood alone); 15, 27 | `last/full-keyboard/keys-controls/probe.toml` | new; answers F2F-1.1's open part | `button.interaction` |
| MAC-63.18 | G05.15, M-2 | slider 0 to 100, 26 | keys and a press on the groove | Up +5, Down -5; Home and End nothing. **A press on the groove takes the knob to the pointer at the press** (50 to 85, read within 21 ms) | Left; 15, 27 | the same | completes F2I-9.1 | `slider.interaction` |
| MAC-63.19 | G24.13, G24.15, G25.7 | table, outline, source list, 26: alike but where said | keys | Up at the first row and Down at the last stay. With nothing chosen Down takes the first row and Up the last. **Home, End, Page Up and Page Down only scroll**, a page being the visible height less 10, with Command or Shift too. Command with Up or Down is as without it; **Option+Up and Option+Down choose the first and the last row**. Where one row can be chosen, Shift with an arrow is as without it; where several can, it extends from the row clicked and, turned round, goes back over it; with rows 2, 3 and 4 chosen Down goes to 5 and Up to 3. Space, Return, the keypad's Enter, Escape and, in a table, Left and Right do nothing. **Tree**: Right opens a folder and does nothing on an open one or a leaf; Left goes from a child to its parent, closes it, then does nothing; Option+Right and Option+Left open and close every level under it; Space and Return do nothing on a folder | 15, 27 | run 53225646206 `keys/ltr/keys-{list,tree,source-list}/probe.toml` | completes F2I-3.1, F2I-3.2, F2I-4.1 | `list.interaction`, `sidebar.interaction` |
| MAC-63.20 | G24.13, G25.7 | the same | the pointer | a press chooses the row and takes the focus at the press (14 to 40 ms). Command+click turns the row over at the press. **A press on one of several chosen rows drops the others about 0.55 s after the release** (the double-click time there is 0.5 s). Dragged over the rows a table and an outline choose the range, a source list takes the choice along; off the side, the row at the pointer's height. The secondary and the middle button choose nothing and take no focus; with a menu the secondary opens it at the press and the choice stays | 15, 27 | the same | new | the same |
| MAC-63.21 | G24.13, G22.14 | typed letters, 26 | the pause that ends a word | the longest pause that still lengthened the word and the shortest that began a new one: table 1252 and 1281 ms, outline 1249 and 1263, source list 1244 and 1255; **a menu 994 and 1006, a pop-up button's open list 991 and 1000**. So about 1.25 s in a view and **1.0 s in a menu** | 15, 27 | the same and `keys-{menu,popup}`, `b_then_e_*` | confirms MAC-62.4; new for the other views and the menu | no field |
| MAC-63.22 | G22.14 | `NSMenu`, opened by the pointer and by a key alike, 26 | keys | Up with nothing current takes the last item; neither end goes round. **Home and Page Up take the first item, End, Page Down and Option+Down the last.** Left and Right do nothing on a plain item. Right on a submenu's item opens it with **its first item current**, after about 25 ms; Left closes it, a second Left does nothing. Up or Down onto a submenu's item opens it after about 210 ms, none of its items current. **Escape in a submenu closes every level.** Return opens a submenu and runs a plain item, as do the keypad's Enter and Command+Return; **Space and Tab do nothing** and the menu stays; F4 makes none current. Right to left Left opens and Right closes | Escape in a submenu right to left (the trial pressed the wrong key); 15, 27 | `keys/{ltr,rtl}/keys-menu/probe.toml` | completes F2I-11.1, F2I-11.3 | `menu.interaction` |
| MAC-63.23 | G22.14, G05.8, G22.15 | the same | the pointer | a submenu opens 221 ms after the pointer came to its item and **closes at once as the pointer goes to another item of the menu** (read 17 ms after the move). Leaving the menu makes none current. An item runs at the release; pressed and let go beside, the menu closes and nothing runs. Opened by a held press: let go on an item it runs, beside or where it was pressed after 1.2 s the menu closes; a short click leaves it open. A press beside an open menu closes it at the press. **A chosen item blinks once**: AppKit names no current item from 7 to 22 ms after the release, or the key, until 76 to 112 ms after it, then the item again, and the menu begins to fade at 127 to 171 ms (five trials) | the way from the item towards the submenu; 15, 27 | the same, `item`, `menu_windows` in `changes` | closes MENUS-6.1's open part and MENUS-6.3 on 26; MAC-23.4's open blink | `timings.menu_hover_close_ms` 0; `timings.menu_linger_ms`; the blink has no field |
| MAC-63.24 | G28.10 | `NSPopUpButton`, 26 | keys | closed: Up and Option+Up open the list too; Return, the keypad's Enter, Home, End, the page keys, Left, Right, Escape, F4 and the wheel do nothing. Open: the chosen item is current, and the list answers as a menu; Return, Enter and Command+Return choose and close, Escape changes nothing | 15, 27 | `keys/ltr/keys-popup/probe.toml` | completes F2I-5.1 | `combo_box.interaction` |
| MAC-63.25 | G28.10 | `NSComboBox`, editable, 26 | keys | closed: Up and Option+Up put the caret at the text's start, Left at the start and Right at the end of the selected text; F4, the page keys, Home, End, Return, Enter and Escape do nothing; Tab leaves. Open: **Up and Down move the marked row and leave the text**, Option+Down goes to the last; **Return takes the marked row and closes**, without a move it only closes; Escape closes; F4, Home, End and the page keys do nothing; Left and Right move the caret and the list stays; Tab leaves the field and the list stays open | the trials `open_{up,down,option_down,tab,left,right}` were ended by the watchdog's Escape, in four runs with the same states before it; 15, 27 | `keys/ltr/keys-fields{,-attempt-1}/probe.toml` | completes F2I-5.2 | `combo_box.interaction` |
| MAC-63.26 | G14.4 | `NSTextField`, 26 | keys | Page Up and Page Down do nothing, with Command neither; Command+Up and Command+Down go to the start and the end; Shift with Up, Down, Page Up or Page Down extends to the start or the end; Return and the keypad's Enter select all; Tab into the field selects all, a click sets the caret | 15, 27 | the same | completes F2I-1 | `input.interaction` |
| MAC-63.27 | G22.1, E31 | a menu's section heading, 15 and 26 | its font | **11 pt semibold** (`.SFNS-Semibold`), in a box 14 high; an item's 13 pt regular. 27 has no text field in its menu to ask; its picture has the heading's ink where 26's is (rows 14 to 22, x 17 to 56) | 27's font by an answer of AppKit | run 53230257929 `menus/`, the text views of `section_header` | closes E31's open part for 15 and 26 | `menu.section_label` size 11, weight 600 |
| MAC-63.28 | G22.9, G22.13 | a menu item with an image, 15, 26 and 27 | whether and where it is drawn; the shortcut's colour | **27 draws neither a symbol nor a folder's picture** (`NSWorkspace` `iconForFileType:`): the menu is as wide as without, the label at its usual x 17. 26 draws both: with a symbol every item's label view moves to 34, with a picture, 16 x 16, its own item's alone, to 36, the others staying at 14. 15 draws both and moves the item's own label alone (35 and 34, the others 12). A highlighted item's shortcut is #ffffff on all three. All else in the pass, 37 layers in each appearance, is the kept runs' to the pixel | - | run 53230257929 `menus/` `icon`, `file_icon`; `cmd_*` | **settles MAC-58.21**: on 27 it is the rule and not the symbol | whether a menu shows images has no field |
| MAC-63.29 | G46.3 | window, Increase Contrast, 15 and 26 | the line under the title bar, key and not | 15 #000000 / #959595, 26 #a6a6a6 / #5f5f5f, **the same in a window that is not key**, and under an expanded tool bar; none under 26's unified tool bar. Title bar, key and not key: 15 #ececec and #e4e4e4, dark #343434 and #242424; 26 #ffffff, #1b1b1b in both | 27 | run 53230257929 `window-contrast/`, captures | closes MAC-60.25's open part | `window.title_bar` stroke, contrast scheme |
| MAC-63.30 | G46.3 | the same | the window's outline | **The outer line, black, 1 px: 0.70 / 0.69 on 15, 0.67 to 0.68 on 26**, key or not, so heavier than without in light and fainter in dark (without, in the presets: 0.13 / 0.94 on 15, 0.15 / 0.93 on 26). **The line inside the edge in dark: on 15 #d2d2d2 on top and #bdbdbd on the other sides, not key #9d9d9d and #7c7c7c; on 26 #cccccc and #bbbbbb, not key #989898 and #767676.** In light 15 has one of #f9f9f9 to #fafafa, 26 none that can be told from its fill. 15's own window tabs: #d4d4d4 / #1d1d1d, the one not chosen #cdcdcd / #141414, between lines #000000 | 27; the shadow apart from the line | the same, over black and over white | new | `window` frame's shadow line and stroke, contrast scheme |
| MAC-63.31 | G05.1 to G05.4 | tooltip, 27 | times | shown 1577, 1564, 1594, 1547 and 1830 ms after the pointer came to rest (light), 1522 to 1581 (dark), 1626, 1723 and 1583 cold, warm and rested. Still there after 30 s. The pointer away for 100 or 300 ms: it stays; for 600 ms: it goes at the return; for longer it has gone. Back after 600 ms or more it shows again after the whole delay, 1527 to 1572 ms. **Left alone it goes by itself earlier than on 26**: last seen 866 and 940 ms after the pointer left (1123 and 1319 in the first run; 26: 1498 to 1501; 15: 1269). The neighbour: the same panel moves to it, 262 ms after the move (305 in the first run; 26: 327, 15: 339) | the neighbour reached 300 to 600 ms after the first was left (M-7: no tooltip came in that case) | run 53230269449 `events`, `tool_tip`, `tool_tip_more`; first run 53051111562 | 27 as 15 and 26 in EVENTS-1.1 and 1.2; EVENTS-1.3 and 1.4 agree but for the two times | `timings.tooltip_show_ms`; `tooltip_linger_ms` has no one value |
| MAC-63.32 | G34.2, G34.3, G34.7 | tooltip, 27 | place and size | as on 15 and 26 (EVENTS-2.1, 2.3, 2.4): the left edge at the pointer's x without its fraction, the top 19 below it, level 103, 28, 37 and 74 wide, the long one 253. **The heights differ: 20, 34 and 104**, 2 more than EVENTS-2.2's 18, 32 and 102. The pictures are the first run's to the pixel | - | the same, `tool_tips` | confirms MAC-58.39 by a second run | `tooltip.panel` |
| MAC-63.33 | G05.5, G05.6, G05.9 | a drag of text, two clicks, the defaults, 27 | when a drag starts, and the values | the drag's trials are the first run's one for one: changes of the drag's pasteboard 2, 0, 2, 0 ... for 1, 2, 3, 4, 5, 6, 8 and 10 pt, 0, 2, 0, 2 ... for the holds; without a hold the text is selected and no drag starts, as on 26. **So 27 gives no answer to EVENTS-3.1 and 3.2 by this case**, whatever its cause. The clicks are counted 1 and 1, as on 15 and 26 (EVENTS-3.3). The defaults are 15's and 26's (EVENTS-3.4): double click 0.5 s, key repeat after 0.5 s, spring loading on, 0.5 s, the others absent | the start of a drag on 27: each trial in a process of its own | the same, `drag_start`, `double_click`, `NSEvent`, `defaults` | repeats MAC-58.59; EVENTS-3.3 and 3.4 agree | `timings.drag_threshold_px`, 27: not read |
| MAC-63.34 | - | text view, 27 | whether typing hides the pointer | **it does, as on 26**: in dark the pointer is gone at the first letter and back at a move of 1 pt. In light, in both runs, the typed letters did not arrive (the text stays "drop here"), so nothing could hide it | - | the same, `typing-pointer` frames and samples | settles MAC-58.60: its light trial typed nothing | none |
| MAC-63.35 | G24.15 | `NSTableView`, a drag held over it: 15 and 26 in both appearances, 27 in dark | the mark of the drop | **on a row: the row filled as a chosen row with the focus**, #0064e1 / #0059d1, from 10 in to 10 before the end, 24 high, round. **Between two rows: a line 2 high of the same colour over the same width**, on the edge between them, with no circle at its end. The button under a held drag (spring loading) is drawn held at first and filled by the accent later on 26 and 27 (26: #afafaf / #424242, then #006be1 / #1f8aff); 15's stays as it is | 27 in light: in both runs the drag did not start | `drag-over-{table-on,table-above,spring-early,spring-late}.png` of runs 52070988181 (15, 26) and 53230269449 (27) | new; settles MAC-58.61 for dark: 27 as 26 | `list.drop_indicator` stroke 2; the filled row has no field of its own |
| MAC-63.36 | G05.11 | list, source list, a click on a half-shown row, 27 | whether it is scrolled whole | **it is not**: chosen, the clip left at y 12 (the one change recorded, 698 and 507 ms after, is to 12) | a row hidden by more than half | run 53230269449 `interaction`, `probe.toml` `click_half_hidden_row` | confirms MAC-57.37 by a second run | `timings.row_reveal_extra_ms`: none on 27 |
