# v0.8.3 (KDE): specification

Status: written 2026-12-14, not yet approved. It builds what the rationale decided for 0.8.3
([rationale](../todo_v0.8.3_correct-values-rationale.md), C1 to C14). The plan is
[todo_v0.8.3_kde-plan.md](todo_v0.8.3_kde-plan.md).
Approved by the maintainer with the plan on 2026-12-15 at 11:17 ("implement v0.8.3"; the ledger). Built on
`v0.8.3-core` from 2026-12-15 (`487f513f4`, the private feature of §7; `9a09e373b` N1a; N3's values `180baafd2` on
`v0.8.3-values`) through core round 80, and not finished. Checked on 2026-12-26 against core `80c50b6d6`, with the facts
of `v0.8.3-rc1` `bd9da5cb6`: each of the 452 names in backticks that look like a type, field, method or function was
looked up in the head's `native-theme` and `tools` sources, and all were found but the renamed `names_end` and
`CentreInside` (§2.6 says so) and the names of scripts, files and upstream code; §5's scripts, their gates and the
comparing test were read. The core rounds kept this text current up to round 58 (`2907f6aa2`, 2026-12-24), so what the
build did otherwise than written is mostly later, and is marked *As built* where it stands (§2.6, §5, §6, §7).
Then core rounds 81 to 92, the last on 2026-12-27 (`37b263435`), with which the lane converged; merged into
`v0.8.3-merge` (`cdd634121`, 2026-12-27) with the three connector lanes and fixed there by the merge's round M1.
Checked again on 2026-12-28 against `496a39f72`: the public items added since `80c50b6d6` (`git diff`), the rows
against `docs/todo.md` there, the moves to 0.8.4 by the triage of 2026-12-27 (scope ruling of 2026-12-27: 0.8.3 fixes
only what it brought in; `a789f1c7a`) and the regression review of the core (`reviews/regression-core.md` beside the
ledger); marked *As built* in §2.2, §2.6, §5, §6 and §7.

| document | holds |
|---|---|
| this one | what all lanes share: scope, the model's additions, KDE's preset and reader, shadows, the release check, the comparison with Breeze |
| [todo_v0.8.3_kde-spec-gpui.md](todo_v0.8.3_kde-spec-gpui.md) | the errors of the gpui connector and the means for each |
| [todo_v0.8.3_kde-spec-egui.md](todo_v0.8.3_kde-spec-egui.md) | the same for egui and its widgets crate |
| [todo_v0.8.3_kde-spec-iced.md](todo_v0.8.3_kde-spec-iced.md) | the same for iced |

An error whose row already says what is wrong and where has no text here beyond its row. A row is
named by its file and key: KDE D17, backlog 604, limits L59 (the line in `limits.md` at the commit
that added this document), exceptions 182.

## 1. Scope

0.8.3 holds every row whose column `release` names `0.8.3` in
[backlog.md](../todo_v0.8.3_correct-values-facts/backlog.md),
[exceptions.md](../todo_v0.8.3_correct-values-facts/exceptions.md) and
[limits.md](../todo_v0.8.3_correct-values-facts/limits.md), and every row of
[kde.md](../todo_v0.8.3_correct-values-facts/kde.md) and
[kde-more.md](../todo_v0.8.3_correct-values-facts/kde-more.md) whose verdict is WRONG, UNSTATED (unless
§2 says it is not taken into the model), CHOICE (as the rationale's C2 settles it) or NO SOURCE (as C5
settles it). Of a row with several releases only
the part KDE needs is built. A row with a `?` is settled by the layout dump of the three
showcases under `kde-breeze`, made once, when the lanes are through (the plan's D1): their units change what it shows.

Rules for every lane:

1. **The smallest means that draws it right:** a setting of the toolkit, then a layer of our own,
   then a widget of our own. An error counts as the toolkit's own only after a trial, and the trial
   is written down (C13).
2. **No value in a connector.** A connector reads the part's own property. Where the theme states
   none, the toolkit's own holds.
3. **What a shared change does to the other presets is looked at.** It has to bring them nearer to
   their sources or leave them as they are.
4. **No new `unsafe`, no panic, no type of the public model changed or removed** (C6).

## 2. The model's additions

All are new fields, methods or types. The fact files of the other platforms were asked first
whether their values fit, since a released field stays. Each comes with its patch, its place in
theme files (a new optional key) and its line in the snapshots; `docs/property-registry.toml` is 0.7.2's frozen record, which nothing reads and which is not updated.
`marks` and `layout.overscroll` can be patched too. Three rules for the lengths:

- **Negative ones.** `segment_gap`, `submenu_offset`, the padding and margin of `combo_box.list` and the `field_inset` of `combo_box.swatch` may be negative and
  get the `finite` check. Every other part's padding stays a size, which refuses negatives (`PartPatch::check`).
- **`spacing_scale`** scales the paddings: `header_padding`, `footer_padding`, `title_padding`, `row_padding` and
  `check_column`. It leaves a negative padding as it is, since that one stands for a line's width, and lines are not
  scaled; a negative margin likewise, and `list.container`'s padding, the frame's blank pixel inside its line, part of the
  frame's width (`frameWidth` 2, D42). Of the other new lengths the message's `icon_text_gap` is scaled, as the button's and the menu's are, and the
  list's `icon_inset`, `icon_text_gap`, `icon_room` and `sort_arrow_gap` with the row's padding, and the side bar's `icon_inset`, `icon_text_gap` and `icon_room` with its item's; a control's own sizes (`step_column`, the combo box's `text_end_room`, `edit_arrow_inset` and `arrow_inset`,
  `tick_length_above_only`, `icon_size`, the spinner's `icon_sizes`) are not.
- **Sizes and states.** A part's box is computed with its resting, framed stroke; a state's own outline or a flat look
  never changes its size; a rule changes the size only through a padding or size it states. Qt's sizes do not change
  with the state: a flat `QPushButton` is 34 as a framed one (K180, design run 5, measured); hover and selection by
  source, `sizeFromContents` takes no state.

### 2.1 Which required numbers the theme does not state (C5)

```rust
/// A value the model always holds a number or a colour for, although a
/// platform may state none.
#[non_exhaustive]
pub enum RequiredValue { /* one variant per value, see below */ }

impl ResolvedTheme {
    /// Whether the theme states this value; `false` where it holds the
    /// crate's named default.
    pub fn states(&self, value: RequiredValue) -> bool;
}
```

The theme keeps one private set of the values its builder calls unstated. `states` answers
`false` only where the value is in the set *and* still equals the named default. One set on the
theme, and not a field in each widget as C5 describes it: the question is the same for widgets,
layout and colour roles, the builders of the other presets need no change (nothing in the set means
all stated, as today), and the answer needs the comparison anyway.

- A palette, a patch or a theme file that sets the number takes it out of the set, also when it sets
  exactly the default. A transform does too, where it changes the value.
- The default is one constant per variant, the same for every preset. Its documentation names the
  platform that states it and says that the preset in hand states none.
- 0.8.3 adds three variants, for what KDE does not state:

| variant | default | of | KDE's row |
|---|---|---|---|
| `SpinnerStrokeWidth` | 2 | libadwaita, whose spinner of 16 px has a ring of 2 | D21, D22, U59, U60 |
| `SpinnerMinDiameter` | 16 | libadwaita | the same |
| `StatusForeground(StatusKind)` (§2.7's enum), text on that solid status colour, asked and stated for each of the four by itself | libadwaita's `error_fg_color`, `warning_fg_color`, `success_fg_color`, and `accent_fg_color` for information, as `presets/adwaita.rs` cites them | libadwaita | K121: KDE writes no text on a solid status colour (backlog 1005) |

  0.8.4 and 0.8.5 add theirs.
- A connector that finds `false` takes the toolkit's own value where the toolkit has one, and the
  default otherwise.

### 2.2 What a spinner is

```rust
#[non_exhaustive]
pub enum SpinnerKind { Arc, Icon }
```

`SpinnerWidget` gets `kind: Option<SpinnerKind>`, `None` where nothing is stated (drawn as today).
KDE states `Icon`: the icon theme's cog, `process-working-symbolic`, 32 px, in
the text colour, one turn in 2000 ms (KDE B9, D21; K68, K69). The role `StatusBusy` loads that name
first from now on, instead of a still picture of three dots (backlog 544; in the plan's N1, so the lanes find it).
The connectors load the role through the icon loader the theme names, and fall back to their arc
where the theme has none. `StatusCheck` tries `dialog-ok`, Breeze's thin check mark, before today's names (K138).
The core's own animated icon (`spinner_in_chain` in `freedesktop.rs`) prefers Breeze's sheet of 15 pictures and turns a
single one in 1000 ms. Where the icon theme or one it inherits from is `breeze`, it takes the same cog, turned in
2000 ms; other icon themes stay as they are. Both are in the plan's N1.
Spokes (macOS, iOS) and the ring under an arc (GNOME) come with their variant and fields in 0.8.4, which draws them.

*As built (checked 2026-12-28, `496a39f72`):* the role loaders try the role's second name, so Adwaita's icons are still
found, but `load_provider_icon` (the `IconProvider` path, `load_custom_icon` and `load_custom_icon_in`) asks the first
name alone: `StatusBusy` and `StatusCheck` no longer load from Adwaita there, where v0.8.2's names did. A must-fix of
the regression review of 2026-12-28, introduced by 0.8.3 and open at `496a39f72`. Fixed after it (`7e6a55ec3`, round
M3): `IconProvider::icon_names` gives a role's freedesktop names, which `load_provider_icon` searches as
`FreedesktopLoader::any` does, so `StatusBusy` and `StatusCheck` load from Adwaita there again.

### 2.3 The part a focus ring goes round

`FocusIndicator` on `checkbox.indicator`, `radio.indicator` and `slider.thumb` already says "round this
part". `kde-breeze` states it there. The connectors obey: a focus stated on the indicator or the
handle is drawn round that part alone; where none is stated there, they ring the row as today
(backlog 558, 5875). GNOME and Windows, which ring indicator and label together, need a part for the
whole control; it is added in 0.8.4 beside this one and contradicts nothing here.

### 2.4 Marks: check, half-checked, arrow

```rust
/// The shape of a mark, in a square of one by one.
#[non_exhaustive]
pub enum MarkShape {
    /// Open strokes through these points, one list per line; the width is the
    /// mark's `IconStyle::stroke_width`. Without round ends a stroke is square
    /// and reaches half its width beyond the last point; corners are mitred.
    Lines { lines: Arc<[Arc<[[f32; 2]]>]>, round_ends: bool },
    /// Filled rectangles, each `[left, top, width, height]`, with this corner radius.
    Boxes { boxes: Arc<[[f32; 4]]>, corner_radius: f32 },
}

/// The shapes a platform draws its marks with; `None`: the toolkit's own.
#[non_exhaustive]
pub struct Marks { pub check: Option<MarkShape>, pub mixed: Option<MarkShape>, pub arrow: Option<MarkShape> }
```

`ResolvedTheme` gets `marks: Marks`: one set for the theme, as Breeze draws every arrow alike (K42) and
the same holds for the check marks. `arrow` points down; the others are turned from it, the one to the
right mirrored from right to left. Size, colour and stroke width stay each part's `IconStyle`
(`checkbox.checkmark`, `combo_box.chevron`, `menu.submenu_arrow`, the expander's arrow), all of which exist;
KDE states the missing values: the check mark's `size` 16, since K36 and K37 count in the box of 16, with a
stroke of 2; every arrow's `size` 10 with a stroke of 1 (K42), their colours K43 and K44. The sorted
header's arrow takes the combo box chevron's size and stroke. KDE: check K36, mixed K37, arrow K42. A platform whose mark is a filled outline or
a font's glyph gets a variant of its own in 0.8.4, and one whose controls differ an override at the
part.

`MenuWidget::check_style: Option<MenuCheckStyle>` (`Mark`, `Indicator`; non-exhaustive) says whether a
checkable menu item shows a bare mark or the whole check box or radio button; KDE `Indicator` (K40),
with `check_column: Option<[f32; 2]>` for its place in such a menu: the indicator's distance from the item's leading
edge, and the room added before the icon or text of every item; KDE `[6, 19]` (K41).

### 2.5 Motion

Most fields exist (`MotionTokens`, `PartStyle::transition`, `UiTimings`, `DialogWidget::entrance`) and no
preset fills them. A `Timing::Spring` is read in real time and ends at `duration_ms`, as its doc states; no connector
computes a settling time (decided 2026-12-15: the theme states as `duration_ms` the time its platform ends the spring,
libadwaita's `estimated-duration`; no epsilon of our own, every theme bounded, one rule in the three connectors). `kde-breeze` states:

| field | value | row |
|---|---|---|
| `motion_tokens.fast` | 100 ms in 10 steps (`Timing::Steps(10)`): Breeze's controls | K49 |
| `motion_tokens.standard` | 200 ms, ease-in-out quad: Kirigami's popover and dialog | K60, K62 |
| `transition` of the parts Breeze fades | 100 ms in 10 steps; a tab's 100 ms, linear; for a part that also states `fades`, what a reader without fades uses | K49, K50, K52, K53, K198 |
| the new `PartStyle::fades: Option<Arc<[FlagFade]>>` (`PartProp::Fades`, `PartStated::FADES`; stated at the part's base, a rule that requires a state may not state it: a theme file is refused for it and a patch built in code leaves it out; a reader reads it at `NONE` only): `FlagFade<P = PartStated> { flags, unless, properties: P, drawn: FadeDrawn, transition, layered, restarts }`, on while the state holds any of `flags` and none of `unless`; `layered` and `restarts` false where a theme file leaves them out, written only where true; `properties` names none that no reader can mix (cursor, fades, transition, ripple, `min_size`, `max_size`, `stroke_inset`: refused); `FadeDrawn` `Both`, `Leaving`, `Entering` (non-exhaustive); each over 100 ms in 10 steps, the tab's two linear. The new `IconStyle::fades: Option<Arc<[FlagFade<IconStated>]>>` (`IconProp::Fades`, `IconStated::FADES`, the same rules; rendering mode, blend mode, weight and fades refused) | `button.body`: FILL on `PRESSED`, `Leaving`; STROKE on `HOVER`, `PRESSED`, `FOCUS_VISIBLE`, `Leaving`. `toolbar.button`: the same, its line on `HOVER`, `PRESSED` (the flags whose rules give the highlighted line). `input.field`, `text_area.field`, `list.container`: STROKE on `FOCUSED`, `Both`; STROKE on `HOVER` unless `FOCUSED`, `Both`. `slider.thumb`: STROKE on `HOVER`, `Both`; STROKE on `FOCUSED`, `Both`. `scrollbar.thumb`: FILL and STROKE on `HOVER`, `Both`; FILL and STROKE on `UNFOCUSED_VIEW`, `Both`; FILL on `HOVER_WITHIN`, `Both`, layered; its hovered and pressed look without `HOVER_WITHIN`, the layered fade's other end, fills Window overlaid with the View set's DecorationHover at 0.35, #b1d9ef / #2a546b (K199; the View set's measured, `kde-measure/c8b/out_m3_sets.txt`: 549 of 551 readings, the Button and Window sets' 497 and 495). `list.header`: FILL on `HOVER`, `Both`, restarting. `tab.tab`: FILL on `HOVER` unless `SELECTED`, `Both`, restarting; FOCUS on `FOCUS_VISIBLE`, `Both`, restarting. `checkbox.indicator`, `radio.indicator`: STROKE on `HOVER`, `Entering` (the check stays the transition's). `checkbox.container`, `radio.container`: FOCUS on `FOCUSED`, `Both`. `input.step_arrow`: COLOR on `HOVER`, `PRESSED` unless `DISABLED`, `Both`. `combo_box.edit_chevron`: COLOR on `HOVER` unless `DISABLED`, `Both`. `combo_box.field`, `breadcrumb.container`: none, the `transition` 0 ms. Every other preset leaves it unstated | K193 to K200, K203 to K205, K50 |
| `transition` of menu rows, menu bar titles, list rows, the progress bar's fill, a chosen tab | 0 ms | K51, K55, K57 |
| `transition` of `switch.thumb`; of a segment | 90 ms, ease-in-out quad (`QSmoothedAnimation::recalc` from rest: constant speeding up to the half, then slowing down); 100 ms, ease-out cubic | K54; K34 |
| `transition` of `menu.panel`, `tooltip.panel`, `popover.panel`: how the panel appears | 150 ms linear for the first two, 200 ms for the third | K59, K60 |
| `dialog.entrance`, with the new `entrance_distance: Option<f32>` and `entrance_transition: Option<Transition>` | `FadeRise`, 36 px, 200 ms | K62 |
| the new `exit_transition: Option<Transition>` of `menu`, `tooltip` and `popover`, and `combo_box.list_exit_transition`: how the panel vanishes, its opacity from 1 to 0 | 600 ms, ease-out quart, KWin's, for the menu, the tooltip and the list; 200 ms, ease-in-out quad, for the popover | K59, K60 |
| the new `dialog.exit_transition: Option<Transition>`: how the dialog leaves, its entrance run backwards | 200 ms, ease-in-out quad | K62, K189 |
| the new `spinner.fade: Option<Transition>`: how the spinner appears when it starts and vanishes when it stops, its opacity | 100 ms, ease-out cubic | K68 |
| `timings` | tooltip, submenu, double click 400 ms and drag distance 10 px where the desktop states none; `tooltip_reshow_ms` is the window of 2000 ms, and counted from the moment the last one was shown, the new `tooltip_reshow_delay_ms: Option<u32>` the 20 ms after which the next one shows in it, and the new `tooltip_linger_ms: Option<u32>` the 300 ms it stays after the pointer has left, and the new `tooltip_hide_per_char: Option<TooltipCharTime>` the 40 ms a tooltip stays longer for each character over 100 (K82) | K82, K83, K98 |

**A change of state.** A change of look runs from the look shown at that moment to the new state's look, over the new
(target) state's `transition`: the part queried with the new state gives it. Its `delay_ms` is waited first. Several
flags changing at once are one change to one target.

- A change back to the look it left, while it runs, runs back from where it is at the speed it came (K49; Qt's
  `setDirection` on a running animation). Any other change while it runs starts from the look shown.
- 0 ms, unstated, or less motion than `Full`: at once.
- A `Timing` the connector does not know, or one whose parameters draw no curve (a Bézier `x1` or `x2` outside 0..1, a
  spring without positive mass and stiffness or with negative damping, 0 steps, a number that is not finite): no
  curve is made up; a theme file is refused for 0 steps (`Timing::Steps(0)`) as for a number that is not finite. The connector reports it at the transition's home as it reports every value it cannot map; one
  that reports by notes changes the look at once.

This rule holds for a part whose `fades` are not stated. A part that states them, `fades = "none"` and `fades = []`
included, is drawn by the next one in its place: the stated bit decides (`PartStyle::stated_fades` is `Some`), not
whether the list is there.

**How a part's `fades` are drawn** (K193 to K200, K204; replaces the rule above for such a part). A connector reads a
part's fades at `NONE`, and calls `FlagFade::is_on`, `FlagFade::runs`, `FlagFade::ends`, `FlagFade::start` and
`fade_states` (for the fill and the line of a check box's or radio button's indicator `indicator_passes`, for a scroll
bar handle's line `scrollbar_thumb_line_states`, in its place, below): it derives no state itself.

- Each fade keeps a progress `o`: 1 if on (`is_on(S)`), 0 if off when the widget is first drawn; then towards 1 while
  on and towards 0 while off, over its `transition` (its delay first), turning round from where it stands. A fade that
  `restarts` does not turn round: turning on it starts again from 0, turning off from 1 (`FlagFade::start`). Of the
  parts of one widget drawn from one part style (a header's sections, a bar's tabs) only one is drawn going off by each
  restarting fade, the same entry of the list: when that fade of another part goes off, the earlier part's progress of
  it is 0 at once, and its other fades go on as they stand. So a tab's focus line fading out keeps fading while the
  pointer leaves another tab: Breeze keeps one outgoing tab per animation, its hover data and its focus data apart
  (breezetabbarengine.h `_hoverData`, `_focusData`, breezetabbardata.cpp `updateState` at breeze v6.8.4). It **runs**
  (`runs(on, o)`) while `o` is not at its end, and only the way it is drawn: `Both` either way, `Leaving` only while it
  goes off, `Entering` only while it comes on; the other way is at once. At 0 ms, or under less motion than `Full`, it
  never runs. The progress runs on the connector's own clock from the moment the state changed. Qt's shared animation
  timer makes every state change that arrives while an animation runs act on the fades as from its last tick, up to
  16 ms earlier (K207); it is the toolkit's frame clock: no connector reproduces its phase.
- The part is drawn in the look of its state now, `look(S)`. For each property the drawn value is the weighted sum over
  the states `fade_states` gives: the **first** fade of the list that is not `layered`, runs and names the property
  gives `mix(look(A), look(B), curve(o))`, `(A, B) = ends(S)`; then each `layered` fade that runs and names it, in list
  order, replaces every look `look(X)` so read by `mix(look(A), look(B), curve(o))`, `(A, B) = ends(X)`. A connector
  selects no fade and forms no weight itself. `fade_states` takes one property bit per call and returns `None` for
  none or more than one; on `None` a connector draws the part's look at its state, at weight 1, as
  `indicator_passes` and `scrollbar_thumb_line_states` fall back. `Both`: A `S - flags`, B `S + flags`; `Leaving`: A `S`, B `S + flags`;
  `Entering`: A `S - flags`, B `S`. S is first taken with `FOCUSED` where it holds `FOCUS_VISIBLE` (before the part's
  exclusive groups, which its query applies); taking `FOCUSED` away takes `FOCUS_VISIBLE` with it, and adding
  `FOCUS_VISIBLE` adds `FOCUSED`, so a keyboard focus fades from the unfocused look.
- Mixed: a colour by the premultiplied colour mix in gamma-encoded sRGB, the new `Color::mix_weighted_srgb` over the
  states and weights `fade_states` gives (for two, `Color::mix_srgb`), as Breeze's `KColorUtils::mix` and the
  measurements (`kde-measure/run9/analyse9.py`) mix: never in linear light or another colour space; a number
  linearly; a line per side, its width a number and its
  colour a colour; an end with no line or no fill is the other end's at alpha 0, a line at the other end's width. What
  is neither (a line's alignment or dash, a gradient against a colour, lists of unequal length) is `look(S)`'s at once.
  `FOCUS`: the indicator of `look(X)` is the part's `focus` there where its trigger shows it at X; an end that shows
  none is the other end's with every colour's alpha times the weight; two different indicators are `look(S)`'s at once.
- An icon part's `fades` are drawn the same way, from its own query and `IconStyle::stated_fades`.
- States. `HOVER_WITHIN` is in the state whenever the pointer is over the part's container, the part included. A
  slider's thumb and a scroll bar's handle that is held keep `HOVER`, the handle `HOVER_WITHIN` too, until the release,
  wherever the pointer is (K206). A press on the bar of a view gives that view the focus (K212): from the press its
  handle is the focused view's. So does a press on its header, with the left or the right button, on any section,
  sortable or not (K221); the sorting stays at the release. A tab bar's focus is in the state of its selected tab alone.
- A fade whose `Timing` the connector cannot map follows the rule above for such a curve, fade by fade: no curve is
  made up, it is reported at the fade's home, and a connector that reports by notes draws that fade's changes at once.
- Every change no running fade covers is at once (a button's `CHECKED`, its shadow, the box's pressed fill, a
  change to or from `DISABLED`, K202), and so is every change of a part whose stated fades are none. The check box's
  and the radio's `CHECKED` change is not such a change: it stays the indicator's `transition`'s, drawn as below.

**How a scroll bar handle's line is drawn** (K199). One field of its own, `idle_line_weight` (§2.6). The handle's line
is drawn from `scrollbar_thumb_line_states`, which a connector calls in place of `fade_states` for the handle's line:
`fade_states`' states for the line, where `idle_line_weight` is stated each state with `UNFOCUSED_VIEW` and neither
`HOVER` nor `PRESSED` weighing that many times its share, and every weight divided by their sum; unstated, the states
`fade_states` gives. The connector sums the line's looks by these weights as R13 sums any look. Breeze mixes the idle
colour, WindowText at alpha 0.5, with the opaque hover or focus colour premultiplied and then sets the pen's alpha
absolutely, so the opaque end weighs `2 o / (1 + o)` (0.18, 0.46, 0.67, 0.75 at 0.1, 0.3, 0.5, 0.6), between hover and
focus `o`; measured on the edge pixel the pen covers whole (design run 10 M2: RMS 0.006 to 0.022, at most 1.4 colour
steps, where the pens mixed by `o` miss by 6.3 to 8.1). The fill is mixed by R13 as it stands.

**Where a part's fill ends under its line.** A line lies inside its part's box whatever its `align`; `align` says where
the fill ends (`StrokeAlign`). kde-breeze states what each part's painter draws: `Center` for every frame Breeze paints
as one path with a brush and a pen (K215); `Outside` for Qt Quick's rectangles, Kirigami's `ShadowedRectangle` and KWin's
outline (K216); `Inside` for a line laid on one edge of a filled bar (K218) and for a table's hovered cell, whose pen of 1
lies on the cell's edge under the cell's `clip`, a mask of whole device pixels that keeps the coverage of the pixels inside it, the band beyond the exact edge included, and drops the pixels outside (K217, K449, K734 to K738). A connector draws the fill first, on the box inset by 0, half or the
whole line's width with its corners' radii less by the same, then the line over it; where a toolkit's own widget draws
the part, the contract's border colour, and the limit is recorded.

**How a stated indicator transition is drawn.** Two fields of their own, `checked_fill_alpha` and `hover_line_over`
(§2.6); where the indicator states no transition, everything below is at once. The indicator's fill and line are drawn
from `indicator_passes`, at rest too, which a connector calls in place of `fade_states` for them: for each pass in
order, its fill and then its line, each laid over what is drawn at its own alpha times the pass's opacity, in
gamma-encoded sRGB, the two not grouped at that opacity. A `Looks` fill is the indicator's fill at those states; a
`LineColor` fill is the line's colour at those states times `alpha`, in the indicator's shape. Every fill of a pass,
`Looks` and `LineColor`, ends where the `align` of the indicator's stroke says: under the whole line at `Inside`, at
the line's centre line at `Center`, at its inner edge at `Outside`. kde-breeze's indicators state `Center` in every
state: Breeze fills and strokes one path. Every line lies on the one path at its width (K211). The mark or the dot
comes after the last pass.

- **The check mark.** From partially checked to checked, and from checked to partially checked, the end state at once,
  whole, the fill unchanged: Breeze animates nothing between two states that are not off (K178). From unchecked to
  checked the mark is drawn along and fades in at once: at the progress `c` it is drawn over the fraction
  `min(1, c * w)` of its length, `w` the check pen's width in logical pixels (`marks.check`'s stroke, 2.002 under KDE;
  Qt counts a dash pattern in units of the pen's width, qpen.cpp), so it is whole from `c` = 0.4995, at opacity `c`
  (K178). From unchecked to partially checked the squares appear only at the end (K178).
- **Removal.** From checked or partially checked to unchecked the mark is gone at once while the fill fades out over
  the transition. While the check fade runs, where `checked_fill_alpha` is stated, the checked layer and the line again
  lie over the unchecked box at opacity `c`: a pixel the line covers whole shows the line on its outer half and the line
  mixed towards the checked line by `(1 - c) * c * checked_fill_alpha` on its inner half (K208); a 1 px line at scale 1
  shows the mean of its halves. Where it is not stated, the fill is the unchecked and the checked fill mixed by `c`.
  The frame's line turns to the unchecked line at once on unchecking, and to the checked line only at the end on
  checking (K178). A radio button's dot shrinks and fades together, radius `3 * c` at opacity `c`, both ways (K179).
- **The hover line** (K186, K196). The pointer enters: the line fades from the resting line to the hovered line over the
  transition. The pointer leaves: the resting line in the first frame, no fade. These two are the indicator's
  `Entering` fade on `HOVER` (above), so a pointer that comes back finds the line where the hidden progress stands. While the
  check fade runs, the line under the hover line is the unchecked line, whatever the state now, and the hover line lies
  over it at the weight of its own fade while that still runs, else at `c`; without the pointer, or disabled, there is
  none. Where `hover_line_over` is stated the hover line is the last pass, over the line at the weight said here; else
  the line is recoloured by that weight. When the check fade has ended, the line under it is the state's own, so a hover
  fade still running goes on over the checked line (K186, measured where the three colours differ). So checking by a
  click shows the unchecked line in the first frame, then `mix(unchecked line, hovered line, c)`, the hovered line at the end; unchecking, the
  same with `c` falling, then the hovered line whole in the next frame. The radio button the same.

**The switch** (K190). `switch.thumb`'s `transition` moves the thumb, nothing else. The track's checked fill reaches
from the track's leading end to the thumb's far edge, so while the thumb slides the checked fill ends at the thumb's
far edge and the unchecked fill lies beyond it; it has no transition of its own (`switch.track` 0 ms stays). The
track's line and the thumb's line change at once. The thumb's fill does not change with the check state or the
pointer, so K54's 100 ms of the handle's colour needs no field. Right to left mirrored (not measured).

`emphasized` stays unstated: Kirigami has a duration of 400 ms, but no use and no curve that would make
it one (K58). `Timing` gets `QuadInOut` and `QuartOut`; ease-out and ease-in cubic are exact Bézier curves.

The user's `AnimationDurationFactor`, which the reader reads already, multiplies every duration Breeze,
Kirigami and KWin multiply by it, the panels' exits and the spinner's fade too, not the spinner's turn and the striped
bar's (K56, K59, K68), when the theme is resolved. A factor of 0 is `MotionPreference::None`, which sets every stated transition to 0 already.
`MotionPreference::Reduced` stays as it is in the core, since KDE has no such setting, and each connector keeps its
own rule for both: whatever the theme states, it animates nothing for a user who asked for less motion. Under `None` the spinner stands still
(K68). The striped bar stands still too, unless the theme says its bar moves whatever the preference
(`ProgressBarWidget::indeterminate_ignores_motion`; kde-breeze: K56, K110).
The connectors take the stated durations where their toolkit lets them (each lane's document says where).

### 2.6 Small fields

| field | type | KDE | for |
|---|---|---|---|
| `DialogWidget::placement` | `Option<DialogPlacement>`, so far `Centered` alone (non-exhaustive) | `Centered` (K65); unstated, the toolkit's own place | backlog 2229 |
| `DialogWidget::button_icons` | `Option<bool>` | `Some(true)` (K67) | OK and Cancel carry icons |
| `ToolbarWidget::button_takes_focus` | `Option<bool>` | `Some(false)` (backlog 2214) | Breeze's tool buttons are no Tab stop |
| `ToolbarWidget::separator` | the part the model has: the line's colour is its `fill`, its width `min_size[0]`, the room beside it `margin`; it is as high as the bar's items; asked with `DISABLED` in a disabled bar | 1 wide in a room of 8, 4 before and 3 after, the Header set's separator colour #b9bbbd / #535659, `DISABLED` #c7c9cc / #35383b (K239, measured) | Breeze draws one between two groups |
| `ToolbarWidget::button_icon`, `HOVER`, `PRESSED` | the icon of an auto-raised tool button under the pointer or pressed, checked or not; `DISABLED` wins | `Lightened`, the colour `icons::lightened` of the window's text, #595d61 / #fdfdfd (K268, measured: the KDE icon engine's Active pixmap, each of R, G and B v to ⌊255 (v / 255)^(1 / 1.9)⌋, the alpha kept, at all 256 values); `button.icon` keeps its resting icon, flat or not (K268) | unstated: the resting icon |
| `ListWidget::grid_shown`, `ListWidget::alternate_rows` | `Option<bool>` | `Some(true)` for a table (K75), `Some(false)` (K76) | backlog 2530 |
| `ComboBoxWidget::list` | a part (`PartStyle` rules) with its query | the menu's fill, line, corners and shadow, with a padding of -1 (K2, K131): padding counts from the line's inner edge, so the rows reach the outer edge and a highlight lies over the line, as Breeze draws it. Where the padding is 0 or more the rows stay inside the line, which ends backlog 5661 for the others; its rows are `combo_box.item`: an opaque line, hovered (`HOVER`) and current (`SELECTED`) alike (K132, K143). Its `transition` is 150 ms, linear (K59) | where a theme does not state it the connectors read what they read today. Backlog 5674 is no longer true: iced's fill is Breeze's |
| `ComboBoxWidget::item` | a part (`PartStyle` rules) with its query: a row of the open list as a menu's item, the pointer's row queried with `HOVER`, the current row, which the keyboard moves, with `SELECTED`; a text list draws one highlighted row, the current one, which the pointer moves; the pointer's row that a key left is not drawn; a disabled row with `DISABLED` | Highlight at 0.3 in an opaque 1 px Highlight line, corners 5, hovered, pressed or current alike: the delegate draws it on `State_Selected` and the pointer moves the current row; at rest nothing, and nothing on a disabled row in any state, stated as none at `DISABLED` (K132, K143: `ComboBoxItemDelegate::paint`; K219) | unstated: a row looks as the list's own row, `list.row` and `list.highlight`, as today |
| `ComboBoxWidget::row_padding` | `Option<Edges>`: from the row's outer edge to its text; such a row has no margin | 6 above and below, 3 at the sides (K132): a row of 30, where `list.row` gives 24. Measured again 2026-12-14, the text too ([evidence](../evidence/breeze-offscreen/2026-12-14/README.md)) | unstated: the list row's own padding |
| `ComboBoxWidget::max_rows` | `Option<u32>` | 10, then the list scrolls (K131); a colour combo's list `swatch.max_rows`. As wide as the combo box less the part's side margins, and touching the box's edge, wherever `combo_box.list` is stated (the margin's row below) | the same |
| `ComboBoxWidget::list`, margin | the part's margin: its room round the field it opens from; the list is as wide as the field less the side margins, its top margin below the field, its bottom margin above it | -1 at the left and right, 0 on top and at the bottom: the popup's x and width are the widget's, one pixel wider at each side than the visible frame, its top on the frame's lower edge (measured 2026-12-15, `kde-measure/lists-tables/` `views_*.txt` section 6, `combo_closed_light_x1.png`; `showPopup`, `SC_ComboBoxListBoxPopup`); opened above, its bottom the box's top + 1, on the frame's upper edge (K132, measured 2026-12-15, `kde-measure/design-run-2/` `m5_combo.py`) | unstated: as wide as the field, touching it |
| `ComboBoxWidget::item_label` | a text part with its query, queried as `item` | the view's text, the current row's too (K132; measured 2026-12-15, section 6: #232629 on the current row's #bcdff1); `DISABLED` the Disabled Text (K219) | unstated: `list.item_label` |
| `MenuWidget::submenu_offset` | `Option<[f32; 2]>`: the submenu's panel from its menu's edge, and from the top of the item that opened it | under KWin Wayland `[-4, 0]`: it overlaps by 4, its top edge level with the item's, so its first item 4 px lower (K84, K85; measured, K481, K482); on X11 `[-5, -4]`: it overlaps by 5, its first item level with the item, the panel 4 px higher (K483). The reader's session type (`$XDG_SESSION_TYPE`) picks X11's on an X11 session, Wayland's otherwise (Plasma 6.8 starts no X11 session) | backlog 2600 |
| `MenuWidget::section_label` | a text part | bold, the text at 0.7 (K89) | a heading inside a menu |
| `MenuWidget::section` | `Option<MenuSection>`, non-exhaustive: `padding: Edges` (inside the item's width; the text and the line stand in it, the text centred), `min_height: f32`, `gap: f32` (from the text's advance to the line) | padding 6, 4, 2, 4; least height 28; gap 6 (K89, measured) | unstated: the separator's side margins, the item's vertical padding and least height, the separator's leading margin as the gap |
| `MenuWidget::arrow_column` | `Option<[f32; 2]>`: the submenu arrow's column, its distance from the item's trailing edge and its width; the arrow centred in it | `[4, 20]` (K43) | unstated: the arrow is the row's last content |
| `MenuWidget::label_inset` | `Option<f32>`: the label's distance from the item's leading edge in a menu none of whose items has an icon; `check_column`'s room is added to it | 16 (K41, K89: 35 with the check column) | unstated: the item's leading padding |
| `ComboBoxWidget::edit_chevron` | an icon part with its query: an editable combo box's arrow, `HOVER` with the pointer on the arrow's column | #424447 / #dbdbdc at rest and with the focus, the View set's DecorationHover with the pointer on it (`_helper->hoverColor`; measured where the View, Button and Window sets and Highlight differ, design run 9 M3 and core C8b), the Disabled group's Text unmixed when disabled (K160, measured); pressed unstated. Fades: COLOR on `HOVER` unless `DISABLED`, `Both`, 100 ms in 10 steps (K203) | unstated: the field's text colour |
| `ComboBoxWidget::list_enter_reaches_parent` | `Option<bool>`: whether Enter or Return on the open list, having chosen the row and closed the list, also reaches the window, where a dialog's default button takes it | `Some(true)` (K185, measured: `QComboBox`) | unstated: it does not |
| `ComboBoxWidget::text_end_room` | `Option<f32>`: where a drop-down sizes itself to its rows, the distance from the widest row's text to the field's trailing edge, the line and the arrow's column within it; its width is then the line, the leading padding, the text and this. Not a padding: a longer text still runs to the arrow's column | 30, in a plain and an editable one alike (K250, measured: the visible frame the text + 36 and + 38, the text 6 and 8 inside it) | unstated: the toolkit's own width |
| `ComboBoxWidget::edit_arrow_inset` | `Option<f32>`: the distance of the arrow's column, `arrow_area_width` wide, from the trailing edge of an editable combo box's field, the line within it | 2, so the arrow's centre is 12 from that edge (K250, K160, measured); in a plain one the column ends at the line's inner edge, the centre at 11 (K45) | unstated: at the line's inner edge, as a plain one's |
| `ComboBoxWidget::arrow_inset` | `Option<f32>`: the distance of the arrow's area, `arrow_area_width` wide, from the trailing edge of a plain combo box's field, the line within it; the label's room ends the field's trailing padding before the area | 1, Breeze's line of 1, so the arrow's centre is 12 from the widget's edge, the area's leading edge 22 (K250; probe FP's arrow 183.5005 to 192.4995 in 200) | unstated: at the line's inner edge |
| `PartStyle::stroke_inset` (`PartProp::StrokeInset`, `PartStated::STROKE_INSET`, key `stroke_inset`) | `Option<f32>`: how far inside the outline the stroke's centre line lies, one value for every side; paint only, no layout reads it; ignored with no stroke; a fade may not name it; refused negative or not finite; `size_of::<PartStyle>()` bounded at 264 bytes, where it was 256 | the paths probe FP recorded (K215; reviews/design-pen-inset.md): 0.5015 for the push button, both tool buttons and the combo box's field; 0.5005 for the 1 px frames, rows, side bar and menu items; 0.5 for the grooves and the radio; a table's cells 0, their pens of 1 on the cell's edge under the cell's `clip`, hovered or selected (K217, K449, probes FP2 and G8; 0.25 with a 0.5 line until core round 49) | unstated: half the stroke's width |
| `PartStyle::clip` (`PartClip`, `PartProp::Clip`, `PartStated::CLIP`, key `clip`) | `Option<PartClip>`: where the fill and the stroke are cut; `DevicePixelBox`, the part's box as a mask of whole device pixels, each edge times the scale rounded to the nearest, halves up at the positive coordinates measured, the clip of a rectangle Qt's painter takes (`qt_clip_rect`): a pixel in the mask keeps the drawing's own coverage, the band beyond the box's exact edge included where the edge rounds outward, a pixel outside gets nothing; paint only; a fade may not name it | a table's cells, hovered or selected: the pen of 1 at the inset 0 under the cell's clip (K217, K449, probe G8, at 2 to 0.5; K734 to K738, probe Q30, at 1.25 and 1.5; core rounds 49 and 50); a top-level table measured, a child at an offset and negative coordinates not | unstated: not cut |
| `ListWidget::icon_inset` | `Option<f32>`: a row's leading icon from the row's side, counted as the row's padding is | 5 in the default framed view, counted from the viewport: a text-only row's text at 6 (K153, measured) | unstated: the icon stands at the row's padding |
| `ListWidget::icon_text_gap` | `Option<f32>` | 7 in the default framed view (K154, measured) | unstated: the toolkit's own gap |
| `ListWidget::icon_size` | `Option<f32>`: a row's leading icon | the small icon size, 16 (K153: the view's `iconSize`, else `PM_SmallIconSize`) | unstated: the toolkit's own |
| `ListWidget::icon_room` | `Option<f32>`: what a leading icon adds to its row: the content is the larger of the text's line and the icon, plus this | 2 (K154: "Prevent icons from overlapping"; computed, not measured): rows of 26 with a 16 px icon, 24 without | unstated: the larger of the two alone |
| `ListWidget::sort_arrow` | an icon part with its query: a sorted column header's arrow, turned by `ascending_arrow_up` | the colour #444649 / #dcdddd, K44's at rest, the same with the pointer on the section (K163, measured; K47's button mix); size and stroke unstated | unstated: the header's text colour; size and stroke `combo_box.chevron`'s (§2.4) |
| `ListWidget::sort_arrow_gap` | `Option<f32>`: between a sorted header's title room and its arrow, which stands flush with the trailing padding | 4, `Header_ItemSpacing`: the title moves 7 left beside the 10 px arrow (K163, measured) | unstated: the toolkit's own |
| `ListWidget::item_icon` | an icon part with its query: a row's leading icon, asked with the flags of the row's text; its size stays `icon_size` | nothing at rest; `DISABLED`, with `SELECTED` or `HOVER` too: opacity 0.5, `Grayscale`, the colour the grey of the window's text, #252525 / #fcfcfc (K224, measured) | unstated: a one-colour icon takes the row's text colour |
| `ListWidget::grid_color_disabled` | `Option<Color>`: the grid lines of a disabled view | #bbc0c5 / #1b1d20, the Disabled group's Mid, derived from the Disabled Window as `grid_color` is from the Window (K226, measured) | unstated: `grid_color` |
| `ListWidget::header_rest` | a part with its query: the column headers' row beyond the last section, where the columns end before the view does; asked with `DISABLED` in a disabled view and with no other flag; the last section keeps its trailing separator | the header's fill; 1 px on the cells' side in the group's ButtonText at 0.1, drawn #e6e6e6 / #3e4144, disabled #e9e9e9 / #2e3134 (K227, measured) | unstated: the header's own look |
| `ListWidget::container` | its padding, the room between the line and the rows and headers; `Focus(None)`; a `FOCUSED` and a `HOVER` line | padding 1 on every side, the frame's blank pixel (D42, measured 2026-12-15); no ring (K162); focused the line in DecorationFocus, hovered without the focus in DecorationHover, #3daee9 both, in 100 ms as `input.field`'s (K162; `kde-measure/design-run-2/` m2, measured; K50; `frameOutlineColor`) | the rows count from inside the padding |
| `ListWidget::row`, `highlight` | the rows counted from the viewport | row padding 3 / 6, highlight margin 1 / 1, a framed view's (K150, D42), the row's height `list.item_label`'s stated line 18 plus the padding: row 1 of a view 200 wide x 2 to 197, y 26 to 49, its highlight x 3 to 196, y 27 to 48 (K162, measured); a table's as before (K152), its hovered cell's line 0.5 (K217); a disabled row ("Disabled" below) under the pointer the hovered row's fill and line in the Disabled group's Highlight, with or without the view's focus (K219); a disabled row of an enabled view asks `row`, whose alternate fill is then the Disabled one, `highlight` and `item_label` with `DISABLED`, never with `SELECTED`; so does every row of a view disabled as a whole, the selected one with `SELECTED` too (K222) | |
| `ListWidget::item_focus` | a part with its query: the frame round the current item, the one the keys act on, of a view that holds the focus, its stroke and its stated fill in the item's box inset by its `margin` and rounded by its `corners`, drawn over the row's highlight, a hover's too; the box the row's rectangle, in a table the current cell without its grid lines, in a row with a leading icon from the row's leading padding before the text, the icon outside it; asked for the current item alone, with its highlight's flags and `FOCUSED`, `FOCUS_VISIBLE` too where the keys gave the focus, `DISABLED` where the item is disabled in a view that is not; never without the focus, a disabled view among them | on `FOCUSED` unless `SELECTED`: 1 px in the Normal group's Window `.lighter(110)`, #ffffff / #23262a (in light the view's Base, so nothing shows), margin 1 above and below and 2 at the sides, corners 5, no fill, at once; `SELECTED` or without the focus, none (K267, measured: framed and unframed lists, a tree and a table cell alike, with a 16 px icon the left line at the cell + 24, over a hover box); on `FOCUSED` and `DISABLED` unless `SELECTED`: the same in the Disabled group's Window `.lighter(110)` in Qt's 16 bits, #fafcfe / #222528 (K275 (1), (5), measured) | unstated: the toolkit's own way of showing the current item |
| `ListWidget::header_label`, `SELECTED` | the title of a section that holds at least one selected cell of a table; a tree's header is never asked with it; a section is as wide as its title at this weight | weight 700 in the same size and colour, with `DISABLED` too, centred by the bold face (K248, measured; K184) | |
| `ListWidget::header`, `SELECTED` | a section whose column holds a selected cell | the pressed fill, #d6ecf8 / #2d4655 (measured 2026-12-15, `views_*.txt` section 3: `highlightSections`, `State_On` drawn sunken) | |
| `SidebarWidget::container` | its line; `Focus(None)` | one line, 1 px, on the edge towards the content, in the frame's colour #c6c8c9 / #4c4e51, the same with the focus and under the pointer (K167, measured; `drawFramePrimitive` draws a view that has `_breeze_borders_sides` by `renderFrameWithSides` in `frameOutlineColor(palette)`); no ring (K162, K167) | KPageView's page list in its `FlatList` face, the side bar that is 300 wide (K116) |
| `SidebarWidget::item`, `item_icon`, `item_gap` | the item's margin (the fill's inset from the row), its padding (from the fill's edge to the content) and corners; the icon's size; the space between rows | margin 1 on every side, padding 2 above and below and 5 at the sides, corners 5; icon 16, the small icon size; gap 0: a row of 26 with an icon, the fill 1 inside it (K167, measured); the text of a row without an icon 6 in, as a framed list's (K150, K153); the radius B11's. The hovered row's line lies inside the fill's edge and moves nothing | unstated: the toolkit's own |
| `SidebarWidget::icon_inset`, `icon_text_gap`, `icon_room` | `Option<f32>` each, as the list's: the icon's distance from the item's side, counted as the item's padding is; from the icon to the text; what an icon adds to its row's height | 4, 7, 2: the icon 5 from the row's edge, the text 28 (K167, measured) | unstated: the icon at the item's padding, the toolkit's own gap, the larger of line and icon alone |
| `SidebarWidget::item_focus` | a method, no field of `SidebarParts`: a part with its query, as `ListWidget::item_focus`: the frame round the current item of a sidebar that holds the focus, its stroke and its stated fill in the item's box inset by its `margin` and rounded by its `corners`, drawn over the item's fill, a hover's too; the box the item's rectangle, its margin included, in an item with a leading icon from the item's leading margin and padding before the text, the icon outside it; asked for the current item alone, with the item's flags and `FOCUSED`, `FOCUS_VISIBLE` too where the keys gave the focus, `DISABLED` where the item is disabled in a sidebar that is not; never without the focus, a disabled sidebar among them | `list.item_focus`'s rules, one source: on `FOCUSED` unless `SELECTED` 1 px #ffffff / #23262a (in light nothing shows), margin 1 above and below and 2 at the sides, corners 5, no fill, at once; `SELECTED` or without the focus, none (K278, measured: KPageView's page list, a `QListView`, its `FlatList` row 0, cell x 0 to 298, y 0 to 25, the rectangle x 24 to 296, y 1 to 24, the leading line past the 16 px icon; its `List` face 2 inside both sides); on `FOCUSED` and `DISABLED` unless `SELECTED` #fafcfe / #222528, the list's (K275 (1), (5)), the sidebar's disabled item not measured | unstated: the toolkit's own way of showing the current item |
| `TabWidget::tab`, `indicator`, `SELECTED` | the selected tab open to its page: a stroke per side whose bottom has no width, the two upper corners round, the two lower square; on the indicator the same corners, which are the tab's own: where one is rounder than the indicator is thick, the indicator is the tab's outline cut off at its thickness. The tab's fill runs on into the page and a line along the bar's edge stops at the tab's side lines | 1 px left, right and top in the frame's colour, #c6c8c9 / #4c4e51, disabled too in its own, `Center`; corners 5, 5, 0, 0; the indicator 3 high over the tab's whole width (K249, measured) | a uniform stroke and one radius: closed, as today |
| `TabWidget::tab`, focus | `Focus(Some(..))` of kind `Underline`: on a tab the line lies under the selected tab's label; the label's box is its advance by its line height, centred in the label's room, each edge moved outward to a whole pixel; the line `stroke.width` thick, its centre line `offset` below the box's lower edge, reaching `stroke.width / 2` beyond the box's left and right edges; each of its four edges, in the window's coordinates, multiplied by the scale and rounded to a whole device pixel, halves up, the rectangle between them filled, then clipped to the widget's rectangle in the window, its edges scaled and rounded the same way (`FocusKind::Underline`; design run 9, ruling 5; measured at scales 1, 1.25, 1.5, 1.75 and 2, `kde-measure/run9/out_m4_check.txt`: rounded in the widget's own coordinates the line is a device row or column off). Drawn on the selected tab alone, which alone carries the bar's focus flags; not on a disabled one; fading in and out over 100 ms, linear, each turn starting again from the far end | 1 px in the View set's DecorationFocus, #3daee9, offset 2, shown for the keyboard's focus alone: a `QTabBar` takes the focus by Tab only (K164, K168, K203; `drawTabBarTabLabelControl`, `renderFocusLine`; `kde-measure/design-run-3/`: 96 readings of 96; scale 2 rows 51 and 52, x 227 to 282) | no ring round a focused tab |
| `ExpanderWidget::header`, focus | `Focus(Some(..))` of kind `Underline`: on an expander's header the line lies under the title as under a tab's label, the box the title's advance by its line height where the title stands in the header; the line by ruling 5's geometry of design run 9, as a tab's, drawn only where it falls inside the expander's box, so a collapsed expander, whose box ends at the header, shows none at scale 1 and its upper device row at scale 2 (rows 43 and 44, x 47 to 218, row 44 clipped) | 1 px in the View set's DecorationFocus, #3daee9, offset 2 (the first row below a header of the title's line and its padding), shown for the keyboard's focus alone: a `KCollapsibleGroupBox` takes the focus by Tab only (K201; `drawCheckBoxLabelControl`, `renderFocusLine`; `kde-measure/design-run-8/` `m4_expander.py`) | no ring round a focused header; a focus a collapsed expander does not show |
| `ListWidget::header_align` | `Option<TitleAlign>`: a table's column header title in its section, before the sort arrow's room in a sorted column | `Center` (K170, measured: `QTableView`) | unstated: the toolkit's own |
| `ComboBoxWidget::swatch` | `Option<ColorSwatch>`, non-exhaustive: `field_inset: Edges` (the colour box's edges in the field, inward from the label's room; negative outside it), `row_inset: f32` (from a list row's edge on every side; the row as high as the text's line and twice this), `radius: f32`, `highlight_margin: Edges`, `text_inset: f32`, `dark_text_above: f32`, `max_rows: u32`. Where it is stated, every row of a colour combo box's list, a colour's and a text's, is an item view's row: its highlight `list.highlight` and its text `list.item_label`, asked with `SELECTED` on the current row, `HOVER` on the pointer's, `PRESSED` with it, `DISABLED` on a disabled row (never with `SELECTED`), without `UNFOCUSED_VIEW`, the highlight `highlight_margin` inside the row in place of `list.highlight`'s margin and under the box; not `combo_box.item`. The list shows `max_rows` rows in place of `combo_box.max_rows`. A row's text, alone or over its box, starts `row_inset + text_inset` from the row's left, in both directions, and from its top (a `KColorCombo`'s own drawing; a plain combo box's text moves to the right; K214), over a box in `text_on(colour)`. `spacing_scale` scales none of the seven | field inset 0, but -1 at the trailing side: the box is the label's room and 1 px of the arrow's column; row inset 3, rows of 24; radius 2 (K133, measured: (7, 7, 122, 18) in a box 150 x 32; kcolorcombo.cpp `paintEvent`, `KColorComboDelegate::paint`); highlight margin 1 above and below, 2 at the sides; 13 rows (K213); text inset 1, black over a colour whose value is above 128 of 255, else white (K214) | unstated: the box fills the label's room and the row's content room, square; the rows, their text and the row limit are the combo box's own; a text over a box in the row's text colour |
| `InputWidget::step_arrow` | an icon part with its query: a number field's step button's arrow, `HOVER` and `PRESSED` with the pointer on that button, `DISABLED` in a disabled field or at the bound the button steps towards | Text mixed 15 % towards Base, #444749 / #d9dada; DecorationHover with the pointer on that button and pressed; the Disabled group's mix, #b5b6b7 / #555658, at the bound and disabled, under the pointer too; size 10, pen 1 (K46, measured; `renderSpinBoxArrow`). Fades: COLOR on `HOVER`, `PRESSED` unless `DISABLED`, `Both`, 100 ms in 10 steps; at the bound at once (K203) | unstated: the field's text colour |
| `InputWidget::step_column` | `Option<[f32; 3]>`: the step buttons in one column at the field's trailing end, centred vertically, increment above decrement, each button half the column's height: the column's distance from the field's trailing edge, its width and its height, the arrows centred | `[2, 20, 20]` (K161, measured in a field 32 high: `SC_SpinBoxUp` and `SC_SpinBoxDown` 20 x 10 each, the column y 6 to 26) | unstated: the toolkit's own layout |
| `InputWidget::text_box_height` | `Option<f32>`: the height of the box a single-line field's text stands in, the box centred in the field with its top rounded up to a whole logical pixel; read together with the text's `centre_baseline`, which is then the ascent less half this height; it takes no part in the field's height, which comes from the text's `line_height`; the number field and the editable combo box follow it, the plain combo box does not | the larger of the font height and the ascent plus the descent rounded: 18 with `centre_baseline` 4.890625 at the default font, 25 at Noto Sans 13.5 pt, where the line is 24 and the field 38 high (K240, measured) | unstated: `centre_baseline` alone |
| `InputWidget::wheel_steps` | `Option<bool>`: whether the mouse wheel over a number field steps it, without the focus too; the field then takes the focus, and the wheel stays taken at the range's end | `Some(true)` (K243, measured: `QSpinBox`) | unstated or `Some(false)`: the field takes no wheel |
| `ButtonWidget::even_label_box` | `Option<bool>`: the label's box, all its lines together, is rounded up to an even number of logical pixels in height and width | `Some(true)` (K180: `pushButtonSizeFromContents`, `QFontMetrics::size` with `AlignCenter`); `button.label.line_height` is the body's own line, 17 at Noto Sans 9 pt, the button 34 high with one line and 50 with two | unstated: the box as it is |
| `ButtonWidget::body`, `min_size[0]` | the least width holds only where the button shows text: a button that shows its icon alone takes no least width, and is as wide as its icon, the padding and the lines; its least height holds | 82 with text (K262, platform-facts.md (§2.3)); none with an icon alone (breezestyle.cpp `Style::pushButtonSizeFromContents` at breeze v6.8.4: the least width stands under `hasText`) | every theme the same: no new field |
| `InputWidget::helper_text`, the fields' and the text area's | its colour alone; the size is unstated | the Window set's ForegroundInactive #707d8a / #a1a9b1, `DISABLED` the Disabled group's #b8bfc5 / #4a4e53 (K229, measured) | unstated: the toolkit's own |
| `UiTimings::menu_hover_close_ms` | `Option<u32>`: how long an open submenu stays open after the pointer left its row for another row of the same menu; entering the submenu, or returning to its row, keeps it open | 300 (K225, measured) | unstated: the toolkit's own rule |
| `UiTimings::spin_repeat_delay_ms`, `spin_repeat_interval_ms` | `Option<u32>` each: how long a number field's arrow is held before it steps again, and the time between two steps from there on; neither follows the animations' speed | 500, 150 (K243, measured) | unstated: one step a press |
| `SliderWidget::tick_length_above_only` | `Option<f32>`: the marks' length above (left of) the groove where the other side has none; the slider is as large as with the marks below | 8 (K130, measured: the widget's edge cuts the ninth row) | unstated: `tick_length` |
| `SpinnerWidget::icon_sizes` | `Option<Arc<[f32]>>`, ascending, with `SpinnerWidget::icon_size(size)`: the largest not above `size` where `size` is from the first to below the last, else `size` | `[16, 22, 32, 48, 64]` (K69: `Kirigami.Icon` rounds down, units.cpp `roundedIconSize`): the room of 36 draws the icon at 32 | unstated: the spinner's size |
| `SpinnerWidget::disabled_color` | `Option<Color>`: the colour a disabled spinner is drawn in, its opacity in the alpha | the Window set's Disabled text in the grey of Kirigami's shader, 0.2126 r + 0.7152 g + 0.0722 b, half opaque: #a1a1a1 / #6a6a6a at 0.5 (K244, measured) | unstated: the toolkit's own |
| `DialogWidget::header_padding`, `footer_padding` | `Option<Edges>` | 8 (K136) | where both are stated, `panel.padding` is the content's alone: 8, Kirigami's for a dialog with a text, and above a footer its lower side is not applied (K136: "0 below where there are buttons"). Where either is unstated, one `panel.padding` goes round the whole dialog, as today |
| `DialogWidget::area_line` | `Option<Stroke>` | 1 px, the panel's line (K136): under the header and above the footer, only while the content scrolls. Which colour set it inherits was not read; the comparison of §6 draws it and settles it | the dialog's three areas |
| `DialogWidget::close_button` | `Option<bool>` | `Some(true)`: a flat tool button at the right of the title (K136) | a dialog that can be dismissed. `Some(false)`: none; unstated: what the toolkit's own dialog does |
| `DialogWidget::window_margin` | `Option<f32>`: the least distance between the panel and the window's edge; the content scrolls where it does not fit | 8 (K136, K189: `absoluteMaximumWidth`, `absoluteMaximumHeight`) | unstated: no margin of ours, the panel just fits the window |
| `DialogWidget::width_from_content` | `Option<bool>`: the panel as wide as the widest of its header, content and footer with their paddings, and as high as they need; `panel.min_size` and `max_size` bound it where stated | `Some(true)` (K189: `implicitWidth`) | unstated: the toolkit's own width. The application may set a width |
| `DialogWidget::exit_transition` | `Option<Transition>`: the entrance run backwards; the scrim fades with it; the dialog gives up its focus when it starts to leave, and the window under it gets the pointer and the focus back only when it is gone | 200 ms, ease-in-out quad (K62, K189) | unstated: gone at once |
| `TextStyle::centre_baseline` | `Option<f32>`: how far below the centre of a box the baseline of the style's text lies before rounding, when the text is centred in the box: half the face's ascent less half its descent. It belongs to the face and the size, as `defined_size` does: no `TextStated` bit; a prop of family, size, weight, style or width clears it; a rule may restate it with `TextProp::CentreBaseline`, after a weight prop, where the weighted face's metrics are measured (a text patch's `centre_baseline`, applied after its other keys); a font-family patch drops a rule's restatement where it replaces the face it belongs to | on every style the preset gives a line height: 5.046875 for Noto Sans at 13 px, 4.5 for Hack at 13 px (K188; §3.1); the breadcrumb's bold `SELECTED` label, the badge's bold label and the menu's bold section label from the bold face's ascent and descent at their size (`OsFont::bold_line_metrics`, of the UI font, the menu's of the menu font where it names a family; where the reader gives none, the regular face's, which equal the bold face's at every font K184 measured), the badge's and the section's line from it too (K184, the bold metrics) | unstated: the toolkit centres the text its own way |
| `TextStyle::line_gap` | `Option<f32>`: what the platform adds between two lines of one paragraph, in whole logical pixels, negative where they overlap: n lines take n x `line_height` + (n - 1) x `line_gap`. It belongs to the face and the size as `centre_baseline` does: no `TextStated` bit, cleared by the same props, restated by `TextProp::LineGap` | every typography slot and every label of a paragraph: ceil(ascent + descent + leading) less the text line, 0 in the preset's own faces, 3 in DejaVu Math TeX Gyre at 11 and 13 px (K175, measured); the rows of a list, a side bar and a combo box's list 0; a text area's line has a leading above 0 in itself, its gap is the rest below 0; a field's, a tool button's, a tab's, a menu's and a breadcrumb's text state none | unstated: the lines follow at `line_height` |
| `ThemeContext::display_scale` | `Option<f32>`: physical pixels per logical pixel of the display the window stands on, told by the program with `with_display_scale`; `None`, not told. A context written without it is read as `None` | told by the connector, resolved again when it changes | the lines, font heights, baseline offsets and text boxes at hint style medium or full (§3.1); `None`, as at any scale but 1 |
| `Typography::composition_underline` | `Option<TextDecoration>` | an underline with no colour and no thickness of its own: the text's colour, the font's thickness (K92 to K94) | limits L97 |
| `TooltipWidget::glides` | `Option<bool>` | `Some(false)`: it jumps to the next control (K97) | backlog 2540 |
| `ColorRoles::spelling_error` | `Option<Color>` | #ff0000, Qt Widgets' (K96); the mark is a wave (K95) | backlog 2502 |
| `LayoutMetrics::scroll_edge_fade` | `Option<bool>` | `Some(false)` (K91) | limits L96 |
| `LayoutMetrics::scroll_chaining` | `Option<bool>`: an inner area at its end hands the wheel to the outer one | `Some(true)`, Qt Widgets' (K127) | backlog 4741 |
| `SpinnerWidget::room` | `Option<f32>` | 36: the square the 32 px icon stands in (K69) | KDE U58 |
| `SegmentedControlWidget::segment_gap` | `Option<f32>` | -1: neighbours share one line, the highlighted one on top (K19, K25) | KDE D8 |
| `SegmentedControlWidget::segment_at_least_square` | `Option<bool>`: a segment is at least as wide as it is high, its height following the font and the icon | `Some(true)` (K28: `Layout.minimumWidth: height`) | unstated or `Some(false)`: the content's width with the padding |
| `ProgressBarWidget::indeterminate_stripes` | `Option<ProgressStripes>`: width, the second colour and `disabled_color: Option<Color>`, the second colour in a disabled bar (unstated, the second colour); drawn in `fill` queried with `INDETERMINATE`, whose fill is the first stripes' colour | 14 px; `fill` under `INDETERMINATE` is Highlight itself (#3daee9 in both schemes), not the progress fill's colour, and has no line; the second stripes Highlight mixed 70 % towards the window, disabled the Disabled Highlight, which the first stripes are too, so a disabled busy bar is one colour (K223) (K56: `drawProgressBarContentsControl`, `renderProgressBarBusyContents`) | KDE's busy bar is striped, not a sliding piece |
| `ProgressBarWidget::label` | a text part with its query: the value beside the groove, "40%", where the application shows one. It stands at a horizontal bar's trailing end, mirrored from right to left, in a box as wide as the wider of itself and "100%", centred in it and in the bar's height; the bar's size does not change with it, so the groove is shorter. A busy bar has neither the text nor room for it, a vertical one none. A connector's bar takes an optional text, off unless the application asks, as Qt Quick's bar has none; the showcase shows one bar with it | the body text in Text, `DISABLED` the Disabled Text #aaabac / #606263 (K237, measured) | unstated: the body text |
| `ProgressBarWidget::label_gap`, `label_end_inset` | `Option<f32>` each: from the groove to the text's box, and from the box to the bar's own edge | 4, 2 (K237, measured) | unstated: the toolkit's own |
| `WindowChrome::tiled` | `Option<TiledFrame>`: `keeps_shadows` and `squares_every_corner`, what the frame does where the window is tiled at any edge | both true: the shadow stays and all four corners are square whichever edges are tiled, the line stays (K106: `recalculateBorders`, `paint`) | unstated: the corners touching a tiled edge square and the inset shadows alone, as today |
| `LayoutMetrics::overscroll` | `Option<bool>` | `Some(false)` (K80) | backlog 2589 |
| `DialogWidget::title_placement` | `Option<DialogTitlePlacement>`, so far `RoundedHalfUp` alone (non-exhaustive): how a title beside the close button is centred down the header on whole pixels | `RoundedHalfUp`: the title `h` high beside the close button's box `b` high at `r((b − h) / 2)` below the box's top, `r(v) = floor(v + 0.5)` on the title's text height, the same as `ceil((b − ceil(h)) / 2)` on its laid-out height (K334's `8 + ceil((34 − h) / 2)`), a whole logical pixel, the odd spare pixel above, read at whole title heights at scales 1 and 2 and below 1 (K269 (4), K334 (4), K405; core rounds 54 and 55) and at 1, 1.25 and 1.5 at whole and fractional heights, light and dark (K753, K754, probe Q33; core round 56); unstated, the toolkit's own centring | a connector's dialog header gates its title's centring on it; the other presets' in 0.8.4 and 0.8.5 |
| `LayoutMetrics::context_menu_dismissal` | `Option<ContextMenuDismissal>`, so far `OutsidePressConsumed` alone (non-exhaustive): how a press outside an open context menu closes it, apart from its placement | `OutsidePressConsumed`: a right or left press outside closes the menu and is used up, the press and its release reaching no widget, the focus kept (K705, K706; core round 49); unstated, the toolkit's own | a connector's context menu gates the outside press on it; the other presets' in 0.8.4 and 0.8.5 |
| `ListWidget::selected_edge_fills` | `Option<Arc<[SelectedEdgeFill]>>`, each a `scale` (above 0), an `edge` (`RowEdge::Top` or `Bottom`), a `cover` (at least 1/2, below 1; scale, edge and cover to the hundredth named once), `focused` and `unfocused` colours; read by `ListWidget::selected_edge_fill(query, scale, edge, cover)` for a table's alternate row, `SELECTED`, neither hovered, pressed, disabled, showing the keyboard focus, dragged nor a drop target, at an entry's scale (equal `f32`), edge and cover (the same hundredth): the colour of the device row holding the selected row's edge where an edge cuts a device row, it goes to the selected row (the row holding its centre, the upper row on a tie, a cover of 1/2 to the hundredth: a top edge's device row at a tie is the neighbour's and only a bottom edge's is looked up; at 0.7 a tie goes either way and is not stated, K752) and no grid line takes it, the cover on the window's device grid (`y` the edge's logical y from the window's top after scrolling: a bottom edge's `fract(s × y)`, a top edge's `1 − fract(s × y)`; core round 55), one colour per scale, edge and cover, no blend between two covers, the same beside a selected or a hovered neighbour | the colours probe Q32 read at 0.9, 0.8, 0.75, 0.7, 0.6 and 1.25 (cover 0.75), at every cover whole logical rows give, both edges, light and dark, with the focus and without it (K747 to K751, correcting K715; core round 54), stated where the view's Base, AlternateBase and selection fills are the ones read; under other colours unstated; none at 1.5 or at 1.25's cover of 1/2, the plain fill (K751), and none at 0.7's cover of 1/2, which goes to either row (K752); at 0.5 no edge cuts a device row (K715); a list insets its selection (K717); a patch whose list rule states the view's, a row's or the highlight's fill and that states no edge fills of its own takes them away, under any state set and axis the rule names, but for a rule that names a variant other than a table and a row's or the highlight's fill in a rule that requires a state `selected_edge_fill` gives `None` for (core rounds 52 and 53) | a connector's table fills that device row with it, the highlight's fill elsewhere; the hovered, pressed and disabled rows, the rows showing the keyboard focus, dragged rows and drop targets, the focused view with the grid, three or more adjacent selected rows, right to left, other scales, covers no whole logical row gives and other colours not read, and K752's one-step rows beside an exact device edge not stated (limits.md, core rounds 51 to 54) |
| `ListWidget::header_line_placement` | `Option<HeaderLinePlacement>`, so far `AliasedClipped` alone (non-exhaustive): how a table's column header lays its section separators and its bottom line on device pixels, and where its sections stand right to left | `AliasedClipped`: `QHeaderView`'s aliased lines one logical pixel wide, a section's clipped to its rect, the empty rest's unclipped; right to left each section's rect one column right of its mirrored place (K454); above 1 a line on logical column or row `x` on the device pixels whose centre lies in `(s (x − 1/2), s (x + 1/2)]`, the clip the section's device span `r(s a)` to `r(s b)` (K721, 1.25 to 4, both directions), a section's bottom line along the device columns whose centre lies in `(s a, s (b + 1/2)]` (K721); at 1 and below `floor(s × c)` where the clip leaves it (K429, K458, K454), the bottom line on `floor(s × y)` (K152-cont); the last section draws no separator in either direction; light, and dark left to right at 1 and 2 (K163) (core round 55; S1, S2 and minors 1 and 2 of its review in round 56); unstated, the toolkit's own | a connector's table header gates these rules on it, not on the header's line colours or a bottom line drawn inside (iced review 44, minor 4); the other presets' in 0.8.4 and 0.8.5 |
| `LayoutMetrics::raster_rule` | `Option<RasterRule>`, so far `QtRaster` alone (non-exhaustive): how the toolkit's painter lays a part's fill and its lines on device pixels at every scale | `QtRaster`: Qt's raster paint engine, a part's brush filled to its pen's centre line and the pen stroked along the path (`qt_fill_path`, `qt_pen_path`; K215 at 1 and 2, K448 at 2 to 0.2); below 1 an aliased pen of 1 one device pixel on `floor(s × c)` at alpha `s` (K389, K393 to K398, K404, 0.9 to 0.2), an antialiased one a box one device pixel wide at alpha `s` centred on `s × c` (K388), every part's fill and pen below 1 inside the widget's device span `r(s x)` to `r(s (x + w)) − 1` (K409, K413, K416, K417); at 1 and above an aliased pen of 1 on the logical row `Y` from column `x0` to `x1` on the device pixels whose centre lies in the half-open box `(s (x0 − 1/2), s (x1 + 1/2)] × (s (Y − 1/2), s (Y + 1/2)]`, at 1 the row `Y` and the columns `x0` to `x1` alone (K252, 1 to 2; K164 at 2); an aliased rectangle's fill on the device columns `floor(l + 0.5)` to `floor(r − 0.5)`, `l = s × x + dx`, `r = fma(s, w, l)`, its pens on `floor(l)` and `floor(r)` (K386, K508); marks stroked with square ends and a mitre cut at twice the width (K36, K42, K160) (core round 56; M1, S1 of its review and W1 in round 57); unstated, the toolkit's own | a connector's thin pen and Qt-raster paint paths gate on it, not on a stroke's width times the scale or a stated scale (core round 55's sweep, KDE K252, K249); the other presets' in 0.8.4 and 0.8.5 |
| `Typography::text_metrics` | `Option<TextMetrics>`, so far `QtFontMetrics` alone (non-exhaustive): how the toolkit measures a text's width for a control's size | `QtFontMetrics`: Qt's `QFontMetrics` over FreeType and HarfBuzz, in 1/64 px: the bounding width, `boundingRect(text).width()`, a combo box's (K251, 21 600 of 21 600 strings at 1, 1.25 and 2); the natural width, `size(Qt::TextShowMnemonic, text).width()`, a tab's and a text tool button's (K257, 64 800 of 64 800); the space's advance, `horizontalAdvance(u' ')`, rounded halves up, twice in a tool button (K258) (core round 56; `fonts::qt_bounding_width`, `qt_natural_width`, `qt_space_advance`, feature `text-width`); a combo box without rows the wider of 7 advances of "x" and the bounding width of `QComboBox`'s own placeholder, an editable box's line edit's placeholder not counted, with rows the placeholder beside the widest row and no floor (K762, K763, probe Q34; core round 57); full hinting not held (K251); unstated, the toolkit's own measure | a connector's combo box, tab and tool button gate Qt's measure on it, not on `combo_box.text_end_room`, `toolbar.button_label_spaces` or `typography.font_whole_pixels` (core round 55's review, M1); the other presets' in 0.8.4 and 0.8.5 |
| `Typography::mnemonic_line` | `Option<MnemonicLinePlacement>`, so far `QtBand` alone (non-exhaustive): where and how thick the line under a label's mnemonic is drawn on device pixels | `QtBand`: Qt's band `w` thick, its top `min(ceil(underlinePos), descent − w)` below the unrounded baseline, `w` the font's `lineWidth` (`max(1, round(lineWidth))` at 1 not antialiased), antialiased on a menu bar's title and solid on the rows and columns whose centre it holds elsewhere, from `int(x)` to `int(x + advance)` of the marked piece, cut at the label's rect where the mark kerns and at a push button's rect less 2 a side (K667 to K673, K708 to K710; dark at scales 1 to 2, light at 1 and 2, the push button's cut light at 1 and 2 only) (core round 56, S2 of its review in round 57; `fonts::qt_mnemonic_line`); unstated, the toolkit's own underline | a connector's mnemonic line gates Qt's band on it, not on `typography.mnemonic_underline`'s mode, a stated `centre_baseline` or scale (core round 55's review, S4); the other desktops' in 0.8.4 |
| `CalendarWidget::table_placement` | `Option<DateTablePlacement>`, so far `KDateTable` alone (non-exhaustive): how a date table lays its rows, and its weekday names' ground and the line under it, on device pixels | `KDateTable`: seven rows of `H / 7` at `y + r H / 7`, `H` the hint plus the window's excess over its own hint (K484 to K487); at scale 1 and above the names' device column `j` painted where `j + 0.5 <= s × E`, `E = x0 + S + c − 0.5`, `c = W / 7`, `S` `c` added six times left to right, `6 × c` right to left, in double precision (K269 (1), K334 (1): 77 of 78 at 1 to 3; K356, K357 at 1.25 and 1.5; K365); below 1 each names' cell an aliased `drawRect(0, 0, c − 1, h − 1)` under the transform `(s, 0, 0, s, dx, dy)` (K384, K385), the last column `floor(fma(s, c − 1, s × (x0 + S)))` (K383, 885 of 885 at 0.9 to 0.5; K386, K387), one less in some cases below 0.5 (K400), the line under the names on `floor(s × (top + H / 7 − 1))` at 0.4, 0.3 and 0.2 (K424: 68 of 72, 72 of 72 on the lowest row listed; K425; K389) (core round 56 as `names_end`, `CentreInside`; renamed and widened in round 57, W2); unstated, the toolkit's own | a connector's date picker gates the rows and the end on it, not on the names' ground being stated (core round 55's sweep, KDE K334; its review, S3); the other presets' in 0.8.4 and 0.8.5 |
| `ListWidget::interaction` | `Option<ListInteraction>`, so far `QtItemView` alone (non-exhaustive): how a list or a table answers the pointer and the keys | `QtItemView`: Qt's item views' current item and its keys (K267, K271 to K277, K285 to K298, K300 to K303, K348, K349, K354, K361 to K364, K444, K466 to K469, K474), the pairing of a press and its release (K549, K550, K537, K500 to K502, K504 to K508, K538 to K554), the tall row by Ctrl+End (K569) (core round 57, N1); unstated, the toolkit's own | a connector's list and table gate their keys and pointer on it; the other presets' in 0.8.4 and 0.8.5 |
| `SidebarWidget::interaction` | `Option<SidebarInteraction>`, so far `KPageView` alone (non-exhaustive) | `KPageView`: K278, K537, K549, K360 (Enter and Return activate and leave it unselected, Space selects again), K301 (core round 57, N2); unstated, the toolkit's own | a connector's sidebar gates its keys on it; the other presets' in 0.8.4 and 0.8.5 |
| `MenuWidget::interaction` | `Option<MenuInteraction>`, so far `QMenu` alone (non-exhaustive) | `QMenu`: K555 to K578, K629 to K636, K642, right to left K630; its place and dismissal `popup_placement`'s and `context_menu_dismissal`'s (core round 57, N3); unstated, the toolkit's own | a connector's menu gates its keys and pointer on it; the other presets' in 0.8.4 and 0.8.5 |
| `ComboBoxWidget::interaction` | `Option<ComboBoxInteraction>`, so far `QComboBox` alone (non-exhaustive) | `QComboBox`: the keys closed and open, plain and editable (K185), the open list's one current row (K132), which stays current when the pointer leaves the list, Return choosing it (K760, probe Q34) (core round 57, N4); unstated, the toolkit's own | a connector's combo box gates its keys and its list on it; the other presets' in 0.8.4 and 0.8.5 |
| `InputWidget::interaction` | `Option<InputInteraction>`, so far `QLineEdit` alone (non-exhaustive) | `QLineEdit`: Escape (K264, K270), a spin box's keys, ends and selection (K243), the text side (K246, moved here from `InputWidget`'s doc) (core round 57, N5); kde-breeze states it for `input` and `text_area` alike (core round 58, review 57 M1); unstated, the toolkit's own | a connector's input and number field gate them on it; the other presets' in 0.8.4 and 0.8.5 |
| `UiTimings::row_reveal_extra_ms` | `Option<u32>`: what the view adds to the double-click interval before it scrolls a partly shown row whole | 100 (K503, K362); `row_reveal_wait_ms` the sum only where both are stated (core round 57, N6) | unstated: no wait stated |
| `UiTimings::long_press_clicks` | `Option<bool>`: whether a press held however long still clicks at its release inside | `Some(true)`: 96 of 96 holds of 0.1 to 10 s, a push button, a tool button and a check box, real X input (K759, probe Q34; core round 57, N7) | unstated: the toolkit's own limit |
| `ToolbarWidget::item_centring`, `MenuWidget::label_centring` | `Option<WholePixelCentring>`, so far `OddPixelBelow` alone (non-exhaustive): a piece `h` high in a room `H` high at the top plus `floor((H − h) / 2)` | `OddPixelBelow`: a tool bar's items (K266, scales 1 and 2) and a menu item's label (K181, twelve fonts at scale 1) (core round 57, N8, N9) | unstated, the toolkit's own centring |
| `BadgeWidget::icon_text_gap` | `Option<f32>` | 4 (K123; core round 57, N10) | unstated: the toolkit's own |
| `TagWidget::remove_gap` | `Option<f32>`: from the box the text is laid in to a closable tag's remove button | 4, the text's box its advance rounded up to a whole logical pixel (K756, probe Q34; core round 57, N11) | unstated: the toolkit's own |
| `MessageWidget::icon_centred_up_to` | `Option<f32>`: the tallest text beside which the icon is centred | 37: centred up to 37, at the content's top + 4 from 38, whatever the line count, read at whole heights only (K757, K758, probe Q34; core round 57, N12) | unstated: the toolkit's own |
| `ProgressBarWidget::label_layout` | `Option<ProgressLabelLayout>`, so far `QProgressBar` alone (non-exhaustive) | `QProgressBar`: the label's box and the groove (K237), the percent cut to a whole number (K761, probe Q34) (core round 57, N13) | unstated, the toolkit's own |
| `CheckboxWidget::check_reveal` | `Option<MarkReveal>`, so far `DrawnAlong` alone (non-exhaustive) | `DrawnAlong`: the mark drawn along its lines as it fades in (K178, K52; core round 57, N14) | unstated, the toolkit's own |
| `ListWidget::highlight` (plain list) | the part's `clip` | `PartClip::DevicePixelBox`, as the table's cell: the row less its margin, logical (1, 73, 194, 22) of the viewport at row 3 (K451, K764, K765; core round 57, W5) | unstated: no clip |
| `SidebarWidget::width` | `Option<f32>` | 300, KPageView's list (K116), as the sidebar is Qt Widgets' | backlog 4220 |
| `OsFont::line_metrics` | `Option<FaceLineMetrics>`: a face's `units_per_em`, `ascent`, `descent` and `line_gap` in font units, as Qt picks them; and `freetype_strikes: Option<Arc<[StrikeLineMetrics]>>`, `Some` where the face has embedded bitmaps and Qt keeps FreeType's metrics, each strike's `ppem`, `ascent` and `descent` in pixels | the KDE reader, with `system-fonts`: the face of each font it reads (§3.3) | the line of a font other than the preset's; `None`, the preset's own face's numbers |
| `OsFont::bold_line_metrics` | `Option<FaceLineMetrics>`: the same of the face the font's bold is drawn in, its family and style at `QFont::Bold` (700) | the KDE reader, with `system-fonts`: the UI font's and the menu font's bold face (§3.3); `None` for every other font and from every other reader | a bold label's line and baseline offset (the breadcrumb's last part, the badge, the menu's section; K184, K188); `None`, the regular face's |
| `CheckboxWidget::container`, `RadioWidget::container` | a part (`PartStyle` rules) with its query: the box of the whole control, the indicator and the label inside its padding; the control is as high as the taller of the two plus the padding above and below, and at least `min_size` | padding 2 above and below and at the leading side, 0 at the trailing one, least size 20 x 20: `CheckBox_Size` 20 is the cell the 16 px box stands 2 inside, `CheckBox_FocusMarginWidth` 2 the label's room above and below (U35, design run 5, measured) | unstated: the toolkit's own room, as today |
| `CheckboxWidget::container`, `RadioWidget::container`, focus | `Focus(Some(..))` of kind `Underline`: the line under the label's text box by ruling 5's geometry of design run 9, as a tab's, drawn only inside the container's box; fades: FOCUS on `FOCUSED`, `Both`, 100 ms in 10 steps | 1 px in the View set's DecorationFocus, #3daee9, offset 2, at any focus (`FocusTrigger::Always`: a click and Tab alike); the box is 22 high, so the line shows at scale 2 alone (row 43, x 47 to 112, row 44 clipped) and none at scale 1 (K205; `drawCheckBoxLabelControl`, `renderFocusLine`; `kde-measure/c7-open/` `q8_focus.py`). The indicator's own ring stays K139's | no line under a focused control's label |
| `CheckboxWidget::checked_fill_alpha`, `RadioWidget::checked_fill_alpha` | `Option<f32>`, 0 to 1: the alpha at which the platform lays the checked line's colour over the unchecked fill to make the checked fill, where it paints the checked state as that layer with the line stroked again over it; `None` where no source states it. Stated only where that layer over the unchecked fill gives the stated checked fill. Read by `indicator_passes` (§2.5). A theme file's value outside 0 to 1 or not finite is refused, as an opacity is | 0.3, `highlightBackgroundAlpha` (K208, K211; `renderCheckBoxBackground`, `renderRadioButtonBackground`) | unstated: the checked fill and line are drawn once, and the two fills mixed while the check fades |
| `CheckboxWidget::hover_line_over`, `RadioWidget::hover_line_over` | `Option<bool>`: `Some(true)` where the platform strokes the hover line over the indicator's line instead of recolouring the line; `None` where no source states it. Read by `indicator_passes` (§2.5) | `Some(true)` (K211; `renderCheckBox`, `renderRadioButton`) | unstated or `Some(false)`: the line is recoloured |
| `ScrollbarWidget::idle_line_weight` | `Option<f32>`, 0 to 1: the weight of the handle's line in a view without the focus, neither hovered nor pressed, against an opaque line it fades with, where the platform mixes the two colours premultiplied before it sets the line's alpha; `None` where no source states it. Read for one thing: while a fade of the handle's line runs, that line's share in the mix (`scrollbar_thumb_line_states`, §2.5). A theme file's value outside 0 to 1 or not finite is refused, as an opacity is | 0.5, the alpha of `scrollBarHandleColor`'s idle colour, WindowText at 0.5 (K199; `scrollBarHandleColor`, `renderScrollBarHandle`; design run 10 M2, `kde-measure/run10/` `g9_pen.py`, `out_g9_summary.txt`) | unstated: the idle line weighs its share of the fade, as any look |

**Disabled.** A disabled control asks every part it draws with `DISABLED`, in addition to the flags it would pass enabled;
only `PRESSED` and the focus flags cannot occur. A disabled view (list, table, sidebar) asks so its container, rows,
highlight, labels, row icons, header sections, labels, separators and rest, the sort arrow, its grid
(`grid_color_disabled`) and the parts of its scroll bars; a disabled tab bar its bar, every tab, label, indicator and
close button; a disabled menu bar every title; a disabled group box its frame and title, and each control in it is
disabled itself and asks its own parts so. `HOVER` is passed with `DISABLED` wherever the pointer is over the part: the
theme's rules say whether anything shows (kde-breeze: a row does, a button does not). There are two kinds of disabled
rows. A row of a disabled VIEW is asked with `DISABLED` and with `SELECTED` if it is selected. A disabled ROW of an
enabled view is asked with `DISABLED`, its `row` (whose alternate fill is then the Disabled one), `highlight`,
`item_label` and `item_icon`, and never with `SELECTED` or `PRESSED`: it cannot be chosen, and the keys pass over it. So
`DISABLED | SELECTED` always means the selected row of a disabled view; `DISABLED` alone and `DISABLED | HOVER` mean
either, and they look the same in both (kde-breeze: K219 and the disabled view's rows are one rule, the group's
Highlight at 0.3 in its line).

A disabled text area that keeps its selection draws it in `colors.text_selection.unfocused_background` and
`unfocused_foreground` (K230).

**A tab bar's focus.** A theme with a focus indicator on the selected tab and a stated none on an unselected one describes
a platform whose focus is always on the selected tab (K231). Under such a theme the bar is one focus stop, Tab reaches
the selected tab, and Left and Right select the previous and the next enabled tab, mirrored from right to left and
without wrapping, the focus staying on it. Under every other theme the toolkit's own keys stay.

`TextRendering` exists and is filled by the reader (§3.3; backlog 31, 2552).

Every arrow takes `marks.arrow`. A spin box's arrows are `input.step_arrow` (K46) and a sorted header's
`list.sort_arrow` (K47); a tree's arrow has no part of its own and takes the colour the toolkit's widget passes. A
header's arrow points up for an ascending sort on KDE, which `ListWidget::ascending_arrow_up: Option<bool>` says. A sheet takes the card's shadows (K15) and a toast
the popover's (its own, K17, is a little stronger).

Not taken, each with a line that says so in `docs/value-findings.toml` (§5): a modal drawer's edge shadow (K16),
which no widget we theme draws; what Qt Quick's menu, tooltip and scroll bar do otherwise than Qt Widgets'
(K9, K10, K48, K81); how far a notch of the wheel scrolls and how it glides (K77 to K79), which segment
takes the focus first (K35) and which separators a menu leaves out (K90), behaviour and no look, and so the user's
choice that a press on a scroll bar's track pages (`ScrollbarLeftClickNavigatesByPage`) and the middle button's jump;
what KWin does to a
window by itself (K61, K64, K108); what the other of two KDE sources does for a control that §3.1 takes from the
first (K115, K119, K120, K128); the one pixel more under the first row of a combo box's list (K132) and of an
unframed item view (K150); a row's text inset that gives way where the text lacks room (K151), which no field
holds; a tree's header, whose title stands at the left, 7 in, where a table's is centred (K170):
the model has no tree; the page list's `List` face, a 32 px icon above a centred label in rows of 60 (K167), a layout no
field holds; the line
round a found setting (K72), which no toolkit widget draws; the fading end of a breadcrumb's long text (K126),
where the toolkits put an ellipsis; the paler text of the one of two path bars that is not the active one (K126: alpha 96, 128 under the pointer), a state the application sets (`KUrlNavigator::setActive`) and no toolkit's breadcrumb has. A breadcrumb's part that is dragged over has the hovered look, which a connector asks with `HOVER`. The corners 5 of a badge of several lines (K123), as the toolkits' badges lay one line; the centred
`OverlaySheet`'s 0.5 scrim (K63) and its 54 px (K65), as the toolkits' sheet is an edge panel and takes `colors.scrim`.
The Qt Quick `Button`'s changes at once and qqc2-breeze-style's colour animation (K209: the button is Qt Widgets',
§3.1); the phase of Qt's animation timer (K207). Of a colour combo box (design run 12): which row is current after an application sets a
custom colour without the list (KDE keeps the old one; ours the custom row, the state its dialog leaves); a colour dropped
on the field and its context menu, behaviour and no look (not read); a text over a listed colour's box, which KDE's
listed rows have none of. Of a disabled control's icon (K224): the opaque grey that QCommonStyle gives a picture the
application made itself, an icon in its own colours being treated as one of the icon theme's; the paler base colour of Qt
Quick's controls that §3.1 takes from Qt Widgets; a tab's icon, which no part holds and no connector draws. Home and End on a
tab bar, which `QTabBar` ignores (K231): a toolkit that has them selects the first and the last enabled tab. A page
indicator (K232), which neither the model nor a connector has; `KMessageWidget`, the other of two KDE sources for a
message, as the model follows Kirigami's.
K16, K77 to K79 and K126's fade go to the backlog as wishes.

*As built (checked 2026-12-26, core `80c50b6d6`):* the table above stops at core round 58. Fields added to the model
after it (`git diff 2907f6aa2 80c50b6d6`), each `Option`, stated by kde-breeze where a K row gives it, decided in
`prep/datums-decision.md` beside the ledger (sections 11 to 17) and in the orchestrator's rulings of 2026-12-24 to
2026-12-26, and documented in their rustdoc, not here:

- **Interactions**, one per widget family as `list.interaction`'s: `ButtonWidget::interaction` (`ButtonInteraction`,
  `QAbstractButton`), `DialogWidget::interaction` (`DialogInteraction`: `QDialog`, and `KirigamiDialog`, which kde-breeze
  states, its look being Kirigami's), `CalendarWidget::interaction` (`CalendarInteraction`, `KDatePicker`),
  `TooltipWidget::dismissal` (`TooltipDismissal`, `QToolTip`), `TabWidget::interaction` (`TabInteraction`, `QTabBar`:
  Left and Right alone, as K231 measured), `SliderWidget::interaction` (`SliderInteraction`, `QSlider`),
  `ScrollbarWidget::interaction` (`ScrollbarInteraction`, `QScrollBar`).
- **Layouts and reveals:** `TabWidget::layout` (`TabLayout`, `QTabBar`, in place of `document_line_one_device_pixel`,
  added in core round 62 and gone since round 71), `TabParts::scroll_button` and `scroll_arrow`; `ToolbarWidget::layout` (`ToolbarLayout`, `QToolBar`), `ToolbarParts::handle`, `extension_button`,
  `extension_arrow`, `ToolbarWidget::menu_arrow_room`, `text_button_as_push_button`; `RadioWidget::dot_reveal`
  (`DotReveal`, `BreezeGrow`); `SwitchWidget::slide_fill` (`SlideFill`, `BreezeTrack`) and `thumb_inset`;
  `ProgressBarWidget::short_fill` (`ProgressShortFill`, `BreezeCut`); `SegmentedControlWidget::wraps`;
  `StatusBarWidget::item_gap`.
- **Window:** `WindowChrome::tools_area_placement` (`ToolsAreaPlacement`, `QtMainWindow`) with the method `tools_area`,
  the Header block and line under the window's top, so kde-breeze states no line on `toolbar.bar` and `menu_bar.bar`;
  `WindowChrome::window_icon_rule` (`WindowIconRule`, `KWinDecoration`) with the new variant
  `CaptionButtonKind::WindowIcon`; `WindowChrome::frame_borders`; `ThemeContext::decoration_direction` with
  `with_decoration_direction` and `title_bar_direction` (the title bar's direction, else `direction`).
- **Lists, menus, fields, dialog, calendar, text:** `ListWidget::grid_width`, `header_min_section_size`,
  `ListParts::item_check`, `drop_indicator`; `MenuParts::scroller`, `scroller_arrow`, `MenuWidget::shortcut_gap`,
  `trailing_padding_without_shortcuts`, `width_columns`; `MenuBarWidget::menu_offset`; `InputWidget::caret_typing`
  (`CaretTyping`), `password_mask`, `password_reveal_ms`; `CaretSpec::direction_mark` (`CaretDirectionMark`),
  `shown_in_read_only`; `ComboBoxParts::placeholder`, `ComboBoxWidget::edit_focus`, `edit_list_as_plain`,
  `first_row_padding`; `DialogWidget::button_row_shares` (`DialogButtonShares`), `button_row_stacks`, `title_close_gap`;
  `CalendarWidget::popup`, `popup_date_actions`, and `KDateTable`'s numbers as methods of `DateTablePlacement`
  (`group_gap`, `names_weight`, `today_weight` and others), so the connectors copy none; `RichTextWidget::layout`
  (`RichTextLayout`), `block_spacing`, `headings`, `rule`, `link`, `table`, `table_cell`, `table_header`, `task_box`.
- **Reader:** `OsColors::kde_no_header_group`, `kde_title_bar_inactive_negative`; `SystemOverrides::caption_layout_unread`,
  `kde_decoration_button_size`, `kde_forced_font_dpi`, `kde_title_bar_font_unread`, `kde_title_font_hinting`,
  `kde_title_font_m_height`.

Added before round 58 and not named in this document either: `ListWidget::grid_line_after_last_column`,
`rows_end_at_last_column`; `ComboBoxWidget::edit_height`; `DialogWidget::button_align`, `button_roles`,
`default_button`, `header_footer_from_outer_edge` with `DialogButtonPlaces`; `ProgressBarWidget::indeterminate_reversed`;
`WindowChrome::fullscreen_title_bar`; `LayoutMetrics::overlay_dialog_placement`; `UiTimings::double_click_distance_px`;
`TooltipCharTime::after_chars`; `IconColors::highlighted_text`, `negative_text`, `neutral_text`, `positive_text`;
`IconThemeSpec::follows_scheme`; `FaceLineMetrics::color_strikes`; `KdeSchemeFile::tint_factor`,
`titlebar_is_accent_colored`; and the reader's `kde_*` fields of `OsColors` and `SystemOverrides` for §3.2 (the
Button set's DecorationHover, the Window set's alternate background, DecorationFocus and DecorationHover, `[WM]`'s
frames and title bars, the decoration's border size), the session type, the style's animations and the busy bar's
step, the empty icon theme and the other scheme's icon theme and sizes.

Read by no library source of the lane at the heads checked (gpui `aa06b84a6`, egui `067d6b118`, iced `6ed977c28`;
by name, tests and examples left out): `toolbar.layout` by none of the three; `tooltip.dismissal` by gpui and iced;
`scrollbar.interaction` by egui and iced; `tab.interaction`, `tab.layout` and `switch.slide_fill` by egui;
`window.tools_area()` by gpui. Where that is a widget the toolkit draws itself, §3.3's rule of
`prep/datums-decision.md` may make it right; which it is was not checked here.

*As built (checked 2026-12-28, `496a39f72`):* added after `80c50b6d6`: `UiTimings::tab_slide` (core round 83, read by
no connector); `OsColors::kde_title_text_invalid`, `kde_header_unread`, `kde_title_bar_unread`,
`kde_title_text_unread`, `kde_header_inactive_background_unread`, `kde_header_inactive_foreground_unread` and
`kde_view_foreground_unread` (core rounds 82 to 89: which of the scheme's colours the reader could not read, so that
the preset's do not stand in); `fonts::qt_line_ascent_hinted` and `qt_mnemonic_line_hinted` (K783, under the system's
hinting). Nothing public was removed. The read-by-none list is the same at `496a39f72`. Where `combo_box.item` and
`item_label` are unstated, egui (`dde7f7d3d`) and iced (`868574e31`) draw the open rows from them alone, gpui in
`list.item_label` (entry "gpui's drop-down letters its open rows in `list.item_label`", `[error 0.8.4]`). The rustdoc
of `ComboBoxWidget::item_label`, not yet brought to this at `496a39f72`, says it since `ee053f5d7` (round M2): an
unstated row text is the toolkit's own, which a connector reports as unmapped, not the list's `item_label`.

### 2.7 Controls the model does not have yet

Toolkits draw them, so under a theme they have to look like the platform's (backlog 829, 4148; limits L177). A connector
draws one of them where its toolkit, or the widget library it supports, has that control. Where neither has, it
draws none, and its README names the parts an application reads for its own.

| new widget of `ResolvedTheme` | parts | KDE |
|---|---|---|
| `group_box` | `container`, `title` (text), `title_align: Option<TitleAlign>` (`Start`, `Center`, `End`), `title_padding: Option<Edges>`. `container.padding` is the content's distance from the line. With a title, the title stands `title_padding.top` below the line's inner edge and, by `title_align`, `title_padding.left` or `.right` from its sides (`Center`: centred between the two), and the content starts `title_padding.bottom` below the title, in place of `container.padding.top`; without a title `container.padding` applies on all four sides. It is the dialog's rule (`header_padding`: where both are stated, `panel.padding` is the content's alone) | K112 to K114: `title_padding` top 5, sides 1, bottom 10; `container.padding` 7 |
| `message` | `container`, `label`, `icon`, each asked with a `StatusKind`, a new enum (`Error`, `Warning`, `Success`, `Information`); `icon_text_gap: Option<f32>` between icon and text; `fill_corners: Option<Corners>`, the corners of the container's fill where they are not the container's less the line's share, scaled by `corner_scale`; unstated, §2.5's rule ("Where a part's fill ends under its line"). The icon is the role `IconRole::for_message(kind)`, one of four new roles (`MessageInfo`, `MessageWarning`, `MessageError`, `MessageSuccess`) | K117, K118: the status colour as line, its 20 % tint as fill, normal text; the fill's corners 3 inside the box's 5 (K220; the field is built, kde-breeze does not state it yet); padding 4 above and below and 8 at the sides (Kirigami's 4, and the 4 it leaves before the icon and after the text); the icon 22 px in its own colours, `emblem-information`, `emblem-warning`, `emblem-error`, `emblem-success`, 8 from the text |
| `tag` | `container`, `label`, with states | K122; pressed wins over checked, and checked over hovered (`DefaultChipBackground.qml`) |
| `badge` | `container`, `label`, with a `StatusKind` | K123 |
| `breadcrumb` | `container`, `item`, `item_label`, with states; `SELECTED` is the last one; `arrow_room: Option<f32>` between two items, half the bar's height on KDE | K125, K126; the bar at least 100 wide and 32 high (`KUrlNavigator`: its height is fixed at its editable path box's size hint, Breeze's 20 + 2 x 6) |
| `calendar` | a date picker's month view: `holiday: Option<Color>`, the colour of the Sundays of the shown month and of the free weekdays' names; `title` (text), the month and the year; `cell_min_height: Option<f32>`, a row's least height, the weekday names' row too; `cell_extra_width: Option<f32>`, what a cell is wider than the widest weekday name; `highlight_margin: Option<Edges>`, the highlight's place in the cell in place of `list.highlight`'s margin: `left` and `top` its distance from the cell's left and top edge, its width the cell's less `left` and `right` and its height the cell's less `top` and `bottom`, each rounded to whole logical pixels, a half up; unstated, `list.highlight`'s margin from the cell's edges, nothing rounded; `year_popup` (part), the box the year is typed in, its padding from the popup's edge to the text; `year_bevel: Option<BevelFrame>`, the raised frame drawn in the popup's edge, `light`, `mid` and `dark` with `line_width` and `mid_width`: light outside at left and top, dark outside at right and bottom, the inner line the other way round, the light line owning the outer top-right and bottom-left pixels; unstated, `menu.panel` round the theme's field; `year_field_chars: Option<f32>`, the year field's width in advances of "x" of the body font; `refused_day_fill` and `refused_day_hover_fill: Option<Color>`, the fill behind a day outside the range the application allows, at rest and under the pointer: such a day keeps the text it would have (a day's, today's, a Sunday's, another month's), the fill has the chosen day's shape and no line, and neither a press nor a key chooses the day; unstated, the toolkit's own look of it. The rest comes from the parts the model has: the popup `menu.panel`'s; the weekday names bold in the window's text on the window's fill; the days `list.item_label`, other months' `list.item_label(DISABLED)`; today bold in `link.label(VISITED)`; the chosen and the hovered day `list.highlight(SELECTED)` and `(HOVER)`, asked without `UNFOCUSED_VIEW`; Sundays win over today's colour and over the chosen day's text | K133, K187: `holiday` #800000 in both schemes, none under high contrast; `title` the body font one point larger (11 pt at 10 pt), the window's text, normal weight; rows `round(ascent + descent + 6)` of the body's face, 24 at the default font; cells 2 wider; the highlight 1 inside the top, 2 inside the left and the bottom, 3 inside the right, the size made whole (K242, K265, measured: x + 2 to x + 2 + round(w - 5) across and 1 to 22 down in a cell at x and w wide); the year's box on Base, square, padding 5 and 6, in lines of 1, 2 and 1 in the Window set's `Light`, `Mid` and `Dark` (#ffffff, #c4c8cc, #888e93 / #393e43, #1c1f21, #131516), its field 17 characters wide (K241, measured: 131 x 28); a refused day on the Disabled Base, #f3f3f3 / #131517, under the pointer #ffffff / #151719, its `lighter(110)`, both derived from the View set (K236, measured) |
| `rich_text` | a static widget: a document's own elements as a text view draws them (Markdown, backlog 5481): `code` (the inline code's box: fill, line, corners) and `code_label` (its text); `bullet` (a bulleted item's marker: fill, `min_size`, corners, centred on the item's first line) and `number` (a numbered item's marker as text, "1."); `number_align: Option<TitleAlign>` (the numbers in their column); `list_indent: Option<f32>` (each level's indent of the items' text); `bullet_gap: Option<f32>` (the bullet's trailing edge to the text); `quote` (a block quote's box: `margin` from the text's edges, line, fill) and `quote_label` (its text) | K192, K743 to K746 (`QTextBrowser`, measured, core round 50): inline code the monospace slot (Hack) in Text, no fill, no line, its padding 0 at the left and the right (core round 51); the bullet a 6 x 6 disc (corners `Corners::pill()`, core round 51) filled in Text, `bullet_gap` 3, `list_indent` 40; numbers the body font in Text, `End`; a quote 40 from the left and the right (top and bottom unstated), no line, no fill, its text the body's in Text, regular and upright; right to left, nested lists and quotes, the numbers' column end and the bullet at another font not measured (limits.md, core round 51) |

They are built as the other widgets are, with an origin, patches and theme file keys. A preset that does not fill one
yet leaves every part unstated, and the connector then draws what it draws today; its `origin` is `Native` there, as for every widget a preset has not built, and says nothing about the platform until the preset fills it (backlog 4148). From a freedesktop icon theme the four message roles load `emblem-information`, `emblem-warning`, `emblem-error` and `emblem-success`, then the dialog role's name of that kind; in every other icon set they are the dialog role's icon of that kind until that set's platform is read (backlog 4148). A label for a key (`Kbd`) has no
KDE counterpart (K124): the toolkit's stays. A date picker's month view is put together from `calendar` and the parts
the model has, as K133 and K187 say; time and colour pickers get no widget; a colour combo box is the combo box with
`combo_box.swatch` (§2.6).

## 3. The core lane: preset, reader, detection

### 3.1 The preset's values

Every row of kde.md and kde-more.md that §1 names, from the row itself; `docs/value-findings.toml` (§5) only tests the
result. Three rules from the fact file:

- **Values that belong together change together:** the 16 px check box with its gap of 6 and corners
  of 4.5; the combo box's height, paddings, line and shadow; the slider's groove, fill, pill and 18 px
  handle; the progress bar's groove, outline and radius.
- **A part gets its own value before a shared one changes.** After `window_border` is corrected the
  combo box, the tooltip and the window's frame need lines of their own (KDE B4, B6; B16 for the frame
  alone, as the dialog is Kirigami's, below).
- **A derived value keeps Qt's 16-bit steps** where the 8-bit sum is off by one (kde.md, section 7), and an alpha
  Breeze sets in several steps is set in the same steps (K199).

KDE's segmented control follows kirigami-addons' `SegmentedButton` 1.16.2 whole (C12; K18 to K35): no track,
the segments' own lines, the chosen segment pale grey in a blue line with normal text.

**Where two KDE sources differ, one control comes whole from one source** (C2, rule 2):

| part | source | so |
|---|---|---|
| menu, tooltip, combo box and its list, button, slider, list, sidebar, group box, breadcrumb | Qt Widgets | Breeze's helper's shadow for the first three (K1 to K4), not Qt Quick's (K9, K10, KDE B20); the sidebar's line is one edge in the frame's colour, unchanged by the focus and the pointer (K167, measured, which corrects S2's Inactive Highlight and Highlight: Breeze draws a view that has `_breeze_borders_sides`, as KPageView's page list has, by `renderFrameWithSides` and never reaches the side panel branch S2 read); its rows are an item view's (KDE U21), with a framed list's margins, padding and icon places (K167) and, in a side bar without the focus, the list's Inactive colours |
| popover, card, dialog, switch, link, message, tag, badge | Kirigami and its desktop style | the dialog is the one drawn in the window, with Kirigami's fill, line, corners, paddings and title (K12, K62, K63, K135, K136), not B16's and U78's: a dialog with a window of its own gets its shadow and entrance from KWin, and the application draws neither |
| spinner | Kirigami's `BusyIndicator` | Breeze draws none for Qt Widgets; `KBusyIndicatorWidget` (K70) is a widget beside the style |
| window frame | KWin | K6; maximized no corners, line or shadow; tiled square corners with the line; full screen nothing (K105 to K107, limits L214), by `WindowChrome`'s query |

**Disabled as a whole.** A disabled view, side bar, tab bar, menu bar and group box take every colour the model has a
part for from the Disabled group (K222): `list`, `sidebar`, `scrollbar`, `menu_bar`, `tab` and `group_box` at `DISABLED`,
each derived from the scheme as §3.2's disabled colours are. `DISABLED` wins over `UNFOCUSED_VIEW`, `HOVER`, `PRESSED`,
`OPEN` and `SELECTED`; three looks keep another state beside it: a selected row and tab (`SELECTED`), a row under the
pointer (`HOVER`) and the scroll bar under it (`HOVER_WITHIN`). An inactive window changes none of these parts.
Every other part that has a disabled look in Breeze or Kirigami takes it the same way (K223): the button (the default
and the checked one too), the tool bar's button, the switch, the fields' placeholder, the progress bar, the menu's item
and separator, the segment, the expander, the splitter, the tag, the message, the badge, the card and the breadcrumb.
Under the pointer a disabled tool button, menu item and path part draw nothing; a disabled switch, tag, segment, flat
default button and breadcrumb keep a hovered line in the Disabled group's colour. The disabled default button has its
tint in an active window only, as the enabled one.

`colors.shadow` is black at the strongest alpha of the menu's layers, the same in both schemes (K5). No
part of KDE draws from it any more; gpui's scrim does today and changes to `colors.scrim` with it (its G12). The status colours (backlog 1005): `fill` and `standalone` are the scheme's status colour, `foreground` is unstated
(§2.1), and what the connectors draw as a message, a tag or a badge reads §2.7's parts instead of putting text
on the fill. `slider.tick` is K129 and K130: the state `CHECKED` is a passed
mark, and the room to the groove is the part's margin, written for marks below a horizontal groove (right of a vertical
one), the side facing the groove first: `margin.top` 1 and `margin.bottom` 0 (vertical: `margin.left` 1, `margin.right`
0), the one free row Breeze leaves (its 2 px count from the groove's last row; measured). A connector mirrors the margin
for marks on the other side, where both sides have marks 9 long on each. With marks above (left of) the groove alone,
Breeze lays the handle's space and the groove 1 px nearer them and leaves the far row empty, so the widget's edge cuts
the marks to 8 (K130's measured row: in 23 rows the groove at 9 to 14, the marks at 0 to 7, row 22 empty); no field
names the marks' side, so that shift is the connector's to make, and `tick_length_above_only` states the 8.
`tick_length` is the painted length, 9 (measured).
The handle's space is `slider.thumb`'s 18 px with a margin of 1 on every side, `Slider_ControlThickness` 20 (U50; K130's
measured row), so a slider is 20 across, 23 with marks on one side and 26 with both, and its end marks stand 10 inside
it; a checked box under the pointer K111, the menu separator's margins K86
and K87. `colors.find_highlight` is K71, `colors.scrim` K63, the caret's width K73.

**The text line.** Qt lays a line of text at a whole number of logical pixels, at every display scale: a face's ascent
and descent at the font's pixel size, each cut to 1/64 px, their sum rounded up (`QTextLine::height()`; measured,
`kde-measure/design-run-4/`): 18 for Noto Sans 10 pt, 15 at 8 pt, 22 at 12 pt, 25 at 13.5 pt, 16 for Hack 10 pt. The
preset states that as `line_height` on `typography`'s slots and on every widget's text part, so a row is its text
part's line plus its padding (a list row 18 + 3 + 3, K150) and a connector multiplies nothing. A single-line field
is as high as `QFontMetrics::height()`, the rounded ascent plus the rounded descent, which is what `input`'s text part
states (18 at the default, 19 where the text line is 20 at 14 px); `text_area`'s states the text line. The face's
numbers are Qt's: `hhea`, overridden by OS/2's typo values with `USE_TYPO_METRICS` and by its win values without.
They come from `OsFont::line_metrics` where the reader gives them (§3.3), else by default from the preset's own face
(Noto Sans 1069 and 293 of 1000; Hack 1901 and 483 of 2048), also for another family, which the reader then reports
(limits). A face with embedded bitmaps has FreeType's metrics, which Qt keeps: `hhea`'s ascent and descent scaled and
each rounded up to a whole pixel, the leading the rounded sum with `lineGap` less both, and at the size of a strike of
its `EBLC` table the strike's ascent and descent with the same leading (design run 15, measured). With the hint style medium or full
(`typography.rendering`) on a display at scale 1 (`ThemeContext::display_scale`), Qt rounds ascent and descent to whole
pixels first, halves up, and the leading is the rounded sum of all three less both: Hack 10 pt 15, Noto Sans 13.5 pt
24 with a `line_gap` of 1 (design run 15, measured). Baseline offsets and text boxes take the rounded values too (K245).
At another scale, or where the context tells none, nothing is rounded. `line_height_multiplier` stays 1.36 for text at a size
no style gives. kde.md D37's 17.68 and 14.96 are `QFontMetricsF`'s unrounded sum, which Qt lays no line at.

**Heights that are not the text line plus the padding.** A widget's text part states the height its widget gives
one line of that text; for two it is not the text line, a tab's label and a menu section's label, and a menu item
differs by its padding (measured at ten fonts, `kde-measure/design-run-5/`). A push button's label states the text
line, and the button that the box of the whole label is rounded up to an even height and width
(`ButtonWidget::even_label_box`): Breeze measures the text centred on an empty rectangle and Qt returns the whole
pixels round it (`pushButtonSizeFromContents`, `QFontMetrics::size` with `Qt::AlignCenter`), so its frame is 32, 32,
34, 36, 36, 40 and 40 high at 9, 10, 10.5, 11, 12, 13.5 and 14 pt with one line, and 48, 50, 54, 56, 58, 64 and 66 with
two. Its least width, the frame's 82, applies to a button with a label: a push button that shows its icon alone has no
least width and is as wide as its icon, the padding and the lines (`ButtonWidget::body`, §2.6; K262, platform-facts.md
(§2.3); breezestyle.cpp `Style::pushButtonSizeFromContents` at breeze v6.8.4, where the least width stands under
`hasText`; K180, measured: an icon alone 31 x 32 at every font). A tab's label and a menu section's label state the font
height, as `input`'s text does (`QTabBar::tabSizeHint` and Breeze's section take `QFontMetrics::height()`): a tab is
32 at 13.5 pt and never under 30. A menu item's padding is 4 above and 5 below: Breeze adds one pixel to the content's
height and its whole-number centring leaves it under the content, so the 18 px line stands 5 below the item's top and
a 16 px icon or check box 6 below it, and from a line of 20 on the text starts at 4; the item is the line + 9, at
least 29. A check box and a radio button stand in `container`'s padding (§2.6): the taller of the 16 px box and the
label's line plus 2 above and 2 below (22 at the default font), the box 2 from the leading edge, nothing after the
label, 20 x 20 without one. Where a piece cannot be centred on whole pixels Breeze divides in whole numbers: in a menu
item the odd pixel goes above the piece, in a check box below the box.

**A centred text.** Qt centres a text's unrounded height in its box and rounds the baseline: it lies
`floor(H / 2 + centre_baseline + 0.5)` below the top of a box H high, `centre_baseline` half the face's ascent less
half its descent (K188; measured on the button, the tab, the check box, the radio and the label at ten fonts). So
the spare pixel of a button's or a tab's text follows the face, not the box's parity: above the text in a button
at Noto Sans 9 pt (9 and 8) and in a tab at 9, 11 and 13.5 pt (7 and 6, 5 and 4, 4 and 3), below it in a button at
7 pt (8 and 9). A connector puts the baseline there; the line boxes of run 5 give the sizes, this gives the place.
At a display scale D the place is counted in the window, scaled, and only then rounded (K259, measured on the tab
at four scales and five places, 540 of 540): the baseline's device row is `floor(D x (y + H / 2 + centre_baseline)
+ 1/2)`, y the box's top in the window in logical pixels, a half going down the screen. Rounding D x y apart from
the rest, as a box rounded on its own does, misses 57 of K259's 540 readings, at scales 1.25 and 1.5.

A single-line field's text, a number field's and an editable combo box's follow another rule (K240): where
`input.text_box_height` states F, the text stands in a box F high with its top at `T = ceil((H - F) / 2)`, a whole
logical pixel, and the baseline's device row is `floor(D x (y + T + F / 2 + centre_baseline) + 1/2)`, y the
field's top in the window, with the field's own `centre_baseline`, which is counted from that box's centre: rounded
once, in the window, as above (K240's readings of a `QLineEdit` at window tops 20 to 23, 120 of 120 at scales 1,
1.25 and 2; rounding D x y apart misses 6 of the 40 at 1.25). The placeholder's baseline follows the same formula
with the placeholder's own `centre_baseline`, (a - d) / 2. The label of a plain combo box keeps the rule above.

Each citation that says `(uncited)` in `presets/kde.rs` and each shared default used in a widget's
function gets its source (C7, checks 2 and 3).

### 3.2 Derived from the user's scheme (C4)

| what | from |
|---|---|
| KDE R1, R3 to R9, D11, D30, D39, B2, B3, B9, B16 | their rows |
| the segmented control, K21 to K24 and K32 | the Window set |
| arrows K43, K44; stripes K56; the card's second shadow K14 | their rows' formulas |
| the pressed check box and radio button | `Button.darker(110)`, `radioCheckSunkenDarkeningFactor` (breezehelper.cpp), unchecked as checked; checked or partial, the Highlight at Blend_Value 0.3 laid on it as on the checked fill (kde-more.md K165, measured) |
| the check box's and radio button's frame | at rest and focused without the pointer, `separatorColor` unchecked and the Highlight checked or partial; hovered, pressed under the pointer included, in any check state, the View set's DecorationFocus (Breeze's `focusColor`), never DecorationHover; the focus alone changes nothing, and a key press (`PRESSED` without `HOVER`) only the fill (kde-more.md K166, measured; c7-open Q10) |

Each is computed by the same function the preset uses for Breeze's own colours. The reader has to read more
for it: `[Colors:Button] DecorationHover` (D39), `[Colors:Header][Inactive]` (R1, B17), `[Colors:Window]
BackgroundAlternate` (K21), `[Colors:Window] DecorationFocus` and `DecorationHover` (K24, K32; the tag's hovered
line, K122), the amounts of `[ColorEffects:Disabled]` (R3, R5), and from `kwinrc`, which is also watched,
`[org.kde.kdecoration2]` `BorderSizeAuto` and `BorderSize` as written (R9). A key the file lacks is unstated. For
the two `kwinrc` keys the builder takes Breeze's own defaults, true and `Normal` (`Helper::shouldDrawToolsArea`),
and under R9's rule only the tools area's fill becomes the window's: its line stays (`Style::drawWidgetPrimitive`).
The new settings are public fields of `OsColors` and `SystemOverrides`; `OsColors::new` keeps its arguments, and a
field added after 0.8.2 is set on the value. Two tests: Breeze through the reader gives exactly the preset; and under a second scheme, in which
every colour differs from Breeze's, none of these values is Breeze's.

**A background window under a scheme that recolours it** (backlog 604): where
`[ColorEffects:Inactive]` is enabled the reader keeps its three effects (intensity, colour,
contrast, each with its amount), and a theme resolved with `window_active: false` applies them to every
colour set before anything is derived from it, in the order KColorScheme applies them. Where the
group is off, as in Breeze's own schemes, nothing changes. The inactive title bar takes the effects too: KWin
reads it as the Header set in the inactive state, and KColorScheme applies them to a set read from its
`[Inactive]` subgroup as well (kwin decorationpalette.cpp at v6.8.4, kcolorscheme.cpp at v6.33.0). A palette's values
pass through the effects as every other colour of the window does, and no derivation replaces a value the palette
states: its `border`, which states the five lines Breeze would mix from the window's colours (the window's, the tab's,
the tooltip's and both title bars' frames), is one colour taken through the effects as a decoration of the Window set,
against the palette's window colour, not those mixes made again from the dimmed colours (decided 2026-12-15, review of
N9). The legacy title bar (`[WM]`'s colours, which KWin takes through no effect) is the exception: there both title
bars' frames keep their value as laid, palette or not (review of N11). The arithmetic is the one the disabled
effects use already; no code is taken from KColorScheme (its licence).

### 3.3 Other reader and detection errors

By their rows: backlog 1005, 1090, 1100, 1145, 1166, 1180, 1671, 1911, 1922, 5295 (the window buttons' roles in the core's own role table; gpui's table is G11's),
5915 and limits L151, L232. Their facts are kde-more.md's section 8. Decided after them:

- **1090:** where the font string has a style name and the feature `system-fonts` finds a face of the family with
  exactly that name, the reader reports that face's weight, style and width; else the string's, as today (K100, K101).
  The name is the one Qt gets from fontconfig, its first `FC_STYLE`: on the Microsoft platform's records first, the
  WWS subfamily, else the typographic subfamily, else the subfamily, in English first; a variable font's named
  instance counts as a face, with its own name, weight and width. The family is one of the names Qt registers the
  face under from fontconfig's `FC_FAMILY` list (the WWS family, else the typographic family, else the family, in
  the same order, each name once, with its language): the first family with the first style; each further family
  `FC_FAMILY[k]` in the first one's language whose `FC_STYLE[k]` (else the first style) differs from the first
  style, with that style, as a face of its own (Noto Sans Light: "Noto Sans Light" with "Regular"); each other
  further family, as another name of the first with the first style (fcfreetype.c at fontconfig 2.17.1,
  qfontconfigdatabase.cpp `populateFromPattern` at qtbase v6.11.0).
- **L151:** the other scheme's colours are read from the day's and the night's global theme only where
  `AutomaticLookAndFeel` is on, with the user's accent laid in (K102 to K104). With it off the two keys say what would
  be used, not what the user chose, and the other scheme stays Breeze's. The other global theme's icon theme goes
  with its colours (1671).
- **L232:** closed for Breeze, which has no XPM (K137). An icon theme that has some gets them reported as not found,
  as today; the README says so.
- **1100:** `detect` does not read `GTK_THEME`. The variable changes what GTK draws in a GTK program; libadwaita's
  style manager goes on reporting the portal's scheme, and so do the reader and `detect`.
- **1145:** a burst of changes is reported 300 ms after its last message and at the latest 2000 ms after its first,
  on Linux, macOS and Windows. Both are values of ours: no platform states one.
- **1180:** `refined_linux_desktop_sync` asks the portal as a system read does, bounded by the same deadline and
  cached, so `Preset::detect` gives one answer before and after a read. Clearing the desktop clears what was detected
  from it.
- **1671:** on KDE the user's icon theme holds in both schemes. Where `AutomaticLookAndFeel` is on and the other
  global theme names an icon theme, the other scheme has that one (K103).
- **1922:** an icon theme's sizes, index and files come from one copy, found in the order the lookup searches: the
  data dirs, the data home, `~/.icons` (freedesktop-icons 0.4.0).

 One rule decides dark or light
everywhere (5915): the reader's, so `detect::system_is_dark` calls the same function. On KDE its answer is final,
light where `kdeglobals` holds no window colour; on another desktop `kdeglobals` is asked after gsettings and answers
only where it holds the key. Backlog 5727 holds three unlike things. (a) Item views: a table's cells and a row's
icon are stated (a `ListVariant::Table` row rule, Breeze's item margins doubled: padding 2 and 6, rows of 30 that hold the 1 px grid line, a cell of 29 and the line, as the row's doc says, K152;
`ListWidget::icon_inset` 5, counted from the viewport, and `icon_text_gap` 7, the default framed view's, K153, K154, measured; the icon's size 16
and the 2 px it adds to its row, `icon_size` and `icon_room`, K153, K154); an unframed view's first row one pixel more
(K150) and the text inset that gives way for a long text (K151) are not taken, as K132's pixel and K126's fade are not. (b) An explicit accent: Breeze's own scheme files have no
`TintFactor` and no `TitlebarIsAccentColored` (K159), so nothing is tinted there; for a user's scheme that has one,
the reader carries the scheme file's colours and the two keys (`SystemOverrides::kde_scheme_files`), and the builder
lays the accent over them as Plasma's `applyScheme` does (K155 to K158). It is built with L151. (c) A palette: the
Button set is `surface_bg` with `foreground`, and the alternate backgrounds of the View and the Window set are the
set's background mixed 4 % towards `foreground`, the share Breeze's own alternates have (3.6 to 5.9 %, measured on
BreezeLight.colors and BreezeDark.colors at breeze v6.8.4); a rule of the mapping, no platform's.

**Font rendering** (backlog 31): on every Apply of its Fonts page KDE writes to `kdeglobals` `[General]`
what the page shows (`XftAntialias`, `XftHintStyle`, `XftSubPixel`), and an X11 program that reads the X resources gets
exactly these values. Qt under KDE takes fontconfig's hint style under every platform plug-in
(qfontconfigdatabase.cpp `defaultHintStyleFromMatch`), so the reader asks `fc-match --format=%{hintstyle}` for the UI
font's family (Noto Sans where none is stated) and keeps `XftHintStyle` only where that gives nothing.
The reader fills `typography.rendering` from these keys as written; a missing key is `None`. `XftSubPixel=none`
and `XftHintStyle=hintnone` are also what the page shows and writes where no fontconfig file, the system's or
the user's, sets the value; a native Wayland program then draws by fontconfig's own defaults, which the reader
does not read (fontsaasettings.cpp, kxftconfig.cpp at plasma-workspace v6.8.4). What a toolkit can obey is in its
lane's document.

**The system fonts' line metrics.** With `system-fonts` the reader gives each font's `line_metrics`: the face
`fonts::system_face` finds for its family, weight and style (after fontconfig's substitute where the family has no
face), its `hhea` ascent and descent, replaced by OS/2's typo values where `fsSelection` bit 7 is set and by
`usWinAscent` and `usWinDescent` where it is not (a pair of 0 and 0 is skipped), as `QFontEngine::processHheaTable`
and `processOS2Table` do (qtbase v6.12.1; equal to Qt's metrics for 14 families at 14 sizes, design-run-4), with the
line gap beside the pair taken (0 with the win pair). A face whose `EBLC` table is not empty (Qt's
`!getSfntTable(…).isEmpty()`, `QFontEngine::initializeHeightMetrics`; a table of no bytes counts as absent) gives
`hhea`'s values with the table's strikes of one size in both directions. `None` where no face is found, the face has a
`CBLC` or `bdat` table that is not empty, or an `EBLC` table and `USE_TYPO_METRICS` (neither was measured), its units
per em are 0, or neither `hhea` nor OS/2 gives a pair that sums to more than 0; and for every font without
`system-fonts`. Each font left without metrics is reported as a `DiagnosticEntry` of the source "font metrics" with its
family and the cause, once for the same two, unless its family is the preset's own for that font (Noto Sans; Hack for
the monospace font). The preset also refuses metrics whose ascent and descent sum to 0 or less and takes its own
face's. The UI font and the menu font also get `bold_line_metrics`, found and read the same way
for their family and style at `QFont::Bold` (700), as a `QFont` set bold asks fontconfig: a breadcrumb's last part, a
badge and a menu's section draw them bold (K184). The preset takes them for those labels' baseline offset and for the
badge's text line and the section's font height; where they are `None` or refused, the regular face's (equal to the
bold face's at the eleven fonts K184 measured).

### 3.4 Icons in the user's colours (backlog 493)

Breeze's SVGs carry a style sheet `current-color-scheme` with classes such as `ColorScheme-Text`.
`FreedesktopLoader` gets a method that takes the colours for these classes, filled from the resolved
theme's roles by `IconColors::from_theme(&ResolvedTheme)`; the loader writes them into that style
sheet and changes nothing else in the file. An SVG without the sheet stays as it is. The connectors
pass the theme's colours and key their icon caches by them.

The core also gives `icons::freedesktop_theme_stamp(theme) -> IconThemeStamp`, the modification times of the
`index.theme` and `icon-theme.cache` of the icon theme and of every theme it inherits from, so that a connector loads
its icons again when the theme on disk changed; and the twins of its two indicator functions,
`load_icon_indicator_with_scheme` and `FreedesktopLoader::load_indicator_with_scheme`, which take the colours as well
(`None` is the result of the functions without them; the other sets ignore the colours).

**An icon's look** is stated on its part (`button.icon`, `menu.icon`, `toolbar.button_icon`, `list.item_icon`,
`sidebar.item_icon`, `message.icon`), which a connector asks with the control's flags, `DISABLED` too. An icon painted
in one colour is painted in the part's `color` at the part's `opacity`, in that colour's grey (`icons::gray`) where
`rendering_mode` is `Grayscale`; under `Lightened` in the `color` as stated, which is lightened already, or, where none is
stated, in `icons::lightened` of the colour it would take. An icon in its own colours is drawn from `icons::gray_icon` of
its data under `Grayscale`, from `icons::lightened_icon` of it under `Lightened`, from its data as it is otherwise, at the
same `opacity`. What the part does not state is the toolkit's own.
`gray_icon` returns an error for an SVG whose grey it cannot promise (no `viewBox` and no absolute size, a filter on the
root, a style sheet that could reach its group or that selects the root's children as such); a connector
then greys the drawn pixels, which is exact.
kde-breeze states it for `DISABLED` on these six parts (K224), and `Lightened` for `HOVER` and `PRESSED` on
`toolbar.button_icon` (K268); `lightened_icon` refuses the SVGs `gray_icon` refuses, for the same reasons, and a connector
then lightens the drawn pixels' straight colour, which is exact on opaque pixels and on translucent ones as exact as their
rounding allows (`lightened_icon`'s rustdoc).

## 4. Shadows (C11)

**What the model says.** A `ShadowLayer` is CSS's: the part's box grown by `spread`, moved by the
offsets, blurred by a Gaussian with sigma = `blur` / 2, inside the box where `inset`. Layers are listed
from the front to the back.

**What KDE states:** menu, combo box list and tooltip K1 to K3, the window's frame K6, the line under a button,
a combo box and a slider's handle K7 and K8 (layers without blur), popover K11, dialog K12, card K13 and
K14, a segment K31. Breeze's blur is CSS's but for rounding. Kirigami's is a smooth step whose width
also depends on the element's size (kde-more.md, *Kirigami's*), so each is **one** layer, fitted at the size its row
names: a blur of about 4.2, 5.1 and 10.7 for popover, dialog and card. It is off by at most 1.6 steps of 255 there. More
layers would come within one step at that size and gain nothing, since the element's size alone moves the curve by up to
2.5 steps between 100 and 600 px. The script that fits them is committed beside the fact file and prints both numbers,
and the citation gives them. An addition to the model that knows the element's size was
weighed and not taken: it would describe one toolkit's shader for a difference in a strip a few
pixels wide.

**What a connector does.** It draws every layer of every part that states some, from the back to the
front, under the part. The part's own box is cut out of every outer layer, so that a translucent fill
shows no shadow. Where a theme states no shadow the toolkit's own stays; where it states that
there is none (the bit `SHADOWS` set and no list) none is drawn. Where one shadow of the toolkit cannot come within 1/255 of the layer, several
do, or a mesh of our own.

**Test, in each connector:** KDE's own layers, at their alphas, offsets, spreads and corners, over white: K1, K6, K7,
K8, K11 to K14, K31. Drawn by the connector and read back, they are at most 1/255 from the formula at every pixel
outside the box, and the box's inside is untouched. This decides pass or fail. A sweep over other layers (blur 0, 4, 24;
spread -3, 0, 2; offset 0, 3) is only printed, for 0.8.4. The formula stands once, in `tools/test-fixtures`, which the tests of
all five crates use already; it takes plain numbers and comes with N1's first commit.

## 5. The release check (C7)

1. **`docs/value-findings.toml`**, one entry per final value: `row` (`"KDE D17"`), `release`, `preset`,
   `scheme`, `at` (the property's path as the snapshots write it, with the state), `context` where it is not the
   usual one, `value` (`"none"` and `"unstated"` are values) and `source`, and `test`, the name of a test, where a
   row is no value of the preset but something another test holds (K102, K138); and one `[[not_taken]]` with `row` and
   `reason` for each row that gets no value. The entries are written by hand: the rows name the place of a value in prose, so
   a script that reads them would leave most to be written anyway. Who writes them does not see the preset's new values, and
   who writes those does not see the list (the plan's N2), so the test compares two readings of the source.
2. **The comparing test** in `native-theme` resolves the preset and compares every entry. It prints the open
   ones, and **fails for each open entry whose release is not later than the crate's own version**
   (`CARGO_PKG_VERSION`). So nothing has to carry a list from one program to another: the commit that sets the
   version to 0.8.3 turns every test run red while an 0.8.3 entry is open, in the full check, in CI and
   in the CI that `publish.yml` runs before it uploads.
3. **`scripts/check_known_errors.py`** reads `docs/todo.md`, `docs/showcase-exceptions.toml`,
   `docs/value-findings.toml` and the fact files (in `docs/` or, after a release, in `docs/archive/`). It fails where:
   - an `[error]` or `[measure]` of this version or an earlier one is open, or an entry has no class;
   - a row with the verdict WRONG, UNSTATED, CHOICE or NO SOURCE, of a preset of this release, has neither an entry
     nor a `[[not_taken]]`;
   - an entry is gone from `docs/todo.md` since the last release and has no line in `docs/archive/todo_closed.md`;
   - the number of values without a platform source in the CHANGELOG's entry is not the counted one.

   It prints every entry that since the last release became `[toolkit]`, `[unknown]` or `[wish]`, was closed as *no
   longer true*, or got a later release than it had. The version is `Cargo.toml`'s, or `--version 0.8.3`
   while the work goes on. `--form` checks only the form and prints the numbers; `--self-test` runs its own cases.
4. **Where it runs:** whole in `check_release.sh`'s full run, in `publish_release.sh` before the tag and in
   `publish.yml`'s gate, which fetches the last release's tag for it (the gate's checkout has no history);
   with `--form` in `--quick`, `--commit` and CI.
5. **The classes in `docs/todo.md`:** `[error 0.8.3]`, `[error 0.8.4]`, `[error 0.8.5]`, `[measure …]`
   with the same numbers, `[toolkit]`, `[unknown]`, `[wish]`, instead of today's tags. The rows of
   limits.md marked NEW and the exceptions that are errors get an entry there first. A script writes
   the classes from the fact files.
6. **`check_preset_citations.py`**, in a corrected preset (the list stands in the script; `kde-breeze` joins it with the
   commit that ends the last `(uncited)` there, as the check runs in every gate):
   refuses `(uncited)`; refuses a shared default without a citation where it is used; allows `no platform
   source`, with its reason, only beside a value left unstated, beside "none" or beside one made by a rule of the
   rationale's C2.
7. **`cargo semver-checks`** fails for a patch version instead of warning (C6).

*As built (checked 2026-12-26, core `80c50b6d6`):* items 1 to 7 stand as written (`value_findings.rs` with
`CARGO_PKG_VERSION`; `check_known_errors.py` in `check_release.sh`, `publish_release.sh`, `publish.yml` and, with
`--form` and `--self-test`, `ci.yml`; `check_preset_citations.py`'s `CORRECTED` holds `kde.rs`; `check_release.sh`
fails a semver break of a patch version). Item 1's list was N2's, 830 entries on 2026-12-15, kept beside the ledger
while the values changed and committed into `docs/value-findings.toml` from 2026-12-23 (`a22f2c739`): 3,088
entries and 176 `[[not_taken]]` at the head checked.

*As built, item 7:* the rule covers the published crates' own items, which `semver-checks` and
`check_api_compat.py` compare. A connector's move to a new toolkit release (gpui: GPUI Kit 1.0.0 on `gpui` 0.3.0)
changes the package its signatures' types come from. 0.8.3 carries that, as 0.8.1 and 0.8.2 did, by the maintainer's
approval of the GPUI Kit plan, marked **breaking** in the CHANGELOG with the `=0.8.2` pin
(`prep/release-decisions-1226.md`, 2026-12-26). Of the crates' own items, the same reading (textual, no tool run) found
one break at the heads, `native_theme_gpui::widgets::TabLook::min_width`, `Pixels` in 0.8.2 and `Option<Pixels>` since
gpui round 33 (`2c7cf2653`); it is to be undone in the gpui lane as `e9396e112` undid `padding_left` and
`padding_right`'s.

*As built (checked 2026-12-28, `496a39f72`):* the break was undone (`1e44cb058`, 2026-12-26): `TabLook::min_width` is
`Pixels` again, 0 where the theme states none, and the new `min_width_stated` (`Option<Pixels>`) holds what the theme
states. Item 1's list holds 3,243 entries and 182 `[[not_taken]]` at `496a39f72` (counted).

## 6. The comparison with Breeze

A sheet with every widget the preset states, light and dark, is drawn by KDE's own code and by each showcase under
`kde-breeze`, and set side by side. For each difference the list says which row explains it and
whether the row is open. A difference no row explains is a new error of 0.8.3.

- **The showcases** are drawn on a hidden display, with their window focused; the pictures are the ones the desktop gives, but
  for what KWin adds (tried 2026-12-14, the plan's §3).
- **KDE's side** is drawn offscreen: Qt Widgets by the recipe in `docs/evidence/breeze-offscreen/`, Kirigami, its desktop
  style and kirigami-addons by a QML sheet. Tried 2026-12-14: message, switch, link, card, tag, spinner, segmented
  control and popup are drawn so, but for their shadows, which Kirigami leaves out under the software renderer.
- **Pictures compare** the rest state and the states a page shows by itself (checked, disabled, selected).
- **Hovered, pressed and focused** are compared by the lanes' own tests, which read what is drawn in each state,
  against `value-findings.toml`.
- **Kirigami's shadows** are compared with the formula (§4).

It is made twice: with the values that need no addition to the model, right after they are in, and at
the end. KWin's title bar is compared by one window capture, which is announced first.

**The layout dump** (the plan's D1). Eleven exceptions compare the showcases with each other, so one reading of all three
settles them, not one in each lane: 148 and 167 (five keys of `kde-breeze` without a reason), 644, 711, 717 and 738 (their
reasons are untrue, and all three showcases draw `switch.label_gap`), 409, 474 and 569 (sums of others, which should be gone, as
gpui's G9 ends its part), 951 and 972 (the expander header, which the core's value D24 ends). Each key is equal now and goes,
is off by a rounding a lane's trial has explained, or is an error for its lane.

*As built (to 2026-12-26):* the first comparison was made on 2026-12-15 at 13:19, after N3 and A3 (the sheets,
`f55434a80`, `113f07162` on `v0.8.3-checks`): of the items it compared, egui's were 17 nearer to Breeze, 19 the same, 1
farther and 2 mixed, iced's 18, 13, 6 and 2; gpui's could not be compared, as its T0 was not yet on N3's values (the
ledger). The second was made per lane on 2026-12-16 (`compare-gpui-2`, `compare-egui-2`, `compare-iced-2` beside the
ledger), its rows sent to the lanes' builders, and not at the end; the one at the end is the plan's D2, still to come.
The layout dump (D1) is not made yet: at every head checked (core `80c50b6d6`, gpui `aa06b84a6`, egui `067d6b118`, iced
`6ed977c28`) ten of the eleven exceptions are open `[error 0.8.3]` entries in `docs/todo.md`; 951's KDE part was closed
(`docs/archive/todo_closed.md`).

*As built (checked 2026-12-28, `496a39f72`):* neither the layout dump (D1) nor the comparison at the end (D2) was made;
no record of either was found in the ledger, and no window capture of KWin's title bar. Of the eleven exceptions, 569,
644, 711, 717, 738 and 972 are closed with their reasons corrected (core round 59) and 951's KDE part is closed;
167, 409 and 474 are `[error 0.8.4]` (retagged 2026-12-27, older than 0.8.3) and 148's open part is
`[error 0.8.5]`. Their keys go, or get the reason a capture shows, at the close-out capture.

## 7. Done when

- `check_known_errors.py` finds nothing open for 0.8.3.
- Breeze through the reader equals the preset; every preset, scheme, contrast and window state maps in
  all three connectors without an error (C10). The readers' test data reaches the connectors' tests through a private
  feature of the core, `__reader-cases = ["serde", "kde", "portal"]`, with one `#[doc(hidden)]` function that gives each
  case's name and its `Theme`: GNOME's, Windows' and macOS' from `reader/cases.rs`, and KDE's seven files in
  `native-theme/tests/fixtures/kde/`, with N5's second scheme later. The data has private types, so the other ways are a
  second copy of it or a published type for it. The feature is in no README. It builds alone (`check_features.sh`) and with
  all features on docs.rs's three targets.
- The second comparison has no difference that no closed row or `[toolkit]` entry explains, and each
  `[toolkit]` entry has its trial.
- The snapshots of the other six presets changed only where a row says so.
- The full release check, the asset run and CI are green.
- CHANGELOG, release notes and README name what moves in layouts, how many of KDE's values have no
  source, and that GNOME, Windows and macOS follow in 0.8.4, iOS and Material in 0.8.5.

*As built (checked 2026-12-26):* the private feature is built as written (`487f513f4`; `native-theme/Cargo.toml`,
`reader_cases()` in `reader/cases.rs`, `check_features.sh` builds every feature alone; eleven files in
`native-theme/tests/fixtures/kde/` at core `80c50b6d6`; which of them, if any, is N5's second scheme was not
established here). The other items are the close-out's and are not reached yet.

*As built (checked 2026-12-28, `496a39f72`):* `check_known_errors.py --version 0.8.3` finds nothing open (`4205c16bc`,
2026-12-28): what the lanes built is closed, what was older than 0.8.3 is `[error 0.8.4]` or `[measure 0.8.4]` by the
scope ruling of 2026-12-27, which `docs/todo.md` records per entry. The second comparison is not made (§6). The
merge's first gate run (`--commit`) was red; its fix round M1 left one test failing, egui's
`the_basic_tool_buttons_are_one_size` in the build without default features, and the regression reviews of 2026-12-28
found must-fixes in the core (§2.2), in egui's drop-down list and, for gpui, a CHANGELOG entry missing for its colours
of design run 7. After `496a39f72`, to `d405c5aef` (rounds M2 and M3 and the integration fixes): the tool buttons'
sizes behind the failing test were decided (`812639a67`; the egui part, E4's *As built*), the core's must-fix fixed
(`7e6a55ec3`, §2.2), egui's drop-down list restored where the theme states no list (`444d608b8`, `0912dff6a`), and
the CHANGELOG's final 0.8.3 section committed with gpui's entry for those colours (`9cc1990dd`), still headed
unreleased. The version is 0.8.3 (`ca19958c5`), and `d405c5aef` records the comparing test green at it. The
compatibility run, the full release check, the asset run, CI on the release commit and the release are still to come.
