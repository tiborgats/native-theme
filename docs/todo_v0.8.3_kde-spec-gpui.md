# v0.8.3 (KDE): specification, the gpui lane

Status: written 2026-12-14, not yet approved. It belongs to [todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md) ("the
shared part"), which holds the scope, the rules, the model's additions and the test of the shadows. The rows are those
of [backlog.md](todo_v0.8.3_correct-values-facts/backlog.md), [limits.md](todo_v0.8.3_correct-values-facts/limits.md)
(`L` and the row's line) and [exceptions.md](todo_v0.8.3_correct-values-facts/exceptions.md); `K` and `S` rows are
[kde-more.md](todo_v0.8.3_correct-values-facts/kde-more.md)'s.

**What was read.** The connector as it is on this day, and gpui-component 0.13.0, gpui-base 0.13.0, gpui-pre 0.3.16
and gpui-pre-wgpu 0.3.16. Below, *component*, *base* and *gpui* name the first three. Nothing was built or run: every
means is read from the source, and what reading could not settle stands under *Open*. GPUI Fast 0.1.22 was not read;
each unit is tested on both engines.

**What holds for every unit.**

- A widget of ours is drawn from the installed theme, and without one falls back to component's, as
  `widgets::Checkbox` does today. Each gets a `…Look` type with `of(&ResolvedTheme, …) -> Mapped<Self>`, as the others
  have.
- Much of what is needed stands in the showcase already (`examples/showcase-gpui/demo.rs`: `MenuBar`, `MenuLook`,
  `SegmentedLook`, `resize_handles`, `combo_surface`, `ListRow`). It moves into the crate and the showcase uses the
  crate's; no second copy stays.
- The unit that ends a row also removes its line from the README's *Limits* and ROADMAP's *Upstream receivers*, its
  exception from `docs/showcase-exceptions.toml`, and corrects the Widget Info that named it.
- Not used: a theme token changed only while one widget is built. `App::global_mut` queues the global's observers at
  every write (gpui `app.rs`), so an application that repaints on a theme change would repaint for ever.

## Units

| unit | what | size | waits for |
|---|---|---|---|
| G1 | the box of a part: fill, lines per side, shadows | L | nothing |
| G2 | small corrections | M | nothing; 1005 for the core's values |
| G3 | button | L | G1; `toolbar.button_takes_focus` for 2214 alone |
| G4 | text fields | M | nothing; 2502 for a field and a fact |
| G5 | splitter, dock, settings | M | nothing |
| G6 | scroll bar, its room, the wheel | M | nothing; `layout.overscroll` for the last step |
| G7 | list rows and tables | M | G6; `list.grid_shown`, `alternate_rows`, `ascending_arrow_up` |
| G8 | drop-downs | L | G1, G6, G7's row; `marks.arrow` |
| G9 | menu, menu bar, context menu | L | G1, G6; `menu.submenu_arrow`, `check_style`, `check_column_width`, `marks` |
| G10 | expander | S | `marks.arrow`; KDE D9, D24 |
| G11 | icons | L | `IconColors` (shared §3.4) for 493 alone |
| G12 | dialog, sheet, toast, flat buttons inside component's widgets | L | G1, G3, G4, G6; `dialog.placement`, `entrance_*`, `button_icons` |
| G13 | segmented control | M | G1; KDE's values K18 to K35, `segment_gap` |
| G14 | check box, radio, slider, progress bar, spinner | M | `marks`, `SpinnerKind`, `indeterminate_stripes` |
| G15 | motion and tooltip | M | shared §2.5; G3, G9 |
| G16 | window and font rendering | M | the reader's `typography.rendering`; a trial for 3077 |
| G17 | controls nobody read yet | M | facts that kde-more.md does not hold |
| G18 | differences laid to the toolkit | M | the layout dump |

G1 to G6 start at once, side by side where the files differ: G1 and G3 one after the other, the others on files of
their own.

### G1. The box of a part

Ends 3290 (but the dialog, G12), 5936, L26, L28, L168 (but the dialog), and the drawing half of 2254.

Built, in a new `widgets/frame.rs`:

```rust
/// A box drawn as `part` states it; the content is its child.
pub struct PartFrame { /* … */ }
impl PartFrame {
    pub fn new(part: &PartStyle, home: &'static str) -> Mapped<Self>;
}
/// `part`'s stated shadow layers as gpui takes them; `None` where the theme states none.
pub fn shadows_of(part: &PartStyle) -> Option<Vec<BoxShadow>>;
/// `part`'s stroke side by side, top, right, bottom, left.
pub fn stroke_sides_of(part: &PartStyle, home: &'static str) -> Mapped<[Option<(Hsla, f32)>; 4]>;
```

It reads `shadows`, `fill`, `stroke` with its `align`, `corners` and `opacity`, and paints from the back to the front:

1. **Outer shadows**, through `Window::paint_drop_shadows`. Its blur radius is the Gaussian's sigma, so half of the
   model's `blur` goes in. Two things it does not do are done here: it grows the box by the spread but not the corners
   (`paint_drop_shadows`), so the box is grown and rounded before the call and the spread given as 0; and it paints
   under the whole box. The box is cut out with `Window::with_content_mask`, four bands round it and, at a round
   corner, one mask per pixel row outside the arc. An opaque fill needs no cut at the corners, as it covers them.
2. **The fill**, inside the line where the line is translucent and lies outside or across the edge (L26), as the
   showcase's `faded_surface` does. So Windows' edge is right as well.
3. **The lines**. One colour on all sides: gpui's border. Otherwise one thin quad per stated side, which is what L28
   lacks; a round corner between two different sides is not drawn by any preset of 0.8.3, and stays `Unmapped`.
4. **Inner shadows**, through `Window::paint_inset_shadows`, whose corners follow the spread already.

On component's own surfaces `shadows_of` goes into the refinement, where the caller's style comes last: `Popover`,
`HoverCard`, `Tooltip`, `GroupBox` and the sheet. `geometry::popover` and `geometry::tooltip` set it; the `Unmapped`
for a stated tooltip shadow goes. Where one layer has a spread and round corners (KDE's menu and tooltip, -2) the list
alone rounds the corners by 2 px too much; the tooltip therefore gets a `PartFrame` in `widgets::Tooltip` (G15).

A bar's line on one edge (status bar, sidebar) is drawn by component on that edge already (`status_bar.rs`,
`sidebar/mod.rs`); only its colour is ours. `status_bar_border` and `sidebar_border` therefore read the stated side of
a per-side stroke instead of failing (S2, KDE's status bar).

C10 is built here as well: every read that can fail a whole theme gets component's own value where the theme states
none, and one test maps every preset, scheme, contrast and window state, and the readers' test data.

**Decided.** A painter of our own and not only gpui's list of shadows: the list can neither cut the box out nor round
a spread layer's corners. KDE's `window_active: false` (backlog 604) needs nothing here: the connector draws the theme
it is given. The README does not say yet that an application applies the inactive one itself; it gets that sentence.

**Tests.** The shared part's shadow test, read back through `gpui_platform::current_headless_renderer` (feature
`test-support`); a scene test for the order and for the four sides; L26 with windows-11's `button.body`.

### G2. Small corrections

Ends 1005, 3334, 4130, 5194, 5420, 5481, L171. No new model field.

- **1005:** nothing changes in the connector but a test that `danger_foreground` and its like are the text *on* the
  fill; KDE's values come from the core.
- **3334:** `widgets::Link::new(id)`, with `href`, `on_click`, `disabled`, on base's `Link` (`link.rs`), which has a
  focus handle and a role, where component's has neither. Label and underline from `link.label(state)`, states NONE,
  HOVER, PRESSED, DISABLED.
- **4130:** `pub fn root_text(r: &ResolvedTheme) -> Mapped<StyleRefinement>`: the body's weight and slant, for `Root`,
  which is `Styled` and applies the caller's style last (base `root.rs`). The quick start and the showcase use it.
- **5194:** `highlight_style_of` fills `status` from the roles: error, warning, info, success from `colors.*`
  (`standalone` where stated, else the fill), `deleted`, `modified`, `created` from error, warning, success; `hint`
  from the muted text, as no platform has a colour for it. Tints and borders stay component's derivation. The fields
  are private, so the style is built through its serialised form (`StatusColors` in `highlighter/registry.rs`). The
  entry feared a loss of contrast; by its own figures KDE's warning reads 2.30 on its tint where component's reaches
  2.27.
- **5420:** `Separator::vertical` takes `align_self: stretch` and no height, so that a row of any height gives it one.
  In a column it then has no height, as today; the doc says so.
- **5481:** `geometry::inline_code(r) -> Mapped<StyleRefinement>` for `TextView::inline_code_style`: the fill of a
  code block, component's `muted`, since both mark code and no platform states another. Nothing is stated for list
  markers and blockquotes; they stay the toolkit's.
- **L171:** see *Open* 1.

**Tests.** One per line: scene quads and text colours for the link, the separator's height in three rows, the
installed status colours.

### G3. Button

Ends 2214, 3108 (button), 3148, 3209, 3311 (button), 3370 (tooltip), 4261, 4734, 5369, L19, L33, L38 (button), L39,
and the buttons' part of L169 and L170.

Built, `widgets/button.rs`, on `gpui_base::Button` (`button.rs`), which brings activation, focus and roles and draws
nothing. It keeps its hover and press style when `selected`, so a checked button answers the pointer (L33).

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
    pub fn on_click(self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
    pub fn tab_stop(self, stop: bool) -> Self;
}
```

- It reads `button.body`, `label`, `icon` (or `toolbar.button`, `button_label`, `button_icon`) at the state's query,
  `icon_text_gap`, `disabled_opacity`, and draws the body with `PartFrame`. A pressed look wins over a hovered one.
- A primary, flat or link button has the line its own variant states, and none where it states none (4261).
  `geometry::button` keeps its meaning for a plain button; its doc names the widget for the others.
- The ring is `FocusRing`, the one the check box draws, its life `focus_seen`: it stays until the focus moves (5369).
  The trigger is the theme's.
- The tooltip is gpui's own `.tooltip()` with `widgets::Tooltip`, and `tooltip_show_delay`.
- With `button_takes_focus` `Some(false)` a toolbar button gets `tab_stop(false)` and no focus at a press
  (`focusable(false)`).

**Decided.** One widget and not two: component's `Toggle` is a button that stays down, and Breeze draws it so. The
existing `variants::*` and `geometry::*` stay for applications that keep component's `Button`.

**Tests.** Every state of every variant against `button.body` in the scene, light and dark; a checked button hovered;
the ring after a click, a key and a pointer move; gap and icon size; disabled with an opacity. Under adwaita and
windows-11 the same test runs, so that nothing there gets worse.

### G4. Text fields

Ends 789, 2502, 3040, 3089, 3108 (field), 3311 (field), 5432, L38 (field), exceptions 560, 769, 775, 797, 804.

Built, `widgets/text_field.rs`: a layer round component's field, not a field of our own.

```rust
impl TextField {
    pub fn input(state: &Entity<InputState>, input: Input) -> Self;
    pub fn area(state: &Entity<TextareaState>, area: Textarea) -> Self;
    pub fn number(state: &Entity<InputState>) -> Self;      // with `.min`, `.max` of the state
}
```

- **Frame:** the surface under the field the showcase draws (`input_surface`), through `PartFrame`, at rest, hovered,
  focused, disabled; the field itself gets `bordered(false)` and `focus_bordered(false)` (component `input/input.rs`),
  and our `FocusRing` goes round it.
- **Colours of the text:** the editor's style is a public setter, `InputBaseState::set_editor_style` (base
  `input/base/state.rs`), which component calls in `Input::render`. A `canvas` laid before the field in the same box
  sets it once more while it is prepainted: after `Input::render`, which runs at layout, and before the text is
  shaped, which the text element does in its own prepaint. It neither notifies nor repaints. So the placeholder takes
  `input.placeholder` (3089), the caret `colors.caret`.
- **Selected text:** `InputBaseState::set_decorations` (base `input/editor/decorations.rs`) takes a colour for a range
  of text. The layer observes the state and keeps one decoration over `selected_range()`, in
  `colors.selection.foreground`. An application's own decorations go through `TextField::decorations`, since the state
  holds one list.
- **Disabled text:** base halves the text's alpha (`element.rs`, `TextElement::prepaint`). The layer hands it twice
  the stated alpha; `Hsla::opacity` multiplies without a limit, so exactly the stated one is left. No colour has to be
  solved for the ground, and none can fall out of range.
- **Text area:** `with_size(Size::XSmall)` pads the editor by 4 and 0 (component `sizing.rs`); `text_area_from` counts
  from these and adds the rest outside: KDE's 5 is exact. GNOME's 0 would need less than 4 and is 0.8.4's.
- **Number field:** base's `NumberInput` with `decrement_button` and `increment_button`, whose buttons we letter: an
  arrow from `marks.arrow`, at a bound in `button.icon(DISABLED)`. Until the shape is there, component's glyph.
- **Misspelled word** (2502): `InputEditorStyle::diagnostics.error` is the one value that reaches it, and the 1 px
  wave is Qt's default too (`QPlatformTheme::defaultThemeHint`, `SpellCheckUnderlineStyle`: a wave). The colour is
  KDE's editor's once it is a row of kde-more.md; the model has no field for it. Until then it stays the danger
  role's.

**Decided.** A layer and not a text field of our own on base: the layer reaches every colour the rows name, and
component's field brings its tokens, overlays, lists, menus and paste with it.

**Tests.** Read back the colours of the glyphs: placeholder, selected, disabled, light and dark, under kde-breeze,
windows-11 and macos-tahoe; the text area's text at 5 / 5; the ring at a click and a key; the step button at a bound;
each of them on both engines.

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

### G6. Scroll bar, its room, the wheel

Ends 1999, 3266, 3387 (the parts not in G9 and G12), 3813, 4741, L43, and the bar's half of 3499 and L25.

- **3813:** `ScrollbarGeometry::thumb_radius` reads `scrollbar.thumb`'s corners; the layout's radius only where they
  are unstated.
- `widgets::ScrollBar::vertical(&handle)`, `::horizontal(&handle)`, over base's public `ScrollbarHandle`: track, its
  line on the inner edge (`scrollbar.track`'s stroke), handle at its full share of the track (3266), its looks for
  hovered, hovered within the bar, pressed, and for a view with and without the focus (`.focused(bool)`). Base's bar
  has one inset for both directions, no line of this kind and no such state (`scrollbar.rs`, `ThumbGeometry`,
  `ScrollbarStyles`), so a setting does not do it. An auto-hiding bar keeps `ScrollbarMode`.
- It is used where component lets its own be switched off: `DataTable::scrollbar_visible(false, false)` with the
  public `vertical_scroll_handle` and `horizontal_scroll_handle` of `TableState` (this ends the 16 px box),
  `List::scrollbar_visible`, `MessageScroller::scrollbar`, the code editor through `set_scrollbar_renderer`, and any
  area of an application through `widgets::scroll_area`.
- **Room for it:** `geometry::scrollbar_gutter` on the rows or the content we or the application pass, where the bar
  does not float: sheet, sidebar, message scroller, tree, settings groups (the showcase does the last two). A command
  palette's rows take it through `CommandItem::child`.
- **4741:** on KDE the wheel goes on to the page at an area's end: Qt's slider accepts the event only if its value
  changed (qtbase 6.12.1 `QAbstractSlider::wheelEvent`, `scrollByDelta`). base's `ScrollBounce` keeps it.
  `widgets::WheelChain::new(outer, inner, child)` listens in the capture phase before its child does, and where
  `inner` stands at its end in the event's direction it moves `outer` and stops the event.
- **L43:** right on KDE: base bounces on macOS, iOS and Android only, and KDE does not (K80). Where
  `layout.overscroll` is stated, the areas of ours pass it to `ScrollBounce::enabled`.

**Decided.** Component's `Command`, `Tree` and settings page cannot hide their bar. They keep base's, whose handle is
13 px too short on KDE; *Open* 3.

**Tests.** The handle's length against view / content for four ratios, on 21 and 12 px tracks; the line's side in both
directions and right to left; a table whose bar is 21 px; the wheel at an inner area's end moves the page, and before
it does not.

### G7. List rows and tables

Ends 2530, L24 (rows and header), and the cell's half of 3499 and L25.

- `widgets::ListRow` from the showcase's: `list.row` and `list.highlight` at the state, with the outline, inset and
  corners, the label's colour, the alternate fill. It is `Selectable`, so it serves as a `ListDelegate`'s item.
- `widgets::TableParts`: `head_cell(…)`, `row(…)`, `cell(…)` for a `TableDelegate`'s `render_th`, `render_tr`,
  `render_td`: the header's fills hovered and pressed, `list.header_separator`, the sort arrow (K47: `marks.arrow`,
  `ascending_arrow_up`), a hovered row's outline. Grid lines where `list.grid_shown` is `Some(true)`, the right and
  lower edge of a cell in `list.grid_color`; stripes by `DataTable::stripe(alternate_rows)`, off unless stated true.
  KDE's answers are K75 and K76.
- **The selected cell's text:** component lays `table_active` over the cell (`table/state.rs`). `TableParts::cell`
  puts the content of the selected cell into gpui's `deferred`, which paints it above that, in
  `list.item_label(SELECTED)`. The selected row keeps the platform's opaque colour.

**Tests.** The showcase's table and list under kde-breeze, all states; the glyphs of a selected cell are painted after
its fill and have the stated colour; grid on and off.

### G8. Drop-downs

Ends 2254 (the combo box's shadow), 2461, 3055, 3108 (`Select`, `Combobox`), 3564, 4562, 4867, L24 (the open
drop-down), L38, L41, exception 831, the select's part of 3499, 4718, L169 and L170.

Built, `widgets/drop_down.rs`, on base's headless `Select` and `Combobox`, which bring keys, focus and roles:

```rust
pub struct DropDownState<D: SearchableListDelegate> { /* selection, query, open */ }
impl<D> DropDown<D> {
    pub fn new(state: &Entity<DropDownState<D>>) -> Self;
    pub fn placeholder(self, text: impl Into<SharedString>) -> Self;
    pub fn searchable(self, on: bool) -> Self;
    pub fn multiple(self, on: bool) -> Self;
    pub fn disabled(self, disabled: bool) -> Self;
}
```

- **Trigger:** `combo_box.field(state)` in a `PartFrame` (so also K7's line below), `combo_box.label(state)`, the
  placeholder in `input.placeholder`, the arrow `marks.arrow` at `combo_box.chevron(state)`'s size, colour and stroke,
  centred in `arrow_area_width` (K44, K45), our ring. Open, hovered and disabled from their own queries.
- **List:** `menu.panel` in a `PartFrame` (K2 gives it the menu's shadow), rows of G7, G6's bar with its room, placed
  by base's `Positioner`.
- **A match** (2461): K71 is a fill behind the text with the text in its own colour. `colors.find_highlight` exists
  and becomes the background of the matched letters. component's `highlight_matches` sets only a colour; `pub fn
  match_highlighted(text, query, cx) -> StyledText` does it right, for our rows and for an application's
  `SearchableListItem::render_highlighted` and command rows. `highlight_matches(true)` on component's widgets keeps
  the text's colour; the README names the function.
- **Colour field** (4867): `widgets::ColorField` is the same trigger on base's `ColorPicker`, whose state is
  component's `ColorPickerState`; the popup's content stays component's.

**Decided.** Not component's `Select` with a layer. `appearance(false)` would take away its frame and ring, and
`Combobox::render_trigger` gives the trigger's content away, but the list's surface is `popover_style` with a shadow
written after every style (`popover.rs`, `dropdown_popup`), so KDE's shadow (K2), the menu's fill and the row's
outline cannot be reached. Its delegates and items are kept: an application hands over the same data.

**Tests.** Every state of the trigger in both schemes; placeholder, title and arrow in their own colours, disabled
without a second fade; the arrow's column under kde-breeze (20) and windows-11 (38); keys, search, several choices,
the list above a trigger at the window's lower edge.

### G9. Menu, menu bar, context menu

Ends 2102, 3008, 3370 (menu), 3387 (menu), L22, L23, exceptions 189, 196, 203, 209, 221, 227, 236, 409, 474, the
menu's part of 3499, 4718, L169 and L170.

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
    pub fn submenu(self, label: impl Into<SharedString>, f: impl FnOnce(MenuBuilder) -> MenuBuilder) -> Self;
}
pub struct MenuBar;                                  // MenuBar::new(menus: Vec<gpui::Menu>, cx) -> Entity<Self>
pub trait ContextMenuExt { fn native_context_menu(self, f: …) -> …; }   // on any element
impl Button { pub fn menu(self, menu: …) -> Self; }  // opens under the button
```

- **Panel:** `menu.panel`'s fill, padding, corners, stroke and shadows (2102: the popover's only where the menu states
  none); G6's bar with its room where the menu is higher than the window.
- **Row:** `menu.item(state)` in a `PartFrame`, `item_label`, `shortcut` and `icon` at the same state,
  `icon_text_gap`, the separator with its margin. The highlight is the pointer's or the key's, one at a time; pressed
  wins over it.
- **Submenu arrow:** `marks.arrow` turned to the side, at `menu.submenu_arrow(state)` (K43). The submenu opens after
  `timings.menu_hover_open_ms` (K83).
- **Checked items:** with `check_style` `Indicator` the whole check box or radio button of G14 (K40), empty where off,
  and the column `check_column_width` for every row of such a menu (K41); with `Mark` the bare `marks.check`.
- **Menu bar:** `menu_bar.bar`, `item`, `item_label`, `item_gap`; the open title keeps its look under the pointer.
- The panel appears by its `transition` (G15). Roles, positions and states for a screen reader as component's
  `PopupMenu` gives them.
- **The context menu of a text field:** base's `InputBaseState::on_context_menu` is public; G4's layer sets our
  handler where component sets its own.

**Decided.** A menu of our own and not component's `PopupMenu` with rows of ours (`menu_element`): the row's height,
padding, hover and the panel are set after or outside such a row (`popup_menu.rs`, `render_item`, `popover_style`).
Where the API of another crate returns a `PopupMenu` (a `TableDelegate::context_menu`, the menus inside component's
dock), it stays component's; an application wraps the table in `native_context_menu` instead.

**Tests.** Rows in each state against the theme, both schemes; the panel's line and fill; keys (arrows, Enter, Escape,
submenus, right to left), the focus handed back, an action dispatched from the element that had it; a menu higher than
the window; a menu with one checkable row; the showcase's three-way parity of the menu's keys, which then need no
exception but what iced's lane leaves.

### G10. Expander

Ends 5605, 5634, the accordion's arrow of 4718 and L169, exceptions 951, 972.

`widgets::Expander` on base's `AccordionItem`, `AccordionHeader`, `AccordionTrigger` and `AccordionPanel`
(`accordion.rs`), from the showcase's `demo::expander`: header height as a least height that grows with the text, its
padding (KDE D24), `marks.arrow` at `expander.arrow`, `arrow_side`, `arrow_gap`, `content_indent`, the frame only
where `frame_enabled` is not `Some(false)`. For an application that keeps component's `Accordion`:
`geometry::accordion` gives a line 0 wide where `frame_enabled` is `Some(false)`, and `accordion_title` uses
`height_rule` in place of the fixed height.

**Tests.** Heights at text scales 1, 1.5 and 2.25; no line under kde-breeze; the arrow's place in both directions.

### G11. Icons

Ends 493, 4626, 5295, L46, L48, L50.

- **5295:** `WindowMaximize` and `WindowRestore` become Lucide's `square` and `copy`, both in the repository's folder,
  in `lucide_name_for_gpui_icon` and in native-theme's role table. Material is 0.8.5's.
- **L48:** a path served by `WidgetIcons` names the size as well. `WidgetIcons::icon(name, size, cx) -> AnyElement`
  gives our widgets the drawing the theme has for the size they draw at. component's resolver receives a path and no
  size (`icon.rs`, `set_icon_resolver`), so the glyphs it draws itself are looked up at 16, which is right for all but
  `Size::Large`.
- **4626, L50:** the path names a generation. `WidgetIcons::reload(cx)` loads the set again under the next one, so
  that gpui's atlas, which keeps a drawing by path and size, draws it anew. `apply` calls it when the icon theme's
  `index.theme` or `icon-theme.cache` has another time than at loading. Drawings of older generations stay in the
  atlas; the doc says so.
- **L46:** gpui draws an `svg()` as a mask of one colour. `WidgetIcons::icon` gives an `img` for an icon of several
  colours, and our widgets take any element. For component's own glyphs see *Open* 4.
- **493:** role icons and widget icons are loaded through the method of shared §3.4 with `IconColors::from_theme`; the
  colours join the keys of both caches (`icons.rs`, `icons/widget.rs`). The test that holds the old colour is turned
  round.

**Tests.** A theme on disk whose file changes between two frames; the served paths of one name at 16, 22 and 32; a
coloured icon in a button; Breeze's icon under a scheme of other colours.

### G12. Dialog, sheet, toast, and the flat buttons inside component's widgets

Ends 2229, 2990, 3290 (dialog), 3387 (dialog, sheet), 5182, L20, L168 (dialog).

Built, `widgets/overlay.rs`:

```rust
pub fn open_dialog(window: &mut Window, cx: &mut App, f: impl Fn(Dialog, &mut Window, &mut App) -> Dialog + 'static);
pub fn close_dialog(window: &mut Window, cx: &mut App);
pub fn open_sheet(side: Side, …);  pub fn show_toast(toast: Toast, …);
```

- The host is a `gpui_base::RootPlugin`, registered by `apply` as `FocusBand` is. The surfaces are base's `Dialog`,
  `Sheet`, `ToastStack` and `Toast`, which bring the focus trap, Escape, the press outside and the roles.
- **Dialog:** `dialog.panel` in a `PartFrame` (K12), `placement` (K65: centred), title, body, buttons of G3 in
  `button_order`, with icons where `button_icons` (K67: `dialog-ok`, `dialog-cancel` through the icon loader), our
  flat close button, the body's bar with room, the scrim from `colors.scrim` (K63), the entrance of G15.
- **Scrim token:** component's `overlay` changes too. It is made from `colors.shadow` today, which becomes KDE's menu
  shadow; it reads `colors.scrim`, and `colors.shadow` only where no scrim is stated.
- **Sheet** takes the card's shadows, **toast** the popover's (shared §2.6); component's toast writes its shadow into
  its animation (`notification.rs`), so a setting cannot.
- **2990, the other flat buttons:** pagination is `widgets::Pagination` on base's `PaginationState` with buttons of
  G3. The date picker is `widgets::DateField`: G8's trigger and base's `Calendar`, whose navigation and days we draw.
  The tab bar is ours already. The editor's search panel and the dock's small buttons: *Open* 5.
- For an application that keeps component's dialog: `geometry::dialog_placement(r) -> Option<bool>` for
  `Dialog::centered`. Its shadow and its close button stay component's; the README says so and names `open_dialog`.
- **5182:** the overlays are opened under kde-breeze in the first comparison with Breeze, and again here.

**Decided.** A dialog of our own: component's surface sets its shadow after the caller's style (`dialog/dialog.rs`,
`dialog_shadow`), so no setting reaches it, and a layer would lie over it.

**Tests.** Place and size in three window sizes; focus in, trap, focus back; Escape with two dialogs open; a dialog of
ours over one of component's; the shadow read back; body longer than the window.

### G13. Segmented control

Ends 3139, exceptions 843, 862 (and what 177 and 3737 of the core lane need on the screen).

`widgets::SegmentedControl::new(id).segments(…).selected(ix).on_change(…)`, from the showcase's `SegmentedLook` and
`segmented`, the segments on base's `ToggleGroup` and `Toggle`. It reads `track`, `segment(state)` (with its position
in the group for the outer corners), `label`, `separator`, `separator_width`, `segment_gap`.

- With a negative `segment_gap` the neighbours overlap by that much, and a hovered, pressed, focused or selected
  segment is painted after the others, the later one last (K25): the row lays its segments out once and paints the
  highlighted ones in a second pass.
- KDE has no track (K18), so nothing is drawn round them; a track is drawn only where one is stated, and the padding
  of 4 px only where the theme states neither a track nor a padding.
- Each segment is a `PartFrame`: K31's shadow, K24's line. With `segment(FOCUS_VISIBLE)` stating its own line and no
  ring, none is drawn (K33).

**Tests.** The order of painting for each state; the corners of first, middle and last, both directions; the width
equal to the sum K27 and K28 give; one Tab stop and the arrow keys.

### G14. Check box, radio, slider, progress bar, spinner

Ends 191, 385, 558, 2478, 5309, L42, L49, L74, exception 670.

- **Marks** (191, 2478, 670): `stroked_check` paints a `MarkShape`. `Lines` by gpui's `PathBuilder::stroke` through
  the points scaled to `checkbox.checkmark.size`; round ends are discs as today, square ends are the line made longer
  by half its width (K36), the corner mitred. `Boxes` as quads (K37's three squares). `None`: as today. The same
  function draws `marks.arrow` everywhere. A filled `MarkShape` at 16 px is snapped by no one; the comparison with
  Breeze shows whether the half pixels agree.
- **558:** nothing to build: the check box, radio and slider already draw a ring stated at the indicator or handle
  round that part (`widgets/mod.rs`, `part_focus`, `states_own_focus`). The preset states it.
- **5309, L42:** Page Up and Page Down in `stepped` (ten steps, as base's), `SliderEvent::Release` after a key's
  `Change`, and `AccessibleAction::SetValue` by `on_a11y_action` on the thumb, with the same rounding and range rule
  as base's private handler.
- **L74:** `Slider::ticks(every: f32)`: lines `slider.tick_length` long in `slider.tick`'s fill, beside the rail, off
  unless asked for. Where no colour is stated, the rail's outline colour.
- **385:** `widgets::Spinner` reads `kind`. `Icon`: the theme's icon of `StatusBusy` at the stated size, turned once
  per `period_ms` by gpui's `svg` transformation, still under reduced motion (K68, K69); arc where the theme has none.
  `Arc` and `None`: as today. `Spokes`: the arc until 0.8.4.
- **Progress bar:** `indeterminate_stripes` `Some`: slanted or upright bands as the fact file's row says, two colours,
  moved by one pair per period, clipped to the bar's corners (K56). A known value jumps where the fill's `transition`
  is 0 (K55).
- **L49:** the Markdown task box is drawn by base from two pictures in its own file (`text/node.rs`); no setting
  reaches it. *Open* 6.

**Tests.** The painted points of each mark at scale 1 and 2; the slider's keys and `SetValue` against base's own for
the same state; ticks at the ends of the rail; the icon's size and turn; the stripes' width.

### G15. Motion and tooltip

Ends 2540, 3815, 5034, 5858, L175, L218.

- **Durations:** `apply` writes component's `Theme::motion` (a public field) from `motion_tokens`: `fast` to
  `duration_fast`, `standard` to `duration_normal`, each with its curve; `duration_slow` keeps component's, as
  `emphasized` is unstated. Where a theme states none, the application's stay, as today. Component's `spring_control`
  and `spring_move` take the part's `transition` for the widgets that have no widget of ours, through
  `Spring::new(duration)`.
- **Widgets of ours** use base's `transition` with the part's own `transition` (K49 to K57); 0 ms means no frame in
  between. A `QuadInOut` or `CubicInOut` goes in as a closure (`Transition::ease`). The check mark is drawn along its
  line (K52), the radio's dot grows (K53).
- **Panels:** menu, tooltip and popover appear by their `transition` as opacity. With `PartFrame` the shadow fades
  with the panel and never shows through it.
- **Dialog:** `FadeRise` with `entrance_distance` and `entrance_transition`, for `open_dialog`; component's has a
  fixed distance and one time for all.
- **5034:** `pub fn set_motion_preference(choice: ReduceMotionPreference, cx: &mut App)`: it hands the choice to
  base's `set_reduce_motion_preference` and remembers it, and `forward_reduce_motion` then follows it. An application
  that calls base's function itself is still not seen; the README says which to call.
- **L218:** reduced motion needs nothing more: the durations come as 0, and `App::reduce_motion` is set as today.
- **Tooltip:** `widgets::Tooltip` (K1 to K3 through `PartFrame`). The next one comes 20 ms after the trigger is
  reached if less than 2000 ms have passed since the last (K82), which is one time in the model and two in the source;
  it goes after `tooltip_hide_ms`. Tooltips of ours are shown by gpui and do not glide from one control to the next;
  for component's, `TooltipDefaults::with_move_transition` is the route. No row says whether KDE's glide: *Open* 7.

**Tests.** With a test clock: value after half the time for each stated part, none for menu rows; factor 0 gives the
end state in the first frame; a switch of the theme keeps an application's own motion where none is stated; the second
tooltip's delay.

### G16. Window and font rendering

Ends 31, 3077, L214, exceptions 174, 424, 869.

- **31, 174, 424, 869:** `apply` calls `App::set_text_rendering_mode` from `typography.rendering`: LCD order stated:
  `Subpixel`; antialiasing on and no LCD: `Grayscale`; unstated: `PlatformDefault`. Only what `apply` wrote is
  replaced later, as with the caret's blink. **Hinting** cannot be obeyed: gpui's Linux text system rasterises every
  glyph with hinting on and lays text out without it, both literals (gpui-pre-wgpu `cosmic_text_system.rs`); no call
  reaches them. Antialiasing switched off has no mode either. That is this row's `[toolkit]` part, with the trial of
  *Open* 8.
- **3077, L214:** only where the application draws its own frame; by default KWin draws it, and the showcase asks for
  that. Component's frame has room for 20 px of shadow (`window_border.rs`, `SHADOW_SIZE`), KWin's needs about 80 (K6:
  48 blur, 12 down). *Open* 9 decides. Corners and shadow at a maximized or tiled edge are 0 in component's frame
  already; ours asks `window.frame(WindowState)` for it.

**Tests.** The mode after `apply` for the four answers; an application's own mode kept.

### G17. Controls nobody read yet

Holds 829, 4148, 4220. None can be built before its fact is there; kde-more.md has none of them.

- **829:** Breeze draws a group box with a frame of its own (`drawFrameGroupBoxPrimitive` in breezestyle.cpp 6.8.4),
  so it is not Kirigami's card. Its padding, title and colours have to be read, and the model has no part for them.
  Then a `geometry::group_box` that reads it.
- **4148:** Alert, tag, key cap, breadcrumb and badge are `Styled` and apply the caller's style last, but the badge
  (`badge.rs`). With facts and parts in the model each is one builder; the badge a small widget.
- **4220:** `Sidebar` reads its caller's width: one line in the sidebar's builder, once KDE's width is found. If none
  is, shared §2.6 adds no field and the row ends as "no source".

### G18. Differences laid to the toolkit

Ends 2878, exceptions 148, 167, 267, 493, 548, 569, 615, 644, 662, 698, 711, 717, 723, 738. In this order:

1. **The layout dump** of the three showcases under kde-breeze, after the units above. 148 and 167 (five KDE keys
   without a reason), 644, 711, 717 and 738 (untrue reasons) are read off it: equal, off by a rounding, or an error
   that gets its own unit. 569 is the sum of others and goes with them.
2. **Rounding** (267, 493, 548, 615, 662, 723): gpui rounds a line's height (`style.rs`, `line_height_in_pixels`) and
   each box's edges in device pixels (`taffy.rs`). The trial: the label of one button with a stated `line_height` in
   whole pixels, and one box at fractional places, read back at scale 1 and 1.25. If the text lies where Qt has it,
   the keys' reason is the *other* toolkit's rounding; if not, the connector gives its labels a line height already
   rounded as Qt's font metrics are. What is left is `[toolkit]` with the numbers.
3. **The 1 px ring** (698): the radio's ring read back beside Breeze's picture. A ring drawn as two discs by
   `paint_path` is tried against the quad's border.
4. **2878:** `resolve_font` panics where no font resolves and has no other form (gpui `text_system.rs`). Trial: an
   empty font directory in a container. The guard in the showcase (`GPUI_FALLBACK_STACK`) stays; `[toolkit]`.

## How KDE's new properties are drawn here

| property | by | unit |
|---|---|---|
| `marks.check`, `mixed`, `arrow` | one painter in `checkbox.rs`, used by check box, menu, drop-down, expander, number field, sorted header | G14 |
| `menu.submenu_arrow`, `menu.check_style`, `check_column_width` | the menu's rows | G9 |
| `segment_gap` | layout with overlap, highlighted segments painted last | G13 |
| `progress_bar.indeterminate_stripes` | `widgets::ProgressBar` | G14 |
| `dialog.placement`, `button_icons`, `entrance_distance`, `entrance_transition` | `widgets::Dialog` | G12, G15 |
| `layout.overscroll` | `ScrollBounce::enabled` of our areas | G6 |
| `transition` of a panel | opacity of panel and shadow together | G15 |
| `list.grid_shown`, `alternate_rows`, `ascending_arrow_up` | `TableParts` | G7 |
| `toolbar.button_takes_focus` | `Button::toolbar` | G3 |
| spinner `Icon`, 32 px, 2000 ms | `widgets::Spinner` | G14 |
| `states(…)` (shared §2.1) | each look asks it where the toolkit has a value of its own | each |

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
| 148: G18 | 167: G18 | 174: G16 | 189: G9 | 196: G9 | 203: G9 |
| 209: G9 | 221: G9 | 227: G9 | 236: G9 | 267: G18 | 409: G9 |
| 424: G16 | 474: G9 | 493: G18 | 548: G18 | 560: G4 | 569: G18 |
| 615: G18 | 644: G18 | 662: G18 | 670: G14 | 698: G18 | 711: G18 |
| 717: G18 | 723: G18 | 738: G18 | 769: G4 | 775: G4 | 797: G4 |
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
4. **L46, coloured icons in component's own glyphs.** *Trial:* `WidgetIcons::report()` under `breeze` and
   `breeze-dark`, reading which of the 106 names have several colours. If none is drawn by component itself, nothing
   is left.
5. **2990, the search panel of a text field and the dock's small buttons.** *Trial:* a search panel of ours over
   base's `SearchSession`, opened by our layer before component's action runs (`capture_action`). If the action cannot
   be taken first, the panel is `[toolkit]`.
6. **L49, the Markdown task box.** *Trial:* a list item rendered by a `MarkdownExtensions` entry of ours (base
   `text/markdown_ext.rs`). If extensions cannot replace a list item, `[toolkit]`.
7. **2540.** Does one of Qt's tooltips glide to the next control? `qtooltip.cpp` answers it by reading; if not, the
   model needs a value for it or the connector's rule "a theme that states `tooltip_reshow_ms` does not glide" has to
   be agreed.
8. **31, hinting.** *Trial:* one word at 13 px with hinting off in fontconfig, in gpui and in a Qt application.
9. **3077, the frame.** Component's plugin sets the window's inset to 20 px at every render
   (`Window::set_client_inset`), and nothing switches it off. *Trial:* a `RootPlugin` of ours outside it, with our
   inset set later in the same frame, on KWin under Wayland: does the window keep its size while it is resized, and do
   dialogs keep to the frame? If not, `[toolkit]` with that trial.
10. **Shadows within 1/255.** gpui's shader is an approximation of a blurred round rectangle, not the Gaussian itself
    (gpui-pre-wgpu `shaders.wgsl`, `prepare_blurred_rounded_rect`), and cuts at three sigma. *Trial:* the first test
    of G1, before the rest of it. If it misses at the corners, several layers are fitted, and only then a mesh.
11. **G4's order of work.** That a `canvas` before the field runs after `Input::render` and before the shaping follows
    from gpui's phases; GPUI Fast keeps layouts between frames and was not read. *Trial:* a red placeholder, two
    frames, both engines. If Fast skips the canvas, the layer becomes an element that sets the style in its own
    `request_layout`.
12. **G4, a password's selected letters.** base draws no decoration in a masked field, so the bullets keep the text's
    colour. *Trial:* the whole field's text colour switched while all of it is selected; a part of it selected stays
    wrong, and is `[toolkit]` if nothing else is found.
13. **G7's `deferred` cell** must be clipped by the table's edge while it scrolls. *Trial:* one selected cell half
    under the header.
