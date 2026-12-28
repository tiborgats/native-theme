# v0.8.3 (KDE): specification, the gpui lane

Status: written 2026-12-14, not yet approved. It belongs to [todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md) ("the
shared part"), which holds the scope, the rules, the model's additions and the test of the shadows. The rows are those
of [backlog.md](../todo_v0.8.3_correct-values-facts/backlog.md), [limits.md](../todo_v0.8.3_correct-values-facts/limits.md)
(`L` and the row's line) and [exceptions.md](../todo_v0.8.3_correct-values-facts/exceptions.md); `K` and `S` rows are
[kde-more.md](../todo_v0.8.3_correct-values-facts/kde-more.md)'s.
Approved with the plan on 2026-12-15 at 11:17 (the ledger). Built on `v0.8.3-gpui` from 2026-12-15: GPUI Kit 1.0.0's move
first (`c120cb0c2`, U1a), T0 with G1's first step (`46351300f`), and every unit G1 to G18 in commits that name it on
2026-12-15 and 2026-12-16, partly by a second builder on `v0.8.3-gpui-b` (all of it in the lane, the branch's head `f42dd2b5c`, 2026-12-22); then
rounds 1 to 35, from 2026-12-21, on the rows measured during the build and the datums decided after the units. Not
finished. Checked on 2026-12-26 against gpui `aa06b84a6`, with core `80c50b6d6` for the model: every public item the
units name in the crate (`PartFrame`, `FrameParts`, `FrameLook`, `shadows_of`, `stroke_sides_of`, `Mark`, `Tooltip`,
`dropped_shadows`, `Button`, `ButtonIcon`, `Link`, `root_text`, `inline_code`, `TextField`, `splitter_handle`,
`splitter_reserve`, `h_resizable`, `DockSkin`, `ScrollBar`, `ScrollBars`, `scroll_area`, `WheelChain`, `ListRow`,
`TableParts`, `DropDown`, `ColorField`, `EditableDropDown`, `Menu`, `MenuBar`, `ContextMenuExt`, `Expander`,
`WidgetIcons`, `Dialog`, `Toast`, `Pagination`, `Slider::ticks`, `TickSide`, `Spinner`, `set_motion_preference`,
`hosted_tooltip`, the widgets of G17, `highlight_style_of`) was found in it; of the names in backticks, those not found
are gpui-component's, gpui-base's and gpui's own. Then rounds 36 to 37k, the last on 2026-12-28 (`ffa7e8500`), with
which the lane converged; merged into `v0.8.3-merge` (`99ce3145c`) and fixed there by the merge's round M1
(`496a39f72`). Checked again on 2026-12-28 against `496a39f72`: the items named above are all still in the crate
(`inline_code` and `highlight_style_of` crate-private), the lane's rows against `docs/todo.md` there, the moves to
0.8.4 by the triage of 2026-12-27 (scope ruling: 0.8.3 fixes only defects it introduced) and the reviews of the merge.
What the build did otherwise than written is marked *As built*.

*As built, beyond the units:* the rounds drew the model's later fields (the shared part's §2.6, *As built*) and the
orchestrator's rulings, which this document does not list. Ruling R-1 (`prep/rounds-1225b.md`) is built: the tab
bar's scroll arrows, where the theme states no mark, are the chosen set's `NavBack` and `NavForward` through
`icons::icon_name` (`widgets/tab_bar/scroll.rs`). Ruling R-5 there, that a frame's round corner is drawn right on
official GPUI and "engine limit" is not accepted, is not built at the head checked: `widgets::ViewFrame` still moves
its view in from the corners on official GPUI and calls that an engine limit, and round 35 (`8b748d791`, 2026-12-26)
kept it so with a test. Of the later datums, `tooltip.dismissal`, `toolbar.layout` and `window.tools_area()` are read
by no library source of the crate at the head checked.

*As built, at `496a39f72`:* R-5 was built later for a view told what lies round it: `ViewFrame::ground(colour)`
(`7265c8974`, 2026-12-26) lays the view at its full inner width on official GPUI too and draws the round corners again
over it; without a ground the view is still moved in, as the `[toolkit]` entry "official GPUI clips to a rectangle
only" records. Design run 7 (`6900485bd`, `c43ff62bd`, 2026-12-16) made the colours the connector used to make up
itself (`muted`, `magenta`, `cyan`, `chart_1` to `chart_5`, an unstated `overlay`) gpui-component's own under every
preset; the regression review of 2026-12-28 found no CHANGELOG entry for it at `496a39f72`, and the final CHANGELOG
section has one (`9cc1990dd`). The later datums read by none of the crate's library sources are the same three, and
`timings.tab_slide` (core round 83). The merge's round M1 found the showcase's page row drawn with the Document tab
variant where iced's and egui's take `tab.bar(NONE)` (a parity difference, open at `496a39f72`). Fixed after it
(`1397d1d50`, round M2): the page row's `widgets::TabBar` stands over its pages framed (`TabPages::Framed`) and reads
`tab.bar(NONE)`.

**What was read.** The connector as it is on this day, and gpui-component 0.13.0, gpui-base 0.13.0, gpui-pre 0.3.16
and gpui-pre-wgpu 0.3.16. Below, *component*, *base* and *gpui* name the first three. Nothing was built or run: every
means is read from the source, and what reading could not settle stands under *Open*. Of GPUI Fast 0.1.22 only the
signatures of the calls that name it were read; each unit is tested on both engines.

**Built on GPUI Kit 1.0.0.** On 2026-12-14 the maintainer put GPUI Kit 1.0.0 into 0.8.3
([its rationale](todo_v0.8.3_gpui-kit-1.0.0-rationale.md)); the move is this lane's first work, so every unit below is
built on gpui-component, gpui-base and gpui-kit 1.0.0, official gpui 0.3.0 and GPUI Fast 0.1.23, and cites them. Every
place a unit names was read again at 1.0.0 (`facts-backlog-and-versions.md`, part 3, in the move's record): moved or
unchanged, but for G3, G6, G12, G13 and G18, whose text below was corrected on 2026-12-15 (the move's rationale, M9).
*As built:* the lane moved to GPUI Kit 1.1.0 on 2026-12-26 (`47bb69536`: gpui-kit, gpui-component and gpui-base at
1.1.0 as floors, GPUI Fast 0.1.24), and 1.1.0 is the only version 0.8.3 supports (the maintainer, 2026-12-27 13:03, the
ledger: the lane does not build on 1.0.0). 1.1.0's new widgets are not shown in 0.8.3: their showcase work (writer
w12) came in with a merge that was reverted (`0ba47bd20`), and is 0.8.4's by the same ruling; no `docs/todo.md` entry
names it at `496a39f72`. Since `14640a570` the entry "GPUI Kit 1.1.0's new variants and parts" (`[error 0.8.4]`) names
them.

**What holds for every unit.**

- A part that answers the pointer is drawn by G1's `PartFrame` with its three looks; no unit picks a look in another
  way.
- The widget that draws a part obeys its `transition`, in its own unit. Under `App::reduce_motion` nothing moves,
  whatever the theme states: base's transitions then finish at once (`motion.rs`, `ReducedMotion::Finish`, the
  default).

- A widget of ours is drawn from the installed theme, and without one falls back to component's, as
  `widgets::Checkbox` does today. Each gets a `…Look` type with `of(&ResolvedTheme, …) -> Mapped<Self>`, as the others
  have.
- Much of what is needed stands in the showcase already (`examples/showcase-gpui/demo.rs`: `MenuBar`, `MenuLook`,
  `SegmentedLook`, `resize_handles`, `combo_surface`, `ListRow`). It moves into the crate and the showcase uses the
  crate's; no second copy stays.
- The unit that ends a row also removes its line from the README's *Limits* and corrects the Widget Info that named it. Its
  report names the row's line in ROADMAP's *Upstream receivers* and its `[parity]` exception in
  `docs/showcase-exceptions.toml`; the plan's D1 removes both.
- Not used: a theme token changed only while one widget is built. `App::global_mut` queues the global's observers at
  every write (gpui `app.rs`), so an application that repaints on a theme change would repaint for ever.

## Units

| unit | what | size | waits for |
|---|---|---|---|
| G1 | the box of a part: fill, lines per side, shadows, looks; the marks; the tooltip's panel | L | nothing |
| G2 | small corrections | M | G1's first step, which works in the same file; `StatusForeground(…)` for 1005 alone |
| G3 | button | L | G1; `toolbar.button_takes_focus` for 2214 alone |
| G4 | text fields | M | G1; `marks.arrow` for the number field, `colors.spelling_error` |
| G5 | splitter, dock, settings | M | nothing |
| G6 | scroll bar, its room, the wheel | M | nothing; `layout.overscroll` and `scroll_chaining` for the last step |
| G7 | list rows and tables | M | G1, G6; `list.grid_shown`, `alternate_rows`, `ascending_arrow_up`, `marks.arrow` |
| G8 | drop-downs | L | G1, G6, G7; `combo_box.list`, `row_padding`, `max_rows`, `marks.arrow` |
| G9 | menu, menu bar, context menu | L | G1, G3, G4, G6, G14; `menu.submenu_arrow`, `submenu_offset`, `section_label`, `check_style`, `check_column`, the separator's margins, `marks` |
| G10 | expander | S | G1; `marks.arrow`; KDE D9, D24 |
| G11 | icons | L | nothing; `IconColors` (shared §3.4) for 493 alone |
| G12 | dialog, sheet, toast, flat buttons inside component's widgets | L | G1, G3, G4, G6, G8; `dialog.placement`, `entrance_*`, `button_icons`, `header_padding`, `footer_padding`, `area_line`, `close_button`, `window_margin`, `width_from_content`, `exit_transition`, `calendar` |
| G13 | segmented control | M | G1; KDE's values K18 to K35, `segment_gap` |
| G14 | check box, radio, switch, slider, progress bar, spinner | M | G1; `marks`, `SpinnerKind`, `spinner.room`, `indeterminate_stripes`; `spinner.fade` for the spinner's fade alone |
| G15 | durations and the tooltip's timing | M | G3, G9, G12, G13, G14; shared §2.5, `tooltip.glides`, the panels' `exit_transition`, `Timing::QuartOut`, `tooltip_hide_per_char` |
| G16 | window and font rendering | M | nothing; the reader's `typography.rendering`; the window's states (K105 to K107) and a trial for 3077 |
| G17 | group box, message, tag, badge, breadcrumb, the sidebar's width | M | G1, G3, G11; the five widgets of shared §2.7 (the plan's N10), `sidebar.width` |
| G18 | differences laid to the toolkit | M | G1, G14; `TextStyle::centre_baseline` for its item 4 alone |

**The order** is the plan's (§2, batches).

Where a second builder takes units of this lane (the plan, §2), they still meet in `widgets/mod.rs`, `mapping/builders.rs`
and the showcase's `demo.rs`, in a few places each; the one merged later adjusts. G16, G12 and G15 all change `apply` in
`lib.rs`, so they are built in this order.

### G1. The box of a part

Ends 3290 (but the dialog, G12), 5936, L26, L28, L168 (but the dialog), and the drawing half of 2254.

#### G1, first step

The plan's T0: merged before KDE's corrected values are, as some of these stop the connector today (C10).

- **A line on one edge** (S2, KDE's status bar) makes the whole theme fail. component draws both lines on that edge
  already (`status_bar.rs`, `sidebar/mod.rs`); only their colour is ours. `status_bar_border` and `sidebar_border`
  read the stated side of a per-side stroke. A builder that meets such a line on another part leaves component's own
  line there until a `PartFrame` draws the part. Our own widgets (check box, radio, switch, slider, progress bar,
  tab bar) draw the stated sides at once, one thin quad per stated side, as "The lines" below says.
- **A missing least width** (KDE U79; `button.body`, `combo_box.field`) makes the builder fail. It sets no least width
  then, and component's own holds.
- **A stated tooltip shadow** makes `geometry::tooltip` fail. It takes the list of `shadows_of` (below), which is
  built in this step, on the mapping side, which is built without the `widgets` feature.
- Every other read that can fail the theme or a builder gets component's own value where the theme states none.

**Test:** every preset in every scheme, contrast and window state, and every reader's test data, through `to_theme`,
every builder and every `…Look::of`; it fails at the first `Unmapped` and names it. No preset of today holds the values
this step is for, so it also maps each preset patched with them: a line on one edge of every part, no least width, and
a shadow of two layers on every panel and the tooltip.

#### The rest

The shadow test comes first (the plan's T1; *Open* 10). Built, in new files `widgets/frame.rs`, `widgets/mark.rs` and
`widgets/tooltip.rs`:

```rust
/// A part's looks: at `state`, and with HOVER and with PRESSED added to it.
pub struct FrameParts { pub rest: PartStyle, pub hovered: PartStyle, pub pressed: PartStyle }
impl FrameParts {
    pub fn of(state: WidgetState, part: impl Fn(WidgetState) -> PartStyle) -> Self;
}
/// A box drawn as its part states it; the content is its child.
pub struct PartFrame { /* … */ }
impl PartFrame {
    /// One look, for a part that does not answer the pointer by itself.
    pub fn new(part: &PartStyle, home: &'static str) -> Mapped<Self>;
    /// Three looks, picked when it is painted.
    pub fn answering(id: impl Into<ElementId>, parts: &FrameParts, home: &'static str) -> Mapped<Self>;
    /// Fades in by the part's `transition` when it is first drawn: a panel.
    pub fn appearing(self, id: impl Into<ElementId>) -> Self;
}
/// Which of the three looks it shows in this frame; asked while painting.
pub enum FrameLook { Rest, Hovered, Pressed }               // PartFrame::look(&self, &Window) -> FrameLook
/// `part`'s shadow layers as gpui takes them, the back one first. `None`: the theme says nothing (`SHADOWS`
/// unset), the toolkit's own stays. Empty: the theme states that there is none (the bit set, no list).
pub fn shadows_of(part: &PartStyle) -> Option<Vec<BoxShadow>>;
/// `part`'s stroke side by side, top, right, bottom, left.
pub fn stroke_sides_of(part: &PartStyle, home: &'static str) -> Mapped<[Option<(Hsla, f32)>; 4]>;
/// A `MarkShape` in a square of `size`, its strokes `stroke` wide.
pub struct Mark { /* … */ }
impl Mark {
    pub fn new(shape: &MarkShape, size: Pixels, stroke: Pixels, colour: Hsla) -> Self;
    pub fn in_text_colour(shape: &MarkShape, size: Pixels, stroke: Pixels) -> Self;   // painted in the text colour of where it stands
    pub fn pointing(self, to: Placement) -> Self;           // an arrow; as stated it points down (base's Placement)
}
/// `tooltip.panel` in a `PartFrame` with `tooltip.text` in it, for gpui's `.tooltip()`; it has no timing.
pub struct Tooltip { /* … */ }                              // Tooltip::new(text)
```

**Which look.** `PartFrame` lays a hitbox over its own bounds (`Window::insert_hitbox`), which blocks nothing, and
picks when it is painted: pressed from a press on it until the button is up, else hovered (`Hitbox::is_hovered`), else
at rest. Like gpui's `div` it listens for the pointer's move, press and release, and has its view drawn again only
when the look changes (`elements/div.rs`). base's `hover` and `active` styles refine the control's own box; they reach
neither the shadows nor a line per side. They carry what the frame does not draw, the colour of label and icon.
Disabled, checked, open and focused are known to the widget, which gives them as `state`. A widget that moves its
highlight itself, as the menu does, uses `new`.

**Between two looks** the colours are mixed over the new look's `transition` through base's `TransitionState`
(`motion.rs`); with 0 ms or none stated the look changes at once. `appearing` uses base's `Presence` as an opacity: the
shadow fades with the panel, and as it is cut out under the box it never shows through.

The frame reads `shadows`, `fill`, `stroke` with its `align`, `corners` and `opacity`, and paints from the back to the
front:

1. **Outer shadows**, as a mesh of quads, one colour each, computed per device pixel (`frame/mesh.rs`):
   `Window::paint_drop_shadows` missed the shadow test, by up to 4.58 steps at the corners and 26.17 for K8's layer
   with no blur (Open 10), so it is not used. Each layer's box is the part's grown by its spread, its corners grown
   as CSS §6.1.1, moved by its offset, blurred by a Gaussian of half its `blur`; the layers are laid from the back
   to the front, the model's list turned round. A pixel inside the part gets nothing; one its edge crosses, which
   the box covers by a share `c`, holds the shadow times `1 − c`, or `(1 − c) / (1 − c·f)` under a fill of alpha
   `f` below 1, and the whole shadow under an opaque fill (iced's painter's rule). The mesh is a nine-slice
   as iced's (four corners and four strips, cut by the part's radii and each layer's grown radius and reach, built on
   the least box whose strips are one pixel long, keyed by the look and the edges' phases on a 1/1024 grid, never the
   size, and the fill's alpha on 1/255 steps); where the box is too small for strips, only the pixels within the
   window's content mask are computed. A mesh whose tables and patches pass 8 MiB (iced's budget) is not built; the
   meshes kept between frames are at most 8 MiB, those of frames before the last dropped first, the last frame's
   next, the frame's own never. A part whose shadow numbers are not finite or whose mesh passes the bound round an
   empty box at scale 1 is `Unmapped`; one that passes it while painting is drawn without its outer shadows and named
   by `widgets::dropped_shadows() -> Vec<Unmapped>`. K11 to K13 are
   tested at the shared part's fitted blurs (S §4: 4.2, 5.1, 10.7).
2. **The fill**, a shape of its own on the box inset by 0, half or the whole line's width, as the line's `align` says
   (L26; design run 13), its corners' radii less by the same; the line then lies over it as stated, in no computed
   colour, inside the box at every alignment. A line narrower than a device pixel is one device pixel at its alpha
   times its share. Where a toolkit's own widget draws the part, the contract's border colour, and the limit is
   recorded.
3. **The lines**. One colour on all sides: gpui's border. Otherwise one thin quad per stated side, which is what L28
   lacks; beside a round corner, sides of different colours are drawn as `Stroke::prevailing` where it reduces to
   one line (§10, rule 2: windows-11's `button.body`, as 0.8.2 drew it), and stay `Unmapped` where it does not; each
   side's own colour at a round corner is 0.8.4's (L27).
4. **Inner shadows**, through `Window::paint_inset_shadows`, whose corners follow the spread already.

On component's own surfaces `shadows_of` goes into the refinement, where the caller's style comes last: `Popover`,
`HoverCard`, `Tooltip`, `GroupBox` and the sheet. `geometry::popover` and `geometry::tooltip` set it. Where one layer
has a spread and round corners (KDE's menu and tooltip, -2) the list alone rounds the corners by 2 px too much; our
own `Tooltip` has no such error, as a `PartFrame` draws it (K1 to K3).

**Marks.** `Lines` are drawn by gpui's `PathBuilder::stroke` through the points scaled to `size`: round ends are
discs, as `stroked_check` draws them today; square ends are the line made longer by half its width, the corner mitred.
`Boxes` are quads. From right to left the arrow to the side is mirrored. The caller gives size, stroke and colour from
its part's `IconStyle`; an arrow without a part of its own takes `combo_box.chevron`'s size and stroke, and its colour
from the toolkit's widget (shared §2.4, §2.6). Where the theme has no shape, the caller keeps the toolkit's glyph.
`Mark` is public: an application's own tree rows draw their arrow with it.

**Decided.** A painter of our own and not only gpui's list of shadows: the list can neither cut the box out nor round
a spread layer's corners. KDE's `window_active: false` (backlog 604) needs nothing here: the connector draws the theme
it is given. The README does not say yet that an application applies the inactive one itself; it gets that sentence.

**Tests.** The shared part's shadow test, read back through `gpui_platform::current_headless_renderer` (feature
`test-support`); two layers of different colours, the first in front; a part that states no shadow, and one that states
that there is none; a scene test for the order and for the four sides; L26 with windows-11's `button.body`; the look at
rest, hovered, pressed and after the release, and the colour after half of a stated `transition`; the painted points of
each mark at scale 1 and 2. A pixel test without a GPU adapter fails, but where `NT_NO_GPU=1` says the machine has
none: CI sets it in the step that runs the gpui tests, and the test is skipped, saying why. `check_release.sh` never
sets it.

*As built (checked 2026-12-28, `496a39f72`):* the connector's part of L26 and L28 is built and tested in `PartFrame`;
gpui-component's own widgets keep the fill under a translucent line and their own one-side lines (status bar, side
bar, tool bar), as at v0.8.2, and 3290's rest is `Theme::shadow`, which only gpui-component's own widgets read. The
three entries are `[error 0.8.4]` (retagged 2026-12-27: L26 and L28 older than 0.8.3, 3290 an upstream candidate).

### G2. Small corrections

Ends 1005, 3334, 4130, 5194, 5420, 5481, L171.

- **1005:** KDE writes no text on a solid status colour (K121). Where `states(StatusForeground(kind))` says `false`,
  that kind's of `danger_foreground`, `warning_foreground`, `success_foreground`, `info_foreground` and of the four
  `button_…_foreground` is the crate's default (`RequiredValue::DEFAULT_*`, shared §2.1), which the field holds:
  component's own colour is the pair of component's own fill and reads 1.04 to 1.48 to 1 on KDE's in the dark
  scheme. Where a theme states
  them they are the text *on* the fill, and a test says so. Messages, tags and badges put no text on the fill (G17).
- **3334:** `widgets::Link::new(id)`, with `href`, `on_click`, `disabled`, on base's `Link` (`link.rs`), which has a
  focus handle and a role, where component's has neither. Label and underline from `link.label(state)`, states NONE,
  HOVER, PRESSED, DISABLED. base's opens nothing by itself, so `href` also installs `open_with` with `App::open_url`,
  which is what component's does. It is a Tab stop, so it draws our `FocusRing`. base's `Link` gives its focus handle to no one; ours reads the
  same keyed state (`Window::use_keyed_state` with the link's id, inside the id base's element pushes, its type's
  name: a view without an entity pushes it in gpui and GPUI Fast), and the ring's test guards that key.
- **4130:** `pub fn root_text(r: &ResolvedTheme) -> Mapped<StyleRefinement>`: the body's weight and slant, for `Root`,
  which is `Styled` and applies the caller's style last (base `root.rs`). The connector's root plugin applies it in `RootPlugin::style` at every render of a `Root`, so it follows a theme
  change in every window; the function is for an application that styles its `Root` itself.
- **5194:** `highlight_style_of` fills `status` from the roles: error, warning, info, success from `colors.*`
  (`standalone` where stated, else the fill), `deleted`, `modified`, `created` from error, warning, success; `hint`
  from the muted text, as no platform has a colour for it. Tints and borders are component's derivation from these colours: the built style leaves all ten unset, also those
  component's dark scheme states as fixed colours. The fields
  are private, so the style is built through its serialised form (`serde_json`, a dependency of the connector from now on) (`StatusColors` in `highlighter/registry.rs`). The
  entry feared a loss of contrast; by its own figures KDE's warning reads 2.30 on its tint where component's reaches
  2.27.
- **5420:** `Separator::vertical` takes `align_self: stretch` and no height, so that a row of any height gives it one.
  In a column it then has no height, as today; the doc says so.
- **5481:** `geometry::inline_code(r) -> Mapped<StyleRefinement>` for `TextView::inline_code_style`: the fill of a
  code block, component's `muted`, since both mark code and no platform states another. Nothing is stated for list
  markers and blockquotes; they stay the toolkit's.
- **L171:** see *Open* 1.

**Tests.** One per line: scene quads and text colours for the link, the address it opens by a click and by Enter, its
ring after Tab; the separator's height in three rows; the installed status colours.

### G3. Button

Ends 2214, 3108 (button), 3148, 3209, 3311 (button), 3370 (tooltip), 4261, 4734, 5369, L19, L33, L38 (button), L39,
and the buttons' part of L169 and L170.

Built, `widgets/button.rs`, on `gpui_base::Button` (`button.rs`), which brings activation, focus and the role and draws
nothing.

```rust
pub struct Button { /* … */ }
impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self;
    pub fn label(self, label: impl Into<SharedString>) -> Self;
    /// An icon at `button.icon`'s size; any element, so a many-coloured icon too.
    pub fn icon(self, icon: impl Into<ButtonIcon>) -> Self;
    pub fn variant(self, variant: ButtonVariant) -> Self;   // native-theme's: primary, flat, link, …
    pub fn default_button(self, default: bool) -> Self;
    pub fn toggled(self, on: bool) -> Self;                 // replaces component's Toggle
    pub fn toolbar(self) -> Self;                           // `toolbar.button*` instead of `button.*`
    pub fn disabled(self, disabled: bool) -> Self;
    pub fn loading(self, loading: bool) -> Self;
    pub fn tooltip(self, text: impl Into<SharedString>) -> Self;
    /// The name a screen reader gives it; a button with an icon alone has no other.
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self;
    pub fn on_click(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
    /// G9: the menu it opens under itself.
    pub fn menu(self, f: impl Fn(MenuBuilder) -> MenuBuilder + 'static) -> Self;
    pub fn tab_stop(self, stop: bool) -> Self;
}
```

`pub struct ButtonIcon { /* … */ }` with `From<IconName>`, `From<gpui_component::Icon>` (tinted by `button.icon(state)`,
at its size) and `From<AnyElement>` (drawn as it is, at that size).

- It reads `button.body`, `label`, `icon` (or `toolbar.button`, `button_label`, `button_icon`) at the state's query,
  `icon_text_gap`, `disabled_opacity`. `PartFrame::answering` draws the body, with CHECKED in its `state` where the
  button is down, so a checked button answers the pointer too (L33). The colours of label and icon go into base's
  `hover` and `active` styles.
- **For a screen reader:** `toggled` sets `aria_toggled`, which base's `Button` does not set by itself, and the
  tooltip's text is the description (`aria_description`); a button with no label and no `accessibility_label` takes it
  as its name instead, as component's does since 1.0.0 (`button/button.rs`, an icon-only button named by its tooltip).
- A primary, flat or link button has the line its own variant states, and none where it states none (4261).
  `geometry::button` keeps its meaning for a plain button; its doc names the widget for the others.
- The ring is `FocusRing`, the one the check box draws, its life `focus_seen`: it stays until the focus moves (5369).
  The trigger is the theme's.
- **Loading:** `widgets::Spinner` in the icon's place, the button at rest and inert, the whole at 0.8, component's own way
  (`button/button.rs`; 0.8.0 spec §10, rule 0a).
- The tooltip is G1's `Tooltip` in gpui's own `.tooltip()`, with `tooltip_show_delay`. G15 puts its timing in front of
  it and keeps this one for a window that has no host of ours.
- With `button_takes_focus` `Some(false)` a toolbar button gets `tab_stop(false)` and no focus at a press
  (`focusable(false)`).

**Decided.** One widget and not two: component's `Toggle` is a button that stays down, and Breeze draws it so. The
existing `variants::*` and `geometry::*` stay for applications that keep component's `Button`.

**Tests.** Every state of every variant against `button.body` in the scene, light and dark; a checked button hovered;
the ring after a click, a key and a pointer move; gap and icon size; disabled with an opacity; name, description and
toggled state in the accessibility tree, for a button with an icon alone too. Under adwaita and
windows-11 the same test runs, so that nothing there gets worse.

*As built (checked 2026-12-28, `496a39f72`):* `widgets::Button` and the tool bar's buttons carry these rows.
gpui-component's own `Button`, `Toggle` and their tooltips keep upstream's ring (3108), icon size class (3148),
pressed `accent` fill (3209), disabled rule (3311), tooltip style (3370), heights and gaps (4734) and
`is_focus_visible` (5369): those rests are `[error 0.8.4]`, upstream candidates not sent without the maintainer
(retagged 2026-12-27).

### G4. Text fields

Ends 789, 2502, 3040, 3089, 3108 (field), 3311 (field), 5432, L38 (field), exceptions 560, 769, 775, 797, 804.

Built, `widgets/text_field.rs`: a layer round component's field, not a field of our own.

```rust
impl TextField {
    pub fn input(state: &Entity<InputState>, input: Input) -> Self;
    pub fn area(state: &Entity<TextareaState>, area: Textarea) -> Self;
    pub fn number(state: &Entity<InputState>) -> Self;      // with `.min`, `.max` of the state
    pub fn decorations(self, decorations: Vec<TextDecoration>) -> Self;
    pub fn disabled(self, disabled: bool) -> Self;      // also read from the field's own state
    pub fn accessibility_label(self, label: impl Into<SharedString>) -> Self;   // the number field's name
    pub fn frames(r: &ResolvedTheme, area: bool) -> bool;   // whether the theme's part frames the field
}
```

- **Frame:** the surface under the field the showcase draws (`input_surface`), through `PartFrame::answering`, at
  rest, focused and disabled, each with its hovered look; the field itself gets `bordered(false)` and
  `focus_bordered(false)` (component `input/input.rs`), and our `FocusRing` goes round it.
- **Colours of the text:** the editor's style is a public setter, `InputBaseState::set_editor_style` (base
  `input/base/state.rs`), which component calls in `Input::render`. A `canvas` laid before the field in the same box
  sets it once more while it is prepainted: after `Input::render`, which runs at layout, and before the text is
  shaped, which the text element does in its own prepaint. It neither notifies nor repaints. So the placeholder takes
  `input.placeholder` (3089), the caret `colors.caret`.
- **Selected text:** `InputBaseState::set_decorations` (base `input/editor/decorations.rs`) takes a colour for a range
  of text. The layer observes the state and keeps one decoration over `selected_range()`, in
  `colors.text_selection.foreground`. An application's own decorations go through `TextField::decorations`, since the state
  holds one list.
- **Disabled text:** base halves the text's alpha (`element.rs`, `TextElement::prepaint`), and component fades a
  prefix and a suffix by half in their own boxes. The layer hands them twice the stated alpha; `Hsla::opacity`
  multiplies without a limit, so exactly the stated one is left. No colour has to be solved for the ground, and none
  can fall out of range. A stated `disabled_opacity` fades the whole field once, an element opacity on the box round
  it, which reaches every quad, glyph and path inside, component's buttons too.
- **Text area:** `with_size(Size::XSmall)` pads the editor by 4 and 0 (component `sizing.rs`); `text_area_from` counts
  from these and adds the rest outside: KDE's 5 is exact. GNOME's 0 would need less than 4 and is 0.8.4's.
- **Number field:** base's `NumberInput` with `decrement_button` and `increment_button`, with `controls_right()`, the
  two buttons in a column at the trailing end, up above down, as Breeze lays them (`spinBoxSubControlRect`) and as the
  showcase does today; `TextField` places the two buttons itself, out of base's flow at the trailing end, as base
  lays its column in a row it does not mirror, so right to left the column stands at the left. We letter them: G1's `Mark` with `marks.arrow` (K46), in `input.step_arrow`'s colour at the
  button's state (hovered, pressed, and `DISABLED` at a bound; the field's text colour where it states none), at its
  size and stroke (`combo_box.chevron`'s where unstated), through `Mark::in_text_colour`: base sets a button's
  `disabled` after the decorator, and the button's own disabled style picks the colour. The column stands where
  `input.step_column` places it; where it is unstated, component's `min_w_8` for each button.
- **Misspelled word** (2502): base's 1 px wave has Qt's shape (K95). Its colour is
  `InputEditorStyle::diagnostics.error`, which the `canvas` sets to `colors.spelling_error` (K96), and to the error
  role's where the theme states none. In a code editor the same value marks a program's errors; there it stays the
  error role's.

**Decided.** A layer and not a text field of our own on base: the layer reaches every colour the rows name, and
component's field brings its tokens, overlays, lists, menus and paste with it.

**Tests.** Read back the colours of the glyphs: placeholder, selected, disabled, light and dark, under kde-breeze,
windows-11 and macos-tahoe; the text area's text 6 in from the frame's outer edge across and down (the 1 px line and
the stated 5), through `TextField::area` and through a `Textarea` sized `Size::XSmall`; a disabled field's prefix; the
step arrows at a bound: these on GPUI Fast alone, whose scene hands glyphs and paths to a test (official GPUI hands
quads and underlines only). On both engines: the ring at a click and a key; the step column's place; a misspelled
word's wave in the spelling colour; the selection's decoration kept beside the application's.

*As built:* besides `TextField::number` over base's `NumberInput`, a number field of the crate's own:
`NumberFieldState` and `TextField::number_field` (`widgets/number_field.rs`; `e282ec4fc`, 2026-12-22), which judges
typed text as KDE's `QSpinBox` and `QDoubleSpinBox` do (K243 and the validator rows).

*As built (checked 2026-12-28, `496a39f72`):* kde-breeze's text area is built (6 in across and down, `TextField::area`
at `Size::XSmall`, gpui round 26); adwaita's 0 across (789, exceptions 560, 797, 804) is 0.8.4's preset. Without
`widgets`, gpui-component's own `Input` keeps its placeholder colour (3089), the halved disabled text (exceptions
769), its ring (3108, exceptions 775), its disabled rule (3311) and no selected-text colour (3040). These entries are
`[error 0.8.4]` (retagged 2026-12-27, older than 0.8.3 or upstream candidates).

### G5. Splitter, dock, settings

Ends 5523, 5573, L18, the resize handle of 4718 and L169.

- `pub fn splitter_handle() -> ResizeHandleRenderer` in `widgets/splitter.rs`, from the showcase's `resize_handles`,
  without its counting of handles: `splitter.handle(NONE, HOVER, PRESSED)` and `divider_width`, for
  `ResizablePanelGroup::with_handle_appearance` (base `resizable/panel.rs`) and `ResizeHandle::with_appearance`. `pub
  fn splitter_reserve(r) -> Option<Pixels>` goes with it. Beside them `widgets::h_resizable` and `v_resizable`, which
  install it.
- **Dock:** `widgets::DockSkin::new(inner: Rc<DockSkin>)` implements base's public `DockAreaRenderer`, hands every
  hook to component's skin and answers `render_split_handle` with our renderer. The line at a dock's outer edge is
  drawn inside component's `render_dock`; see *Open* 2.
- **Settings:** *Open* 2.

**Decided.** Wrap component's skin and not write one: all its hooks but these two are right as they are.

**Tests.** A group's line has the theme's width and colour at rest, hovered and dragged; the dock's split too; a test
names every hook of `DockAreaRenderer`, so that a new one is noticed at an upgrade.

*As built (checked 2026-12-28, `496a39f72`):* the dock's splits take the theme's line (gpui round 26, test
`the_docks_split_has_the_themes_line`). `Settings`' divider and the dock's outer edge need a setter upstream (5523;
*Open* 2's trial, `32ea1e597`), and gpui-component's own widgets keep their inner geometry (4718): both
`[error 0.8.4]`, upstream candidates (retagged 2026-12-27).

### G6. Scroll bar, its room, the wheel

Ends 1999, 3266, 3387 (the parts not in G9 and G12), 3813, 4741, L43, and the bar's half of 3499 and L25.

- **3813:** `ScrollbarGeometry::thumb_radius` reads `scrollbar.thumb`'s corners; the layout's radius only where they
  are unstated.
- `widgets::ScrollBar::vertical(&handle)`, `::horizontal(&handle)`, over base's public `ScrollbarHandle`: track, its
  line on the inner edge (`scrollbar.track`'s stroke), handle at its full share of the track (3266), its looks for
  hovered, hovered within the bar, pressed, and for a view with and without the focus (`.focused(bool)`). Base's bar
  has one inset for both directions, no line of this kind and no such state (`scrollbar.rs`, `ThumbGeometry`,
  `ScrollbarStyles`), so a setting does not do it. An auto-hiding bar keeps `ScrollbarMode`. A press on the track
  moves the handle's middle to the press, as base does, and then holds the handle: the drag goes on and the handle is
  drawn pressed (`QScrollBar::mousePressEvent`; KStyle's `SH_ScrollBar_LeftClickAbsolutePosition`).
- It is used where component lets its own be switched off: `DataTable::scrollbar_visible(false, false)` with the
  public `vertical_scroll_handle` and `horizontal_scroll_handle` of `TableState` (this ends the 16 px box),
  `List::scrollbar_visible`, `MessageScroller::scrollbar`, the code editor through `set_scrollbar_renderer`. The bars
  round such content are placed by `widgets::ScrollBars::new(id, content)` with `.vertical(&handle)`,
  `.horizontal(&handle)`, `.focused(bool)` and `.mode(ScrollbarMode)`; any area of an application is
  `widgets::scroll_area(id, &handle, content)`, a builder with `.axis`, `.focused` and `.mode`,
  which is a `div` tracking the handle inside `ScrollBars` and base's `ScrollBounce`.
- **Where a bar stands** (Qt: `layoutChildren_helper`). Where the bar does not float, `ScrollBars` gives it a strip
  beside the content, the vertical one over the whole height, a table's header included, the horizontal one below up
  to it, each only while its handle has something to scroll; the content is laid out smaller by the strip, which is
  the bar's room there. Where the bar floats, it lies over its handle's viewport, for a table the rows below the
  header.
- **Room for it:** `geometry::scrollbar_gutter` on the rows or the content we or the application pass, where the bar
  does not float and component draws the bar; `ScrollBars` makes the room itself: sheet, sidebar, message scroller,
  tree, settings groups (the showcase does the last two). A command palette's rows take it through
  `CommandItem::child`.
- **4741:** in Qt Widgets the wheel goes on to the page at an area's end, and at once where the area has nothing to
  scroll (K127). Since 1.0.0 base passes the wheel to the surrounding scroll area at an area's end (#4441), as Qt
  does. `widgets::WheelChain::new(inner, child)` listens in the capture phase, where base moves the area that takes
  the wheel, and as base does, after its child's listeners: an area nested in an inner area at its end still scrolls,
  and the page's listener, which comes after, never has the wheel. Where `layout.scroll_chaining` is `Some(false)`, it
  stops the event where `inner` stands at its end in the event's direction, so the page does not move (whether it can
  stop base's claim is *Open* 14). Where it is `Some(true)` or unstated, it is only its child, and base's chain holds:
  base passes the wheel on at once where the area has nothing to scroll (measured:
  `an_inner_area_with_nothing_to_scroll_passes_the_wheel_on`), so nothing moves the area round it here. The wheel over
  a bar moves its handle and stops there only where the handle moved: at its end the page has it, as Qt's
  `QScrollBar::wheelEvent` ignores a wheel that moved nothing. Keyboard focus moved by Tab, the
  arrows, Home/End or the page keys now scrolls every base scroll area to show the control (#4759), with no way to turn
  it off; the tests below take it into account.
- **A faded edge** (`layout.scroll_edge_fade`, K91): component draws one nowhere but in `MessageScroller`, and there
  only where the application asks for it (`with_bottom_fade`). Nothing of ours asks for it.
- **L43:** right on KDE: base bounces on macOS, iOS and Android only, and KDE does not (K80). Where
  `layout.overscroll` is stated, the areas of ours pass it to `ScrollBounce::enabled`.

**Decided.** Component's `Command`, `Tree` and settings page cannot hide their bar. They keep base's, whose handle is
13 px too short on KDE; *Open* 3.

**Tests.** The handle's length against view / content for four ratios, on 21 and 12 px tracks; the line's side in both
directions and right to left; a table whose bar is 21 px; the wheel at an inner area's end moves the page, before it
does not; with `Some(false)` the page stays; unstated, base's chain moves it; a table's vertical bar starts at the
table's top beside the header where the bar does not float, and below the header where it floats; no strip while
nothing scrolls; a press on the track, then a move, drags the handle.

*As built (checked 2026-12-28, `496a39f72`):* `MessageScroller`, `Tree`, `Command` and `Settings` keep gpui-base's bar
over their content (3387; *Open* 3's trial, `32ea1e597`), and the bar's half of 3499, the four requests to GPUI Kit,
is unsent: both `[error 0.8.4]`, upstream candidates (retagged 2026-12-27).

### G7. List rows and tables

Ends 2530, L24 (rows and header), and the cell's half of 3499 and L25.

- `widgets::ListRow` from the showcase's: `list.row` and `list.highlight` at the state, through `PartFrame::answering`,
  with the outline, inset and corners, the label's colour, the alternate fill for a row marked `.alternate(true)`. It is
  `Selectable`, so it serves as a `ListDelegate`'s item.
- `widgets::TableParts`: `head_cell(col_ix, content)` (with `sorted`, `on_sort`, `paddings`), `row(…)`, `cell(…)`,
  `stripes()` for a `TableDelegate`'s `render_th`, `render_tr`, `render_td`: the header's fills hovered and pressed
  where the cell has an `on_sort`, as Qt shows them only on clickable sections; component's own sort control is not
  used, the columns are unsortable for it; `list.header_separator`, the sort arrow (K47: `marks.arrow` at
  `combo_box.chevron`'s size and stroke, `ascending_arrow_up`), a hovered row's outline. Grid lines where
  `list.grid_shown` is `Some(true)`, the right and lower edge of a cell in `list.grid_color`; stripes by
  `DataTable::stripe(parts.stripes())`, off unless stated true. KDE's answers are K75 and K76.
- **The selected cell's text:** component lays `table_active` over the cell (`table/state.rs`). `TableParts::cell`
  puts the content of the selected cell into a small element of our own, which paints it above that, in
  `list.item_label(SELECTED)`. It lays its child out in place, as gpui's `deferred` does, and in prepaint hands it to
  `Window::defer_draw` with `Some(window.content_mask())`: `deferred` itself passes no mask (`elements/deferred.rs`),
  and the text would run over the header and the fixed columns. A deferred element is drawn above everything in normal
  flow: above a bar that floats over the table, and above component's sheet and its scrim (`root.rs`, `sheet_layer`).
  *Open* 13's trial comes first; the deferred element is built only if it fails. So nothing is deferred while a sheet
  is open, component's (`WindowExt::has_active_sheet`) or ours (G12); see
  *Open* 13. The selected row keeps the platform's opaque colour.

**Tests.** The showcase's table and list under kde-breeze, all states; the glyphs of a selected cell are painted after
its fill, have the stated colour and end at the header and at a fixed column while the table scrolls; with
a sheet over the table none of them is painted above the sheet; grid on and off.

*As built (checked 2026-12-28, `496a39f72`):* the cell's half of 3499 is among the unsent requests (`[error 0.8.4]`,
upstream candidate). Beyond the unit's rows: gpui's tables, lists and trees select one row; Qt's selection modes
(K1172 to K1184, the Q77 and Q78 rows) are not built, the entry "gpui's tables, lists and trees select one row"
`[error 0.8.4]` (written, not compiled, on `v0.8.3-gpui-w14`).

### G8. Drop-downs

Ends 2254 (the combo box's shadow), 2461, 3055, 3108 (`Select`, `Combobox`), 3564, 4562, 4867, L24 (the open
drop-down), L38, L41, exception 831, the select's part of 3499, 4718, L169 and L170.

Built, `widgets/drop_down.rs`. The trigger is ours, with the role `ComboBox` and the keys of `QComboBox` (K185):
closed, Down and Page Down, Up, Alt+Up and Page Up, Home, End and a letter choose a row without opening the list, Space,
Alt+Down and F4 open it, and Enter goes on to the parent. base's headless `Select` and `Combobox` cannot carry that:
they know nothing of rows, and Up and Down only open the list (`select.rs`). component's `List` is the list in the
panel: scrolling to the row, groups, only the visible rows built, the search, Escape, the roles `List` and `ListItem`
with place and selection. Five of its keys are taken before it: Up and Down, which stop at the ends and pass over a
disabled row as `QListView::moveCursor` does, where component's wrap round; Home and End, which it lacks; and Enter,
which chooses, closes and goes on to the parent (K185), where component's keeps it. A press outside the panel closes
it and gives the trigger the focus back.

```rust
pub struct DropDownState<D: SearchableListDelegate> { /* selection, open, component's ListState */ }
impl<D> DropDownState<D> {
    pub fn new(delegate: D, selected: Vec<IndexPath>, window: &mut Window, cx: &mut Context<Self>) -> Self;
    pub fn selected_values(&self) -> Vec<<D::Item as SearchableListItem>::Value>;
}
impl<D> DropDown<D> {
    pub fn new(state: &Entity<DropDownState<D>>) -> Self;
    pub fn placeholder(self, text: impl Into<SharedString>) -> Self;
    pub fn searchable(self, on: bool) -> Self;
    pub fn multiple(self, on: bool) -> Self;
    pub fn highlight_matches(self, on: bool) -> Self;
    pub fn disabled(self, disabled: bool) -> Self;
    /// Runs after each choice the user makes, with all values that are chosen then.
    pub fn on_change(
        self, f: impl Fn(&[<D::Item as SearchableListItem>::Value], &mut Window, &mut App) + 'static,
    ) -> Self;
}
```

- **Trigger:** `combo_box.field(state)` in a `PartFrame::answering` (so also K7's line below),
  `combo_box.label(state)`, the placeholder in `input.placeholder`, the arrow `marks.arrow` at
  `combo_box.chevron(state)`'s size, colour and stroke, centred in `arrow_area_width` (K44, K45), our ring. Open and
  disabled from their own queries.
- **Panel:** `combo_box.list` in a `PartFrame`, the list laid in it at the part's padding from the line's inner edge.
  KDE's is -1 (K131): gpui has no negative padding, so the list is placed absolutely, 1 px further out, and as the
  frame paints its line before its child, a highlighted row lies over the line. Where a theme does not state the part,
  `popover.panel`, which is what component's list is drawn from today. Base's `Positioner` places it
  touching the trigger's edge (offset 0, below or above), as wide as the trigger less `combo_box.list`'s side margins:
  kde-breeze states -1, so the panel is 1 px wider at each side (measured 2026-12-15). It is at most `combo_box.max_rows` rows high (`List`'s `max_h`), then it scrolls; where that is unstated
  component's greatest height holds. It appears by the list's `transition` (`PartFrame::appearing`; K59).
- **Rows:** `List` is given a `ListDelegate` of ours, which draws a row from `combo_box.item` and
  `combo_box.item_label` where the theme states `item`, else G7's `ListRow`, and hands every question on to the
  application's `SearchableListDelegate`; component's own such adapter is private (`searchable_list/adapter.rs`). The
  choice is reported from its `confirm`, which refuses a disabled row; `ListEvent::Confirm` comes for such a row too.
  A row's text stands at `combo_box.row_padding` from the row's outer edge, and the row has no margin; where that is
  unstated, `list.row`'s own. Where `combo_box.item` is stated, K132 holds: the
  pointer moves the current row (`ListState::set_selected_index`), which is drawn as `combo_box.item(SELECTED)` with its
  text in `combo_box.item_label`'s colour, and a single choice has no check mark. A multiple choice marks its chosen
  rows with `marks.check` in the row's text colour.
- **Bar:** `scrollbar_visible(false)`, and G6's bar with its room on `ListState::scroll_handle`.
- **Above the trigger:** component keeps such a list at its first height while a search shortens it, through a private
  setting (`List::hold_items_height`). Ours measures the list when it opens and keeps that as its least height.
- The search field in the list is component's.
- **A match** (2461): K71 is a fill behind the text with the text in its own colour. `colors.find_highlight` exists
  and becomes the background of the matched letters. component's `highlight_matches` sets only a colour; `pub fn
  match_highlighted(text, query, cx) -> Div` does it right, for our rows (`DropDown::highlight_matches(true)`; off by
  default; no mark where `colors.find_highlight` is unstated) and for an application's
  `SearchableListItem::render_highlighted` and command rows. `highlight_matches(true)` on component's widgets keeps
  the text's colour; the README names the function.
- **Colour field** (4867): `widgets::ColorField` is KDE's `KColorCombo` (K133): the same trigger with the chosen
  colour as a box in the label's room, and the same panel with one row per colour the application gives, each a box in
  the row. The box's insets and radius are `combo_box.swatch`'s; unstated, the box fills its room. Its rows are the
  list's (`list.highlight`, `list.item_label`) at `swatch.highlight_margin`, `swatch.max_rows` of them; an optional
  custom row (`ColorChoice::custom`), its text the application's, `row_inset + text_inset` from the row's left in both
  directions and from its top, over its colour's box in `swatch.text_on` (K213, K214). Choosing it runs `on_custom`
  and changes nothing, and the Enter that chose it goes no further; `ColorFieldState::set_color` gives it a colour that
  is in no row, which the field shows and which new items keep. It belongs first, as KDE's; without an `on_custom` it is
  disabled until it has a colour. A disabled row takes the list's disabled text and highlight and is never current; a
  click on it changes nothing. A highlight gpui cannot draw makes the row component's, as a `ListRow`. It draws no picker: the application
  opens its own, and component's `ColorSelect` stays the kit's field with one in it, of which the showcase keeps a
  sample.
- **Editable:** `widgets::EditableDropDown::new(&state, &input)`, the editable `QComboBox` (design run 9, ruling 12):
  component's `Input` in `TextField`'s `input.field` frame, its trailing content the arrow's column at the line's inner
  edge, on the left from right to left (K45), the arrow `marks.arrow` in `combo_box.edit_chevron`'s colour (K160); the
  same panel, rows and state. A row chosen writes its title into the field. Its keys are K185's: Up, Down, Page Up and
  Page Down choose the row before or after without opening, Alt+Down and F4 open, Space, Home and End are the text's,
  Enter goes on to the parent. A press on the arrow opens the list and a second one closes it.

**Decided.** Not component's `Select` with a layer. `appearance(false)` would take away its frame and ring, and
`Combobox::render_trigger` gives the trigger's content away, but the list's surface is `popover_style` with a shadow
written after every style (`popover.rs`, `dropdown_popup`), so the list's shadow (K2) and padding and the row's outline
cannot be reached. Its delegates and items are kept: an application hands over the same data.

**Tests.** Every state of the trigger in both schemes; placeholder, title and arrow in their own colours, disabled
without a second fade; the arrow's column under kde-breeze (20) and windows-11 (38); the list's fill, line and shadow,
a highlighted row over the line at the list's edge, rows 30 high with the text 3 from the edge, ten rows of eleven, and under adwaita the popover's panel; Up,
Down, Enter and Escape, a disabled row, the row in view; `on_change` once for each choice, by key and by click;
search, several choices, the list above a trigger at the window's lower edge, as high while a search
shortens it; the arrow's column from right to left; the roles in the accessibility tree.

*As built (checked 2026-12-28, `496a39f72`):* `widgets::DropDown`, `ColorField` and `EditableDropDown` carry the
rows. gpui-component's own `Select`, `Combobox`, `ColorSelect` and `Checkbox` keep their trigger without a hover style
(3564), the muted arrow (exceptions 831), the ring (3108), their framing (4867), the label colour (3055) and their
inner geometry (4718): `[error 0.8.4]` (retagged 2026-12-27). The open list's rows all take `combo_box.row_padding`,
not kde-breeze's `first_row_padding` (the entry "egui and gpui: an open drop-down's rows all take
`combo_box.row_padding`", `[error 0.8.4]`), and are lettered in `list.item_label` where K862 rules out the list's
text (`[error 0.8.4] (KDE K862)`, older).

### G9. Menu, menu bar, context menu

Ends 2102, 3008, 3370 (menu), 3387 (menu), L22, L23, exceptions 189, 196, 203, 209, 221, 227, 236, 409, 474, the
menu's part of 3499, 4718, L169 and L170. The seven exceptions from 189 to 236 come from the room round a separator;
they end only with its margins stated (K86, K87), and for `kde-breeze`.

Built, `widgets/menu.rs`. base has no menu, only `Positioner`, `Popup` and the key bindings' actions; the showcase's
`MenuBar` is the start.

```rust
pub struct Menu { /* an entity: rows, highlighted row, open submenu */ }
impl Menu {
    pub fn build(window: &mut Window, cx: &mut App, f: impl FnOnce(MenuBuilder) -> MenuBuilder) -> Entity<Self>;
}
impl MenuBuilder {
    pub fn action(self, label: impl Into<SharedString>, action: Box<dyn Action>) -> Self;
    pub fn item(self, item: MenuItem) -> Self;       // icon, checked, radio, disabled, danger, on_click
    pub fn separator(self) -> Self;
    pub fn section(self, label: impl Into<SharedString>) -> Self;   // a heading
    pub fn submenu(self, label: impl Into<SharedString>, f: impl Fn(MenuBuilder) -> MenuBuilder + 'static) -> Self;
}
pub struct MenuBar;   // MenuBar::new(menus: Vec<gpui::Menu>, cx) -> Entity<Self>; of(menus, cx) -> Self; menu(title, f: impl Fn(MenuBuilder) -> MenuBuilder); unfilled() where the row it stands in draws the fill
pub struct InputMenuLabels;   // Default (English), a method per label, set_global(cx, labels)
pub trait ContextMenuExt { fn native_context_menu(self, f: …) -> …; }   // on any element
impl Button { pub fn menu(self, menu: …) -> Self; }  // opens under the button
```

- **Panel:** `menu.panel`'s fill, padding, corners, stroke and shadows (2102: the popover's only where the menu states
  none); G6's bar with its room where the menu is higher than the window.
- **Row:** `menu.item(state)` in a `PartFrame`, `item_label`, `shortcut` and `icon` at the same state,
  `icon_text_gap`. The highlight is the pointer's or the key's, one at a time, so the menu gives each row its one look
  (`PartFrame::new`); pressed wins over it. A shortcut is plain text; component's `Kbd` has no part here (K124).
- **Separator:** `menu.separator`'s fill as a line, with the part's margins round it: on KDE 2 above and below and 4 at
  each side (K86, K87). Which ones show is the application's matter, as today.
- **Heading:** `section` letters its label in `menu.section_label` (K89), in the body's text where the theme states
  none.
- **Submenu:** its arrow is `marks.arrow` turned to the side, at `menu.submenu_arrow(state)` (K43). It opens after
  `timings.menu_hover_open_ms` (K83), at `submenu_offset` from its menu's edge and its item's top (K84, K85), and
  where it does not fit on that side at the same offset on the other. Where no offset is stated it lies as component's
  does (`popup_menu.rs`, `submenu_target`).
- **Checked items:** with `check_style` `Indicator` the whole check box or radio button of G14 (K40), empty where off,
  in every row of such a menu at `check_column`'s first number from the row's leading edge, whatever the row's padding
  is, with icon and text moved by its second (K41: 6 and 19); with `Mark` the bare `marks.check`.
- **A danger item:** where the theme's menu is native, drawn as any row (Qt's menus have no such look); else in the
  theme's danger role as component's `PopupMenu` draws it.
- **Menu bar:** `menu_bar.bar`, `item`, `item_label`, `item_gap`; the open title keeps its look under the pointer.
  A menu with checkable rows is given by `MenuBar::menu`, as `gpui::Menu` cannot say that a row is checkable and off
  (K40). Escape closes one level; from a bar's menu it closes the menu, leaves no title current and hands the focus back
  at once, and Alt alone does nothing, as QMenuBar does under Plasma (measured: Breeze 6.8.4, Qt 6.12.1). A title's
  font is `menu_bar.item_label`'s over the menus'; where the theme states no fill for a title under the pointer or
  open, gpui-component's own ghost Button's fill and text stay (0.8.0 spec, §10 rule 0).
- **Keys and pointer, as qmenu.cpp has them:** the menu binds its keys in a key context of its own, so a list, a
  table, a dialog or `Root` round it takes none of them; Page Up and Page Down move by a view where the menu scrolls;
  Right on a row without a submenu asks the bar for its next menu from any depth. The highlight goes where the pointer
  rests on no row or leaves; the pointer anywhere on a submenu keeps every menu above it open. A wheel outside an open
  context menu scrolls nothing. `Menu::inline` lays a menu in place: its submenu closes when the pointer leaves both or
  presses outside them, and hands the focus back.
- **The menu under a button:** `Button::menu(f)`, as `QPushButton::setMenu`'s (qpushbutton.cpp): it opens at a press of
  the button or of Space, at Enter's release, under the button at its start edge, over it where the window has no room
  below, with no row highlighted. The button stays down while it is open, keeps the look of its focus, tells a screen
  reader that it is open, and a press on it closes the menu. Its `on_click` never runs.
- The panel appears by its `transition` (`PartFrame::appearing`; K59), its rows change at once (K51). Roles, positions
  and states for a screen reader as component's `PopupMenu` gives them.
- **The context menu of a text field:** base's `InputBaseState::on_context_menu` is public; G4's layer sets our
  handler where component would draw a `PopupMenu` (not on macOS or Windows, where the menu is the system's): a
  `widgets::Menu` with component's rows, enabled by `InputContextMenuCapabilities`, labelled from `InputMenuLabels`
  (English unless the application sets them: component's translations are private). Component's `Input::context_menu`
  builds a `PopupMenu` from private rows, so it cannot be read; `TextField::context_menu(f)` hands the application
  these rows to add to, or to replace.

**Decided.** A menu of our own and not component's `PopupMenu` with rows of ours (`menu_element`): the row's height,
padding, hover and the panel are set after or outside such a row (`popup_menu.rs`, `render_item`, `popover_style`).
Where the API of another crate returns a `PopupMenu` (a `TableDelegate::context_menu`, the menus inside component's
dock), it stays component's; an application wraps the table in `native_context_menu` instead.

**Tests.** Rows in each state against the theme, both schemes; the panel's line and fill; keys (arrows, Enter, Escape,
submenus, right to left), the focus handed back, an action dispatched from the element that had it; a menu higher than
the window; a menu with one checkable row, its box 6 from the edge; the separator's line and room; a submenu's
place at both sides; the showcase's three-way parity of the menu's keys, which then need no
exception but what iced's lane leaves.

*As built (checked 2026-12-28, `496a39f72`):* gpui-component's own `PopupMenu`, which its other widgets open, stays on
the popover's surface with its own items and geometry (3008, 3370, 3387, 4718): `[error 0.8.4]`, upstream
candidates. The fixes behind exceptions 189, 196, 203, 209, 221, 227, 236, 409 and 474 are built; their keys stay in
`docs/showcase-exceptions.toml` until the close-out capture, the entries `[error 0.8.4]` (retagged 2026-12-27, older
than 0.8.3). The merge's fix round M1 found, open at `496a39f72`: the showcase's menu-bar row pads by
`menu_bar.bar(NONE).padding` and `widgets::MenuBar` pads by it again (no bundled preset states it but 0). Fixed after
it (`81fc95843`, round M2): the padding is counted once, by `widgets::MenuBar` where the showcase is built with
`widgets`, and by the row where it is built without.

### G10. Expander

Ends 5605, 5634, the accordion's arrow of 4718 and L169, exceptions 951, 972.

`widgets::Expander` on base's `AccordionItem`, `AccordionHeader`, `AccordionTrigger` and `AccordionPanel`
(`accordion.rs`), from the showcase's `demo::expander`: header height as a least height that grows with the text, its
padding (KDE D24), G1's `Mark` with `marks.arrow` at `expander.arrow`, `arrow_side`, `arrow_gap`, `content_indent`,
the frame only where `frame_enabled` is not `Some(false)`. For an application that keeps component's `Accordion`:
`geometry::accordion` gives a line 0 wide where `frame_enabled` is `Some(false)`, and `accordion_title` sets the
header's height as a least height at every text scale, with the header's stated padding (D24: the text's height and 2
above and below, at least 20), in place of the fixed height.

**Tests.** Heights at text scales 1, 1.5 and 2.25; no line under kde-breeze; the arrow's place in both directions.

*As built (checked 2026-12-28, `496a39f72`):* the accordion's arrow of 4718 is gpui-component's own, `[error 0.8.4]`
as an upstream candidate.

### G11. Icons

Ends 493, 4626, 5295, L46, L48, L50.

- **5295:** `WindowMaximize` and `WindowRestore` become Lucide's `square` and `copy`, both in the repository's folder,
  in `lucide_name_for_gpui_icon`. native-theme's own role table is the core's unit N6. Material is 0.8.5's.
- **L48:** a path served by `WidgetIcons` names the size as well. `WidgetIcons::icon(name, size) -> WidgetIcon`, an
  element of ours with `.text_color` and `.selected(bool)`, gives our widgets the drawing the theme has for the size
  they draw at: looked up at the logical size and rasterized at the window's scale, and for a raster file on a scaled
  display looked up once more at the device size. component's resolver receives a path and no
  size (`icon.rs`, `set_icon_resolver`), so the glyphs it draws itself are looked up at 16, which is right for all but
  `Size::Large`.
- **4626, L50:** the path names a generation. `WidgetIcons::reload(cx)` loads the set again under the next one, so
  that gpui's atlas, which keeps a drawing by path and size, draws it anew. `apply` calls it when the core's
  `icons::freedesktop_theme_stamp` (the times of `index.theme` and `icon-theme.cache` of the theme and of those it
  inherits from) differs from the one taken at loading. Drawings of older generations stay in the
  atlas; the doc says so.
- **L46:** gpui draws an `svg()` as a mask of one colour. `WidgetIcons::icon` gives an `img` for an icon of several
  colours, and our widgets take any element. component's own glyphs are loaded as masks (`IconUse::Mask`), and an icon
  of several colours is answered `IconAnswer::Empty`, which paints nothing (`icons/widget.rs`). *Open* 4 is answered
  (2026-12-15): component draws such names itself. Its `Alert` and `Notification` draw `Info`, `TriangleAlert` and
  `CircleX`, which the freedesktop table maps to Breeze's `dialog-information`, `dialog-warning`, `dialog-error`, of
  several colours, so under Breeze three of the showcase's four alerts draw no icon (seen on the hidden display, 0.13.0
  and 1.0.0 alike; Success, `emblem-ok-symbolic`, draws). The mask path then takes, in the same theme, the name's
  `-symbolic` form where the theme has it, one colour, as KDE's own symbolic icons are; where the theme has no form of
  one colour, the answer stays empty and the report (`WidgetIcons::report()`) names it, `[toolkit]`. Never a name of
  another theme. `WidgetIcons::icon` keeps the icon of several colours, so G17's `Message` draws Breeze's own colours.
- **493:** widget icons are loaded through the method of shared §3.4 with `IconColors::from_theme`, and the colours
  join the keys of `icons/widget.rs`'s cache; `icons::themed_icon_to_image_source(r, provider, size)` does the same for
  role icons and an application's own, beside `custom_icon_to_image_source`, which stays and cannot know the theme;
  the showcase's cache keys by the colours. `WidgetIcon::selected` loads with `IconColors::selected()`. The busy
  indicator takes the colours in G14, through the core's `load_icon_indicator_with_scheme`; its test is turned round
  there.

**Tests.** A theme on disk whose file changes between two frames; the served paths of one name at 16, 22 and 32; an
icon of several colours from `WidgetIcons::icon`; Breeze's icon under a scheme of other colours; a theme on disk whose
`dialog-error` has several colours and whose `dialog-error-symbolic` has one: the mask answer is the symbolic file, and
without it the answer is empty and the report names it. The report under `breeze` and `breeze-dark` names `Info`,
`TriangleAlert` and `CircleX`; the page's four alerts are checked in G17.

*As built (checked 2026-12-28, `496a39f72`):* 4626's request to let an application drop the SVGs a window has drawn is
an upstream candidate; Material's window glyphs (5295, `open_in_full`, `close_fullscreen`) and gpui-component's
16 px lookup (L48) are as at v0.8.2: the three are `[error 0.8.4]` (retagged 2026-12-27).

### G12. Dialog, sheet, toast, and the flat buttons inside component's widgets

Ends 2229, 2990, 3290 (dialog), 3387 (dialog, sheet), 5182, L20, L168 (dialog).

Built, `widgets/overlay.rs`:

```rust
pub fn open_dialog(window: &mut Window, cx: &mut App, f: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static) -> Shown;
pub fn close_dialog(window: &mut Window, cx: &mut App);
pub fn open_sheet(placement: Placement, …) -> Shown;  pub fn show_toast(toast: Toast, …) -> Shown;   // base's Placement
pub enum Shown { Ours, Component, Nowhere }   // must_use; Nowhere in a window without a `Root`
pub fn has_overlay_host(window: &Window, cx: &App) -> bool;
```

- **`widgets::Dialog` and `widgets::Toast`** are builders of ours. `Dialog` (title, body element, `buttons(accept,
  reject)` with their labels and handlers, `on_close`, `width(..)`) is what `open_dialog`'s closure gets and returns;
  `Toast` (title, body, `StatusKind`) is what `show_toast` takes. With a host and an installed theme ours draws them;
  else they are converted to component's `Dialog` and `Notification` (component's `Dialog` has no getters, so it
  cannot be the argument).
- **The host** is a `gpui_base::RootPlugin`, registered by `apply` as `FocusBand` is; G15's tooltip has a root plugin of its own beside it.
  The surfaces are base's `Dialog`, `Sheet`, `ToastStack` and `Toast`, which bring the focus trap, Escape, the press
  outside and the roles.
- **A window without a host:** a `Root` takes its plugins when it is made (`root.rs`, `RootPlugin`), so a window opened
  before the first `apply` has none. There, and where no theme is installed, the functions hand the same title, body
  and buttons to component's `open_dialog`, `open_sheet_at` and `push_notification` (`WindowExt`), and `close_dialog`
  closes component's. So a confirmation always appears. `widgets::has_overlay_host(window, cx)` tells which it is
  (`false` in a window opened before `apply` or without a `Root`); the host itself is crate-private. component's
  functions need `gpui_component::init` before the window is opened, as everywhere; our doc says so.
- **Dialog:** `dialog.panel` in a `PartFrame` (K12, K135), `placement` (K65: centred), title, body, buttons of G3 in
  `button_order`, with icons where `button_icons` (K67: `dialog-ok`, `dialog-cancel` through the icon loader), our
  flat close button unless `close_button` is `Some(false)` (component's dialog has one too), the body's bar with room, the scrim from `colors.scrim` (K63). Where `header_padding`
  and `footer_padding` are both stated (K136), the title's row and the buttons' take them and `panel.padding` is the
  body's alone, without its lower side above the buttons. Else one `panel.padding` goes round the whole dialog, as
  today. `dialog.area_line` is drawn under the title's row and above the buttons', the panel's whole
  width, only while the body is higher than its room (the scroll handle's `max_offset` is not 0).
- **Size** (K136, K189): where `dialog.width_from_content` is `Some(true)` the panel is as wide as the widest of the
  title's row, the body and the buttons' row with their paddings (the builder's `width(..)` wins) and as high as they
  need, within `panel.min_size` and `max_size` where stated; where `dialog.window_margin` is stated it never comes
  nearer the window's edge than that (8), and the body scrolls. Both unstated: component's width (448 px), its margin,
  and its place a tenth down where the placement is not `Centered`. The buttons' row is right-aligned and mirrors
  right to left (not measured).
- **Entrance** (K62): opacity and place, `FadeRise` over `entrance_distance` by `entrance_transition`, through base's
  `Presence`. Where they are not stated, component's distance and time. component's own dialog has a fixed distance
  and one time for all.
- **Leaving** (K62, K189): `close_dialog`, Escape, the close button and a button's handler run
  `dialog.exit_transition` on the same `Presence`: opacity `1 - curve(t)`, the panel
  `(1 - opacity) * entrance_distance` low for `FadeRise`, opacity alone for `Fade` and `ScaleFade`; the entrance is the same formula
  with `opacity = curve(t)`. The dialog gives up its focus when it starts to leave; the window under it gets the
  pointer and the focus back only when it is gone (base `Dialog`'s trap and backdrop stay mounted while `Presence` is
  exiting). Unstated, 0 ms or `App::reduce_motion`: gone at once. `ScaleFade` with a stated transition is drawn as
  `Fade`, as the model states no scale to start from (README *Limits*).
- **Dismissing** (K189): Escape and a pointer release outside the panel close a dialog that can be closed
  (`closePolicy: CloseOnEscape | CloseOnReleaseOutside`). If base's `Dialog` closes on the press and offers no other
  way, README *Limits* names it, `[toolkit]`. In a window that draws its own title bar that strip closes neither a
  dialog nor a sheet, as under component's; a press outside an open list in either closes the list alone.
- **Focus:** an overlay gives it back to what had it, or, where that is gone, to the topmost overlay still open; one
  opened while another leaves gives it to what the first would have. Where the focused control in an overlay is drawn
  no more, its nearest ancestor there takes it.
- **First focus and keys of a dialog** (K234): the focus starts on the first control of the Tab order, on the accepting
  button where that control is a push button, and stays on the dialog where its only control is the title's close
  button; a control the application focuses as it opens keeps it. Tab goes through the body, the dialog's buttons and
  the close button, a Tab stop though `toolbar.button_takes_focus` is `Some(false)`, and round. Enter presses a
  `widgets::Button`, opens its menu and follows a `widgets::Link`, in gpui-component's dialog too; on anything that
  takes no Enter itself it accepts, and without an accepting button it goes on to what lies round the dialog. Space
  presses at its release (K177). The Enter that opened the dialog never accepts it: until it is let go its repeats reach
  nothing in the dialog. A repeat is a press of Enter with no release since the last one, as gpui's X11 client sets no
  `KeyDownEvent::is_held`; `App::intercept_keystrokes` hears each press before any binding. Another key, the pointer
  pressed or another window made active end it, so a dialog the pointer opens takes its first Enter.
- **Scrim token:** component's `overlay` changes too. It is made today from `colors.shadow`, which becomes KDE's menu
  shadow, at an alpha of the connector's own (0.5 dark, 0.4 light); a shadow colour is no scrim. A stated scrim is
  read (`colors.scrim`), else GPUI Kit's own `overlay` (`upstream_colors(r).overlay`, the default theme's
  `#0000000d` / `#00000033`; gpui-component `theme/schema.rs` `apply_background_color!(overlay)`, no fallback). The
  `reduce_transparency` branch stays. Our dialog's scrim fades with it: its alpha times the dialog's opacity,
  entering and leaving (K63, K189).
- **Sheet** takes the card's shadows, **toast** the popover's (shared §2.6); component's toast writes its shadow into
  its animation (`notification.rs`), so a setting cannot. `open_sheet` takes base's `Placement` (four sides), not
  component's (the fallback converts). base's `Sheet` takes the surface as an element, so ours places the
  `card.container` frame along the whole edge itself; its extent across is the application's (`size(px)`), by
  default the extent component's own sheet has at that side (no field of the model states one).
- **2990, the other flat buttons:** pagination is `widgets::Pagination` on base's `PaginationState` with buttons of
  G3. The date picker is `widgets::DateField`: G8's trigger and a calendar of ours over base's `CalendarState` (the
  days, today, the first weekday), put together from `calendar` (shared §2.7) and the parts the model has, as K133
  and K187 say:
  - *Popup:* `menu.panel`'s frame, appearing and leaving as the menu does (KDE's date field opens
    `KDatePickerPopup`, a `QMenu`).
  - *Navigation row:* year back, month back, [6] month button, year button, [6] month forward, year forward, centred.
    The four arrows are G3's flat tool buttons with a 16 px icon by name, `arrow-left-double`, `arrow-left`,
    `arrow-right`, `arrow-right-double`, swapped right to left; where the theme lacks them or the set is not a
    freedesktop one, the month buttons draw `marks.arrow` and the year buttons are not shown. The month and the year
    are flat buttons in `calendar.title`'s text: the month opens G9's menu of the twelve names over the button, the
    current one active; the year is checkable and, checked, opens a G4 number field below it in `menu.panel`'s frame,
    Enter takes it, Escape leaves.
  - *Grid,* 7 x 7: the weekday names bold in `colors.window.foreground` on `colors.window.background`, over a 1 px
    line in `colors.view.foreground` in the row's last pixel row; the days on `colors.view.background`, centred, in
    `list.item_label(NONE)`; other months' days in `list.item_label(DISABLED)`'s colour; today bold in
    `link.label(VISITED)`'s colour; the chosen day `list.highlight(SELECTED)` with `list.item_label(SELECTED)`, the
    hovered day `list.highlight(HOVER)` with its text's own colour, both asked without `UNFOCUSED_VIEW` whether the
    grid has the focus or not. Sundays and the
    names of free days take `calendar.holiday` (the shown month's Sundays only, the chosen one too); the text's
    colour goes today, chosen, Sunday, the later winning. The highlight lies `calendar.highlight_margin` inside the
    cell; rows are `calendar.cell_min_height` high; a column is at least the widest bold name plus
    `cell_extra_width` and at least the advance of "88", then the grid is stretched to the picker's width, the columns
    equal.
  - *Bottom row,* no gaps: a framed G3 tool button with `go-jump-today` by name (not shown where the set has none; the
    N key stays), G4's field with the date, G8's box of the year's ISO weeks (one entry per seventh day from 1
    January, `*` where the week belongs to another ISO year).
  - *Keys,* the grid focused: Up, Down a week; Left, Right, Minus, Plus a day; N today; Return, Enter accept.
  - *Locale:* the application's (first weekday, day and month names, free days, the date's format and reading, the
    week's label, the controls' names for a screen reader); defaults Monday, English, Saturday and Sunday, ISO 8601, "Week {n}".
  - Unstated `calendar` fields: no holiday colour, the body text for month and year, the list row's height,
    `list.highlight`'s margin. Not measured: right to left, scale 2.

  A time is base's time field (`time_field.rs`) in G4's frame. The tab bar is ours already. The editor's search panel
  and the dock's small buttons: *Open* 5.
- For an application that keeps component's dialog: `geometry::dialog_placement(r) -> Option<bool>` for
  `Dialog::centered`. Since 1.0.0 component sets its dialog's shadow before the caller's style (#4768), so
  `geometry::dialog` also sets `dialog.panel`'s stated shadows, and the README's sentence that the shadow stays
  component's goes. Its close button stays component's; the README says so and names `open_dialog`.
- **5182:** the overlays are opened under kde-breeze in the first comparison with Breeze, and again here.

**Decided.** A dialog of our own. Until 0.13.0 component's surface set its shadow after the caller's style; 1.0.0 sets
it before (#4768), so that reason is gone. The others hold at 1.0.0 (`dialog/dialog.rs`): one padding round title, body
and buttons, with a gap of the top padding, at least 8 px, so `header_padding`, `footer_padding` and the body's own
padding (K136) cannot be told apart; and its entrances (`DialogEntrance`) travel the theme's short motion distance,
shared by other motions, not the dialog's own `entrance_distance` (K62).

**Tests.** Place and size in three window sizes; focus in, trap, focus back; Escape with two dialogs open; a dialog of
ours over one of component's; the shadow read back; body longer than the window, with the two area lines, and a short
one without them; the space between body and buttons, 8 under kde-breeze and under adwaita what it is today; the entrance with a test clock:
distance and opacity after half the time, and the end state in the first frame with a time of 0. **A window opened
before the first `apply`, and one without a theme: dialog, sheet and toast appear as component's, and `close_dialog`
closes the dialog.** Under kde-breeze a panel as wide as a fixed 300 px body with its paddings and lines, centred,
and in a 200 px wide window 184 wide, 8 from each edge; under adwaita 372 and a tenth down. Leaving: 100 ms after
`close_dialog` opacity 0.5, 18 px low, the scrim at half its alpha, a click on a button under it not delivered; at
200 ms gone and the earlier focus back. Escape and a release outside close it. `overlay` is K63's colour under
kde-breeze and the default theme's `overlay` of its scheme under a preset whose scrim is `None`. The calendar: the
names' row the window's and bold over its line; Sundays and the free days' names in `calendar.holiday`, none where it
is unstated; the chosen and the hovered day the focused looks without the focus; the highlight 2 inside the cell's
left and 1 inside its top, its size the cell's less 5 across and 3 down, made whole; the cell from the calendar's fields; the month menu and the year field set the date; the bottom row sets today,
a typed date and a week; the arrows by name, and without them; text weight and colour on GPUI Fast, fills as quads on
both engines.

*As built (checked 2026-12-28, `496a39f72`):* the flat buttons gpui-component builds inside its own widgets (2990, L20)
are `[toolkit]` (gpui writer 9, 2026-12-26); the dialog's shadow from `Theme::shadow` (3290) and the sheet's bar (3387)
are upstream candidates, and the overlays' review on input (5182) needs desktop captures: those are
`[error 0.8.4]` (retagged 2026-12-27).

### G13. Segmented control

Ends 3139, exceptions 843, 862 (and what 177 and 3737 of the core lane need on the screen).

`widgets::SegmentedControl::new(id).segments(…).selected(ix).on_change(…).disabled(bool)`; a segment is
`widgets::Segment::new(label).disabled(bool)`, and a label converts into one. From the showcase's `SegmentedLook`
(now the crate's, beside the mapping, so a build without `widgets` reads it too) and `segmented`, the segments on
base's `ToggleGroup` and `Toggle`, Kirigami's focus model (design ruling, 2026-12-15): every enabled segment is a
Tab stop of its own, in index order (the group a `tab_group`, each toggle its `tab_index`); Space and Enter choose
the focused segment, and choosing the chosen one runs nothing; the arrow keys are not consumed; a disabled segment,
or a disabled control, is no Tab stop. base's `RadioGroup` is one Tab stop that moves and chooses by the arrow keys
(`radio_group.rs`), which Kirigami's segments do not do. (component's `Toggle` changed in 1.0.0, in
`button/toggle.rs`: Enter and Space reach its `on_click`, and the focused toggle's ring is painted above its
neighbours; base's `toggle_group.rs` is unchanged.) It reads `track`, `segment(state)` (with its position in
the group for the outer corners), `label`, `separator`, `separator_width`, `segment_gap`. Under a right-to-left
theme (`ThemeContext::direction`) the first segment stands right-most, as the preset rounds `First`'s corners on
that side. Kirigami's least width of a segment, its height (K28), is not drawn: the model gains
`segment_at_least_square` in the core lane after this unit's base.

- With a negative `segment_gap` the neighbours overlap by that much, and a hovered, pressed, focused or selected
  segment is painted after the others, the later one last (K25): the row lays its segments out once, asks each
  frame's shared pointer slot which look it shows (one look logic, `FramePointer::look`) and paints the highlighted
  ones in a second pass. A click in the shared column chooses the later segment only.
- KDE has no track (K18), so nothing is drawn round them; a track is drawn only where one is stated, and its padding
  is the theme's on each side it states; an unstated left or right is component's rems(0.25), an unstated top or
  bottom none, as today. Without a `segment_gap` the segments adjoin, as today.
- Each segment is a `PartFrame::answering`: K31's shadow, K24's line, K34's fade. With `segment(FOCUS_VISIBLE)`
  stating its own line and no ring, none is drawn (K33).

**Tests.** The order of painting for each state; the corners of first, middle and last, both directions; the width
equal to the sum K27 gives; a Tab stop per enabled segment in order, the arrow keys choosing nothing, a disabled
segment; KDE's missing track and ring; a click on the shared column.

*As built (checked 2026-12-28, `496a39f72`):* gpui-component's segmented `TabBar` still fills its selected segment
with `background` (3139, upstream candidate), and the showcase built without `widgets` keeps its 4 px track inset
(exceptions 862, older than 0.8.3): both `[error 0.8.4]` (retagged 2026-12-27).

### G14. Check box, radio, switch, slider, progress bar, spinner

Ends 191, 385, 558, 2478, 5309, L42, L49, L74, exception 670.

- **Marks** (191, 2478, 670): G1's `Mark` takes the place of `stroked_check`, with `marks.check` (K36) and
  `marks.mixed` (K37's three squares) at `checkbox.checkmark`'s size, colour and stroke; a shape that is not stated:
  as today. No one snaps a mark of 16 px to whole pixels; the comparison with Breeze shows whether the half pixels
  agree.
- **Under the pointer** the box and the ring are a `PartFrame::answering` that answers the whole row's hitbox, box
  and label, as Qt's click rectangle does: on KDE the line changes, also of a checked
  box, and the fill does not (K111).
- **Motion:** the mark is drawn along its line and the dot grows over the part's `transition` (K52, K53); the mixed mark's squares appear when the time has passed, as
  Breeze draws them (K52); the switch's
  handle slides by `switch.thumb`'s (K54), instead of component's springs; an unselected tab's hover fill fades by its
  own (K57). Where a theme states none, component's springs stay.
- **558:** nothing to build: the check box, radio and slider already draw a ring stated at the indicator or handle
  round that part (`widgets/mod.rs`, `part_focus`, `states_own_focus`). The preset states it.
- **5309, L42:** Page Up and Page Down in `stepped` (ten steps, as base's), `SliderEvent::Release` after a key's
  `Change`, and `AccessibleAction::SetValue` by `on_a11y_action` on the slider's root, where base registers it, with the same rounding and range rule
  as base's private handler.
- **L74:** `Slider::ticks(values, side: TickSide)` (`TickSide { Above, Below, Both }`, non-exhaustive; left, right,
  both for a vertical slider): one line at each value's handle centre, `slider.tick_length` long in `slider.tick`'s
  fill, the part's margin away from the rail (K130: 1 on the side facing the groove, 0 on the far side; written for
  marks below or right of it and mirrored for the other side), 8 rows above or left and 9 below or right as Breeze
  shows them (`tick_length_above_only`), off unless asked for; a value outside the range is left out; each side with
  marks makes the slider larger by what they reach beyond the handle (K130: 3). Those up to and with the value are asked with `CHECKED` (K129). Where no colour is stated, none is drawn.
- **385:** `widgets::Spinner` reads `kind`. `Icon`: the icon of the role `StatusBusy`, which on KDE is the cog
  (`process-working-symbolic`), at the stated size in the middle of a square of `spinner.room` (K69, K134) at
  `Size::Medium`; the icon comes from the `Spinner`'s own icon set and theme; turned once
  per `period_ms` by gpui's `svg` transformation and still under reduced motion (K68); the arc where the icon theme has
  none. Its frames and its icon are loaded with `IconColors::from_theme` through `load_icon_indicator_with_scheme`
  (493). `Arc` and `None`: as today. Where `states(SpinnerStrokeWidth)` or
  `states(SpinnerMinDiameter)` says `false`, the arc's stroke and least size are the crate's defaults (shared §2.1):
  component has no arc.
- **Progress bar:** `indeterminate_stripes` `Some`: upright bands (Breeze's tile is one pixel high,
  `renderProgressBarBusyContents`), two colours,
  moved by one pair per period, clipped to the bar's corners (K56), and still under reduced motion (shared §2.5). A
  known value jumps where the fill's `transition` is 0 (K55).
- **L49:** the Markdown task box is drawn by base from two pictures in its own file (`text/node.rs`); no setting
  reaches it. `[toolkit]`: an extension can replace the list item but not keep its click (*Open* 6, read).
- **Fixes after the core batch (design run 6).** What G14 built is checked against these and fixed where it differs:
  - *Check box and radio:* a stated indicator `transition` is drawn as shared §2.5's "How a stated indicator transition
    is drawn" says: from unchecked the mark over the fraction `min(1, c * w)` of its length at opacity `c`, `w`
    `marks.check`'s stroke in logical pixels (2.002 under KDE), whole from `c` = 0.4995; partial to checked and back at
    once; on unchecking the mark gone at once while the fill fades out; the radio's dot radius `3 * c` at opacity `c`
    both ways (K178, K179). The hover line fades in over the transition and is the resting line in the first frame
    the pointer is off; on a click it is drawn at the check's progress over the unchecked line (K186).
  - *Switch* (K190): `switch.thumb`'s transition moves the thumb and nothing else. The track's checked fill reaches
    from its leading end to the thumb's far edge, so while the thumb slides the unchecked fill lies beyond it; the
    track's and the thumb's lines are the target's in the first frame; the thumb's fill does not change. Right to left
    mirrored (not measured).
  - *Spinner* (K68, `spinner.fade`): it fades in from 0 over the fade when it first appears, and `running(false)`
    while it is still shown takes it back to 0 over the same fade, keeping its room; where the application just stops
    adding it, it is gone at once. Unstated, 0 ms or `App::reduce_motion`: at once.

**Tests.** The mark's place in the box; the slider's keys and `SetValue` against base's own for the same state; ticks
at the ends of the rail and on both sides of the value; the icon's size, its square and its turn; the stripes' width;
a checked box under the pointer; with a test clock the mark, the dot and the handle after half the time; spinner and
stripes still under reduced motion. After the fixes: at `c` 0.1 the mark ends 2.4 px along K36's 12 px path, at 0.25
half of it, from 0.5 all of it, its alpha `c`; the hover line at +50 ms of the pointer's entering `mix(rest, hovered,
0.5)` and the resting line in the first frame after it leaves; a click on an unchecked box under the pointer: at
+30 ms the line `mix(#c6c8c9, #3daee9, 0.3)`, at the end #3daee9 (kde-breeze, light); half-way through the switch's
slide the checked fill ends at the thumb's far edge, and its lines are the target's in the first frame; the spinner at
+50 ms of its fade at the curve's value of 0.5, and stopped, fading out with its room kept.

*As built (checked 2026-12-28, `496a39f72`):* L49, the Markdown task box, is `[error 0.8.4]` (retagged 2026-12-27,
older than 0.8.3), not the `[toolkit]` that *Open* 6's result reads.

### G15. Durations and the tooltip's timing

Ends 2540, 3815, 5034, 5858, L175, L218. The transitions of our own widgets are in their units; with G9, G12, G13 and
G14 in, what 3815 and 5858 name is complete.

- **Durations:** `apply` writes two values of component's `Theme::motion` (a public field) from `motion_tokens`:
  `duration_fast` from `fast`, `duration_normal` from `standard`. `duration_slow` stays, as `emphasized` is unstated.
  The curves and springs stay component's: it has one curve for entering, one for leaving and one for moving, each
  used with every duration, and one spring for many parts (`theme/motion.rs`), so a token's curve or a part's
  `transition` has no place there.
- **The application's own motion** is remembered and comes back. As `TooltipDelayWrite` does for the delay, a global
  keeps the two durations the connector wrote last and the application's own: installed durations that are not the
  written ones were set by the application. Under a theme that states none, the application's are installed again.
- **5034:** `pub fn set_motion_preference(choice: ReduceMotionPreference, cx: &mut App)`: it hands the choice to
  base's `set_reduce_motion_preference` and remembers it, and `forward_reduce_motion` then follows it. An application
  that calls base's function itself is still not seen; the README says which to call.
- **L218:** reduced motion needs nothing more. Under `MotionPreference::None` every stated duration comes as 0, and for
  every preference but `Full` `App::reduce_motion` is set, as today.
- **The tooltip's timing** (K82, K98). gpui's own `.tooltip()` takes its delay when the control is painted (`div.rs`,
  `register_tooltip_mouse_handlers`), so it cannot be 20 ms now and 700 ms later. Where the window has G12's host, our
  controls use `on_hover` instead: it works the delay out at that moment and gives base's `TooltipRequest`, with
  `with_show_delay`, to a `TooltipOverlay` of ours in the host. component's own route to its overlay is private
  (`ManagedTooltipExt`). The delay is `tooltip_reshow_delay_ms` while less than `tooltip_reshow_ms` have passed since
  the last tooltip was shown, else `tooltip_show_ms`. A press, a key, the wheel or a change of focus or window hides the tooltip
  and ends that time; a press also keeps it away until the pointer has left. It goes when its control is gone, and
  after `tooltip_hide_ms`.
- **The overlay's own grace** would show the next tooltip at once while the last one stands (`had_recent_tooltip`). So
  where the theme states `tooltip_reshow_ms`, the host never calls `request_hide`: after the pointer has left it waits
  for `tooltip_linger_ms` itself (K98: 300), or for `TooltipDefaults::grace_period` where that is unstated, and calls
  `hide`; a control reached
  before that calls `hide` and then `request_show`, which takes the delay. Where the theme does not state it, base's
  rule holds.
- **component's own tooltips** linger as long: `apply` gives `tooltip_linger_ms` to
  `TooltipDefaults::with_grace_period`, and brings the application's back where a theme states none. They wait
  `tooltip_show_ms` always, after one of ours too, and ours after one of component's (`[toolkit]`, trial 7).
- **Nested controls** (G15's review): the innermost control under the pointer that has a tooltip shows it; as the
  pointer goes back to the outer one, that one's comes. What ends a tooltip (a press, a key, the wheel over a scroll
  area too, another window made active) ends the delay of one to come as well.
- **To a screen reader** the tooltip is a `Role::Tooltip` with its text as its name, and `hosted_tooltip` makes the text
  the element's description; gpui does not tell whether an element has one, so an own one is given after the call.
- **`widgets::hosted_tooltip<E>(element: E, text: impl Into<SharedString>, window: &Window, cx: &App) -> E`**, public,
  for an element that has an id and can be hovered; the window and the app are arguments, as only they say whether the
  window has a host and which theme is installed: with a host it asks the host as above, without one it is gpui's `.tooltip()` with
  `tooltip_show_delay`. Every widget of ours with a tooltip calls it, and an application's own elements may (README;
  a parity line against iced's `widgets::Tooltip`). The tip is text, so its length is known.
- **How long a long tip stays** (K82): the host hides it `tooltip_hide_ms` plus `tooltip_hide_per_char`'s `ms` for
  every UTF-16 unit of its text beyond `after_chars` after it was shown. Unstated per-character time: the plain time.
  *Held:* every tip stays the plain `tooltip_hide_ms` until the maintainer has ruled on the hook that refused the code.
- **The tooltip's fade** (K59, shared §2.5): the host draws our tooltip in a `PartFrame` shown by `frame::Fade` over
  `tooltip.panel`'s `transition` (150 ms linear) when it shows, and over `tooltip.exit_transition` (600 ms ease-out
  quart) when it is hidden by leaving, by its time, by a press, a key or the wheel; a vanishing tip takes no input. A
  tip that moves to a neighbour inside the reshow window does not fade either way (`hide`, then `request_show`: K97,
  it jumps). Unstated, 0 ms or `App::reduce_motion`: at once.
- **Vanishing panels** (shared §2.5): the panels built before (G9's menu, G8's list, the popover) leave over their
  `exit_transition` (the list over `combo_box.list_exit_transition`), at opacity `1 - eased(t)`, and take no input while
  they vanish. The menu and the tooltip are shown by `frame::Fade`, not by base's `Presence`: that reads the share it
  has reached by the new motion's curve, so a panel that turns round between two motions jumps. `Motion::policy` gains
  `Timing::QuartOut`. component's own menus, which component removes at once, are README *Limits* `[toolkit]`.
- **No host:** gpui's `.tooltip()` as G3 built it, with the one delay.
- **2540:** ours jumps from one control to the next. For component's own tooltips `apply` gives `tooltip.glides` to
  `TooltipDefaults::with_move_transition`, `Some(false)` on KDE (K97), and brings the application's choice back where a
  theme states none.

Where the connector draws a theme's `Timing::Spring` itself, it is read at the linear progress times the duration (§2.5).

**Tests.** The two durations after `apply`, with component's curves and springs as they were; after KDE a theme that
states none, and the application's own motion is back. With a test clock: the second tooltip 20 ms after the second
control is reached and 700 ms after it when 2000 ms have passed, on a control that was not painted in between; a click
ends the short delay; a tooltip still there just before 300 ms after the pointer has left, and gone after them; a
window without a host shows its tooltip after 700 ms. A tip of 150 UTF-16 units under kde-breeze still there at
11,999 ms and leaving at 12,000, one of 100 at 10,000; the host's tooltip at opacity 0.5 75 ms after it shows, and
0.0625 300 ms into its exit; a tip moved to a neighbour does not fade. At half the exit time a menu's and a list's
alpha is 0.0625 (quart) and the popover's 0.5 (quad), gone at the end, at once under 0 ms and reduced motion.

*As built (checked 2026-12-28, `496a39f72`):* `set_motion_preference` is built; 5034's getter is a request to
gpui-base, not sent, and the entry stays `[error 0.8.4]`.

### G16. Window and font rendering

Ends 31, 3077, L214. The exception groups at 174, 424 and 869 stay with a new reason: they are the preset run's, where
no rendering is stated.

- **31, 174, 424, 869:** `apply` calls `App::set_text_rendering_mode` from `typography.rendering`: LCD order stated
  and antialiasing not off: `Subpixel`; antialiasing on and no LCD, or antialiasing off: `Grayscale`; unstated: the
  application's own, `PlatformDefault` where it set none. Only what `apply` wrote is replaced later, as with the
  caret's blink. **Hinting** cannot be obeyed: gpui's Linux text system rasterises every glyph with hinting on and
  lays text out without it, both literals (`cosmic_text_system.rs` of gpui_renderer_wgpu 0.3.0 and gpui-fast-wgpu
  0.1.23, `rasterize_glyph`, `layout_line_no_separators`); no call reaches them. Antialiasing switched off has no mode
  either: `Grayscale` obeys its half, no colour at the edges, and the edges stay smoothed. Both are this row's
  `[toolkit]` part, with the trial of *Open* 8.
- **3077, L214:** only where the application draws its own frame; by default KWin draws it, and the showcase asks for
  that. Component's frame has room for 20 px of shadow (`window_border.rs`, `SHADOW_SIZE`), KWin's needs about 80 (K6:
  48 blur, 12 down). *Open* 9 decides.
- **Maximized, tiled, full screen** (L214): our frame asks `window.frame(WindowState)`, which says it for KDE:
  maximized no corners, line or shadow; tiled square corners with the line and the shadow; full screen nothing (K105
  to K107). component's frame squares only the corners at a touched edge, takes the line away there, and the whole
  shadow with any edge (`window_border.rs`). Where *Open* 9 fails and component's frame stays, these tiled differences
  stay with it.

**Tests.** The mode after `apply` for the five answers (LCD, grey, antialiasing off, unstated, an order alone); an
application's own mode kept; the frame's corners, line and shadow in each window state.

*As built (checked 2026-12-28, `496a39f72`):* `apply` sets the text rendering mode from `typography.rendering`
(`install_text_rendering`); exceptions 174 is closed; the keys of 424 and 869 stay until the close-out capture, their
entries `[error 0.8.4]` (retagged 2026-12-27). Hinting: *Open* 8's trial ran Qt's half alone (gpui round 37c); gpui's
half, and the trial written into the `[toolkit]` entry or a fix, is the entry "gpui's text does not follow the
system's font hinting", `[error 0.8.4]`. 3077: no trial of *Open* 9 was found; the entry is `[error 0.8.4]`, an
upstream candidate. L214's other desktops' frames are `[measure 0.8.4]`.

### G17. Group box, message, tag, badge, breadcrumb, the sidebar's width

Ends 829, 4148, 4220. The parts are shared §2.7's. Where a preset leaves one unstated, the widget or builder gives
what is drawn today.

- **Group box** (829; K112 to K114): `geometry::group_box(r) -> Mapped<GroupBoxStyles>` with the styles of root, title
  and content for component's `GroupBox` without a variant of its own (`Normal`). It is `Styled` and has `title_style`
  and `content_style` (`group_box.rs`). `group_box.container`'s fill, line, corners and shadows go on the
  root, which holds the title too, so the title stands inside the frame; the container's padding goes on the content, not
  on the root; `group_box.title` with `title_align` goes on the title, and `title_padding` places it from the line's inner
  edge. `GroupBoxStyles { root, title, content, content_untitled }`, from one call: with a title the content's top is
  `title_padding.bottom` below the title, in place of `padding.top` (`content`); without one the padding goes on all
  four sides (`content_untitled`; shared §2.7). Unstated (`container(NONE)` and `title(NONE)` state nothing and
  `title_align` and `title_padding` are `None`; never `origin` or `is_native`): four empty refinements, component's
  own box. `title_align` `None`: no alignment set, the start; a variant this crate does not know:
  `Unmapped("group_box.title_align")`; `Start` and `End` follow the window's direction. `title_padding` `None` with a
  stated container: no title margin, and `content` equals `content_untitled`. The content gets no surface. The
  showcase's card keeps `card.container`.
- **Message** (4148; K117, K118): `widgets::Message::new(id, kind, text)`, with `title` and `on_close`:
  `message.container` in a `PartFrame`, `message.label`, and `message.icon`, the icon of `IconRole::for_message(kind)` at its size
  through `WidgetIcons::icon`, which keeps its own colours; G17 maps the four roles in gpui's `icon_name` to what `Alert` draws
  today. component's `Alert` takes fill, line and text from its
  caller's style, but its icon is an `Icon`, drawn in one colour. It keeps `Alert`'s role; the close button is G3's
  flat one. In the showcase, the Feedback page's alert with `on_close` (GPUI Kit 1.0.0's U4) stays component's
  `Alert` wherever `Message` takes the other alerts' place: it is the sample of component's close button. It is the
  Success alert, whose glyph Breeze has in one colour. Test: in the capture check under kde-breeze the Feedback page's
  four alerts draw their icons, as its heading says.
- **Tag** (4148; K122): `geometry::tag(r)` for component's `Tag`, which applies the caller's style last (`tag.rs`):
  `tag.container` and `tag.label` at rest. `Tag` does not answer the pointer. One that does is `widgets::Tag`, on
  base's `Button` with `PartFrame::answering`, `selected` (the part at CHECKED) and `on_remove`.
- **Badge** (4148; K123): component's writes white text on a solid fill and gives its caller the wrapper's style alone
  (`badge.rs`). `widgets::Badge::new(kind)` with `count`, `max`, `label` and `icon` draws `badge.container` and
  `badge.label` of that kind, at the corner of its child where component's stands, or by itself in a line. A status
  `Tag` is the same thing to KDE: `geometry::status_tag(r, kind)` gives it the badge's parts.
- **Breadcrumb** (4148; K125, K126): component's `Breadcrumb` draws an arrow of its own and its items have no hovered
  look (`breadcrumb.rs`). `widgets::Breadcrumb`: `breadcrumb.container` in a `PartFrame::answering`, each part a
  `breadcrumb.item` in another on base's `Link`, the last at SELECTED, `marks.arrow` between them in the label's colour
  at `combo_box.chevron`'s size and stroke, in the middle of `breadcrumb.arrow_room`.
- **Key cap** (4148): component's `Kbd` stays as it is. KDE has none (K124), and the model no part.
- **Sidebar** (4220; K116): `geometry::sidebar(r)` sets `sidebar.width` in pixels, which `Sidebar` reads from its
  caller's style, its opening and closing included (`sidebar/mod.rs`, `sidebar_expanded_width`). Where none is stated
  component's 255 stays. It stays for component's `Sidebar`; fill, text and the one line come through the theme's
  tokens already.
- **`widgets::Sidebar`** (K167): component's `Sidebar` cannot take K167's rows, as its inner container and items fix
  their paddings, gaps and height after the caller's style, and its keyboard state is private (`SidebarKeyboard`,
  `pub(super)`). So `widgets::Sidebar::new(id)` with `.item(SidebarItem::new(label).icon(..).selected(bool)
  .on_click(..))`, `.section(label)` and `.side(..)`: the panel a `PartFrame` of `sidebar.container` (its one line on
  the edge towards the content, `Focus(None)`), `sidebar.width` wide where stated and the application sets none; each
  item a `PartFrame` of `sidebar.item` by state (rest, hovered, pressed, `SELECTED`, key focus), its label
  `sidebar.item_label`, its icon `sidebar.item_icon` at `icon_inset` from the item's side with `icon_text_gap` to the
  text and `icon_room` added to the row's height, `item_gap` between items; a section's header in
  `sidebar.section_header`. The rows are painted and walked as G7's list rows are: Up, Down, Home, End; Enter and Space
  choose; one Tab stop; the roles as component names them. Where `sidebar.item(NONE)` and `sidebar.container(NONE)`
  state nothing, it is component's `Sidebar` with `SidebarMenuItem`s of the same labels, icons and handlers. The
  showcase shows ours on the Layout page beside component's, with Widget Info; the README's widget table names it.

**Tests.** Each part's fill, line, corners and text colour in the scene under kde-breeze, light and dark, for every
kind and state; the group box's title inside its frame and in the middle; a message's icon in its own colours; a
breadcrumb by Tab and Enter; the sidebar 300 wide, and folded as before; under adwaita all of them as component draws
them. The untitled content padded on four sides. `widgets::Sidebar` under kde-breeze: the fill 1 inside the row, the
icon 16 at 5 from the row's edge, the text at 28, corners 5; its line ignores hover and focus (1 px towards the
content, #c6c8c9 / #4c4e51); walked by the arrows, one Tab stop; a hovered row keeps its box; under adwaita
component's.

### G18. Differences laid to the toolkit

Ends 2878, exceptions 267, 493, 548, 615, 662, 698, 723. What the layout dump settles is the plan's D1. In this order:

1. **Rounding** (267, 493, 548, 615, 662, 723): gpui rounds a line's height (`style.rs`, `line_height_in_pixels`) and
   each box's edges in device pixels (`taffy.rs`). The trial: the label of one button with a stated `line_height` in
   whole pixels, and one box at fractional places, read back at scale 1 and 1.25. Qt's line boxes are whole logical
   pixels at every scale and the theme states them (S §3.1, the text line); the connector lays each text at its
   style's stated `line_height`. The trial is only whether the toolkit keeps that absolute line and where it snaps the
   glyphs inside it. What is left is `[toolkit]` with the numbers.
2. **The 1 px ring** (698): the radio's ring read back beside Breeze's picture. A ring drawn as two discs by
   `paint_path` is tried against the quad's border.
   **Result (2026-12-16, both engines, scale 1; no picture of Breeze's at scale 2 was read):** unchecked, the quad is
   at most 3 steps of 255 off in the light scheme and 4 in the dark, two discs 6, the fill and the line as two quads 5
   and 8: the quad stays, `[toolkit]`. Checked it is 37 and 40 off, as the line is laid once where Breeze lays it twice
   (K211): the connector's, ended by drawing `indicator_passes`. **Measured again with them:** unchecked 3 and 4,
   checked 21 and 24, on both engines; the fill ends at the line's middle as a path, since a whole pixel's share of it
   shows outside the ring (5 steps in the dark scheme). A disabled one is still laid once.
3. **2878:** `resolve_font` panics where no font resolves and has no other form (gpui `text_system.rs`). Trial: an
   empty font directory in a container. The guard in the showcase (`GPUI_FALLBACK_STACK`) stays, one list per engine
   since GPUI Fast 0.1.23 has its own (the move's U1); `[toolkit]`.
   **Result:** with an empty font directory both engines have no font name at all and `resolve_font` panics.
4. **Where a centred text's baseline falls** (K188, shared §3.1; part of item 1's question where gpui snaps the
   glyphs): Qt puts it `floor(H / 2 + centre_baseline + 0.5)` below the top of a box H high. The trial, on GPUI Fast
   where glyphs are read and on the hidden display for the default engine, kde-breeze, scale 1: G3's `Button` label
   and a tab's label at 7, 9, 10 and 13.5 pt in boxes 30, 32 and 34 high, the glyph run's baseline row against the
   rule (10 pt in 32: row 21; 9 pt in 34: 22; 7 pt in 30: 18; 13.5 pt in a tab of 32: 23). Where it differs and a
   widget of ours lays the text (G3's `Button`, the tab, the segment, list and menu rows), the label's box is moved by
   whole pixels (a top padding of the difference, taken from the bottom) so the baseline falls on that row, button
   and tab labels first, one test per widget; where component lays the text, the difference per size goes into the
   report and README *Limits*, `[toolkit]`. Unstated `centre_baseline`: nothing moves. Scale 1.25 is recorded, not
   asserted (K188 was measured at scale 1).
   **Result (both engines, 7 to 14 pt, scales 1 and 2; GPUI's read from the pixels of its headless renderer):** the
   labels of the push button, the toolbar button, the segment, the list row, the check box, the radio and the switch
   stand on Qt's row, and at 1.25 and 1.5 on the row the rule gives there too, which no measurement of Breeze's
   backs. At 9 pt the tab's and the drop-down's stand 1 px
   above it (row 19, Qt's 20): open, not built. A text field's, which component lays, stands on 18 at 9 pt where the
   rule gives 19; K188 was not measured on a line edit, so which is Breeze's is open.
   *As built:* the tab's and the drop-down's label were moved onto Qt's row on 2026-12-22 (`f42dd2b5c`: one device
   pixel lower where the spare height is odd, row 20 at 9 pt), and a tab's label whose theme states `centre_baseline`
   takes K259's rule in the window's device rows (`2fcc3c372`). The text field's row was not rechecked here.

*As built (checked 2026-12-28, `496a39f72`):* item 1's and item 4's trials are tests (`8bc71fd48`), item 3's result
stands; the groups 267, 493, 548, 615, 662, 698 and 723 were not settled into `[toolkit]` rows: their entries are
`[error 0.8.4]`, class U below the widget (retagged 2026-12-27, older than 0.8.3), and the layout dump (D1) that was
to settle them was not made. 2878 is a gpui-kit issue for the maintainer to file, `[error 0.8.4]`.

## How KDE's new properties are drawn here

| property | by | unit |
|---|---|---|
| `marks.check`, `mixed`, `arrow` | one painter, `Mark`, used by check box, menu, drop-down, expander, number field, sorted header, breadcrumb | G1 |
| `menu.submenu_arrow`, `submenu_offset`, `section_label`, `check_style`, `check_column`, the separator's margins | the menu's rows and places | G9 |
| `combo_box.list`, `row_padding`, `max_rows` | the drop-down's panel, its greatest height and its rows' look | G8 |
| `slider.tick` at rest and at `CHECKED` | `Slider::ticks` | G14 |
| `segment_gap` | layout with overlap, highlighted segments painted last | G13 |
| `progress_bar.indeterminate_stripes` | `widgets::ProgressBar` | G14 |
| `dialog.placement`, `button_icons`, `header_padding`, `footer_padding`, `area_line`, `close_button`, `entrance_distance`, `entrance_transition`, `window_margin`, `width_from_content`, `exit_transition` | `widgets::Dialog` | G12 |
| `calendar` | `widgets::DateField`'s calendar | G12 |
| `layout.overscroll` | `ScrollBounce::enabled` of our areas | G6 |
| `layout.scroll_chaining` | `WheelChain` | G6 |
| `layout.scroll_edge_fade` | nothing draws one unless an application asks for it | G6 |
| `transition` of a part that answers the pointer, of a panel | `PartFrame`: mixed colours; opacity of panel and shadow together | G1 |
| `transition` of the mark, the dot, the switch's handle, the progress bar's fill | the widget itself | G14 |
| `exit_transition` of `menu`, `tooltip`, `popover`; `combo_box.list_exit_transition`; `Timing::QuartOut` | the panel's `PartFrame`, on `frame::Fade` or base's `Presence`; the host's tooltip | G15 |
| `spinner.fade` | `widgets::Spinner` | G14 |
| `motion_tokens.fast`, `standard` | two durations of component's `Theme::motion` | G15 |
| `timings.tooltip_reshow_ms`, `tooltip_reshow_delay_ms`, `tooltip_linger_ms`, `tooltip_hide_per_char`; `tooltip.glides` | the host's tooltip; `TooltipDefaults` for component's | G15 |
| `list.grid_shown`, `alternate_rows`, `ascending_arrow_up` | `TableParts` | G7 |
| `toolbar.button_takes_focus` | `Button::toolbar` | G3 |
| spinner `Icon`, 32 px, 2000 ms, `spinner.room` | `widgets::Spinner` | G14 |
| `colors.spelling_error` | the field's editor style | G4 |
| `group_box`, `message`, `tag`, `badge`, `breadcrumb`, `sidebar` | builders for component's `GroupBox`, `Tag` and `Sidebar`; widgets of ours for the rest, `widgets::Sidebar` among them | G17 |
| `TextStyle::centre_baseline` | the labels our widgets lay | G18 |
| `states(…)` (shared §2.1) | the arc's stroke and least size; the text on a status colour | G14, G2 |

## All rows and the unit that ends each

Backlog, 64 rows:

| | | | | | |
|---|---|---|---|---|---|
| 31: G16 | 191: G14 | 385: G14 | 493: G11 | 558: G14 | 789: G4 |
| 829: G17 | 1005: G2 | 1999: G6 | 2102: G9 | 2214: G3 | 2229: G12 |
| 2254: G1, G8 | 2461: G8 | 2478: G14 | 2502: G4 | 2530: G7 | 2540: G15 |
| 2878: G18 | 2990: G12 | 3008: G9 | 3040: G4 | 3055: G8 | 3077: G16 |
| 3089: G4 | 3108: G3, G4, G8 | 3139: G13 | 3148: G3 | 3209: G3 | 3266: G6 |
| 3290: G1, G12 | 3311: G3, G4 | 3334: G2 | 3370: G9, G3 | 3387: G6, G9, G12 | 3499: G6, G7, G9, G8 |
| 3564: G8 | 3813: G6 | 3815: G15 | 4130: G2 | 4148: G17 | 4220: G17 |
| 4261: G3 | 4562: G8 | 4626: G11 | 4718: G5, G8, G9, G10 | 4734: G3 | 4741: G6 |
| 4867: G8 | 5034: G15 | 5182: G12 | 5194: G2 | 5295: G11 | 5309: G14 |
| 5369: G3 | 5420: G2 | 5432: G4 | 5481: G2 | 5523: G5 | 5573: G5 |
| 5605: G10 | 5634: G10 | 5858: G15 | 5936: G1 | | |

Limits, 27 rows:

| | | | | | |
|---|---|---|---|---|---|
| L18: G5 | L19: G3 | L20: G12 | L22: G9 | L23: G9 | L24: G7, G8 |
| L25: G6, G7 | L26: G1 | L28: G1 | L33: G3 | L38: G3, G4, G8 | L39: G3 |
| L41: G8 | L42: G14 | L43: G6 | L46: G11 | L48: G11 | L49: G14 |
| L50: G11 | L74: G14 | L168: G1, G12 | L169: G3, G5, G8, G9, G10 | L170: G3, G8, G9 | L171: G2 |
| L175: G15 | L214: G16 | L218: G15 | | | |

Exceptions, 37 rows:

| | | | | | |
|---|---|---|---|---|---|
| 148: D1 | 167: D1 | 174: G16 | 189: G9 | 196: G9 | 203: G9 |
| 209: G9 | 221: G9 | 227: G9 | 236: G9 | 267: G18 | 409: G9 |
| 424: G16 | 474: G9 | 493: G18 | 548: G18 | 560: G4 | 569: D1 |
| 615: G18 | 644: D1 | 662: G18 | 670: G14 | 698: G18 | 711: D1 |
| 717: D1 | 723: G18 | 738: D1 | 769: G4 | 775: G4 | 797: G4 |
| 804: G4 | 831: G8 | 843: G13 | 862: G13 | 869: G16 | 951: G10 |
| 972: G10 | | | | | |

**128 rows.** Counted by a script over the three tables: every row whose column `release` names `0.8.3` and whose
column `crates` names gpui (or the connectors). It compared the keys with the lists above and found none missing and
none too many. `exceptions.md` has no column `crates`; its 47 rows were sorted by reading: 37 compare gpui, the other
ten are iced's and egui's (182, 400, 965, 993) and iced_aw's (101, 103, 104, 106, 108, 109). L176, L177 and L231 name
native-theme alone and repeat 3815 and 5936, 4148, and 493. 1649 names gpui only to say that it draws KDE's 1 px
already.

## Open

1. **L171, the diff's code size.** component multiplies the monospace size by the window's rem over 16 (`diff/mod.rs`,
   `render_diff`). Two ways: an element that wraps the `Diff` in `Window::with_rem_size(16 px)`, or the
   `mono_font_size` token raised by 16 / UI size for code only. The first changes the diff's other rem sizes, the
   second every other reader of the token. *Trial:* the wrapper round one `Diff` at 13 px, its header and buttons
   measured. If they change, their sizes are set back by the refinement; if that does not reach them, `[toolkit]`.
2. **5523, Settings and the dock's outer edge.** Both call component's own handle inside. *Trial for Settings:* our
   sidebar and a one-page `Settings` whose sidebar is 0 wide, side by side in our `h_resizable`, the hairline at its
   left edge clipped away; does search over pages have to be ours then? *Trial for the dock:* our line laid over the
   edge in `render_dock`; does the pill under the pointer show beside it? Both small: KDE's line is 1 px, as
   component's, so colour and hover differ only.
3. **Component's `Command`, `Tree` and settings page cannot hide their bar.** *Trial:* a `ScrollbarThumbStyle` with
   inset 0 and the track's width as the handle's, filled with a background that is clear at both sides. If gpui's
   two-stop gradient cannot make the two hard edges, these three keep a handle 13 px short, or get a widget of ours.
4. **L46, coloured icons in component's own glyphs.** Answered 2026-12-15 (G11): component draws three such names
   itself. Left: `WidgetIcons::report()` under `breeze` and `breeze-dark` lists every name of the 107 whose file has
   several colours and whether a `-symbolic` form exists; G11 takes it.
5. **2990, the search panel of a text field and the dock's small buttons.** *Trial:* a search panel of ours over
   base's `SearchSession`, opened by our layer before component's action runs (`capture_action`). If the action cannot
   be taken first, the panel is `[toolkit]`. A panel of ours carries every option component's 1.0.0 panel has, the
   whole-word toggle (`input/search.rs`, `WholeWord`) among them, so taking it over loses nothing.
6. **L49, the Markdown task box.** *Trial:* a list item rendered by a `MarkdownExtensions` entry of ours (base
   `text/markdown_ext.rs`). If extensions cannot replace a list item, `[toolkit]`. *Result (read, G14):*
   `[toolkit]`: an extension can replace the list item but not keep its click; the handler that toggles a task is
   private to base's node rendering (`text/node.rs`, `task_toggle_handler`).
7. **L175, component's own tooltips.** Those of component's widgets that have no widget of ours know one delay,
   `TooltipDefaults`, which base reads at each request (`tooltip.rs`, `request_show`). *Trial:* the host sets it to
   `tooltip_reshow_delay_ms` while its own time runs, and back; does component's next tooltip come after 20 ms, and
   does `TooltipDelayWrite` not take the short delay for the application's? If it fails, these tooltips keep the one
   delay, as `[toolkit]`. *Result (G15):* both hold, and a test keeps them, after a tooltip of ours alone:
   component's showing gives no event, so ours waits the whole delay after one of component's, as `[toolkit]`.
   *Decided after G15's review:* component's keep the long delay always. 20 ms after ours one of component's came while
   ours still lingered or vanished, two tooltips at once, and nothing but its delay can hold it back.
8. **31, hinting.** *Trial:* one word at 13 px with hinting off in fontconfig, in gpui and in a Qt application.
9. **3077, the frame.** Component's plugin sets the window's inset to 20 px at every render
   (`Window::set_client_inset`), and nothing switches it off. *Trial:* a `RootPlugin` of ours outside it, with our
   inset set later in the same frame, on KWin under Wayland: does the window keep its size while it is resized, and do
   dialogs keep to the frame? If not, `[toolkit]` with that trial.
10. **Shadows within 1/255.** gpui's shader is an approximation of a blurred round rectangle, not the Gaussian itself
    (`gpui_renderer_wgpu` `shaders.wgsl`, `prepare_blurred_rounded_rect`), and cuts at three sigma. *Trial:* the shadow test
    of G1, after its first step and before the rest of it. If it misses at the corners, several layers are fitted, and
    only then a mesh. *Answered by G1:* gpui's shadow missed by up to 4.58 steps at the corners and 26.17 for a layer
    with no blur moved by a fraction of a pixel (K8); a corner radius fitted to its shader by up to 1.75; the mesh is
    within 0.71 at scale 1 and 2 on both engines, and at 1.25 off the device grid under a translucent fill.
11. **G4's order of work.** That a `canvas` before the field runs after `Input::render` and before the shaping follows
    from gpui's phases; GPUI Fast keeps layouts between frames, and that part of it was not read. *Trial:* a red
    placeholder, two frames, both engines. If Fast skips the canvas, the layer becomes an element that sets the style
    in its own `request_layout`.
12. **G4, a password's selected letters.** base draws no decoration in a masked field, so the bullets keep the text's
    colour. *Trial:* the whole field's text colour switched while all of it is selected; a part of it selected stays
    wrong, and is `[toolkit]` if nothing else is found. *Answered by G4:* the switch holds on GPUI Fast's painted glyphs
    under kde-breeze light (`a_password_all_selected_takes_the_selected_colour`); a part selected keeps the text's
    colour, `[toolkit]`.
13. **G7's selected cell while a sheet is open, and under a bar that floats.** With a sheet its text is not deferred
    and lies under component's opaque fill, so it cannot be read beside the sheet, nor in a table inside one. Over a
    floating bar it is drawn although the bar should cover it. *Trial:* the whole table painted in one
    `Window::paint_layer`; a line of text is a layer of its own, and gpui draws inner layers above everything of the
    outer one (`scene.rs`, `pop_layer`), so the text would be above the fill without being deferred. Does the table's
    own order survive (fills, lines, icons, a bar that floats), on GPUI Fast too, whose `paint_layer` also takes
    bounds? If it does, it takes the place of the deferred element; if not, these two cases stay, as `[toolkit]`.
    *Answered by G7:* it does, on both engines (`widgets::TableLayer`; `tables.rs`,
    `a_selected_cells_text_lies_above_its_fill_in_one_layer` and
    `a_layered_tables_text_ends_at_its_header_and_fixed_column`): a layer's own shapes share one order and are drawn
    by kind, the text lines are layers inside it, so the selected cell's text is drawn after `table_active`, every
    text shown stays inside the rows' and the scrolled columns' viewports, and a box painted after the table is drawn
    after its text. A bar inside the table that is a layer of its own (gpui-base's scroll bar) stays above the text.
    No deferred element and no `sheet_open` are built.
14. **G6, stopping base's chain.** base claims the wheel for the area under the pointer in the capture phase through a
    global (`scroll_bounce.rs`, `claim_scroll`, `ScrollOwner`). *Trial:* does `WheelChain`'s capture listener, on the
    element around the area, run before base's claim and stop the event so the page does not move, on both engines?
    If not, `Some(false)` cannot be honoured, and it is `[toolkit]`. *Answered (G5 G6 review, item 4):* base moves
    the area that takes the wheel in a capture listener laid after its children, so a listener laid after
    `WheelChain`'s child, in the capture phase, runs after the areas inside and before the page's, on both engines
    (`with_no_chaining_the_page_stays_at_an_inner_end`, `with_no_chaining_an_area_inside_an_inner_end_scrolls`); in
    the bubble phase it runs after the page has moved.

*As built (checked 2026-12-26, gpui `aa06b84a6`):* 1 by the first way, `widgets::diff_sized`, which letters the `Diff` at
the theme's monospace size whatever the window's rem (`ce8a1cb9f`, 2026-12-16; L171); 2 and 3 tried on 2026-12-16
(`32ea1e597`): a line of ours over Settings' and the dock's dividers and one thumb style on base's bars, none of which
can be mended from outside the toolkit, so they stay `[toolkit]`; 5's trial passed, and `widgets::CodeEditor` carries
the search panel of ours (`cbdc449f7`, 2026-12-16). For 8, 9 and 11 no commit of the lane names a trial or a result,
and none was found here; G16 sets the text rendering mode from `typography.rendering` (`bcd2ac0b0`), which is not 8's
trial.

*As built (checked 2026-12-28, `496a39f72`):* 2's and 3's rows, 5523 and 3387, are `[error 0.8.4]` as upstream
candidates (retagged 2026-12-27), not `[toolkit]`. 8: Qt's half of the trial ran in gpui round 37c (three pictures for
hinting off, slight and full); gpui's half is the entry "gpui's text does not follow the system's font hinting",
`[error 0.8.4]`. For 9 and 11 no trial was found; 3077 is `[error 0.8.4]`, an upstream candidate.
