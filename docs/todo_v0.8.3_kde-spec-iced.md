# v0.8.3 (KDE): specification, the iced lane

Status: written 2026-12-14, not yet approved. Part of
[todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md), here "the shared part". Read in the code of branch
`v0.8.3-rc1` and in the sources of iced 0.14.0, iced_core 0.14.0, iced_widget 0.14.2, iced_wgpu 0.14.0,
iced_tiny_skia 0.14.1 and iced_aw 0.14.1. Nothing was built, drawn or run: each "iced can" below was read, not
tried. What needs a trial stands under "Open" (O1 to O12).

"Connector" is `native-theme-iced`. A toolkit file without a crate name is iced_widget's. KDE rows with a letter D, U,
B or R are those of `kde.md`, with K or S those of `kde-more.md`. "Own" means written by us, not copied.

## Rules for every unit

- **Where it goes.** One new public module `widgets` (feature `widgets`), as the gpui connector has. The existing functions
  (`styles::*`, `switch`, `radio`, `focus_ring`) keep their signatures. An application that keeps iced's widget keeps
  its style function; the README says what only our widget draws.
- **Signatures.** A constructor takes `r: &ResolvedTheme`, captures what it needs by value and returns `Mapped<_>`. `M` is the
  message, `R` the renderer; below, `El<'a>` stands for `iced_core::Element<'a, M, Theme, R>`.
- **The bound on `R`** is `iced_core::Renderer`, with `text::Renderer` where text is drawn and `svg::Renderer` where a mark or an
  icon is. No canvas, no shader: a canvas is smooth only with `Settings::antialiasing`, and a mesh is not drawn by tiny-skia.
- **Code that works in the showcase moves** into the connector and is deleted there (`ghost_button`, `menu_row`, `menu_title`,
  `list_row`, `list_row_fill`, `tab_row`, `basic_table`, `drawable_font`, `register_weight`). It is not written twice.
- **A tree's state is read through its variant** (`tree::State::Some`, then `downcast_ref`), as `focus_ring.rs` does, since
  iced's own downcasts panic.
- **Focus.** Each focusable widget of ours reports itself through `iced_core::widget::operation::Focusable` in `operate`, so
  `focus_next` and `focus_previous` reach it. It draws the ring of `part_ring_look`, with the trigger rule of
  `focus_ring.rs`. Space and Enter press it, as in egui.
- Each unit updates `contract/homes.rs` (its `UNREAD_*` entries go), the README's *Limits*, ROADMAP's point, the showcase sample
  and its Widget Info.

## Order

| unit | what | size | waits for |
|---|---|---|---|
| **start at once** | | | |
| I1 | the part painter: shadows, one-sided lines, outline beside the fill | L | - |
| I2 | looks with no function; every preset maps | M | I1 for its boxes |
| I3 | fonts and the start settings | M | - |
| I4 | button: focus, icon by state | L | I1 |
| I5 | slider: focus, disabled, ticks | M | I1 |
| I6 | text field and text area | L | - |
| I7 | scroll bar | M | - |
| I8 | drop-down and combo box | L | I1, I6, I7 |
| I9 | menu | L | I1, I4 |
| I10 | tab bar and side bar | L | I1, I4 |
| I11 | list and table | L | I1, I7 |
| I12 | splitter | S | - |
| **wait for the model** | | | |
| I13 | marks; check box, radio button, switch | L | §2.3, §2.4; I1 |
| I14 | segmented control | M | §2.6, §3.1; I4 |
| I15 | popover, tooltip, dialog: how they appear | M | §2.5, §2.6; I1 |
| I16 | spinner and progress bar | M | §2.2, §2.6; I1, I17 |
| I17 | icons in the user's colours | S | §3.4 |
| I18 | motion | M | §2.5; I4, I5, I7, I13 |
| I19 | badge, frame with a title, pickers, slide bar | M | facts nobody has read; I1 |
| I20 | the layout dump; trials for `[toolkit]` | M | the values, I4, I9 to I11, I13 |

I1 comes first: nine units draw with it. I3, I6, I7 and I12 touch nothing of it and can go beside it.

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

and in the crate one `paint_part(renderer, bounds, &look)`, which all our widgets call.

- **Shadows as plain quads.** For each pixel round the box the Gaussian's formula gives every layer's strength: along one axis in
  closed form, across rounded corners summed. The layers are laid over each other into one colour and one alpha, and the part's
  box, with its rounded corners, is cut out. Alphas are rounded to steps of 1/255, and neighbours with the same one are joined into
  rectangles. Each is one `Renderer::fill_quad` with `snap: true`, no border and no shadow. Inner layers are the same, cut to the
  inside and painted after the fill. The list is kept in the widget's tree, by size, corners and layers.
  Counted by a script with K1's two layers on a menu of 200 x 250: 1,564 rectangles; one layer of blur 24 on 300 x 200: 2,296.
- **A line on one side** (`Stroke` per side): one quad per stated side. A uniform stroke stays one quad with a border.
- **A translucent outline** (L125): the fill is a quad of its own, inset by the stroke's width, and the outline a quad with no
  fill, in the colour the module `mapping` computes today. So nothing lies under it on either renderer.
- `styles::*` keep one quad, since iced draws it. Under KDE only `progress_bar.track` and `scrollbar.thumb` have a
  translucent centred stroke (the two snapshots); both get widgets of ours (I16, I7).

*Decided:* plain quads. Pictures would need the feature `image` and are drawn above all quads of their layer, and iced_tiny_skia
places a stretched one wrongly (`raster::Pipeline::draw` cuts the position to whole pixels before scaling). Gradients differ
between the renderers: iced_wgpu eases between two stops, iced_tiny_skia does not.

*Tests:* §4's, read back from `iced_test`'s snapshot, on tiny-skia in CI and with `ICED_TEST_BACKEND=wgpu` on this machine; one
stated side draws one quad; a translucent outline over a translucent fill gives the same pixels on both. *Waits for:* nothing.
K1 to K3, K7, K8 and K11 to K14 are values. O1, O2 first. **L**

## I2 — Looks with no function; every preset maps

*Ends:* backlog 3635, 1005 (iced's part); limits L117, L139, L143, L144 (the link), L163. C10's test for this connector.

```rust
// styles
pub fn button_flat(r, checked: bool) -> Mapped<impl Fn(&Theme, button::Status) -> button::Style + ..>;
pub fn link(r, visited: bool) -> Mapped<impl Fn(&Theme, button::Status) -> button::Style + ..>;
pub fn button_background(r) -> ..;  // as iced's `button::background`
pub fn checkbox_status(r, status: StatusRole) -> ..;      // and progress_bar_status, container_status
pub enum StatusRole { Accent, Secondary, Success, Warning, Danger }   // non-exhaustive
// widgets
pub fn popover(r, content) -> Mapped<El>;   // and status_bar, tool_bar, card, dialog, tooltip_box
pub fn close_button(r, on_press: M) -> Mapped<El>;
```

- `button_flat` is the showcase's `ghost_button`. `link` reads `link.label(VISITED)`; whether a link was visited the
  application says. `button_link` stays, as `link(r, false)`.
- The boxes are `part_box` of the part (`popover.panel`, `status_bar.bar`, `toolbar.bar`, `card.container`, `dialog.panel`,
  `tooltip.panel`) with its padding and text colour. The status bar's line is so drawn at the top alone (B19). iced's `Tooltip`
  takes `tooltip_box` as its content with `container::transparent` as its style.
- The status classes take the widget's own geometry and `colors.accent`, `.success`, `.warning`, `.error`: fill and foreground.
  `Secondary` is `colors.window.foreground_muted` with `colors.window.background` on it. `container::rounded_box` becomes `card`.
- `close_button` is a flat button with the icon of the role the showcase uses, in `button.label(NONE; variant=Flat)`'s colour. The
  README tells an application to put it in the card's head instead of `Card::on_close`, whose closure reads the default class.
- **1005:** the connector letters a status fill in `foreground`. It is right as soon as the core settles that this is the text on the
  fill; nothing else changes here (see "What the shared part lacks").
- `container::dark` stays iced's: a fixed black box no platform states.

*Decided:* boxes are widgets and not container styles, because a `container::Style` has one shadow and one border.
*Tests:* each new function's style equals its homes, through the contract's walk; a status bar draws one line; every preset,
scheme, contrast and window state, and the readers' test data, maps in every public function. *Waits for:* I1 for the boxes. **M**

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

*Decided:* inside `font`, not a function beside it: an application that does not know of the second call gets the monospace bold.
*Stays:* iced fixes both defaults when the renderer is made, so a text without a size keeps the size of the start after a change
of the theme. That is below the widget; its trial is O10.
*Tests:* the showcase's own on a database of fixtures, moved; `settings` under `kde-breeze` is Noto Sans at 13. **M**

## I4 — Button: focus, icon by state

*Ends:* backlog 2214; limits L126 (buttons), L136.

```rust
pub struct Button<'a, M, R>;
impl Button { pub fn new(r, kind: ButtonKind, label: impl Into<El>) -> Mapped<Self>;
    pub fn icon(self, icon: impl Into<Icon>) -> Self;   pub fn on_press_maybe(self, m: Option<M>) -> Self;
    pub fn checked(self, on: bool) -> Self;   pub fn id(self, id: Id) -> Self; }
pub enum ButtonKind { Plain, Primary, Default, Flat, Danger, Success, Warning, Link, Toolbar }   // non-exhaustive
/// An svg drawn in the text colour its surroundings hand down.
pub fn text_icon<'a>(handle: svg::Handle, size: f32) -> El<'a>;
```

- A widget of ours like `SwitchBox`: one child for the label, the icon drawn by us. Its look in each state is what the existing
  style functions give for that status; focused, `button.body(FOCUS_VISIBLE)` and its ring. The shadow is the state's
  `button.body(..).shadows` through I1, so it goes while pressed, checked and disabled (K7).
- The icon takes `button.icon(state)` or `toolbar.button_icon(state)`: its colour where stated, else the label's in that state, and
  its opacity (`iced_core::svg::Svg::color`, `opacity`). An icon of several colours keeps them, with the opacity alone.
- The gap is `button.icon_text_gap`, the least size and padding those of `button_content_min_size` and `button_padding`.
- `Toolbar` is no Tab stop where `toolbar.button_takes_focus` is `Some(false)`.
- `text_icon` is for iced's own button, which already hands its content the label's colour (`renderer::Style::text_color` in
  `Button::draw`). Only iced's `Svg` does not read it.

*Decided:* a widget, not a wrapper round iced's button: iced keeps the pressed state private, and a wrapper could not press by key.
*Tests:* for each kind and state the quads, the ring and the icon's colour; Tab order; Space presses once; a press dragged off does
nothing; a tool button is passed over. *Waits for:* I1; `button_takes_focus` (§2.6) for 2214. **L**

## I5 — Slider: focus, disabled, ticks

*Ends:* limits L74, L126 (sliders), L142 (slider); backlog 558 (the handle).

```rust
pub struct Slider<'a, T, M>;   // new(r, range, value, on_change), vertical(), step(), shift_step(), on_release(), enabled(bool),
                               // ticks(impl IntoIterator<Item = T>), id()
```

- Own widget: groove, filled part, handle and marks as `slider.*` states them for rest, hover, pressed, focused and disabled. The
  disabled fills are D2 to D4. The handle's shadow is K8 and stays while disabled; its ring is `slider.thumb`'s focus where stated,
  else the ring goes round the whole slider.
- A mark is `slider.tick_length` long and as wide as `slider.tick`'s least width, 1 px where none is stated (U51: a 1 px line), in
  `slider.tick`'s fill. Without a stated fill no mark is drawn.
- Keys: arrows by `step`, Page Up and Down by `shift_step` (both named as iced's slider names them), Home and End.

*Tests:* quads per state in both directions; a mark under each value at the handle's centre; keys; a disabled slider answers nothing.
*Waits for:* I1. The ticks' colour is on no fact row. **M**

## I6 — Text field and text area

*Ends:* limits L128, L129; backlog 1649 (iced's part: iced draws 1 px, which is right for KDE; from now on `caret.width` is read).

```rust
pub struct TextField<'a, M, R>;   // new(r, placeholder, value), on_input(), on_submit(), secure(), width(), id()
pub struct TextArea<'a, M, R>;    // new(r, &'a text_editor::Content<R>), on_action(), height(), id()
```

**Field: a layer of ours over iced's `TextInput`.** iced keeps the editing, the pointer, the clipboard and the input method. Its
style gets a transparent `value` and `selection`, so it paints neither text nor caret nor selection. We paint them: the value with
our own `text::Paragraph` in the same font and size; the caret at `Paragraph::grapheme_position` of
`text_input::State::cursor`; the selection behind the text; and the selected text a second time in
`colors.text_selection.foreground`, clipped to the selection. The scroll offset has to equal iced's own, which keeps
the caret 5 px inside the right edge (`measure_cursor_and_scroll_offset`), or a click would miss its letter.

**Area: settings of iced's `TextEditor`.** Its `Highlighter` gives each piece of text a colour
(`TextEditor::highlight_with`). Ours gives the text colour, and the selected colour between the two ends of `Content::cursor`. So
`style.value` colours the caret alone and can be the caret's colour, or transparent while it is hidden. A caret wider than
iced's 1 px is painted over it at the place iced reports to the input method (`Shell::input_method`).

- The caret blinks by `caret.blink_on_ms`, `blink_off_ms` and `blink_timeout_ms`, on its own clock, from the last change of text or
  cursor. `blink_off_ms` 0 is a steady caret.
- iced's own clock would hide the area's caret too. Before each `RedrawRequested` the wrapper hands it a
  `window::Event::Focused`, which restarts that clock, in a `Shell` of its own, whose extra redraw request it drops.
- While the window is in the background a selection keeps `colors.text_selection.unfocused_background` where stated.
- Both draw the focus ring, so they need no `focus_ring` round them.

*Decided:* not a text field of our own, which limits.md names as the way round: the layer needs no editing code. An application's own
highlighter and our colours exclude each other; with its own, the area is iced's, and the README says so.
*Tests:* text, caret and selection at iced's pixels for short, scrolled, right-aligned and secure values; each blink phase by a
given time; selected text in both colours; a click lands on the letter under it after scrolling. *Waits for:* nothing. O3, O4
first. **L**

## I7 — Scroll bar

*Ends:* backlog 1999 (iced's part), 3606 (the least length); limits L131.

```rust
pub fn scroll<'a>(r, view: WidgetState, direction: Scroll, content: impl Into<El<'a>>) -> Mapped<ScrollArea<'a, M, R>>;
// ScrollArea: width, height, id, on_scroll
```

- iced's `Scrollable` with `Scrollbar::hidden()` and `Scrollbar::spacing` as wide as the groove, so the content keeps room for it.
  It scrolls, clips and answers the wheel as today. `scrollbar.overlay_mode` leaves the spacing out.
- Our bar is painted over that room. Bounds, content and offset come from iced's own report (`Operation::scrollable`); a drag and a
  click in the groove move it through `operation::Scrollable::scroll_to`.
- Groove with the line on its inner edge (I1), handle at least `scrollbar.min_thumb_length` long, in `scrollbar.thumb` for
  `HOVER_WITHIN` (pointer on the bar), `HOVER`, `PRESSED` and `UNFOCUSED_VIEW`. The connector sets that last one by itself where
  no widget inside has the focus.
- `styles::scrollable` and `styles::scrollbar` stay for iced's own.

*Not needed:* `layout.overscroll`. iced's `State::scroll` clamps the offset, so nothing overshoots (K80).
*Tests:* the handle's place and length at both ends and for very long content; a drag reaches both ends; the line lies on one edge; the
colour per state. *Waits for:* nothing. O5 first. **M**

## I8 — Drop-down and combo box

*Ends:* backlog 5657, 5661, 5674, 2254 (point 5); limits L127, L142 (drop-down). Not touched: backlog 4562, whose arrow column
`combo_box_padding` already keeps.

```rust
pub struct DropDown<'a, T, M, R>;   // new(r, &'a [T], Option<&T>, on_select), placeholder(), width(), enabled(bool), id()
pub struct ComboBox<'a, T, M, R>;   // the same, with a text field to filter by: on_input(), value
```

- **Field:** `combo_box.field` and `.label` for rest, hover, open, focused and disabled; shadow D31, none while open or disabled; the
  arrow K44, K45 in the column, drawn from `marks.arrow` (I13), else today's glyph.
- **List:** an overlay of ours (`iced_core::Overlay`) with the panel by I1 and the rows in I7's area. Rows lie inside the panel's line
  and padding, so a highlight covers no frame. The list is as wide as its widest row asks, at least as the field, at most the
  window.
- **Long labels** are measured (`Paragraph::min_width`) and shortened at a letter boundary with "…", in the field short of the
  arrow's column.
- **Keys:** Space, Enter and Down open; arrows, Home, End and letters move; Enter takes, Escape closes.
- `ComboBox` is the same list under I6's `TextField`, so it has the ring and the caret.

*Decided:* both are ours. iced's `PickList` and `ComboBox` build `overlay::menu` themselves, with no setter for a row's inset or
its text; and iced's `ComboBox` implements no `operate`, so its field cannot be asked for the focus.
*The list's look* is filled in one function. Today it can only read `menu.*`, since the model has no part for this list (see "What the
shared part lacks"); 5674 ends when it has.
*Tests:* first and last row highlighted leave the frame whole; a label of 335 letters ends in "…" in field and list; the list
opens upwards near the window's foot; keys; disabled. *Waits for:* I1, I6, I7; the list's part. **L**

## I9 — Menu

*Ends:* backlog 2074 (iced's part), 2102, 2445 (the arrow), 3606 (the menu bar's text); limits L134, L144 (menu bar titles); exceptions 182,
189, 196, 203, 209, 221, 227, 236. 2102 is right already: `styles::menu`, `styles::aw::menu` and the showcase read `menu.panel`'s
stroke first and the popover's only where it has none; only the preset's value (D30) is missing.

```rust
// widgets::menu, feature `iced_aw`
pub struct Entry<'a, M, R>;   // new(r, label), icon(), shortcut(), check(Option<CheckKind>), on_press_maybe(), submenu(Vec<Entry>)
pub fn separator<'a>(r) -> Entry<'a, M, R>;
pub fn panel<'a>(r, entries: Vec<Entry>) -> Mapped<iced_aw::Menu<'a, M, Theme, R>>;
pub fn bar<'a>(r, menus: Vec<(El<'a>, Vec<Entry>)>) -> Mapped<iced_aw::MenuBar<'a, M, Theme, R>>;
```

- iced_aw keeps opening, closing and placing. A row is I4's widget with `menu.item`, `menu.item_label`, `menu.shortcut` and
  `menu.icon` in its state, so the pressed shortcut is right too. A title reads `menu_bar.item` and `.item_label`, open included.
- **No side padding for iced_aw's menu** (`Menu::padding`): each row insets itself by `menu.panel`'s. So the panel starts under its
  title. The padding above and below stays iced_aw's setting.
- **Separator:** `menu.separator`'s fill, `separator.thickness`, and its margin above and below.
- **Highlight:** drawn by the row, under both `DrawPath`s. `styles::aw::menu` keeps its `path`, for applications with rows of their own.
- **Shadow:** iced_aw draws the panel and one iced shadow, and no call takes ours. The rows share a cell with their bounds. The last
  row to draw knows the panel's box and paints the cut-out shadow in a layer of its own (`Renderer::with_layer`, whose clip is not
  cut by the one around it).
- **Submenu's arrow** K43 from `marks.arrow` in `menu.submenu_arrow`'s size and colour, in its column. **Check marks:** with
  `menu.check_style` `Indicator` the row draws I13's whole box or circle (K40), and every row keeps `menu.check_column_width` (K41);
  with `Mark` the bare mark.

*Decided:* iced_aw's menu stays under rows of ours; a menu of our own would be iced_aw's 3,600 lines written again for one shadow.
*Tests:* the panel's left edge is its title's; a separator's room; each state of a row and its shortcut; the shadow's pixels outside the
panel for a menu and an open submenu. *Waits for:* I1, I4; `marks`, `check_style`, `check_column_width` for the last point. The
separator's margin is on no KDE row. O6 first. **L**

## I10 — Tab bar and side bar

*Ends:* backlog 3622, 3606 (side bar), 4220; limits L132 (side bar); exceptions 400, 993. All still true: iced_aw's `TabBar` and
its side bar ask the pointer before the selection, and take lengths, not least sizes.

```rust
pub struct TabBar<'a, M, R>;   // new(r, labels: Vec<El<'a>>, selected: usize, on_select), on_close(), id()
pub struct SideBar<'a, M, R>;  // the same, with icons and sections; width()
```

- `TabBar` is the showcase's `tab_row` with `tab_indicator` and `tab_flares` inside: padding, least size, gap and corners from
  `tab.*`, selected and hovered together. A focused bar rings its selected tab, inside the tab; the
  arrow keys move the selection.
- `SideBar`: rows as I11's, with `sidebar.item`, `.item_label` and `.item_icon` (U21: outline and translucent fill), the panel by
  I1, so its line is one edge (S2). `sidebar.width` where the theme states one, else the application's.
- Choosing a tab moves nothing (K57).

*Tests:* a selected tab under the pointer keeps its look; a bar as tall as Breeze states; corners; the side bar's one line.
*Waits for:* I1, I4. The field `sidebar.width` is added only if somebody finds KDE's. **L**

## I11 — List and table

*Ends:* backlog 2530 (iced's part), 3606 (rows, corners, separators, stripes); limits L132 (list), L144 (table).

```rust
pub struct List<'a, M, R>;    // new(r, rows: Vec<El<'a>>, selected: Option<usize>, on_select), height(), id()
pub struct Table<'a, M, R>;   // new(r, columns: Vec<Column<'a>>, rows, selected, on_select), on_sort(), grid(bool), stripes(bool), id()
```

- Rows are the showcase's `list_row_fill`: `list.highlight` with its margin, corners and outline, cut by the view.
  `UNFOCUSED_VIEW` where the list has no focus. Arrows, Home and End move the selection.
- The frame is `list.container` by I1, with I7's area inside.
- `Table` adds `list.header` by state with its lines, the grid in `list.grid_color` where `list.grid_shown` (K75) and stripes where
  `list.alternate_rows` (K76); both can be set by the application. The sort arrow is `marks.arrow` (K47), turned by
  `list.ascending_arrow_up`.
- `styles::aw::selection_list` stays for iced_aw's.

*Decided:* a table of ours, since iced's `Table` has no `style` setter and no row state.
*Tests:* outline of a hovered and a selected row (D38); a half-scrolled row; corners of first and last row; grid on and stripes off under
`kde-breeze`; header states. *Waits for:* I1, I7; three fields of §2.6, which only choose defaults. **L**

## I12 — Splitter

*Ends:* backlog 3606 (its line at rest); limits L144 (splitter).

*Built:* `widgets::pane_grid_lines(r, grid)`: iced's `PaneGrid` with `spacing` set to `splitter.divider_width`, on a container filled
with `splitter.handle(NONE).fill`, so the gaps between the panes are the lines. `styles::pane(r)` gives each pane the window's
background for `pane_grid::Content::style`. Hovered and picked lines stay `styles::pane_grid`'s.
*Decided:* a setting, not a pane grid of ours. *Tests:* a line of the stated width and colour at rest, both directions, none at the outer
edge. **S**

## I13 — Marks; check box, radio button, switch

*Ends:* backlog 55, 191, 2478, 558 (indicators), 821 (iced's part, see below); limits L142 (radio button); exceptions 670, 951, 965,
972.

```rust
pub fn mark<'a>(shape: &MarkShape, style: &IconStyle, turn: Turn) -> El<'a>;   // Turn: Down, Up, Left, Right
pub struct Checkbox<'a, M, R>;   // new(r, label, Checked), on_toggle_maybe(), id();  enum Checked { Off, On, Mixed }
pub struct Radio<'a, M, R>;      // new(r, label, selected: bool), on_press_maybe(), id()
pub fn expander_arrow<'a>(r, expanded: bool) -> Mapped<El<'a>>;
```

- A mark is a small SVG written from `marks`' points, stroke width and colour, drawn by `svg::Renderer::draw_svg`. It is sharp at
  every scale and on both renderers. `round_ends` is the SVG's line cap; square ends where false (K36, K42). `Boxes` are
  rectangles (K37). Without a shape the toolkit's own mark stays. `widgets` turns on `iced_widget/svg`; the default features have
  it already, through `spinner`.
- Check box: 16 px box, its stroke, fill and mark by state, also hovered while checked and mixed; the ring where `checkbox.indicator`
  states a focus, else round the row (§2.3). Radio button: the same with `radio.dot`, disabled included. `switch` and
  `switch_over` get the focus and the ring without a new signature.
- The expander's arrow is in the connector for the first time (D9, and its side). The showcase's own triangle is 0.8.4's by the
  row's release; it goes here if it costs nothing.

*Decided:* a check box of ours: iced's draws a glyph of a font, has no mixed state and no focus. SVG and not a canvas, see the rules.
*Tests:* the mark's pixels against its points at scale 1 and 2; the 18 states of a check box; ring round the box alone; Space.
*Waits for:* `marks` (§2.4), the focus on the parts (§2.3), I1. **L**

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
pub struct Dialog<'a, M, R>;   // new(r, base, content), on_dismiss(), open(bool)
```

- `Dialog` lays its content over `base`: the scrim (`colors.scrim`, K63), the panel by I1, and its place: `Centered`, or `NearTop` where
  `dialog.placement` says so (K65). It keeps the pointer and the Tab key inside. The showcase's `dialog` goes onto it.
- Entrance `FadeRise`: `dialog.entrance_distance` upwards (`Renderer::with_translation`) over `dialog.entrance_transition`.
- Popover, tooltip and our drop-down list appear by `transition` of their panels.
- **The fade.** `iced_core::Renderer` has no opacity for a group. Shadow, fill, line and every text or icon that takes its colour from us fade;
  a colour the application sets itself is there at once. O7 decides whether that will do.
- `dialog.button_icons`: the application builds its buttons, so the showcase reads the field and gives I4's `icon`.

*Tests:* place and alpha of the panel at given times; durations of 0 show it at once; a dialog stays inside a small window.
*Waits for:* §2.5, §2.6; I1. **M**

## I16 — Spinner and progress bar

*Ends:* backlog 385 (iced's part). It also draws K55, K56, D17, D18.

- `spinner`: with `kind` `Icon` the icon of role `StatusBusy` from the theme's loader, in I17's colours, `spinner.diameter` across,
  one turn in `spinner.period_ms` (K68: 32 px, 2,000 ms); without it, the arc as today. `Spinner::view` stays. A period of the
  theme replaces the loader's own, which is one second.
- `widgets::ProgressBar`: `new(r, value: Option<f32>)`, `None` while the end is unknown. Groove and fill by I1, so the translucent
  outline is right on both renderers. The unknown bar is striped by `progress_bar.indeterminate_stripes`: pieces of the stated width
  in the fill's colour and the second one, moved by two widths per `indeterminate_period_ms`, the outer ones rounded with the bar.
  A known value jumps where the fill's `transition` is 0.

*Decided:* a bar of ours, since iced's takes one quad for groove and outline and has no unknown state.
*Tests:* stripes at three times; a stopped bar under reduced motion; the icon's turn; the arc where the theme has no icon.
*Waits for:* §2.2, §2.6, I1, I17. **M**

## I17 — Icons in the user's colours

*Ends:* backlog 493; limits L231. `icons::role_icon_to_svg_handle(r, role, size)` and its twin for any `IconProvider` load through the
core's method with `IconColors::from_theme`. The old functions stay and cannot know the theme. The handle's identity is a hash of its bytes
(`svg::Handle::from_memory`), so iced's cache needs no key of ours. A selected row and a primary button ask with their own label's
colour, if the core's type can say so. *Tests:* a fixture icon under a red scheme; the three tests that assert the stock colour change
sides. *Waits for:* §3.4. **S**

## I18 — Motion

*Ends:* backlog 3815, 5858 (iced's parts); limits L176 (motion), L218.

One type in the crate, `Fade`, kept in a widget's tree: it holds the look it left, the one it goes to and the time, and starts back from
where it is (K49). It takes the part's `transition`; unstated or 0 ms means at once, as iced does today. While it runs it asks for the next
frame (`Shell::request_redraw`). Used by I4 and I14, I5, I7, I8's field, I13 (the mark drawn along its line K52, the dot growing K53,
the switch's handle K54) and I15. Rows of menus and lists, titles and tabs' choice have 0 ms.
*Decided:* not `iced_core::animation::Animation`: its curve is a plain `fn`, which cannot hold the numbers of a `CubicBezier`.
*Tests:* each `Timing` at five points; a hover that turns back half-way; factor 0 gives one frame. *Waits for:* §2.5 and the widgets. **M**

## I19 — Badge, frame with a title, pickers, slide bar

*Ends:* exceptions 101, 103, 104, 106, 108, 109.

`styles::aw::{badge, color_picker, date_picker, time_picker, labeled_frame}`, each the `Style` of iced_aw's widget, the five features in
`Cargo.toml`, and a sample for each. The panels take `popover.panel`, the chosen day and the clock's hand `colors.selection`, days
outside the month `colors.window.foreground_muted`, the frame `card.container`'s line. `SlideBar` has no style, only public fields, so
`widgets::slide_bar(r, bar)` sets them from `slider.*`.
*Not known:* how KDE draws these six. No fact file has a row, and the exceptions say it has to be read first. Until it is read, the list
above is a proposal and the rows stay open. iced_aw draws the buttons inside the pickers itself, in iced's palette (O8).
*Waits for:* the facts (Breeze's group box, Kirigami's chip and date picker, Qt's calendar); I1. **M**

## I20 — The layout dump; trials for `[toolkit]`

*Ends:* by the dump exceptions 148, 167, 409, 474, 569, 644, 711, 717, 738; by a trial each exceptions 174, 267, 424, 548, 615, 662, 698,
723, 869, backlog 31 and limits L119.

- **The dump** of the three showcases under `kde-breeze` after the values and the units above. 409, 474 and 569 are sums and should
  be gone. For the others no cause on iced's side was found by reading: `switch.label_gap` is drawn. Each key left over gets its
  cause, and the fix if it is ours.
- **Line boxes** (267, 548, 615, 662, 723): iced keeps fractions, as the theme gives them. Trial O9 rounds the line box where
  `typography.font_whole_pixels` says KDE does.
- **Font rendering** (31; 174, 424, 869): iced builds its text attributes without any flag (`iced_graphics::text::to_attributes`), and
  cosmic-text renders one coverage per pixel and always hints. So neither hinting nor LCD text can be told. O11.
- **A 1 px ring's antialiasing** (698): the renderer's own. O9's picture shows it.
- **The title bar's colour** (L119): O12.

*Waits for:* those units. **M**

## The shared additions, in iced

| addition | drawn how | unit |
|---|---|---|
| `marks` | an SVG written from the points | I13; used by I8, I9, I11 |
| `menu.submenu_arrow`, `check_style`, `check_column_width` | by our menu row | I9 |
| `segmented_control.segment_gap` | spacing of the row; the highlighted segment drawn last | I14 |
| `progress_bar.indeterminate_stripes` | quads in our bar | I16 |
| `dialog.entrance_distance`, `entrance_transition`, `placement` | our `Dialog` | I15 |
| `dialog.button_icons` | read by whoever builds the buttons; `Button::icon` | I4, I15 |
| `layout.overscroll` | nothing to do, iced never overshoots | I7 |
| `transition` on `menu.panel` | not on iced_aw's panel (O6); on our drop-down's list yes | I15 |
| `transition` on `tooltip.panel`, `popover.panel` | box, line, shadow and our text colours fade | I15 |
| spinner `Icon` | the icon turned by `Svg::rotation` | I16 |
| `toolbar.button_takes_focus` | the button reports no `Focusable` | I4 |
| `list.grid_shown`, `alternate_rows`, `ascending_arrow_up` | defaults of our `Table` | I11 |
| `states()` (§2.1) | `false`: iced's own value where it has one, through the readers in `mapping` | I2 |

## All rows

Of the rows whose `release` names 0.8.3, **98** touch iced: 33 of backlog.md, 26 of limits.md, 39 of exceptions.md.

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
| backlog 1999; limits L131 | I7 |
| backlog 3606 | I7, I9, I10, I11, I12 |
| backlog 5657, 5661, 5674; limits L127 | I8 |
| backlog 2074, 2445; limits L134; exceptions 182, 189, 196, 203, 209, 221, 227, 236 | I9 |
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
| exceptions 101, 103, 104, 106, 108, 109 | I19 |
| backlog 31; limits L119; exceptions 148, 167, 174, 267, 409, 424, 474, 548, 569, 615, 644, 662, 698, 711, 717, 723, 738, 869 | I20 |
| backlog 3813, 4562, 5605 | none: not true for iced under KDE, see below |

**Not true for iced in 0.8.3.** 3813: `styles::scrollable` draws the stated pill; only presets that state no corners show iced's 2 px, and
they are 0.8.4's and 0.8.5's. 4562: `combo_box_padding` keeps the arrow's column. 5605: `styles::expander_frame` obeys
`frame_enabled`. 2102: see I9. 1649: 1 px is KDE's.

**How it was counted.** A script took every table row whose last column holds `0.8.3` and split them by whether the row says "iced":
25, 23 and 15 do. The others were read one by one. Added, since iced draws the part or shows the difference: backlog 55, 177, 558, 2214, 2445, 3737, 3815, 4220;
limits L176, L218, L231; 24 exceptions. Left out: exceptions 493,
560, 769, 775, 797, 804, 831 and 862, whose cause is gpui's alone. A second script compared this table with that list: none missing, none extra.

Rows that repeat each other: L124 = L165 = 5936, L131 = 1999, L132 is in 3606, L139 = 3635, L231 = 493, 993 = 400, 965 = 821,
L118 and L144 are in no other row.

## What the shared part lacks for this lane

- **A part for the combo box's list.** §3.1 and §4 give it Breeze's shadow (K2), but `ComboBoxWidget` has only `field`, `label` and
  `chevron`. Panel (fill, line, corners, shadow), row and highlighted row are needed for 5674: KDE's list has the window's colour,
  its menu another, and the popover has the right fill with the wrong shadow (K11).
- **`menu.submenu_arrow` is in the model already** (`MenuWidget::submenu_arrow`, an `IconStyle` by state). §2.4 calls it missing. Only
  `marks.arrow` and the values are new.
- **1005 is named and not decided:** is `StatusColors::foreground` the text on the fill or beside it, and where does the other go? This
  connector reads it as the text on the fill.
- **Values on no row:** the colour of a slider's ticks, the room round a menu's separator, the looks of I19.
- **The spinner's control** is 36 px with the icon of 32 in it (K69). §2.2 states the 32; the room round it is stated nowhere.

## Open

| | not settled by reading | the smallest trial |
|---|---|---|
| O1 | whether 1,500 to 2,300 quads per shadow cost no visible time, with a page of 20 cards and a resizing dialog | I1's painter alone in a window, frame times on this machine on both renderers |
| O2 | the shadow at a fractional scale: cells are logical pixels, so a 1 px line is drawn at 1.25 px by rounding; a widget learns the scale only from `window::Event::Rescaled`, and whether that comes at the start was not found | §4's test at scale 1.25 and 2; print the event |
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
