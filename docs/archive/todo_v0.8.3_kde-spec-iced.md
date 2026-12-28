# v0.8.3 (KDE): specification, the iced lane

Status: written 2026-12-14, not yet approved. Part of
[todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md), here "the shared part". Read in the code of branch
`v0.8.3-rc1` and in the sources of iced 0.14.0, iced_core 0.14.0, iced_widget 0.14.2, iced_wgpu 0.14.0,
iced_tiny_skia 0.14.1 and iced_aw 0.14.1. Nothing was built, drawn or run: each "iced can" below was read, not
tried. What needs a trial stands under "Open" (O1 to O13).
Approved with the plan on 2026-12-15 at 11:17 (the ledger). Built on `v0.8.3-iced` from 2026-12-15: T0 (`ce87ea18b`),
T3 (`260e51e7e`) and every unit I1 to I21 in commits that name it, on 2026-12-15 and 2026-12-16 but for later tails
(I11 to 2026-12-22, I1 to 2026-12-25), partly by a second builder on `v0.8.3-iced-b`, all of whose work is in the lane;
then rounds 1 to 59, from 2026-12-21, on the rows measured during the build and the datums decided after the units.
Not finished. Checked on 2026-12-26 against iced `6ed977c28`, with core `80c50b6d6`: every public item this part
names in a code block is in the crate; of the names in backticks, the seven not found are iced's, iced_aw's or the
showcase's helpers since removed. I2's paragraph on the status classes was brought up to date by the lane itself
(`ae73abe50`, round 26), which this branch does not yet hold. Then rounds 61 to 72b, the last on 2026-12-28
(`094b7de54`), with which the lane converged; merged into `v0.8.3-merge` (`77624e63e`) and fixed there by the merge's
round M1 (`496a39f72`). Checked again on 2026-12-28 against `496a39f72`: the lane's rows against `docs/todo.md`
there, the moves to 0.8.4 by the triage of 2026-12-27 (scope ruling of 2026-12-27: 0.8.3 fixes only what it brought
in) and the reviews of the merge. What the build did otherwise than written is marked *As built*.

*As built, beyond the units:* the rounds drew the model's later fields (the shared part's §2.6, *As built*), which
this part does not list. Of them, `tooltip.dismissal`, `scrollbar.interaction`, `toolbar.layout`,
`window.window_icon_rule` and `ThemeContext::title_bar_direction` are read by no library source of the crate at the
head checked, nor the calendar's `table_placement`: the calendar is iced_aw's `DatePicker`, with no date table of ours.
At `496a39f72` the same, and `timings.tab_slide` (core round 83) is read by no connector. Rounds 70 to 72b added
`widgets::fades_unmapped` and `transitions_unmapped`, which name the fades and transitions the widgets do not draw as
stated, as gpui's do.

"Connector" is `native-theme-iced`. A toolkit file without a crate name is iced_widget's. KDE rows with a letter D, U,
B or R are those of `kde.md`, with K or S those of `kde-more.md`. "Own" means written by us, not copied. N1 to N10 are the
core lane's units in the [plan](todo_v0.8.3_kde-plan.md).

## Rules for every unit

- **Where it goes.** One new public module `widgets` (feature `widgets`), as the gpui connector has. The existing functions
  (`styles::*`, `switch`, `radio`, `focus_ring`) keep their signatures. An application that keeps iced's widget keeps
  its style function; the README says what only our widget draws.
- **Signatures.** A constructor takes `r: &ResolvedTheme`, captures what it needs by value and returns `Mapped<_>`. `M` is the
  message, `R` the renderer; below, `El<'a>` stands for `iced_core::Element<'a, M, Theme, R>`.
- **The bound on `R`** is `iced_core::Renderer`, with `text::Renderer` where text is drawn and `svg::Renderer` where a mark or an
  icon is; `image::Renderer` is added only if T3 (I1) takes the pictures. No canvas, no shader: a canvas is smooth only with
  `Settings::antialiasing`, and a primitive of iced_wgpu is not drawn by tiny-skia.
- **Code that works in the showcase moves** into the connector and is deleted there (`ghost_button`, `menu_row`, `menu_title`,
  `MenuTitles`, `menu_width`, `sized_menu`, `list_row`, `list_row_fill`, `tab_row`, `basic_table`, `drawable_font`,
  `register_weight`). It is not written twice.
- **A tree's state is read through its variant** (`tree::State::Some`, then `downcast_ref`), as `focus_ring.rs` does, since
  iced's own downcasts panic.
- **Focus.** Each focusable widget of ours reports itself through `iced_core::widget::operation::Focusable` in `operate`, so
  `focus_next` and `focus_previous` reach it. It draws the ring of `part_ring_look`, with the trigger rule of
  `focus_ring.rs`. Space and Enter press it, as in egui, once for each press of the key (a repeated `KeyPressed` is passed
  over); a check box, a radio button and a switch take Space and Select alone, at the key's release, as Qt's
  `ButtonPressKeys` and `QAbstractButton` (`keyReleaseEvent` → `click`), and leave Enter uncaptured for the dialog's default
  button. A left press on it gives it the focus and a press elsewhere takes it away, as Qt's `StrongFocus` and iced's text
  input do. A disabled widget is no Tab stop and holds no focus.
- **Less motion.** Where the theme was resolved with another `MotionPreference` than `Full`, our widgets animate nothing (shared
  part, §2.5). Waiting times of tooltips and submenus are no motion and stay (K110), and so does the caret's blink.
- Each unit updates `contract/homes.rs` (its `UNREAD_*` entries go), the README's *Limits*, the showcase sample and its Widget
  Info; what a widget of ours draws outside a style function comes from a look function of the crate, which the walk reads
  too. Its report names its point in ROADMAP and its `[parity]` exceptions in
  `docs/showcase-exceptions.toml`; the plan's D1 removes them.

## Order

| unit | what | size | waits for | of the core |
|---|---|---|---|---|
| T0 | the first step of I2: no line and no shadow fails the theme; every preset maps | S | - | - |
| I1 | the part painter: shadows (first T3), one-sided lines, outline beside the fill | L | - | - |
| I2 | looks with no function | M | T0, I1, I4 | §2.1 for 1005 |
| I3 | fonts and the start settings | M | - | - |
| I4 | button: focus, icon by state | L | I1 | §2.6 for 2214 |
| I5 | slider: focus, disabled, ticks | M | I1 | - |
| I6 | text field and text area | L | - | - |
| I7 | scroll bar | M | I1 | §2.6 for the wheel |
| I8 | drop-down and combo box; the row painter | L | I1, I6, I7, I13 | §2.6 |
| I9 | menu | L | I1, I4, I13 | §2.4, §2.6 |
| I10 | tab bar and side bar | L | I1, I4, I8 | §2.6 |
| I11 | list and table | L | I1, I7, I8, I13 | §2.6 |
| I12 | splitter | S | - | - |
| I13 | marks; check box, radio button, switch, number input | L | I1 | §2.3, §2.4 |
| I14 | segmented control | M | I4 | §2.6, §3.1 |
| I15 | popover, tooltip, dialog: how they appear | L | I1, I2, I4, I21 | §2.5, §2.6 |
| I16 | spinner and progress bar | M | I1, I17 | §2.2, §2.6 |
| I17 | icons in the user's colours | S | - | §3.4 (N7) |
| I18 | motion | M | I4, I5, I7, I8, I13, I14, I21 | §2.5 |
| I19 | group box, badge; pickers, slide bar | M | I1, I4, I13 | §2.7 (N10) |
| I20 | trials for `[toolkit]` | M | I13 | - |
| I21 | `Fade` | S | - | §2.5 |

The order is the plan's (§2, batches).

"Of the core" names the shared part's section whose types (N1) or values the unit reads. What needs a type can be built
with test values as soon as N1 is in.

## I1 — The part painter

*Ends:* backlog 5936 (iced's part), 2254 (its point 5, with I4 and I8); limits L120, L124, L125, L165, L176 (shadows).
Still true: `styles::shadow` takes the first outer layer and drops its spread.

*What iced has.* `iced_core::Shadow` is one layer without spread. Both renderers draw it as a smooth step that is never stronger
than half its colour (`solid_fs_main` in iced_wgpu, `Engine::draw_quad` in iced_tiny_skia). At a blur of 0 its two limits are the
same number. iced_tiny_skia also paints it under the fill. So no list of such shadows meets §4.

*Built:*

```rust
/// `content` on `part`'s box: its shadows, fill, stroke and corners.
pub fn part_box<'a>(part: &PartStyle, home: &'static str, text: Option<&TextStyle>,
    content: impl Into<El<'a>>) -> Mapped<El<'a>>;
```

and in the crate one `paint_part(renderer, bounds, &look)`, which all our widgets call. `look` is built from a part at a
query, or from a style function's `Background` and `Border` with a part's shadow layers.

- **The shadow's strength.** For each pixel round the box the Gaussian's formula gives every layer's strength: along one axis in
  closed form, across rounded corners summed. The layers are laid over each other into one colour and one alpha, and the part's
  box, with its rounded corners, is cut out. A pixel the box's edge crosses, which the box covers by a share `c`, holds the
  outer layers' alpha `a` times `(1 − c) / (1 − c·O)`, `O` the alpha of everything drawn over the covered share,
  composited: the fill's `f` (0 without a fill), and where the stroke covers the pixel `O = 1 − (1 − f)(1 − σ)`, `σ` the
  stroke's alpha (on the translucent-outline path, where the fill ends at the band, the stroke's alone). Once they are laid
  over it the pixel holds `O·c + a·(1 − c)`, the two mixed by their areas (shared part §4: no shadow under the box); with
  nothing over it `a·(1 − c)`, under an opaque fill or stroke `a`. Inner layers are the same, cut to the inside and painted after the fill. No layer is
  drawn where the theme states that there is none (the bit `SHADOWS` set and no list). Where it states nothing, a box of ours
  has no shadow, as iced's container.
- **How it is drawn is decided by the plan's T3,** the first step of this unit, between two ways:
  - *(a) plain quads:* alphas are rounded to steps of 1/255, and neighbours with the same one are joined into rectangles, each one
    `Renderer::fill_quad` without a border or a shadow, snapped only where no scale is stated (below). Counted by a script with K1's two layers on a menu of
    200 x 250: 1,564 rectangles; one layer of blur 24 on 300 x 200: 2,296.
  - *(b) four corner pictures* (`image::Renderer::draw_image`) with one picture pixel for each pixel of the screen, and the straight
    edges as strips of quads 1 px wide. Most of (a)'s cells lie in the corners.

  The cheaper one that meets the shared part's §4 on both renderers is taken: T3 took (a), quads on cells of **physical**
  pixels (O1, O2). Decided 2026-12-15 (the session and one `design` check):
  - **How it is computed.** Not with the test reference of `tools/test-fixtures` (34 to 235 ms a frame for a resizing
    dialog), but by a fast method of the connector's own, tested against that reference within 1/255: a nine-slice, the
    corner patches computed once per (corner radii, layers, scale) and each straight edge as a 1D profile, laid out at any
    size. It is exact within the reference's reach, since a pixel of an edge away from the corners depends only on its
    distance from that edge.
  - **Where it is kept.** One thread-local cache in the crate (`RefCell`, taken with `try_borrow_mut`; where that fails the
    patch is computed uncached), keyed by corner radii, layers, the fill's alpha and the box's edges on a grid of 1/1024 px (the
    scale's noise rounded away), bounded at 8 MiB, least recently used dropped, the entry in use kept. A shadow whose cells
    alone would exceed the 8 MiB is not drawn: `Unmapped` where it does at scale 1, left out where a larger scale brings it
    there. I1's test prints the real size of KDE's set at scales 1, 1.25 and 2; the bound stands
    while that is under half of it. A fading shadow (I15) fades over cached geometry, not a new key each frame.
  - **How the painter learns the scale.** iced 0.14 gives a widget none (no accessor on `Renderer`; `Limits`, `Layout` and
    `Shell` are logical; X11 sends no `Rescaled` at the start), so the application supplies it:
    `pub fn window_scale_changes() -> Subscription<window::Id>` (on `Opened` and `Rescaled`, through
    `iced_futures::event::listen_with`; the feature `widgets` gains `dep:iced_futures`) and
    `pub fn window_scale<'a>(scale: Option<f32>, content: impl Into<El<'a>>) -> El<'a>`, a wrapper transparent in the tree
    (`tag`, `state`, `children`, `diff` are the content's) that sets a thread-local `Cell<Option<f32>>` while it draws its
    content and each overlay, nested ones included, and restores the previous value after. The application asks
    `iced::window::scale_factor(id)` for each id, multiplies it by its own `Program::scale_factor` where it sets one, keeps it
    per window and wraps each `view`'s root; the README shows these lines and the showcase uses them. Unwrapped, `None`,
    non-finite or not above 0: drawn as for scale 1 (exact at 1, coarser above; the README's *Limits* gives O2's figures).
  - **Tests.** Headless: §4's cases through `window_scale(Some(s), ..)` at 1, 1.25 and 2 within 1/255; `None` at scale 1
    within 1/255; `None` at scale 2 equals the scale-1 picture with every pixel doubled. Scope: an overlay's shadow meets §4
    at 2; two trees at 1 and 2 drawn alternately each meet it; an unwrapped tree after a wrapped one gets scale 1. Real
    windows: an example using only the README's lines takes `iced::window::screenshot(id)`, checks that its
    `scale_factor` equals the scale passed and §4 on the pixels, under Xvfb with `WINIT_X11_SCALE_FACTOR` 1, 1.25 and 2 and
    under a hidden `kwin_wayland` at 1.25, there also after `kscreen-doctor` changes the scale while the window is open; one
    run with the application's `scale_factor` 1.5. **Not tried yet, so tried here:** a box off the physical grid (one at
    logical x = 13 at scale 1.25, and one inside a scrolled `scrollable`); if it misses §4, that is a `[toolkit]` trial
    (C13) with its numbers.
- **Snapping.** `snap` acts in iced_wgpu only; iced_tiny_skia never reads it. Where the window's scale is stated the cells lie on
  its physical pixels already and are drawn with `snap: false`: in a page scrolled to half a pixel a snapped cell goes whole onto
  the row beside it (K6 at 1.25: 46.9 steps off, 27.9 unsnapped). Where none is stated they are drawn with `snap: true` (24.8
  steps, 47.8 unsnapped).
- **What T3 has to look at.** At a fractional scale or place each cell
  of (a) is smoothed at its edges there, and two neighbours can leave a seam: the test is made at scale 1.25 too and looks
  at it. For (b): a picture is drawn above all quads of its layer, so the test puts a neighbour within the shadow's reach; and a
  *stretched* picture is misplaced by iced_tiny_skia (`raster::Pipeline::draw` cuts the position to whole pixels before
  scaling), which is why the pictures are not stretched. (b) needs `iced_widget/image`, which the default feature `spinner`
  turns on already; `widgets` then turns it on as well.
- **If neither way meets §4** the numbers of both go to the session, which decides what is drawn. Until then `styles::shadow`
  stays, our boxes draw no shadow, and the rest of this unit and of the lane goes on.
- **A line on one side** (`Stroke` per side): one quad per stated side. A uniform stroke is one quad with a border and no fill. A
  per-side stroke that `Stroke::prevailing` does not reduce and that meets a rounded corner draws no line; the fill, the
  corners and the shadows stay, nothing is `Unmapped`, and the README's *Limits* names it.
- **Where a part's fill ends under its line** (L125; design run 13). A line lies inside its part's box whatever its `align`;
  `align` says where the fill ends (`StrokeAlign`): the painter draws the fill first, a shape of its own on the box inset by 0,
  half or the whole line's width with its corners' radii less by the same, then the line over it in its own colour, one
  path for opaque and translucent lines. A line narrower than a device pixel is one device pixel at its share of the alpha.
- `styles::*` keep one quad, since iced draws it, in the colour the module `mapping` computes; a `widgets::Button` draws its
  style function's answer, which holds the fill in a translucent line's colour already, so that fill ends at the line's inner edge.
  Where one of iced's own widgets draws the part, the contract's border colour, and the limit is recorded (shared §2.5).

*Not used:* gradients, which differ between the renderers: iced_wgpu eases between two stops, iced_tiny_skia does not.

*A condition:* iced's feature `web-colors`, one of its default features. Without it iced_wgpu blends in linear light
(`GAMMA_CORRECTION`), and alphas worked out for sRGB miss by more than 1/255. The README says so.

*Tests:* §4's, read back from `iced_test`'s snapshot, with `web-colors`, on tiny-skia in CI and with `ICED_TEST_BACKEND=wgpu` on this
machine; one stated side draws one quad; a translucent outline over a translucent fill gives the same pixels on both. *Waits
for:* nothing. K1 to K3, K7, K8 and K11 to K14 are values. T3 (O1, O2) first. **L**

*As built (checked 2026-12-28, `496a39f72`):* the crate's painter draws a line per side and the fill under a translucent
line as written (`cb206dabe`, `72769ab02`); iced's own widgets through `styles::*` keep one stroke and may show the fill
under a translucent outline on tiny-skia, so L120 and L125 are `[error 0.8.4]` (retagged 2026-12-27, older than 0.8.3).

## I2 — Looks with no function; every preset maps

*Ends:* backlog 3635, 1005 (iced's part); limits L117, L139, L143, L144 (the link), L163. C10's test for this connector.

**First step (the plan's T0), before the core's corrected values arrive.**

- A line on one edge never fails the theme. Where iced takes one border and the stated stroke does not reduce to one
  (`Stroke::prevailing`), the style function hands iced a border of width 0 with the stated corners instead of `Unmapped`
  (`mapping/borders.rs`, `line_width`, `tab_flares_look`). `toolbar_rule` and `toolbar_border_line_width` read the stroke's bottom
  side, since the rule under a tool bar is that line. The README's *Limits* says so. The test that expects an error for a stroke of
  two and two sides now expects the border of width 0.
- A stated shadow never fails it either. `styles::shadow` gives none or one already; the test keeps it so.
- **C10's test:** every preset in every scheme, contrast and window state, and every reader's test data, maps in every public
  function without an error. No preset of today holds the values this step is for, so the test also maps each preset patched with
  them: a line on one edge of every part, no least width, and a shadow of two layers on every panel and the tooltip.

**Then:**

```rust
// styles
pub fn button_flat(r, checked: bool) -> Mapped<impl Fn(&Theme, button::Status) -> button::Style + ..>;
pub fn link(r, visited: bool) -> Mapped<impl Fn(&Theme, button::Status) -> button::Style + ..>;
pub fn button_background(r) -> ..;  // as iced's `button::background`
pub fn checkbox_status(r, status: StatusRole) -> ..;      // and progress_bar_status
pub fn container_status(r, role: StatusRole) -> Mapped<impl Fn(&Theme) -> container::Style + ..>;
pub enum StatusRole { Accent, Secondary, Success, Warning, Danger }   // non-exhaustive
// widgets
pub fn popover(r, content) -> Mapped<El>;   // and status_bar, tool_bar, card, dialog
pub fn close_button(r, on_press: M) -> Mapped<Option<El>>;
```

- `button_flat` is the showcase's `ghost_button`. `link` reads `link.label(VISITED)`; whether a link was visited the
  application says. `button_link` stays, as `link(r, false)`.
- The boxes are `part_box` of the part (`popover.panel`, `status_bar.bar`, `toolbar.bar`, `card.container`, `dialog.panel`)
  with its padding and text colour. The status bar's line is so drawn at the top alone (B19). The tooltip's box is I15's.
- The status classes take the widget's own geometry and `colors.accent`, `.success`, `.warning`, `.error`: fill, and the text on it.
  `container_status`'s box takes the theme's corners and line: `Success`, `Warning` and `Danger` those of `message.container` of
  their kind (`Danger` the `Error` kind's), `Accent` and `Secondary` those of `card.container(NONE)`; iced's own container's,
  square and no line, where the theme states them not, and `Unmapped` where they are stated in a form iced cannot draw; never
  iced's `rounded(2)` (iced round 26, 6727b861e; limits L163 closed in 3b80debcb).
  `Secondary` is `colors.window.foreground_muted` with `colors.window.background` on it. `container::rounded_box` becomes `card`.
  For a message or a badge the README names `styles::aw::badge` and the parts `message` and `badge`, which put no text on a solid
  status colour.
- **1005:** where `states(RequiredValue::StatusForeground(kind))` is `false`, `override_colors` leaves the text iced itself pairs with that
  status colour (`palette::Pair::new`, which picks a readable one), and the status buttons and classes read that. Where a theme
  states it, it is the text on the fill, as today.
- `close_button` is I4's `Flat` button with the icon of `IconRole::WindowClose`; `Ok(None)` where the theme's icon set has no
  such icon (I15's dialog then shows no close button). The README tells an application to put it in the
  card's head instead of `Card::on_close`, whose closure reads the default class.
- `button_background` is the flat button's look with each status's fill laid over the opaque window background.
- `container::dark` stays iced's: a fixed black box no platform states.

*Decided:* boxes are widgets and not container styles, because a `container::Style` has one shadow and one border.
*Tests:* each new function's style equals its homes, through the contract's walk; a status bar draws one line; the text on a status
fill with the foreground stated and not. *Waits for:* T0 for nothing; the rest for I1 and I4. **M**

*As built (checked 2026-12-28, `496a39f72`):* 3635 is `[toolkit]`: tried in iced round 62 (2026-12-26), the card's
close button still reads iced_aw's default class; the upstream draft is beside its rationale, not posted.

## I3 — Fonts and the start settings

*Ends:* limits L140, L141.

```rust
pub fn settings(r: &ResolvedTheme) -> Mapped<iced_core::Settings>;   // feature `system-fonts`
```

- `settings` fills `default_font` from `typography.body` and `default_text_size` from its `size_px`; the rest is iced's. An
  application passes it to `Application::settings`.
- `font` gives a font iced can draw: what the showcase's `drawable_font` and `register_weight` do, moved here. It files a copy of
  a variable face at the asked weight in iced's font database (`iced_graphics::text::font_system`, reached as
  `iced_widget::graphics`), else asks for the family's nearest weight. `system_font_family` stays as it is.
- **The feature `system-fonts` also enables `dep:iced_widget`,** since `font` stands under it alone. iced_widget 0.14.2 and
  iced_renderer 0.14.0 have no default features, so an application gets none it did not ask for. As with `widgets` today,
  iced_renderer refuses a release build in which nobody chose a renderer; an application that uses `iced` has chosen one. The
  gate builds `--no-default-features --features system-fonts` once (a debug build).

*Decided:* inside `font`, not a function beside it: an application that does not know of the second call gets the monospace bold.
*Stays:* iced fixes both defaults when the renderer is made, so a text without a size keeps the size of the start after a change
of the theme. That is below the widget; its trial is O10.
*Tests:* the showcase's own on a database of fixtures, moved; `settings` under `kde-breeze` is Noto Sans at 13. **M**

## I4 — Button: focus, icon by state

*Ends:* backlog 2214; limits L126 (buttons), L136.

```rust
pub struct Button<'a, M, R>;
impl Button { pub fn new(r, kind: ButtonKind, label: impl Into<El>) -> Mapped<Self>;
    pub fn icon(self, icon: Icon) -> Self;   pub fn on_press_maybe(self, m: Option<M>) -> Self;
    pub fn checked(self, on: bool) -> Self;   pub fn id(self, id: Id) -> Self; }
pub enum ButtonKind { Plain, Primary, Default, Flat, Danger, Success, Warning, Link, Toolbar }   // non-exhaustive
pub struct Icon;
impl Icon { pub fn in_text_color(handle: svg::Handle) -> Self;   // one colour: the state's
    pub fn in_own_colors(handle: svg::Handle) -> Self; }          // keeps them, with the state's opacity alone
/// An svg drawn in the text colour its surroundings hand down.
pub fn text_icon<'a>(handle: svg::Handle, size: f32) -> El<'a>;
```

- A widget of ours like `SwitchBox`: one child for the label, the icon drawn by us. Its look in each state is what the existing
  style functions give for that status; focused, `button.body(FOCUS_VISIBLE)` and its ring. The shadow is the state's
  `button.body(..).shadows` through I1, so it goes while pressed, checked and disabled (K7).
- The icon takes `button.icon(state)` or `toolbar.button_icon(state)`: its colour where stated, else the label's in that state, and
  its opacity (`iced_core::svg::Svg::color`, `opacity`). `Svg::color` recolours every visible pixel, and a handle does not
  say how many colours it has, so the application says it with `Icon`'s two constructors.
- The gap is `button.icon_text_gap`, the least size and padding those of `button_content_min_size` and `button_padding`.
  The icon is as large as `button.icon` (`toolbar.button_icon`) states, else as its handle (`measure_svg`).
- `checked` has a look of its own on `Plain`, `Flat` and `Toolbar`, whose style functions take it. Another kind keeps its
  fill, line and label, and its part is asked with `CHECKED` for the shadow, the focused line and the icon.
- `Toolbar` is no Tab stop where `toolbar.button_takes_focus` is `Some(false)`.
- **In the crate, a kind for a menu's titles and rows** (I9): it reports no `Focusable`, as iced's buttons there report none today,
  and takes "enabled" apart from the message, so that a title or a submenu's row without a message does not look disabled.
- `text_icon` is for iced's own button, which already hands its content the label's colour (`renderer::Style::text_color` in
  `Button::draw`). Only iced's `Svg` does not read it.

*Decided:* a widget, not a wrapper round iced's button: iced keeps the pressed state private, and a wrapper could not press by key.
*Tests:* for each kind and state the quads, the ring and the colour of both kinds of icon; Tab order; Space presses once; a press
dragged off does nothing; a tool button is passed over; a title without a message looks enabled. *Waits for:* I1;
`button_takes_focus` (§2.6) for 2214. **L**

## I5 — Slider: focus, disabled, ticks

*Ends:* limits L74, L126 (sliders), L142 (slider); backlog 558 (the handle).

```rust
pub struct Slider<'a, T, M>;   // new(r, range, value, on_change), vertical(), step(), shift_step(), on_release(), enabled(bool),
                               // backdrop(Color), ticks(impl IntoIterator<Item = T>, TickSide), id()
#[non_exhaustive] pub enum TickSide { Above, Below, Both }   // for a vertical slider left, right and both
// T: Copy + Into<f64> + num_traits::FromPrimitive, as iced's slider (`widgets` turns on `dep:num-traits`)
```

- Own widget: groove, filled part, handle and marks as `slider.*` states them for rest, hover, pressed, focused and disabled. The handle is hovered while the pointer is over the handle, the
  other parts while it is over the slider. Where `slider.disabled_opacity` is below 1 the slider is faded as one over
  `colors.window.background`, or over `backdrop`'s colour. The
  disabled fills are D2 to D4. The handle's shadow is K8 and stays while disabled; its ring is `slider.thumb`'s focus where stated,
  else the ring goes round the whole slider.
- A mark is `slider.tick_length` long and as thick as `slider.tick`'s least size across the line (its width for a horizontal slider, its height for a vertical one,
  asked with the orientation), 1 px where none is stated (U51: a 1 px line), in
  `slider.tick`'s fill. The marks up to and with the value are asked with `CHECKED` (K129: Highlight, the others the separator's
  colour, disabled all alike). Without a stated fill no mark is drawn. They stand beside the groove, away from it by
  `slider.tick`'s margin (K130: 1 on the side facing the groove, 0 on the far side; written for marks below or right of it and mirrored for the other side), the first and the last under the handle's centre at the ends.
  A value outside the range or not finite is left out. Each side that has marks makes the slider larger by what they reach
  beyond the handle (K130: 3).
- Without `ticks` there are none, as in KDE.
- Keys: arrows by `step`, Page Up and Down by `shift_step` (both named as iced's slider names them), Home and End.

*Tests:* quads per state in both directions; a mark under each value at the handle's centre, passed ones in their colour; keys; a
disabled slider answers nothing and is no Tab stop. *Waits for:* I1. **M**

## I6 — Text field and text area

*Ends:* limits L128, L129; backlog 1649 (iced's part: iced draws 1 px, which is right for KDE; from now on `caret.width` is read).

```rust
pub struct TextField<'a, M, R>;   // new(r, placeholder, value), on_input(), on_submit(), secure(), width(), id()
pub struct TextArea<'a, M, R>;    // new(r, &'a text_editor::Content<R>), on_action(), height(), id()
```

**Field: a layer of ours over iced's `TextInput`.** iced keeps the editing, the pointer, the clipboard and the input method. Its
style gets a transparent `value` and `selection`, so it paints neither text nor caret nor selection. We paint them: the caret at
`Paragraph::grapheme_position` of `text_input::State::cursor`, the selection, and the value with our own `text::Paragraph` in the same
font and size. The value is drawn in pieces that do not overlap, by the clip bounds of `fill_paragraph`: the parts outside the
selection in the text's colour, the part inside in `colors.text_selection.foreground`. Painted over each other the dark letters
would show at the edges of the white ones. The scroll offset has to equal iced's own, which keeps
the caret 5 px inside the right edge (`measure_cursor_and_scroll_offset`), or a click would miss its letter.

**Area: settings of iced's `TextEditor`.** Its `Highlighter` gives each piece of text a colour
(`TextEditor::highlight_with`). Ours gives the text colour and, *only while the area has the focus*, the selected colour between the two
ends of `Content::cursor`: iced paints the selection itself only then, and white text without it would be white on white.
A focus change causes no layout by itself, and iced compares the highlighter's settings only in `TextEditor::layout`. So
on a focus change the wrapper calls `Shell::invalidate_layout`, and its own `layout` builds the inner `TextEditor` anew with settings
that hold the focus; our `Highlighter::update` goes back to line 0, since iced colours only from `current_line` on.
`style.value` so colours the caret alone and can be the caret's colour, or transparent while it is hidden. A caret wider than
iced's 1 px is painted over it at the place iced reports to the input method (`Shell::input_method`).

- The caret blinks by `caret.blink_on_ms`, `blink_off_ms` and `blink_timeout_ms`, on its own clock, from the last change of text or
  cursor. `blink_off_ms` 0 is a steady caret.
- iced's own clock would hide the area's caret too. Before each `RedrawRequested` the wrapper hands it a
  `window::Event::Focused`, which restarts that clock, in a `Shell` of its own, whose extra redraw request it drops. It does so *only
  while the window has the focus*, which it follows by `Focused` and `Unfocused`: the event also marks the window as active in
  iced's state, and a background window would ask for the input method again.
- While the window is in the background a selection keeps `colors.text_selection.unfocused_background` where stated.
- Both draw the focus ring, so they need no `focus_ring` round them.
- `colors.spelling_error` has no reader: no widget of iced marks a misspelled word (K95, K96).

*Decided:* not a text field of our own, which limits.md names as the way round: the layer needs no editing code. An application's own
highlighter and our colours exclude each other; with its own, the area is iced's, and the README says so.
*Tests:* text, caret and selection at iced's pixels for short, scrolled, right-aligned and secure values; each blink phase by a
given time; selected text in both colours; text selected in the area stays readable after a click elsewhere; a redraw of a
background window leaves the area inactive; a click lands on the letter under it after scrolling. *Waits for:* nothing. O3, O4
first. **L**

## I7 — Scroll bar

*Ends:* backlog 1999 (iced's part), 4741 (iced's part), 3606 (the least length); limits L131.

```rust
pub fn scroll<'a>(r, view: WidgetState, direction: Scroll, content: impl Into<El<'a>>) -> Mapped<ScrollArea<'a, M, R>>;
pub enum Scroll { Vertical, Horizontal, Both }
// ScrollArea: width, height, id, on_scroll
```

- iced's `Scrollable` with `Scrollbar::hidden()`, laid out by our wrapper. Where the content is larger than the view in a direction
  that scrolls, the wrapper lays the `Scrollable` out again, smaller by the groove, and puts our bar beside it; a bar that makes the
  other one necessary brings that one too. `Scrollbar::spacing` is not used: `Scrollable::layout` obeys it for one direction only, and with
  both the bars would cover the content. Under `scrollbar.overlay_mode` the `Scrollable` keeps the whole room and the bars lie over it.
- iced scrolls, clips and answers the wheel as today. Bounds, content and offset come from iced's own report
  (`Operation::scrollable`); a drag and a click in the groove move it through `operation::Scrollable::scroll_to`.
- Groove with the line on its inner edge (I1), handle at least `scrollbar.min_thumb_length` long, in `scrollbar.thumb` for
  `HOVER_WITHIN` (pointer on the bar), `HOVER`, `PRESSED` and `UNFOCUSED_VIEW`. `view` is read for `UNFOCUSED_VIEW` alone, as
  `styles::scrollable` reads it: the caller passes `NONE` where the area is itself the view that holds the focus,
  `UNFOCUSED_VIEW` otherwise (Breeze asks the scroll area's own focus). A press on the groove moves the handle's middle to the
  press and holds the handle. Where both bars stand, the square between their ends is the groove's fill. Floating bars are
  shown while the pointer is over the area or a handle is dragged.
- **The wheel at the end of an inner area** (`layout.scroll_chaining`, K127). iced's `Scrollable` passes on a wheel event that did not
  move it, but not for up to 1.5 s after its last movement (`last_scrolled`). Where the theme states `Some(true)` the wrapper
  hands it the wheel in a `Shell` of its own and drops what comes back if there is no message and no request for a frame: nothing
  moved, so the event goes on to the outer area at once (the inner shell's layout and widget invalidation are passed on, its
  capture is not). `Some(false)`: the wrapper takes the event. Unstated: iced's way.
- `styles::scrollable` and `styles::scrollbar` stay for iced's own.

*Not needed:* `layout.overscroll`: iced's `State::scroll` clamps the offset, so nothing overshoots (K80). `layout.scroll_edge_fade`:
iced draws no fade at the edges (K91).
*Tests:* the handle's place and length at both ends and for very long content; a drag reaches both ends; the line lies on one edge; the
colour per state; with `Both` neither bar covers the content; the notch after the inner area's end moves the outer one. *Waits for:*
I1. O5 first. **M**

## I8 — Drop-down and combo box

*Ends:* backlog 5657, 5661, 2254 (point 5); limits L127, L142 (drop-down). Not touched: backlog 4562, whose arrow column
`combo_box_padding` already keeps.

```rust
pub struct DropDown<'a, T, M, R>;   // new(r, &'a [T], Option<&T>, on_select), placeholder(), width(), enabled(bool), id()
pub struct ComboBox<'a, T, M, R>;   // the same, with a text field to filter by: on_input(), value
```

- **Field:** `combo_box.field` and `.label` for rest, hover, open, focused and disabled; shadow D31, none while open or disabled; the
  arrow K44, K45 in the column, drawn by I13's `mark` from `marks.arrow`, else today's glyph.
- **List:** an overlay of ours (`iced_core::Overlay`) with the panel by I1 from `combo_box.list` (fill, line, corners, shadow K2, padding),
  and the rows in I7's area. Where the theme states no list it is today's source, `menu_source`. The rows are laid
  by its padding from the line's inner edge and cut by its corners: -1 on KDE, where a highlight lies over the line (K131), 0 or more
  elsewhere, where it covers no frame. With `combo_box.max_rows` it scrolls after that many rows. Where `combo_box.list` is
  stated it is as wide as the field, a long label cut with an ellipsis; else it is as wide as its widest row asks, at least as the field, at most the window.
  It opens directly below the field or above it.
- **A colour combo box** (`DropDown::swatches`, K133, K213, K214): where `combo_box.swatch` is stated and an option has a colour,
  the box in the field and in the row as it states, every row `list.highlight(q)` with `swatch.highlight_margin` for its margin, under
  the box, q the current row, the row under the pointer or both, a held button adding PRESSED; at most `swatch.max_rows` rows; a row's
  text in `list.item_label(q)` at `row_inset + text_inset` from the row's left and top in both directions, over its box in
  `swatch.text_on(colour)` (`swatch_texts`); `swatch_shown` is the field's colour while no option is selected. Unstated: the box in the
  text's room, the rows as below.
- **Rows** have the list's look: `list.highlight(HOVER)` and `list.item_label` (K132), the text at `combo_box.row_padding` from the row's
  outer edge (6 above and below, 3 at the sides, so 30 high), without a margin; where that is unstated, `list.row`'s own. The pointer moves the current row, so there is one
  highlight. Where the theme states no `combo_box.list` they stay `menu.item` and `menu.item_label`.
- **The row painter,** in the crate, is built here: fill, margin, corners, outline and text of a row by its state, cut by the view.
  It is the showcase's `list_row_fill`, moved; I10 and I11 paint with it.
- **Long labels** are measured (`Paragraph::min_width`) and shortened at a letter boundary with "…", in the field short of the
  arrow's column.
- **Keys:** Space, Enter and Down open; arrows, Home, End and letters move; Enter takes, Escape closes.
- `ComboBox` is the same list under I6's `TextField`, so it has the ring and the caret.

*Decided:* both are ours. iced's `PickList` and `ComboBox` build `overlay::menu` themselves, with no setter for a row's inset or
its text; and iced's `ComboBox` implements no `operate`, so its field cannot be asked for the focus.
*Tests:* first and last row highlighted leave the frame whole; a label of 335 letters ends in "…" in field and list; the list
opens upwards near the window's foot; `combo_box.list` stated and unstated; keys; disabled. *Waits for:* I1, I6, I7, I13;
`combo_box.list`, `row_padding` (§2.6). **L**

*As built (checked 2026-12-28, `496a39f72`):* the open list's rows take `combo_box.item` and `combo_box.item_label`
alone, not `list.highlight` and `list.item_label` (iced round 70, `868574e31`, K862), and report their text to
operations, as iced's `Text` does (`9b015bdf9`, the merge's round M1).

## I9 — Menu

*Ends:* backlog 2074 (iced's part), 2102, 2445 (the arrow), 2600 (iced's part), 3606 (the menu bar's text); limits L134, L144 (menu bar
titles); exceptions 182, 189, 196, 203, 209, 221, 227, 236. 2102 is right already: `styles::menu`, `styles::aw::menu` and the showcase read
`menu.panel`'s stroke first and the popover's only where it has none; only the preset's value (D30) is missing.

```rust
// widgets::menu, feature `iced_aw`
pub struct Entry<'a, M, R>;   // new(r, label), icon(), shortcut(), check(Option<CheckKind>), on_press_maybe(), submenu(Vec<Entry>)
pub fn separator<'a>(r) -> Entry<'a, M, R>;   // and section(r, label)
pub fn panel<'a>(r, entries: Vec<Entry>) -> Mapped<iced_aw::Menu<'a, M, Theme, R>>;
pub fn bar<'a>(r, menus: Vec<(El<'a>, Vec<Entry>)>) -> Mapped<El<'a>>;
```

- iced_aw keeps opening, closing and placing. A row is I4's kind for menus with `menu.item`, `menu.item_label`, `menu.shortcut` and
  `menu.icon` in its state, so the pressed shortcut is right too.
- **Titles** read `menu_bar.item` and `.item_label`, open included. iced_aw keeps its open title to itself (`MenuBarState` is private,
  and `DrawPath::FakeHovering` only makes it look hovered), and KDE's open title is not its hovered one. So `bar` wraps the
  `MenuBar` in the showcase's `MenuTitles`, which follows the bar by the bar's own rules. It tells the titles through a cell they
  share instead of a message, which is why `bar` returns an element.
- **The panel's width.** `Menu::new` fills the window's width, and shrinking rows would each be highlighted over their own width only.
  `panel` measures its widest row (`R::Paragraph::with_text(..).min_width()`, which needs no renderer: label, gap, shortcut, icon,
  arrow and check columns, paddings) and sets `Menu::width`.
- **No side padding for iced_aw's menu** (`Menu::padding`): each row insets itself by `menu.panel`'s. So the panel starts under its
  title. The padding above and below stays iced_aw's setting.
- **Separator:** `menu.separator`'s fill, `separator.thickness`, and its margins: above and below (K87: 2 each) and at the sides, from the
  items' width (K86: 4). **A heading** (`section`) is a separator with `menu.section_label`'s text before the line (K89).
- **Highlight:** drawn by the row, under both `DrawPath`s. `styles::aw::menu` keeps its `path`, for applications with rows of their own.
- **Shadow:** iced_aw draws the panel and one iced shadow, and no call takes ours. The rows share a cell with their bounds. The last
  row to draw knows the panel's box and paints the cut-out shadow in a layer of its own (`Renderer::with_layer`, whose clip is not
  cut by the one around it).
- **A submenu's place** (`menu.submenu_offset`, K84, K85): the first number is iced_aw's `Menu::offset` of the submenu, which may be
  negative (`Aod::adaptive` adds it on either side). The second cannot be told: iced_aw puts the first row level with the row
  that opened it. With KDE's values that is the stated place.
- **A submenu's delay** (`timings.menu_hover_open_ms`, K83: 150 ms). iced_aw opens a submenu at the first event with the pointer on its
  row (`try_open_menu`). `bar`'s wrapper also wraps the open menus' overlay. Until the pointer has rested that long on a submenu's
  row that is not open, it hands iced_aw each event but a press with `mouse::Cursor::Unavailable`, for which iced_aw neither opens nor closes
  anything (`MenuBarOverlay::update`), and asks for a frame at the end of the time. A row takes its hovered look from the pointer
  `draw` gets, so it does not wait. O13 tries it. If it does not hold, the delay ends as `[toolkit]`, with the trial. `panel` alone has no
  delay.
- **Submenu's arrow** K43 by I13's `mark` from `marks.arrow`, in `menu.submenu_arrow`'s size, stroke and colour, in its column. **Check
  marks:** with `menu.check_style` `Indicator` the row draws I13's whole box or circle (K40), at
  `menu.check_column`'s first number from the row's leading edge, whatever the row's padding is, and every row of such a menu moves
  icon and text by its second (K41: 6 and 19); with `Mark` the bare mark.

*Decided:* iced_aw's menu stays under rows of ours; a menu of our own would be iced_aw's 3,600 lines written again for one shadow.
*Tests:* the panel's left edge is its title's; its width is its widest row's and every highlight as wide; the open title's fill beside
a hovered one; Tab stops at no title; a separator's room; each state of a row and its shortcut; a submenu's place; closed after
100 ms on its row and open after 150; the shadow's pixels outside the panel for a menu and an open submenu. *Waits for:* I1, I4, I13;
`check_style`, `check_column`, `submenu_offset`, `section_label`. O6 and O13 first. **L**

*As built (checked 2026-12-28, `496a39f72`):* exceptions 189, 196, 203, 209, 221, 227 and 236 are `[error 0.8.4]`:
KDE's room round a menu separator is built (`180baafd2`) and the kde-breeze keys go at the close-out capture (189,
retagged 2026-12-27, older than 0.8.3).

## I10 — Tab bar and side bar

*Ends:* backlog 3622, 3606 (side bar), 4220; limits L132 (side bar); exceptions 400, 993. All still true: iced_aw's `TabBar` and
its side bar ask the pointer before the selection, and take lengths, not least sizes.

```rust
pub struct TabBar<'a, M, R>;   // new(r, labels: Vec<El<'a>>, selected: usize, on_select), trailing(El), width(), id()
pub struct SideBar<'a, M, R>;  // new(r, rows: impl IntoIterator<Item = impl Into<ListRow<'a, M, R>>>, selected, on_select), section(before_row, El), width(), id()
```

- `TabBar` is the showcase's `tab_row` with `tab_indicator` and `tab_flares` inside: padding, least size, gap and corners from
  `tab.*`, selected and hovered together. The bar
  is one Tab stop; the arrow keys move the selection, swapped from right to left. A focused bar shows `tab.tab`'s focus
  indicator on its selected tab: an `Underline` as a line under the label (kde-breeze: 1 px, 2 below the label's line box),
  a `Ring` inside the tab. More tabs than fit scroll sideways without a bar, whole tabs alone, the selected one kept in
  view; `trailing` stays at the far end. The wheel over the strip chooses the tab before or after the selected one, a
  whole line at a time, and a touchpad's sideways stroke scrolls the strip, as `QTabBar::wheelEvent` under Breeze. Tabs
  do not close in 0.8.3: no row gives Breeze's close button.
- `SideBar`: rows by I8's row painter, with `sidebar.item`, `.item_label` and `.item_icon` (U21: outline and translucent fill), the panel
  by I1, so its line is one edge (S2). It is `sidebar.width` wide (K116: 300) where the theme states one and the application sets none. A row is a `ListRow`
  (I11); its icon is laid by the side bar's `icon_inset`, `icon_text_gap` and `icon_room`. The panel draws no focus ring
  (`Focus(None)`). Rows past the panel's end scroll in I7's area (K167).
- Choosing a tab moves nothing (K57).

*Tests:* a selected tab under the pointer keeps its look; a bar as tall as Breeze states; corners; the side bar's one line and width.
*Waits for:* I1, I4, I8. **L**

*As built (checked 2026-12-28, `496a39f72`):* 3622 is `[error 0.8.4]`, an upstream candidate not posted without the
maintainer (retagged 2026-12-27). Open at `496a39f72`, found by the merge's round M1 and not checked by a render: the
showcase's page tabs draw `tab.bar(NONE)`'s stroke and a separator line under it, so kde-breeze and adwaita probably
show a double line. Fixed after it (`0f0ee8263`, round M2): where the theme states `tab.bar(NONE).stroke`, the bar's
own bottom line is the rule under the tabs and no separator line is drawn under the bar.

## I11 — List and table

*Ends:* backlog 2530 (iced's part), 3606 (rows, corners, separators, stripes); limits L132 (list), L144 (table).

```rust
pub struct ListRow<'a, M, R>; // new(label), icon(Icon); From<El<'a>>
pub struct List<'a, M, R>;    // new(r, rows: impl IntoIterator<Item = impl Into<ListRow<'a, M, R>>>, selected: Option<usize>, on_select), height(), id()
pub struct Column<'a, M, R>;  // new(header), width(Length), sort(Option<Sort>)
pub enum Sort { Ascending, Descending }
pub struct Table<'a, M, R>;   // new(r, columns: Vec<Column<'a, M, R>>, rows: Vec<Vec<El<'a>>>, selected, on_select), on_sort(), grid(bool), stripes(bool), height(), id()
```

- Rows by I8's row painter: `list.highlight` with its margin, corners and outline, cut by the view.
  `UNFOCUSED_VIEW` where the list has no focus; with the focus the frame is `list.container(FOCUSED)` and no ring is drawn
  where the theme states none (kde-breeze: the line turns Highlight). The rows lie inside `list.container`'s padding. A
  row's icon stands by `list.icon_inset`, `icon_size`, `icon_text_gap` and `icon_room` (K153, K154). Arrows, Home, End,
  PageUp and PageDown move the selection and bring the row into view; without a selection each of them selects the first
  row.
- The frame is `list.container` by I1, with I7's area inside, in both directions for a table.
- `Table` adds `list.header` by state with its lines, the grid in `list.grid_color` where `list.grid_shown` (K75) and stripes where
  `list.alternate_rows` (K76); both can be set by the application. A table's highlight is drawn cell by cell, the grid
  between (K152); the grid lines are each cell's last column and row, `separator.thickness` wide, and the line between two
  titles stands on the left title's last column in `list.header_separator`, none after the last; the last column takes the
  width the others leave. A section over a selected cell is `list.header(SELECTED)`. The sort arrow is `marks.arrow` (K47)
  by I13's `mark`, in the combo box chevron's size and stroke, in `list.sort_arrow`'s colour where stated, else the header
  text's, at the header's trailing padding; the title is aligned by `list.header_align` in the room `list.sort_arrow_gap`
  before it. Up for an ascending sort where `list.ascending_arrow_up` is `Some(true)`, down where `Some(false)`; unstated,
  no arrow.
  A click on a section sends `on_sort`: pressed and released on the same section (`QHeaderView::mouseReleaseEvent`).
  The keys follow `QTableView::moveCursor`, rows selected: Home and End alone move the column and leave the row,
  Control+Home and Control+End choose the first and the last row; Page Up and Page Down measure from the row less its grid
  line. Columns that fit end at the view's edge, and from right to left a table wider than its view opens on its first
  column, at the right.
- `styles::aw::selection_list` stays for iced_aw's.

*Decided:* a table of ours, since iced's `Table` has no `style` setter and no row state.
*Tests:* outline of a hovered and a selected row (D38); a half-scrolled row; corners of first and last row; grid on and stripes off under
`kde-breeze`; header states; the arrow's direction. *Waits for:* I1, I7, I8, I13; three fields of §2.6, which only choose
defaults. **L**

## I12 — Splitter

*Ends:* backlog 3606 (its line at rest); limits L144 (splitter).

*Built:* `widgets::pane_grid_lines(r, grid)`: iced's `PaneGrid` with `spacing` set to `splitter.divider_width`, on a container filled
with `splitter.handle(NONE).fill`, so the gaps between the panes are the lines. `styles::pane(r)` gives each pane the window's
background for `pane_grid::Content::style`. Hovered and picked lines stay `styles::pane_grid`'s.
*Decided:* a setting, not a pane grid of ours. *Tests:* a line of the stated width and colour at rest, both directions, none at the outer
edge. *Waits for:* nothing. **S**

## I13 — Marks; check box, radio button, switch

*Ends:* backlog 55, 191, 2478, 558 (indicators), 821 (iced's part, see below); limits L142 (radio button); exceptions 670, 951, 965,
972.

```rust
pub fn mark<'a>(shape: &MarkShape, style: &IconStyle, home: &'static str, turn: Turn) -> Mapped<El<'a>>;   // Turn: Down, Up, Left, Right
pub struct Checkbox<'a, M, R>;   // new(r, label: impl Into<El>, Checked), on_toggle_maybe(Option<impl Fn(bool) -> M>), backdrop(Color), id();  enum Checked { Off, On, Mixed }
pub struct Radio<'a, M, R>;      // new(r, label: impl Into<El>, selected: bool), on_press_maybe(), backdrop(Color), id()
pub fn expander_arrow<'a>(r, expanded: bool, hovered: bool) -> Mapped<El<'a>>;
pub struct NumberField<'a, T, M, R>;   // new(r, value: T, range: RangeInclusive<T>, on_change: impl Fn(T) -> M), step(T), decimals(u8), enabled(bool), width(), placeholder(), id(), font()
pub fn number_arrows<'a, T>(r, input: iced_aw::NumberInput<'a, T, M, Theme, R>) -> Mapped<El<'a>>;   // feature `iced_aw`
```

- A mark is a small SVG written from `marks`' points, in the part's `IconStyle`: its size (K36: 16 for the check mark; K42: 10 for an
  arrow), stroke (2 and 1) and colour, drawn by `svg::Renderer::draw_svg`. It is sharp at every scale and on both renderers.
  `round_ends` is the SVG's line cap `round`, else `square`, which reaches half the stroke beyond the last point; corners are
  mitred. `Boxes` are rectangles (K37). Without a shape, or with one `mark` cannot draw (no
  size, no stroke width for lines, a shape this version does not know: `Unmapped`), the toolkit's own mark stays: iced's
  check glyph, the renderer's chevrons for an arrow, iced_aw's letters in a number input. iced has no mark for a mixed
  box; none is drawn there, and the README says so. A mark is drawn in its style's colour where stated, else in the
  text colour handed down. `widgets` turns on `iced_widget/svg`; the default
  features have it already, through `spinner`.
- Check box: 16 px box, its stroke, fill and mark by state, also hovered while checked and mixed (K111); the ring where `checkbox.indicator`
  states a focus, else round the row (§2.3). Indicator and label stand in `checkbox.container`'s padding, at least its least size
  (K183), and its focus line lies under the label by `UnderlineLook`, clipped to the control, fading by its own fades (K205). The
  indicator's fill and line are the passes of `native_theme::indicator_passes`, the line inside the box whatever its
  alignment, which says where each fill ends: under kde-breeze at the line's centre line (K211); its hover line fades in and leaves at once (K186, K196). A click on a mixed box asks `true`. Space and Select toggle, at the key's release; Enter is not captured. Radio button: the same with `radio.dot`, disabled included. `switch` and
  `switch_over` get the focus and the ring without a new signature.
- The expander's arrow is in the connector for the first time (D9, and its side). The showcase's own triangle goes: where `marks.arrow` is
  unstated the arrow is the renderer's own chevron for the turn. `hovered` asks `expander.arrow(HOVER)`; the application
  says it, since iced's button tells its content no status.
- **A number field** (K161, K174, K243, K246). `NumberField` is `TextField`'s field of a number with our own two step buttons in
  `input.step_column`; iced_aw's input cannot take Breeze's behaviour. It steps at the press and by `timings.spin_repeat_delay_ms`
  and `spin_repeat_interval_ms`, by the keys and, where `input.wheel_steps` says so, by the wheel's summed parts; a step selects the
  number, an arrow and the wheel give the focus. The arrows and their column are the code `number_arrows` draws with.
- **iced_aw's number input's arrows** (K46), for an application that has one. iced_aw's `NumberInput` draws two letters of its icon font and has no setter for them. `number_arrows`
  gives it a style with a transparent `icon_color` and paints `marks.arrow`, up and down, at `input.step_arrow`'s size and stroke (`combo_box.chevron`'s where unstated), at its two buttons' places, read
  from its layout, each in `input.step_arrow`'s colour for its own button's state by that arrow's fades (K203), in the field's text colour by state where the theme leaves it unstated. It sets the field's
  style itself (`styles::text_input`, replacing an application's), so that the field's line fades as a text field's (K194).

*Decided:* a check box of ours: iced's draws a glyph of a font, has no mixed state and no focus. SVG and not a canvas, see the rules.
*Tests:* the mark's pixels against its points at scale 1 and 2; the 18 states of a check box (off, on and mixed, each at rest,
hovered, pressed, disabled, focused by the pointer and focused by a key); ring round the box alone; Space; a number
input's two arrows, and neither letter. *Waits for:* `marks` (§2.4), the focus on the parts (§2.3), I1. **L**

*As built (checked 2026-12-28, `496a39f72`):* the expander's chevron (exceptions 965) is built (`2a72d3899`); its keys
go at the close-out capture, the entry `[error 0.8.4]` (retagged 2026-12-27).

## I14 — Segmented control

*Ends:* backlog 177, 3737 (iced's part); exceptions 843.

```rust
pub struct Segmented<'a, M, R>;   // new(r, labels: Vec<El<'a>>, selected: usize, on_select), enabled(bool), id()
```

Segments of I4's kind in a row whose spacing is `segmented_control.segment_gap`; at -1 neighbours share a line. They are drawn in two
passes: first those without the highlight line, then those with it, so it lies whole on top (K25). Outer corners by
`SegmentPosition` (K26), shadow K31, states K20 to K24, K32, K33: the line alone shows the focus. A track and a divider are drawn
only where stated; KDE states none. `styles::segment` and its neighbours stay.
*Tests:* two neighbours are one pixel apart where the gap says so; the blue line on all four sides of a middle segment; width and height
of K28. *Waits for:* `segment_gap` and C12's values; I4. **M**

## I15 — Popover, tooltip, dialog: how they appear

*Ends:* backlog 2229 (iced's part); limits L118.

```rust
pub struct Dialog<'a, M, R>;   // new(r, base, content), title(impl Into<String>), footer(), on_dismiss(), open(bool)
pub struct Tooltip<'a, M, R>;  // new(r, content, tip: impl Into<String>, tooltip::Position), gap()
pub struct Popover<'a, M, R>;  // new(r, content), open(bool); widgets::popover(r, content) stays, always open
```

- `Dialog` lays its content over `base`: the scrim (`colors.scrim`, K63), the panel by I1 (K135), and its place by
  `dialog.placement` (K65: `Centered`), centred as today where unstated. It keeps the pointer and the Tab key inside. The showcase's `dialog` goes onto it.
- **Its three parts** (K136): the title in `dialog.title` with I2's `close_button` at its right where `on_dismiss` is set and `dialog.close_button` is `Some(true)`, inside
  `dialog.header_padding`; the content inside `dialog.panel`'s padding; the footer, right aligned, inside `dialog.footer_padding`. Above a
  footer the content's lower padding is not applied. Where the theme does not state both the header's and the footer's, one
  `panel.padding` goes round the whole dialog, as today. While the content scrolls,
  `dialog.area_line` is drawn under the header and above the footer.
- **Size** (K189): the panel is as wide as the widest of header, content and footer with their paddings where
  `dialog.width_from_content` is `Some(true)`, and as high as they need, within `panel.min_size` and `max_size` where
  stated, never nearer the bounds' edge than `dialog.window_margin` (8); the content scrolls where it does not fit
  (I7's area). Margin unstated: the panel just fits the bounds. The title is one line, cut with the ellipsis (K136).
  Under `Rtl` the footer's row stands at the left end, its order running from the right, and the close button at the
  title's left (not measured).
- Entrance `FadeRise`: `dialog.entrance_distance` upwards (`Renderer::with_translation`) over `dialog.entrance_transition`.
  `ScaleFade` with a stated transition is drawn as `Fade`: the model states no scale to start from (README *Limits*;
  no `Unmapped`).
- **Leaving** (K62, K189): `open(false)` runs `dialog.exit_transition`: opacity `1 - curve(t)`, the panel
  `(1 - opacity) * entrance_distance` below its place for `FadeRise` (opacity alone for `Fade` and `ScaleFade`); the
  entrance is the same formula with `opacity = curve(t)`. While it leaves, `base` gets no mouse, touch or key event and
  no `focusable` operation, and the dialog's content is drawn and answers as it is; when it is gone the widget lays out
  and draws `base` alone. Unstated, 0 ms or less motion: gone in the frame `open` turns false. The scrim's alpha is
  `colors.scrim`'s times the dialog's opacity, entering and leaving.
- **Dismissing** (K189): where `on_dismiss` is set, Escape (not captured by the content) and a pointer **release**
  outside the panel whose press was outside it too send it (`closePolicy: CloseOnEscape | CloseOnReleaseOutside`).
  Without `on_dismiss`, neither.
- **The tooltip is ours,** because iced's cannot do two things: its overlay has only `layout` and `draw`, so nothing inside it gets an event or
  can ask for a frame to fade by; and it has one fixed `delay`. Ours is the same wrapper with an overlay whose `update` runs the clock:
  - It shows after `timings.tooltip_show_ms`. Where less than `timings.tooltip_reshow_ms` has passed since a tooltip was last shown
    (K82, K98: 2000 ms), it shows after `timings.tooltip_reshow_delay_ms` (20 ms). That moment is one cell for the process, as two
    tooltips share no tree; a click, a key, the wheel or the window's loss of the focus empties it.
  - It goes `timings.tooltip_linger_ms` after the pointer has left (K98: 300 ms; at once where unstated), at once at a press,
    a key, the wheel or when the window loses the focus (K98), and after `timings.tooltip_hide_ms` where
    stated, plus `tooltip_hide_per_char`'s `ms` for every UTF-16 unit of the tip beyond `after_chars` (K82).
  - The tip is text, not an element, so its length is known. Its box is `tooltip.panel` by I1; the text is laid in
    `tooltip.text`'s font, size, colour and stated line, wrapped at `tooltip.panel`'s greatest width. No field states a
    gap: `gap()` has iced's default 0. `styles::tooltip` stays for iced's.
  - `tooltip.glides` needs nothing: each control shows its own, so it jumps (K97).
- Popover, tooltip and I8's list appear by `transition` of their panels. The box `popover` starts when its state is made.
- **The fade** is I21's `Fade` from nothing to the panel's look. `iced_core::Renderer` has no opacity for a group. Shadow, fill, line and every
  text or icon that takes its colour from us fade; a colour the application sets itself is there at once. O7 decides whether that
  will do.
- **Vanishing** (shared §2.5; K59, K60): `Appear`, the wrapper that runs the fade above, gets a second direction,
  `leave(now)`, a fade from the opacity shown to 0 over the widget's exit transition, and `is_gone(now)`; `Curve::of` and `Curve::at` gain `Timing::QuartOut`
  (`1 - (1 - t)^4`). Unstated, 0 ms or less motion: gone at once.
  - *Tooltip:* hidden by leaving, by its time, by a press, a key or the wheel, or with the window's focus, its overlay stays for
    `tooltip.exit_transition` at the falling opacity, taking no input. A tip shown for another control inside the
    reshow window does not fade: the old one is dropped in that frame (K97).
  - *I8's list:* on closing, `overlay()` still returns it until it is gone, at the falling opacity over
    `combo_box.list_exit_transition`; it takes no event and gives no `mouse_interaction`.
  - *Popover:* with `open(false)` it draws at the falling opacity over `popover.exit_transition`, takes no input, and lays
    out as nothing once gone. An application that just stops adding the element removes it at once (README).
  - *I9's menu* is iced_aw's, and nothing of ours holds it after it closes: where iced_aw removes it in the frame it closes,
    README *Limits* says so, `[toolkit]`, with what was tried.
- `dialog.button_icons`: the application builds its buttons, so the showcase reads the field and gives I4's `icon`.

*Tests:* place and alpha of the panel at given times; durations of 0 show it at once; a dialog stays inside a small window (200 x
120, content 400 x 300: under kde-breeze the panel's bounds are the window's shrunk by 8, under a theme without the margin the
window's); its three paddings; a tooltip after its delay, a second one inside the window after the short delay and outside it
after the long one; a tip of 150 UTF-16 units under kde-breeze goes at 12,000 ms, one of 100 at 10,000. Leaving, kde-breeze: the
list at +300 ms at alpha 0.0625 of its settled one, no overlay at +600 ms, a press on a row at +100 ms sends nothing; the tooltip
fades out and one moved to a neighbour does not; the popover at alpha 0.5 at +100 ms of 200; the dialog at +100 ms of 200 18 px
low at alpha 0.5 with the scrim at half its alpha, a press on a `base` button not delivered then and delivered at +200 ms; exits
of 0 ms and under less motion at once. Escape and a release outside dismiss, a press inside released outside does not; the
footer and the close button mirror under `Rtl`; a patched `ScaleFade` fades as `Fade` with the panel's settled bounds.
*Waits for:* §2.5, §2.6; I1, I2, I4, I21; the core's `exit_transition`, `Timing::QuartOut`, `window_margin`,
`width_from_content`, `tooltip_hide_per_char`. **L**

## I16 — Spinner and progress bar

*Ends:* backlog 385 (iced's part). It also draws K55, K56, D17, D18.

- `spinner`: with `kind` `Icon` the icon of role `StatusBusy`, the cog, from the theme's loader, in I17's colours, `spinner.diameter` across and
  centred in a square of `spinner.room` (K69: 32 px in 36), one turn in `spinner.period_ms` (K68: 2,000 ms); without it, the arc as today,
  and so where the theme's icons have no such role. `Spinner::view` stays, and stands still when told to. A period of the
  theme replaces the loader's own, which is one second. Where `states()` (§2.1) says that the arc's stroke or least size is not
  stated, the arc takes the default, as iced has no spinner.
- **Its fade** (K68, `spinner.fade`): `Spinner::view`'s element is wrapped in I15's `Appear` on `spinner.fade`, its opacity
  from 0 from the first `RedrawRequested` after its state is made (the svg's and the frame image's `opacity`, the arc's
  colour alpha). The new `Spinner::running(bool)`: `false` takes the opacity back to 0 over the same fade and keeps the room
  (BusyIndicator.qml: the control keeps its size, its content hides); an application that just stops adding it removes it at
  once. Unstated, 0 ms or less motion: at once.
- `widgets::ProgressBar`: `new(r, value: Option<f32>)`, the value a fraction of `0.0..=1.0` (clamped; NaN: no fill), `None`
  while the end is unknown, and `width(impl Into<Length>)` (default `Fill`). No range, no girth (the height is the track's)
  and no vertical bar: no fact row states one, and an application's vertical bar stays iced's own, styled by the lane's
  catalog style as today (README *Limits*). Groove and fill by I1, so the translucent
  outline is right on both renderers. The unknown bar is striped by `progress_bar.indeterminate_stripes`: pieces of the stated width
  in the fill's colour and the second one, moved by two widths per `indeterminate_period_ms`, the outer ones rounded with the bar.
  A known value jumps where the fill's `transition` is 0.
- **With less motion** (`MotionPreference::None`, and `Reduced` by the connector's own rule) the icon stands still and so do the
  stripes, which stay visible.

*Decided:* a bar of ours, since iced's takes one quad for groove and outline and has no unknown state.
*Tests:* stripes at three times; a still bar and a still icon under `None`; the icon's turn and its place in the room; the arc where
the theme has no icon; under kde-breeze the spinner's opacity at +50 ms of its 100 ms fade the curve's value at 0.5 (0.875);
stopped, it fades out and keeps its room. *Waits for:* §2.2, §2.6, I1, I17; the core's `spinner.fade` for the fade alone. **M**

*As built (checked 2026-12-28, `496a39f72`):* a turning icon is rasterised once and the picture turned, since
iced_tiny_skia shrinks a turned `Svg`; with no `window_scale` stated it is rasterised at 2x, softer above scale 2 (the
regression review of 2026-12-28, note 2).

## I17 — Icons in the user's colours

*Ends:* backlog 493; limits L231. `icons::role_icon_to_svg_handle(r, role, size)` and its twin for any `IconProvider` load through the
core's method with `IconColors::from_theme`. The old functions stay and cannot know the theme. The handle's identity is a hash of its bytes
(`svg::Handle::from_memory`), so iced's cache needs no key of ours. A selected row and a primary button ask with their own label's
colour, if the core's type can say so. *Tests:* a fixture icon under a red scheme; the three tests that assert the stock colour change
sides. *Waits for:* §3.4 (N7). **S**

## I18 — Motion

*Ends:* backlog 3815, 5858 (iced's parts); limits L176 (motion), L218.

I21's `Fade` in the widgets that stand by then: I4 and I14, I5, I7, I8's field, I13 (the mark drawn along its line K52, the dot growing K53,
the switch's handle K54). Rows of menus and lists, titles and tabs' choice have 0 ms (K51, K57). Each keeps one `Fade` of its look,
run as shared §2.5's "A change of state" says, as `Fade::go` already does.

- **The check box and the radio button** draw a stated indicator transition as shared §2.5's "How a stated indicator transition
  is drawn" says. From unchecked the mark is drawn along over the fraction `min(1, c * w)` of its length at opacity `c`, `c`
  the check's progress and `w` the mark's stroke width in logical pixels (2.002 under KDE: qpen.cpp counts a dash in pen
  widths; K178), as `stroke-dasharray` `L * min(1, c * w), L`; the rest of that paragraph (partial and checked at once from
  rest, a change still running going on with the new mark; the mark gone at once on unchecking, the dot radius `3 * c` at opacity `c`; K178, K179) as written there. The hover line
  (K186) is the indicator's `fades`, by `indicator_passes` (I13), which then takes the check's flag and `c`.
- **The switch** (K190): the thumb slides by `switch.thumb`'s transition and nothing else fades. The track is drawn in the
  unchecked look, and over it the checked look's fill from the track's leading end to the thumb's far edge, so the on colour
  grows with the thumb by itself; the track's and the thumb's lines are the target state's in the first frame, and the
  thumb's fill does not change. Under `Rtl` mirrored (not measured).

*Tests:* a button's colour half-way; the mark whole at half the time (at +25 ms the first half of the polyline at a quarter of
the settled alpha and none beyond, at +50 ms the whole mark at half the alpha, at +100 ms the settled frame); a click on an
unchecked box under the pointer: at +30 ms the line `blend(#c6c8c9, #3daee9, 0.3)`, at +100 ms #3daee9, and unchecking at +70 ms
`blend(.., 0.3)`; the hover line fades in and leaves at once; unchecking with the pointer off the box drops the mark and the line
at once; at +45 ms of the switch's 90 the thumb half-way and the checked fill ending at its far edge, the track's line the
target's in the first frame; under `None` and `Reduced` one frame (K109). *Waits for:* §2.5, I21 and the widgets. **M**

## I19 — Group box, badge; pickers, slide bar

*Ends:* backlog 829, 4148 (iced's parts); limits L177 (iced's part); exceptions 101, 103, 104, 106, 108, 109.

```rust
pub fn group_box<'a>(r, state: WidgetState, title: Option<&'a str>, content: impl Into<El<'a>>) -> Mapped<El<'a>>;
```

iced has none of §2.7's five; iced_aw has a badge and a frame with a title. So those two are drawn (shared §2.7). For a message, a tag and
a breadcrumb the README names the parts, which an application hands to `part_box` (I1).

- **Group box** (K112 to K114): `group_box.container` by I1, the title inside it at the top, placed by `title_align` at `title_padding` from
  the line's inner edge, then the content in the container's padding, its top `title_padding.bottom` below the title in place of
  `padding.top`; without a title the padding on all four sides (shared §2.7). iced_aw's
  `LabeledFrame` puts the title into the line, which KDE does not do; it gets `styles::aw::labeled_frame` with the container's line
  (its corners stay square: the widget draws the line as five thin quads), and `widgets::labeled_frame(r, frame: LabeledFrame) -> Mapped<LabeledFrame>` sets its `.stroke_width` from
  `group_box.container(NONE)`'s stroke where stated and that style, as `slide_bar` does (with nothing stated it changes
  nothing). The README names ours.
- **Badge** (K123): iced_aw's `Badge` gets `styles::aw::badge` from `badge.container` and `.label` asked with the kind: its `Style`
  has background, radius, line and text colour; its padding is the application's call.
- **Where a preset leaves the parts unstated** `styles::aw::*` give iced_aw's own look, and `group_box` returns
  iced_aw's `LabeledFrame` itself, so it needs that feature.
- **Pickers** (K133, K187) are put together from the parts the model has: `styles::aw::date_picker` has `menu.panel`'s fill, line
  and corners (KDE's date field opens `KDatePickerPopup`, a `QMenu`), the days in `list.item_label(NONE)`'s colour, the chosen
  and the hovered day `list.highlight(SELECTED)` and `(HOVER)`'s fills with `list.item_label` of the same state, asked without
  `UNFOCUSED_VIEW`, and the days of other months in `list.item_label(DISABLED)`'s colour (measured #aaabac / #606263, the
  Disabled group's Text, not `colors.disabled_text`). What iced_aw's picker cannot take, as its `Style` has seven
  fields (`background`, `border_radius`, `border_width`, `border_color`, `text_color`, `text_attenuated_color`,
  `day_background`; iced_aw 0.14.1) and its overlay lays the grid itself, is README *Limits* and one `limits.md` row, `[toolkit]`, each named: the holiday
  colour of Sundays and free days' names, the bold weekday names on the window's fill with their line, today bold in the
  visited link's colour, the cell's size and the highlight's inset, the month's and year's text, KDE's four arrow icons,
  the today button, the date field, the week box, the month menu and the year field.
  `styles::aw::color_picker` has `popover.panel`'s fill, line and corners, its bars in `input.field`'s line.
  `styles::aw::time_picker` has the panel, and its
  hand and numbers in `colors.selection` and the text's colour. KDE has no clock face: its time picker is two fields for
  numbers, and the README says that an application builds that from two `NumberField`s. iced_aw draws the buttons inside the pickers itself,
  in iced's palette (O8).
- `SlideBar` has no style, only public fields, so `widgets::slide_bar(r, bar)` sets them from `slider.*`.
- A label for a key has no KDE counterpart (K124), and iced has none.
- The features of iced_aw's five widgets go into `Cargo.toml`, and each control gets a sample.

*Tests:* the group box's quads and its title at the three places, with `title_padding`; the badge's style for every kind; every function with
the parts unstated; the date picker's days as list rows, the attenuated colour #aaabac in light, the panel from `menu.panel`.
*Waits for:* §2.7 (N10); I1, I4, I13. **M**

## I20 — Trials for `[toolkit]`

*Ends:* by a trial each exceptions 174, 267, 424, 548, 615, 662, 698, 723, 869, backlog 31 and limits L119. What the layout dump
settles is the plan's D1 (shared part, §6).

- **Line boxes** (267, 548, 615, 662, 723): iced keeps fractions, as the theme gives them. Trial O9 rounds the line box where
  `typography.font_whole_pixels` says KDE does.
- **Font rendering** (31; 174, 424, 869): iced builds its text attributes without any flag (`iced_graphics::text::to_attributes`), and
  cosmic-text renders one coverage per pixel and always hints. So neither hinting nor LCD text can be told. O11.
- **A 1 px ring's antialiasing** (698): the renderer's own. O9's picture shows it.
- **The title bar's colour** (L119): O12.
- **Where a centred text's baseline falls** (K188, shared §3.1; part of O9's trial). For the kde-breeze body at 7, 9, 10 and
  13.5 pt, a one-line text at its stated line as `LineHeight::Absolute`, centred (`Vertical::Center`) in boxes 30, 32 and 34
  high, both renderers, scale 1: the ink's baseline row (the last ink row of "H") against
  `floor(H / 2 + centre_baseline + 0.5)` below the box's top (10 pt in 32: row 21; 9 pt in 34: 22; 7 pt in 30: 18; 13.5 pt in a tab of 32: 23). A text our
  widgets lay themselves (`fill_text` or a paragraph at a place we choose: button, tab, segment, header and row labels) is
  moved by whole pixels onto that row, button and tab labels first, each with a test; for a text iced's own widgets place the
  report gives the difference per size, `[toolkit]`. Unstated `centre_baseline`: nothing moves. Scales 1.25 and 2 are
  recorded, not asserted (K188 was measured at scale 1).
- **Results** (`examples/trial-text.rs`, 2026-12-16, kde-breeze with Noto Sans; the texts alike on wgpu and tiny-skia):
  - *O9, the line:* iced keeps an absolute line. At 10 pt the "H"s of three lines stand 18 px apart at scale 1, 36 at 2, and 22 and
    23 at 1.25 for the stated 22.5. Nothing to round.
  - *O9, the baseline* (the row under "H"'s last ink row, as K188 was read), scale 1, boxes 30, 32 and 34: on Qt's row at 7 pt
    (18, 19, 20) and at 10 pt (20, 21, 22), one px above it at 9 pt (19, 20, 21) and at 13.5 pt (21, 22, 23). cosmic-text cuts a
    glyph's device y to a whole pixel where Qt rounds it (`LayoutGlyph::physical`, cosmic-text 0.15.0 `src/layout.rs`). So a
    text a widget of ours draws would take Qt's row by half a device pixel more in y, which needs `window_scale`. Built 2026-12-16
    (`line_top`, `FieldText`) for the texts our widgets lay: a field's and an editable combo box's text and placeholder by K240, the
    drop-down's label, both lists' rows, a menu's rows and headings, a group box's and a dialog's title by K188. Built 2026-12-16
    too: `widgets::TextLine`, the label an application gives a button, a tab, a segment, a row or a header, and a tooltip's lines,
    each by K188 (at 12, 13 and 18 px and scales 1, 1.25, 1.5 and 2 on Qt's row, wgpu and tiny-skia). What iced's own widgets lay
    (`text`, `text_editor`, iced_aw's `NumberInput`) stays `[toolkit]`.
  - *O11, hinting:* cosmic-text's `CacheKeyFlags::DISABLE_HINTING` reaches the glyphs through `fill_raw` (at scale 1, 564 pixels differ
    of a text of 685), so for a text a widget of ours draws itself only; iced's own build their attributes without it.
  - *698, a ring of 1 px:* its sides are one whole pixel line at scales 1 and 2 on both; its corners of radius 5 differ between the
    two by up to 98 of 255 at scale 1 and 48 at 2; at 1.25 the sides differ too. Each renderer's own.
  - *O12:* not run on a desktop. L119 stays `[toolkit]` by KWin's source: the bar is drawn from a colour scheme file named per
    window, through a window property (X11) or a protocol object made from the surface's raw pointer (Wayland, `unsafe`).

*Waits for:* I13; the core's `TextStyle::centre_baseline` for the baseline alone. **M**

*As built (checked 2026-12-28, `496a39f72`):* L119 is not `[toolkit]`: its entry is `[error 0.8.4]` (retagged
2026-12-27, older than 0.8.3), and the X11 trial cannot run here, as Plasma 6.8 ships no `kwin_x11` (`1a3584571`,
2026-12-26). Exceptions 267, 424, 548, 615, 662, 698, 723 and 869 are `[error 0.8.4]` (retagged 2026-12-27, older than
0.8.3); what was built for 424 and 869 is gpui's text rendering mode, and their keys go at the close-out capture. D1
was not made.

## I21 — `Fade`

*Ends:* no row by itself; I15 and I18 are built on it.

One type in the crate, kept in a widget's tree: it holds the look it left, the one it goes to and the time, and starts back from
where it is (K49). It takes the part's `transition`; unstated or 0 ms means at once, as iced does today. While it runs it asks for the next
frame (`Shell::request_redraw`).
*Decided:* not `iced_core::animation::Animation`: its curve is a plain `fn`, which cannot hold the numbers of a `CubicBezier`.
A spring is libadwaita's `oscillate` (`adw-spring-animation.c`) from 0 to 1 at the seconds passed, 1 from `duration_ms` on
(§2.5); the colours fade premultiplied, as `KColorUtils::mix` does.
*Tests:* each `Timing` at five points, `QuadInOut` included; a hover that turns back half-way; factor 0 gives one frame. *Waits for:*
`Timing::QuadInOut` (§2.5). **S**

## The shared additions, in iced

| addition | drawn how | unit |
|---|---|---|
| `states()` (§2.1) | `false`: iced's own value where it has one (the text on a status colour), else the default (the spinner's) | I2, I16 |
| spinner `Icon`, `spinner.room` | the icon turned by `Svg::rotation`, centred in the room | I16 |
| `marks` | an SVG written from the points | I13; used by I8, I9, I11, I19 |
| `menu.check_style`, `check_column`, `section_label`, the separator's margins | by our menu's rows | I9 |
| `menu.submenu_offset` | iced_aw's `Menu::offset`; the height follows the row by itself | I9 |
| `Timing::QuadInOut` | one more curve | I21 |
| `Timing::QuartOut` | one more curve | I15 |
| `transition` on `menu.panel` | not on iced_aw's panel (O6); on our drop-down's list yes | I15 |
| `transition` on `tooltip.panel`, `popover.panel` | box, line, shadow and our text colours fade | I15 |
| `timings.tooltip_reshow_delay_ms` | by our `Tooltip` | I15 |
| `dialog.entrance_distance`, `entrance_transition`, `placement`, `header_padding`, `footer_padding`, `area_line`, `close_button`, `window_margin`, `width_from_content`, `exit_transition` | our `Dialog` | I15 |
| `exit_transition` of `menu`, `tooltip`, `popover`, `combo_box.list_exit_transition` | our `Tooltip`, `Popover` and list leave at a falling opacity; iced_aw's menu, which nothing of ours holds after it closes, by README *Limits* where iced_aw removes it in the frame it closes | I15 |
| `timings.tooltip_hide_per_char` | by our `Tooltip` | I15 |
| `spinner.fade`, `Spinner::running` | the spinner's opacity | I16 |
| `dialog.button_icons` | read by whoever builds the buttons; `Button::icon` | I4, I15 |
| `toolbar.button_takes_focus` | the button reports no `Focusable` | I4 |
| `list.grid_shown`, `alternate_rows`, `ascending_arrow_up` | defaults of our `Table` | I11 |
| `list.icon_inset`, `icon_text_gap`, `icon_size`, `icon_room` | the place of a row's icon | I11 |
| `list.sort_arrow`, `header_align`, `sort_arrow_gap` | the arrow's colour, the title's place | I11 |
| `combo_box.list`, `row_padding`, `max_rows` | the panel of our list, its rows, its height | I8 |
| `segmented_control.segment_gap` | spacing of the row; the highlighted segment drawn last | I14 |
| `progress_bar.indeterminate_stripes` | quads in our bar | I16 |
| `sidebar.width` | the side bar's width | I10 |
| `layout.scroll_chaining` | our scroll area passes on a wheel event that moved nothing | I7 |
| `layout.overscroll`, `layout.scroll_edge_fade`, `tooltip.glides` | nothing to do: iced overshoots, fades and glides nowhere | I7, I15 |
| `colors.spelling_error` | no reader: no widget of iced marks words | I6 |
| `group_box`, `badge` (§2.7) | a widget of ours; iced_aw's badge and frame by a style | I19 |
| `calendar` (§2.7) | nothing iced_aw's date picker can take; README *Limits* | I19 |
| `TextStyle::centre_baseline` | the labels our widgets lay | I20 |
| `message`, `tag`, `breadcrumb` (§2.7) | neither iced nor iced_aw has them; the README names the parts | I19 |
| window states of `window.frame` (K105 to K107) | nothing to do: the system draws the window's frame, and the connector reads only its fill | - |

## All rows

Of the rows whose `release` names 0.8.3, **103** touch iced: 37 of backlog.md, 27 of limits.md, 39 of exceptions.md.

| rows | unit |
|---|---|
| backlog 5936; limits L120, L124, L125, L165 | I1 |
| backlog 2254 | I1 (drawing), I8 (the combo box) |
| limits L176 | I1 (shadows), I18 (motion) |
| backlog 1005, 3635; limits L117, L139, L143, L163 | I2 |
| limits L144 | I2 (link), I9 (titles), I11 (table), I12 (splitter) |
| limits L140, L141 | I3 |
| backlog 2214; limits L136 | I4 |
| limits L126 | I4 (buttons), I5 (sliders) |
| limits L74 | I5 |
| limits L142 | I5 (slider), I8 (drop-down), I13 (radio button) |
| backlog 1649; limits L128, L129 | I6 |
| backlog 1999, 4741; limits L131 | I7 |
| backlog 3606 | I7, I9, I10, I11, I12 |
| backlog 5657, 5661; limits L127 | I8 |
| backlog 2074, 2445, 2600; limits L134; exceptions 182, 189, 196, 203, 209, 221, 227, 236 | I9 |
| backlog 2102 | I9 (right already; waits for D30) |
| backlog 3622, 4220; exceptions 400, 993 | I10 |
| limits L132 | I10 (side bar), I11 (list) |
| backlog 2530 | I11 |
| backlog 558 | I5 (handle), I13 (indicators) |
| backlog 55, 191, 821, 2478; exceptions 670, 951, 965, 972 | I13 |
| backlog 177, 3737; exceptions 843 | I14 |
| backlog 2229; limits L118 | I15 |
| backlog 385 | I16 |
| backlog 493; limits L231 | I17 |
| backlog 3815, 5858; limits L218 | I18 |
| backlog 829, 4148; limits L177; exceptions 101, 103, 104, 106, 108, 109 | I19 |
| backlog 31; limits L119; exceptions 174, 267, 424, 548, 615, 662, 698, 723, 869 | I20 |
| exceptions 148, 167, 409, 474, 569, 644, 711, 717, 738 | the plan's D1 |
| backlog 3813, 4562, 5605, 5674 | none: not true for iced under KDE, see below |

**Not true for iced in 0.8.3.** 3813: `styles::scrollable` draws the stated pill; only presets that state no corners show iced's 2 px, and
they are 0.8.4's and 0.8.5's. 4562: `combo_box_padding` keeps the arrow's column. 5605: `styles::expander_frame` obeys
`frame_enabled`. 5674: the fill iced's drop-down has is Breeze's (K131). 2102: see I9. 1649: 1 px is KDE's.

**How it was counted.** A script took every table row whose last column holds `0.8.3` and split them by whether the row says "iced":
25, 23 and 15 do. The others were read one by one. Added, since iced draws the part or shows the difference: backlog 55, 177, 558, 829,
2214, 2445, 2600, 3737, 3815, 4148, 4220, 4741; limits L176, L177, L218, L231; 24 exceptions. Left out: exceptions 493,
560, 769, 775, 797, 804, 831 and 862, whose cause is gpui's alone. A second script compared this table with that list: none missing, none extra.

Rows that repeat each other: L124 = L165 = 5936, L131 = 1999, L132 is in 3606, L139 = 3635, L177 = 4148, L231 = 493, 993 = 400, 965 = 821,
L118 and L144 are in no other row.

**The rows of kde-more.md that iced draws.** Their values are the core's, what draws them is ours, also where their verdict is UNSTATED:

| rows | unit |
|---|---|
| K1 to K3, K7, K8, K11 to K14 | I1; on their parts by I2 (K11 to K14), I4 (K7), I5 (K8), I8 (K2, K7), I9 (K1), I15 (K2, K11, K12) |
| K18 to K34 | I14 |
| K36 to K39, K42, K46, K111 | I13 |
| K40, K41, K43, K83 (the submenu), K84 to K89 | I9 |
| K44, K45, K131, K132 | I8 |
| K47, K75, K76 | I11 |
| K49 to K54, K109 | I21, I18 |
| K55, K56, K68, K69, K110 (the stripes), K134 | I16 |
| K57, K116, S2 | I10 |
| K59, K60, K62, K63, K65, K67, K82, K97, K98, K135, K136 | I15 |
| K73, K74 | I6 |
| K80, K91, K127 | I7 |
| K112 to K114, K123, K133 | I19 |
| K121 | I2 |
| K129, K130 | I5 |

## Open

| | not settled by reading | the smallest trial |
|---|---|---|
| O1 | which of I1's two ways costs less, and whether it costs no visible time, with a page of 20 cards and a resizing dialog | T3: I1's painter alone in a window, frame times on this machine on both renderers. **Settled 2026-12-15:** way (a), plain quads, with cells of physical pixels (O2); its trial code is `connectors/native-theme-iced/examples/trial-shadow.rs`, (b)'s was deleted. Both met §4 with physical cells (worst 0.69 steps of 255 for (a), 0.76 for (b)). (b) failed the neighbour check: its pictures are drawn above every quad of their layer, so an opaque quad drawn after the shadow within its reach was covered (K1 276 to 984 pixels, K6 960 to 3,408, K13 with K14 4 to 17, on both renderers); it would need a layer per shadow. Measured headless, release, median of 40 frames: a page of 20 cards (K13, K14) and a dialog (K12) growing by 2 x 2 px a frame. The 21 shadows added to a frame at scale 1, 1.25 and 2: wgpu 0.40, 0.78, 1.06 ms for (a), 0.35, 0.56, 2.55 for (b); tiny-skia 8.1, 9.4, 14.5 for (a), 7.4, 11.7, 26.7 for (b). Without shadows a frame took 2.2, 2.5, 8.8 ms (wgpu) and 2.1, 3.4, 13.9 (tiny-skia). So (a) costs no more at 1 and 1.25, less at 2, and needs no layer. Quads at scale 1 and 2: K1 on 200 x 250 1,300 and 2,994 (the script above counted 1,564 at 1); K6 on 400 x 250 10,364 and 24,320. **Not settled, for the session:** computing the cells with `tools/test-fixtures`' formula is visible time. It took 34, 66, 235 ms for the 400 x 250 dialog at 1, 1.25, 2, the same for both ways, and 118 to 877 ms for a card. Keeping what is drawn "by size", as I1 states, recomputes every frame while a dialog resizes. A faster evaluation, or cells kept by something other than size, was not tried |
| O2 | the shadow at a fractional scale: cells are logical pixels, so a 1 px line is drawn at 1.25 px, rounded by iced_wgpu and smoothed by iced_tiny_skia, with a seam between neighbours; a widget learns the scale, which the pictures need, only from `window::Event::Rescaled`, and whether that comes at the start was not found | T3: §4's test at scale 1.25 and 2 on both renderers; print the event. **Settled 2026-12-15:** cells must be physical pixels, so (a) needs the scale as (b) does. Logical cells met §4 only at scale 1 (worst 0.50). At 1.25 they missed by up to 74.33 steps (wgpu) and 23.47 (tiny-skia), and at 2 by 75.55 on both: neighbouring physical pixels of a shadow differ by more than one step, and a logical cell on the box's edge also covers physical pixels outside the box. Physical cells gave worst 0.50, 0.50, 0.69 at 1, 1.25, 2 on both renderers, with no pixel over one step (so no seam) and the box's inside untouched. Each box stood on whole physical pixels (at multiples of 4 logical px); a box off them, whose cells would be computed for its offset, was not tried. The event was printed by `trial-shadow rescaled`. Under X11 (Xvfb, `WINIT_X11_SCALE_FACTOR` 1, 1.25, 2) no `Rescaled` comes at the start, only `Opened` and `Unfocused`; `window::scale_factor(id)`, asked on `Opened`, gave 1, 1.25, 2 within 20 ms. Under Wayland (a hidden `kwin_wayland --virtual`, its output set to 1.25 by `kscreen-doctor`, since KWin ignored `--scale`) `Rescaled(1.25)` came with `Opened`, before the first `Resized`. **Not settled, for the session:** on X11 a widget never learns the scale by itself. The application asks `window::scale_factor` and has to hand the result to the painter; how is not settled |
| O3 | whether our painted text lies on iced's to the pixel, with kerning, an input method's text and from right to left | draw both over each other for ten strings, compare pictures |
| O4 | whether the area's highlighter keeps up while a selection is dragged in a long text, since each change shapes the visible lines again, and whether the handed-in `Focused` disturbs the input method | a text of 5,000 lines, drag, look at frame times; type with an input method |
| O5 | whether `scroll_to` from inside `operate` sends `on_scroll`, and whether a drag outside the window goes on | one area with a counter |
| O6 | whether a layer opened by the last row shows outside iced_aw's clip on both renderers, in a menu cut by the window's edge too; and whether a row can tell that its menu has just opened, for the fade | one menu with a red frame 10 px outside |
| O7 | whether the partial fade looks right in 200 ms | the showcase's dialog recorded beside Kirigami's. If not: `[toolkit]`, no group opacity in `iced_core::Renderer` |
| O8 | how much of iced_aw's pickers the palette colours behind our style | one picture of each under `kde-breeze` |
| O9 | whether whole line boxes make 267, 548, 615, 662 and 723 go, and bring the labels nearer to Breeze's | the dump with the line box rounded, and Breeze's sheet |
| O10 | that a renderer's default font and size cannot change while it lives | look for a second way through `iced::window::open`; else `[toolkit]` |
| O11 | that hinting and LCD text are out of reach | one text through `graphics::text::Renderer::fill_raw` with a buffer whose attributes carry `DISABLE_HINTING`. That works for a text of ours, not for iced's widgets; then `[toolkit]` |
| O12 | that the title bar's colour is out of reach: winit 0.30.13 was searched for a call, and only `set_theme` was found | under X11, whether KWin takes a colour scheme from a property of the window (to be looked up in KWin's source; not read here), set from outside on a showcase window; if so, whether a crate sets it without `unsafe`. What Wayland offers was not read |
| O13 | whether a submenu can be held back by handing iced_aw an unavailable pointer, without its neighbours or the open menu flickering | a menu with two submenus, the pointer 100 ms and 200 ms on each row, moved between them and straight into an open one |

*As built (checked 2026-12-26, iced `6ed977c28`):* O9, O11 and O12 were answered by I20's trials (`cc3646362`,
2026-12-16; I20, *Results*). O13 was built (`b9f55c1cd`, 2026-12-16: a menu bar's submenus wait
`timings.menu_hover_open_ms` under the pointer, timed from redraws, and a press opens at once). O3 and O5 have tests of
their questions (`text_and_caret_at_icy_pixels` in `widgets/text_field/tests.rs`, `scroll_to_then_a_frame_sends_on_scroll`
in `widgets/scroll/tests.rs`), which leave out kerning, an input method's text and right to left (O3) and a drag
outside the window (O5). The O numbers of rounds 47 and 48 (`11605c9cb`, `e5fc91723`, 2026-12-24) are those of the
round's sweep of values with no source (`reviews/sweep-unsourced-iced.md`, beside the ledger), which runs to O14, not
this table's. No commit or test of the lane names a trial of O4, O6, O7, O8 or O10, and no result of them was found
here.

*As built (checked 2026-12-28, `496a39f72`):* O4, O6 and O8 were taken up by iced round 61 (2026-12-26, `43aa3ea57`;
O4's example `trial-editor`, `2ed49a410`): the ledger records no stall for O4, a pass on wgpu for O6 and O8 settled in
the README; their numbers were not read here. For O7 and O10 no trial was found.
