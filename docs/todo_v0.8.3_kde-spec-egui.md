# v0.8.3 (KDE): specification, the egui lane

Status: written 2026-12-14, not yet approved. Part of
[todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md), here "the shared part". Read in the code of branch
`v0.8.3-rc1` and in the sources of egui, epaint, emath and egui_extras 0.38.0. Nothing was built or run:
each "egui can" below was read, not tried. What needs a trial stands under "Open" (O1 to O11).

"Connector" is `native-theme-egui`, "widgets crate" is `native-theme-egui-widgets`. A toolkit
function without a crate name is egui's. KDE rows D30, B17 and the like are those of `kde.md`, K1 to K83 and S2 those of
`kde-more.md`.

## Rules for every unit

- **How a widget of ours is made.** Three ways, the first that draws it right:
  1. *Prepared:* egui's own widget in a scope whose style holds the one look for this pass. The look is chosen
     from `Context::read_response(ui.next_auto_id())`, the state egui itself reads for the same purpose.
  2. *Overlaid:* egui's own widget with one part made transparent, and that part painted by us.
  3. *Assembled* from the public parts egui's `Button` is made of: `WidgetAtom`, and
     `widget_style::AtomLayoutStyle::apply`.
- **Not used: egui's `StyleProvider`.** It would give each state its own look in stock widgets, but it is public only
  under the feature `experimental`, which every application would then get. 0.7.2 decided against it (E7 and E15
  of the egui 0.37 rationale in `docs/archive/`), and egui 0.38.0 still has it so.
- **Pressed is not focused.** `Response::widget_state` gives `Active` for both. Our widgets ask
  `Response::is_pointer_button_down_on` for the press and `has_focus` for the focus.
- Every widget falls back to egui's own without an atlas, as today. `unstated` keeps egui's own value.
- Each unit updates its rows in `mapping.toml`, the README's *Limits*, the showcase sample and its Widget Info.
  A new widget replaces the showcase's own code for the same thing.

## Order

| unit | what | size | waits for |
|---|---|---|---|
| **start at once** | | | |
| E1 | every preset maps; text size cap; parts of a nested window | S | - |
| E2 | a font of its own per widget, both schemes | L | - |
| E3 | menus: item, title, frame; tooltip and list | L | - (D30's value for the picture) |
| E4 | buttons that are on | M | - |
| E5 | drop-down: margin by state | S | - |
| E6 | range slider, tick marks | M | - |
| E7 | tables: frame, header, rows | L | - (the sort arrow: E12) |
| E8 | lines on one side | S | - (B19's value for the picture) |
| E9 | the window in the background | M | - (B17, D41 for the picture) |
| **wait for the model or a fact** | | | |
| E10 | shadows | L | §4 and K1 to K14; the drawing itself can start at once |
| E11 | focus ring round the indicator or handle | M | shared part §2.3 |
| E12 | marks and arrows | M | §2.4; E3 for the menu's, E11 for the check box |
| E13 | scroll bars | M | E8; §2.5, §2.6 `overscroll` |
| E14 | segmented control and switch by state | M | K18 to K35, D39, §2.6 `segment_gap`; E10 |
| E15 | caret, hinting, composed text | S | §3.3, K73; a fact for composed text |
| E16 | motion and the dialog | L | §2.5, §2.6; E3, E4, E10, E12 |
| E17 | icons in the user's colours | S | §3.4 |
| E18 | spinner | S | §2.2; E17 |
| E19 | date picker | L | E2, E4, E5, E7 |
| E20 | settled by the layout dump; trials for `[toolkit]` | M | the values, and E3, E7, E10, E12 |
| E21 | the busy progress bar | S | §2.6 `indeterminate_stripes` |

E1, E2, E5, E6, E8 and E10's drawing touch separate files. E3 and E4 share one helper (the look of a pass): E4
builds it, or whichever starts first.

## E1 — Every preset maps; text size cap; parts of a nested window

*Ends:* backlog 5621, 5631. C10's test for this connector.

- **The abort is gone upstream.** epaint 0.38.0 (and already 0.37.0) draws no glyph wider or taller than
  `epaint::text::MAX_GLYPH_SIZE`, 1024 px (`GlyphAtlas::allocate_bitmap`), so the assertion in
  `TextureAtlas::allocate` is out of reach. Backlog 5621 is closed as no longer true, and so is the first half of 5631.
- **What is wrong instead:** `derive_text_size_cap` measures against the atlas's width, up to 16384 px. Between a glyph
  of 1024 px and that cap the text is invisible. Built: the cap takes `MAX_GLYPH_SIZE` in place of
  `FONT_ATLAS_MAX_WIDTH`, and the height of the tallest glyph beside the width of the widest. Hinting that
  moves a glyph past it costs that glyph, no longer the program.
- **Second half of 5631:** `parts::forget_closed_viewports` drops a viewport whose count of finished passes is 0. An
  outer window in its very first pass has 0 as well. Built: each generation keeps the root viewport's pass
  number too; one written in the root's running pass is never dropped.
- **C10:** one test maps every preset in every scheme, contrast and window state, and every reader's test data, through
  `to_theme`, and fails on an error or on a note that is not in a written list.

*Tests:* the cap with a face of known box, at 1 and 2 pixels per point; a glyph just under the cap has pixels; three
nested immediate viewports keep their parts in the first pass. *Waits for:* nothing. **S**

## E2 — A font of its own per widget, both schemes

*Ends:* backlog 2577, 5654; limits L90, L106.

Still true: `fonts.rs` installs two faces, from the light theme only, and no cell names another family.

*Built.* For each text style a role cell, a surface or a public font function reads, the atlas collects family, weight
and slant, of both schemes. Those equal to the light theme's body keep `FontFamily::Proportional`. Each other one gets
a `FontFamily::Name` of ours, and the cell's `override_font_id` or `text_styles` entry names it. The switch's label,
the window title and the table header take theirs the same way.

- `font_plan_from_system_for(themes: &[&ResolvedTheme]) -> FontPlan` beside today's `font_plan_from_system` for one theme.
  `to_theme` uses all four themes it has.
- A family no face is found for keeps the body's chain and is a `Note::FontFamilyUnavailable`, as today.

*Rests on:* `epaint::text::FontProvider::fonts_for_family`, registered once by the plugin with
`Context::add_font_provider`. Our provider answers for our names only: the widget's face first, then the body's chain.

*Decided:* a provider, not entries in `FontDefinitions`, because an application's own later `set_fonts` would drop such
entries and its menus would be drawn as boxes. The reason the old entry gives for waiting is untrue now: an unbound
family draws boxes by default (`MissingGlyphPolicy::Tofu`) and does not panic.

*Tests:* a menu font of another family is the face the galley uses; a dark variant with another family is drawn in it; the
application's `set_fonts` after the install leaves both; an installed theme without other families registers nothing new.
*Waits for:* nothing; O3 first. **L**

## E3 — Menus: item, title, frame; tooltip and list

*Ends:* backlog 2074 (the states KDE states), 2102 (egui's part), 2445 (size; its shape in E12), 2600; limits L59, L68,
L69, L70, L71, L72; exceptions 189, 196, 203, 209, 221, 227, 236.

**Frame (setting).** The `Role::Menu` cell writes `visuals.window_stroke`, `visuals.menu_corner_radius` and
`spacing.menu_margin` from `menu.panel(NONE)`, each from `popover.panel` where the menu states none. `Popup::show` applies
the cell before `Frame::popup` reads it, so every menu that takes our modifier is right. The showcase's `menu_modifier`
goes. `Role::ComboBox`'s cell does the same for the list.

**Item (assembled), in the widgets crate:**

```rust
pub mod menu {
    pub struct Item<'a> { /* .. */ }      // impl egui::Widget
    impl<'a> Item<'a> {
        pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self;
        pub fn icon(self, icon: egui::Image<'a>) -> Self;
        pub fn shortcut(self, text: impl Into<String>) -> Self;
        pub fn checked(self, checked: bool) -> Self;   // a check box item
        pub fn chosen(self, chosen: bool) -> Self;     // one of an exclusive group
        pub fn enabled(self, enabled: bool) -> Self;
    }
    pub struct SubMenu<'a> { /* .. */ }
    impl<'a> SubMenu<'a> {
        pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self;
        pub fn show<R>(self, ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R)
            -> (egui::Response, Option<egui::InnerResponse<R>>);
    }
    pub struct BarTitle<'a> { /* same two functions as SubMenu */ }
    pub fn separator(ui: &mut egui::Ui) -> egui::Response;
}
```

- `Item` reads `menu.item`, `menu.item_label`, `menu.shortcut` and `menu.icon` at rest, hovered, pressed and disabled,
  `menu.icon_text_gap`, and the item's left and right padding apart. Its frame is ours, so the two paddings are the two
  sides of `Frame::inner_margin`. A focused item without a press keeps the hover look; only a press shows the pressed one.
- *A checkable item* (`menu.check_style`): for `Indicator` it draws the whole box of `checkbox.indicator`, or the circle and dot of
  `radio`, with their hover line on a hovered item, empty where unchecked (K40). For `Mark` it draws `marks.check` alone, where
  checked. Every item of a menu that has a checkable one starts after `menu.check_column_width` (K41). An item cannot see the
  later ones, so the menu keeps in its data whether the last pass had one. A popup's first pass is its invisible sizing
  pass, so the first one seen is right.
- `SubMenu` draws the same row with the arrow as an `Atom::paint`, in `menu.submenu_arrow`'s size, colour and opacity (K43), and
  hands the response to egui's own `containers::menu::SubMenu::show`. An open submenu's row shows `OPEN`, else `HOVER`.
  egui opens it as soon as the pointer is on the row. Ours calls `show` for a hover only after `timings.menu_hover_open_ms`
  (K83: 150), at once for a click, a key, or a submenu that is open.
- `BarTitle` is egui's `MenuButton` in a scope prepared from `menu_bar.item`. It knows that its menu is open before it is
  drawn: `Popup::is_id_open` with the id `Popup::default_response_id` gives for the last pass's response.
- `separator` is egui's `Separator::spacing`, with `menu.separator`'s line and its margin above and below.
- The submenu's distance is `MenuConfig::submenu_gap`, set by our `BarTitle` and `SubMenu`.

**Tooltip and other containers.** `pub fn native_tooltip<'a>(response: &egui::Response) -> egui::Tooltip<'a>` in the
connector: egui's `Tooltip::for_enabled` with `popup.frame(Surface::Tooltip)` and `popup.style(Role::Tooltip)`. A new sealed trait
for `egui::Response` has `on_native_hover_text(self, text)`. `Window` takes `native_frame(Surface::Window)` as today; `Modal`
gets E16's `Dialog`; our `ComboBox` sets its list by itself.

*Decided:* stock `on_hover_text`, `Window` and `Modal` stay on egui's one popup style. They all read the context's style, and
egui tells no one which container asks. The README says which call to use instead of calling it a limit.

*Tests:* each state's fill, outline, label and shortcut colour from the shapes of one pass, for `kde-breeze` light and dark; a
row with 8 and 20 px of padding ends 20 px from the edge; arrow keys never show the pressed fill; a title is `OPEN` in the
pass its menu shows; frame of menu and list equal `menu.panel`; tooltip equals `tooltip.panel`.
A menu of three items, the last checkable, has all three texts in one column. *Waits for:* nothing to start; §2.4 for the
arrow's values and the checkable item. The separator's margin and the submenu's distance have no row in the fact files yet, and
the distance no field (see "What the shared part lacks"). **L**

## E4 — Buttons that are on

*Ends:* backlog 2214 (egui's part); limits L83, L93.

Still true: egui's default `ButtonStyle` writes `selection.*` over every state of a selected button. The outline does follow
the state there, so the fill and the label are what is lost, and the checked tool button's own outline.

*Built, prepared:* `button::Button` in the widgets crate, with `new(atoms)`, `kind(ButtonKind)`, `selected(bool)`,
`enabled(bool)`, `small()` and `min_size(Vec2)`; `#[non_exhaustive] pub enum ButtonKind { Push, Default, Primary, Flat, Tool }`.
It reads `button.body`, `.label` and `.icon`, or `toolbar.button`, `.button_label` and `.button_icon`, at the state asked, with
`CHECKED` where selected, and writes them into the scope's `widgets.*` and `selection`. `Button::selected` is still called, so a
screen reader hears the state. `toolbar_button_checked` stays for applications that use it.

- A tool button takes `Button::sense(Sense::CLICK)` where `toolbar.button_takes_focus` is `Some(false)`. `Sense::CLICK`
  without `FOCUSABLE` is egui's own way to leave the Tab order.
- An image in the button takes the state's icon colour as its tint, where the icon has one colour.

*Tests:* push and tool button, on and off, at rest, hovered, pressed, focused and disabled, against the preset; Tab skips a tool
button under `kde-breeze` and stops on it where nothing is stated.
*Waits for:* nothing; the Tab rule for `ToolbarWidget::button_takes_focus` (§2.6). **M**

## E5 — Drop-down: margin by state

*Ends:* backlog 2613.

Still true: `ComboBox::show_ui` measures with `widgets.inactive` and always with a frame. Built: the margin comes from the
look egui will use (`open`, else that of the last response), and is zero where `visuals.button_frame` is `false` and no class
asks for a frame. The rest of the function stays. *Tests:* the text's and the arrow's rectangles against the shapes drawn, with
`button_frame` off, and with a theme whose stroke is wider when hovered. *Waits for:* nothing. **S**

## E6 — Range slider, tick marks

*Ends:* backlog 2606; limits L74.

*Built* in `slider`: the painting of rail, fill and handle moves out of `slider_ui` into functions both widgets use.

- `slider::RangeSlider::new(low: &'a mut f64, high: &'a mut f64, range: RangeInclusive<f64>)`, with `label`, `enabled`,
  `backdrop` and `min_separation`. The handles read `slider.thumb` as our `Slider`'s does.
- `Slider::ticks(self, values: impl IntoIterator<Item = f64>)`, and the same on `RangeSlider`. A mark is `slider.tick_length`
  long, in `slider.tick`'s fill, as wide as `slider.tick`'s least width, else one point. `ticks` takes the side too (above, below,
  both), as Qt's slider does: which one is the application's choice.

*Decided:* our own range slider, assembled, not egui's overlaid, because `slider_core::paint_handle` takes the fill at rest from
the rail's slot, and an opaque handle painted over it would still show egui's outline at its edge. Each handle is a response of
its own, so Tab and a screen reader reach both. *Tests:* both handles' fill and outline by state; handles do not cross; keys
and `SetValue` per handle; a mark under each value, at the handle's centre. *Waits for:* nothing. **M**

## E7 — Tables: frame, header, rows

*Ends:* backlog 2530 (egui's part), 2650, 2655; limits L75, L76, L77, L78, L79, L80.

**Stripes and grid (setting):** the `Role::List` cell writes `visuals.table.striped` from `list.alternate_rows`, and
`row_stroke` and `column_stroke` from `list.grid_shown` with `grid_color`. `None` leaves them as today.

**The table of ours** is a layer over `egui_extras::TableBuilder`, in the widgets crate, behind a new feature `tables`
(dependency `egui_extras` 0.38.0, off by default):

```rust
pub mod table {
    pub struct Table<'a> { /* .. */ }
    impl<'a> Table<'a> {
        pub fn new(ui: &'a mut egui::Ui) -> Self;
        pub fn focused(self, focused: bool) -> Self;
        pub fn show<R>(self, add: impl FnOnce(egui_extras::TableBuilder<'_>, &Look) -> R) -> R;
    }
    impl Look {
        pub fn title(&self, row: &mut egui_extras::TableRow<'_, '_>, text: &str, sorted: Option<Sort>)
            -> egui::Response;
        pub fn row(&self, row: egui_extras::TableRow<'_, '_>, selected: bool,
                   add: impl FnOnce(&mut egui_extras::TableRow<'_, '_>)) -> egui::Response;
    }
}
```

- *Frame:* one `Frame` from `list.container(NONE)` round table and scroll bar; `visuals.table.corner_radius` is its
  inner radius.
- *The two lower corners of a scrolled table:* after the body, the corner outside the arc is filled with what lies behind the
  frame (`UiStack::bg_color` of the caller, or `.backdrop(Color32)`), and the frame's line is stroked once more over it.
  The band goes.
- *Title:* `list.header_label`'s font (E2) and colour; a hovered or pressed section's `list.header` fill; the line between
  two titles in `list.header_separator`; the header's own side padding. With `sorted` it gets `marks.arrow`, up for an
  ascending sort where `list.ascending_arrow_up` is `Some(true)` (K47), in the title's colour.
- *Row:* egui_extras' own hover and selection fills are set transparent. The row reserves one shape before its first cell
  (`Painter::add` of `Shape::Noop`) and fills it after its last, when `TableRow::response` is known: `list.row` and
  `list.highlight` with its margin, corners and outline, at `HOVER`, `PRESSED`, `SELECTED` and, where `focused(false)`,
  `UNFOCUSED_VIEW`.
- *The line under the header* gets the header's fill painted under it. *A resize line* takes `splitter.handle`'s colours in
  the scope's `widgets.hovered.fg_stroke` and `active.fg_stroke` while the lines are drawn; the cells keep theirs.

*Decided:* a layer, not a table of our own, because widths, resizing, scrolling and virtual rows are egui_extras' and right.
*Tests:* the pixels of the four corners, at rest and half scrolled; every row and section state; a selected row of an unfocused
view; stripes and grid for `Some(true)`, `Some(false)`, `None`. The showcase's Data, Basic and Theme Map pages use it.
*Waits for:* nothing; `grid_shown` and `alternate_rows` (§2.6) for the setting. O5 first. **L**

## E8 — Lines on one side

*Ends:* limits L61.

Still true, and sharper once B19 and S2 are in: a bar with one line alone does not reduce (`Stroke::prevailing`), so `panel_edge`
would lose the line it draws today. *Built:*

- `pub fn edge_strokes_of(part: &PartStyle) -> [Option<egui::Stroke>; 4]` (top, right, bottom, left) and
  `pub fn paint_edges(painter: &egui::Painter, rect: egui::Rect, part: &PartStyle)`, which fills one thin rectangle per stated
  side, inside, across or outside the edge as the stroke says.
- `panel_edge` reads the one side stated. egui paints a panel's line on the edge that faces the content, which is the side
  B19 states for a bar at the bottom and S2 for a side bar.
- A field and any other box of ours draws its sides with `paint_edges`. `Frame` has one stroke, so a frame egui draws gets
  its sides from the plugin in the same replacement as its shadow (E10).

*Tests:* one side at a time, 1 and 2 px, on a panel, a frame and a field; the other three sides have no line. *Waits for:*
nothing. **S**

## E9 — The window in the background

*Ends:* backlog 604 (egui's part), and with it B17, D41 and the last sentence of backlog 1999.

Today the atlas reads the inactive theme for one fill, `Surface::WindowTitleBar`. *Built:* the atlas compiles the four
themes it is given, not two. The plugin's `input_hook` sees `RawInput::focused` of each viewport before egui builds its root `Ui`, and
sets the base styles of the active or the inactive pair (`Context::set_style_of`, an `Arc`); `output_hook` puts the outer
window's back after a nested one. `native_scope`, `native_frame`, the modifiers and the widgets crate ask the pair the window
is in: `pub fn resolved(&self, ctx: &egui::Context) -> Option<&ResolvedTheme>` on `ThemeAtlas`, which the widgets use in place
of `resolved_for`. `resolved_for` keeps meaning the active one. Where the two themes are equal, one compilation serves both.

*Decided:* by the window's own focus, not by an argument at each call, because no application would pass it.
*Tests:* tool bar, default button and selection in a focused and an unfocused viewport, and with one of each in one pass; no style is
set where the state did not change. *Waits for:* nothing. **M**

## E10 — Shadows

*Ends:* backlog 5936 (egui's part), 2254 (egui's part, D31); limits L65, L176 (shadows).

*What egui has:* `epaint::Shadow` holds whole points and one layer, and `tessellate_rect` draws its blur as a straight ramp,
never wider than the box's shorter side. It paints the whole box under the part. So no list of them meets §4.

*Built,* in the connector:

```rust
pub fn shadow_shape(rect: egui::Rect, corners: [f32; 4], layers: &[ShadowLayer], inset: bool) -> egui::Shape;
```

`inset` picks the inner layers, which are painted over the fill, or the outer ones, painted under it.

- **An outset layer is a mesh of our own** (`Shape::Mesh`, coloured vertices). Its inner ring of vertices is the part's outline,
  the next rings lie outside it, out to three sigma. So nothing is painted inside the part. Each vertex has the colour the
  Gaussian's formula gives at its place: along one axis in closed form, across the rounded corners summed. The rings stand closer
  than 0.18 sigma, which keeps the straight line between two vertices within a quarter of 1/255. A negative spread (K3: -2, K6:
  -3) and a fractional offset (K8: 0.71) need nothing more, as only the formula changes.
- **A layer without blur** is the band between the part's outline and the moved, grown box, with epaint's 1 px soft edge.
- **An inner layer** is the same mesh, inwards. Meshes are kept by size, corners and layers, so a still window computes none.
- **Our widgets** paint it under themselves: button, drop-down, the handles of slider and switch, segmented control, expander,
  card, table. A part's layers are drawn in the states they are stated in (K7: none flat, pressed, checked, disabled or in a
  background window; K8: none on a pressed handle; K31: none on a pressed or disabled segment).
- **Frames egui draws** (`Window`, `Modal`, `Popup`, `Tooltip`, menus, lists) keep one `epaint::Shadow`, the nearest single
  layer, as a carrier. (Its `spread` cannot be negative, so it is never the picture itself.) `Frame::paint`
  writes it as `Shape::Vec([shadow, box])`. The plugin's `output_hook`, which gets `FullOutput::shapes`, finds exactly that pair, the first being the carrier's own rectangle for the second, and puts our
  shape in its place, faded by the carrier's own opacity. Where the pair is not found, the carrier is what shows.

*Decided:* the plugin, not a frame function of ours, because `Window`, `Popup` and `Tooltip` take only an `egui::Frame`, and a stock
container should have the right shadow too. *Stays:* no layers stated, egui's own shadow; an empty list, none.

*Tests:* §4's test on the mesh. It is read back on the CPU: the triangles interpolated at each pixel's centre in 8 bits, as
egui's renderers do. (eframe dithers by default, so a window's pixels differ by one more step.) Then: the carrier is replaced in a
window, a menu, a tooltip and a list, at rest and half faded, and in a nested viewport; a frame of the application's own with
another shadow is left alone. *Waits for:* the numbers, not for the drawing. O1 and O2 first. **L**

## E11 — Focus ring round the indicator or handle

*Ends:* backlog 558, 5875; limits L67.

*Built:* a scope's record gets the shape its part has. For `Role::Checkbox`, where `checkbox.indicator` states a focus, the plugin
rings the square of `spacing.icon_width` at the widget's leading edge, where `Checkbox` draws it, and not the whole rectangle.
So egui's own check box is right without a new widget. The same for a new `Role::Radio`, whose cell is `radio.*` and whose
ring is `radio.indicator`'s; our `RadioButton` and the README use it. `register_focus_shape` still wins over both. Our sliders
call it with the handle's rectangle; egui's own slider keeps its whole rectangle, since nobody can ask where its handle is.

*Decided:* a new role, not a field in the check box's cell, because the radio button has its own fills and marks too.
`Role` is `#[non_exhaustive]`. *Tests:* the ring's rectangle for check box, radio button, slider and both handles of a range,
under `kde-breeze`, and the whole row where no focus is stated on the part. *Waits for:* §2.3. **M**

## E12 — Marks and arrows

*Ends:* backlog 191, 821, 2445 (shape), 2478; exceptions 670, 951, 965, 972.

*Built* in the widgets crate: `marks::shape(rect: egui::Rect, mark: &MarkShape, turn: f32, stroke: egui::Stroke) -> egui::Shape`,
from `ResolvedTheme::marks`.

- `Lines` becomes one `Shape::line` per list. epaint ends a line flat at its last point, so a square end (`round_ends` `false`, K36,
  K42) moves the first and last point out by half the pen, and a round one gets a filled circle. epaint mitres a right
  angle. Its path asserts two points, so a list with fewer is left out and noted.
- `Boxes` becomes one `RectShape` each, without rounding to pixels.
- `arrow` points down. Right, left and up are the same points turned; right is mirrored where `context.direction` is
  right to left.
- `check_box::CheckBox::new(&mut bool, atoms)` with `indeterminate(bool)` and `enabled(bool)`. It is egui's `Checkbox`, overlaid:
  the mark's colour (`fg_stroke`) transparent, the label's colour given by `override_text_color`, and `marks.check` (K36) or
  `marks.mixed` (K37, three squares) painted over the box, which is the mark's square. Without marks it is egui's own.
- Our drop-down's chevron (`combo_box.chevron`, K44), the submenu's arrow, the expander's arrow and the table's sort arrow take
  `marks.arrow` in their own `IconStyle`. Without one the drop-down keeps its chevron, and the expander draws the same
  chevron instead of `triangle()`, turned as today, since no preset's platform draws a triangle (backlog 821).
- *Not reached:* egui has no tree or spin box with an arrow (`DragValue` has none), so K46 has no place here. A stock
  `egui::ComboBox` takes ours through `ComboBox::icon`, a stock `SubMenuButton` through `from_button`.

*Tests:* the mark's points at 16 px against K36, K37 and K42; a list of one point draws nothing and does not panic; the arrow
closed, half open, open, before and after the title, and from right to left; sizes from the theme. *Waits for:* §2.4. The
fallback chevron can be built at once. O10 first. **M**

## E13 — Scroll bars

*Ends:* backlog 1999, 2521, 2589; limits L94, L96, L98 (hover fade).

Backlog 2521 is partly untrue: `ScrollArea` fades the handle to its hovered colour over `animation_time` (`Ui::delayed_highlight`).
The time is egui's 0.2 s instead of Breeze's. Splitters and panel lines use the same function.

*Built:*

- *Setting:* the `Role::Scrollbar` cell takes `animation_time` and `hover_highlight.easing` from `scrollbar.thumb`'s
  `transition` (K50: 100 ms, linear, which is `Easing::Linear`).
- *Layer:* `fn native_scroll<R>(&mut self, area: egui::ScrollArea, focused: bool, add: impl FnOnce(&mut egui::Ui) -> R) ->
  egui::containers::scroll_area::ScrollAreaOutput<R>` on the extension trait. The bar takes the handle of a focused view
  (`scrollbar.thumb(NONE)`) or of one without the focus (`UNFOCUSED_VIEW`, today's everywhere); the contents keep the caller's
  style. Then `paint_edges` draws `scrollbar.track`'s line on the bar's inner side. The bar's rectangle is that of the response
  `ScrollArea` makes under `output.id.with(0)` and `with(1)`.
- *Setting:* `spacing.scroll.kinetic.rubber_band` from `layout.overscroll` (K80: none). Under reduced motion it is `false` and
  `kinetic.decay_time` is 0, as `scroll_animation` is already. Otherwise the glide after a drag stays egui's: §2.6 counts
  it with the wheel as behaviour (K79), so that half of backlog 2589 is a wish, not an error.
- *Setting:* `spacing.scroll.fade.strength` (egui's is 0.5, over 20 points) is written as soon as a fact and a field say that a
  platform draws none.

*Decided:* the application says whether the view has the focus, since egui's focus belongs to widgets, not to views.
*Tests:* handle colour focused and not, hovered, half way through the fade; the line's rectangle in both directions; no
overshoot under `kde-breeze`. *Waits for:* E8; §2.5 and §2.6; a fact and a field for the fade at the edge (L96), which no row
of kde-more.md answers. **M**

## E14 — Segmented control and switch by state

*Ends:* backlog 177 and 3737 (egui's part); exception 843. Also K18 to K35 and D39, which no row names for this lane: our
`SegmentedControl` draws one frame with dividers, and reads no outline for a segment; our `Switch` reads no outline for the hovered
or focused track and thumb.

*Built* in `SegmentedControl`: where `segmented_control.segment_gap` is stated, each segment is a box of its own, that far from its
neighbour. KDE's -1 lets two neighbours share one line. Each reads `segmented_control.segment` at its state and
`GroupPosition`: fill (selected and pressed the pale grey, hovered as at rest), line, the outer corners only, padding on all sides,
shadow; the label its own colour. Segments with a hovered, pressed, selected or focused look are painted after the others, the
later of two on top (K25). `track` is drawn only where stated; KDE states none. A segment is at least as wide as high
(K28). The focused segment's blue line is its whole focus look, so no ring is drawn round it (K33). Without a
`segment_gap` the control is as today.

`Switch` reads the outlines of `switch.track` and `switch.thumb` at `HOVER` and `FOCUS_VISIBLE`.

*Tests:* places, widths and lines of three segments against K19, K26, K27 and K28, each state, selected beside hovered, right to
left; the other presets' control unchanged; the outline of each state of the switch. *Waits for:* the values and §2.6; E10
for K31. **M**

## E15 — Caret, hinting, composed text

*Ends:* backlog 31 and 2552 (egui's part), 1649; limits L97, L98 (caret width, hinting); exception 174 (egui's part).

All settings. *Caret:* `visuals.text_cursor.stroke.width` from `caret.width` (K73: 1, egui's is 2).
*Hinting:* `typography.rendering.hinting` of `FontHinting::None` writes `visuals.text_options.font_hinting` `false`; `Slight` sets `FontTweak::hinting_target` of our faces to `HintingTarget::Smooth` with
`light`; `Medium` and `Full` keep egui's default target. *Composed text:* `visuals.ime_composition`'s two underlines.

*Not possible by a setting:* text without antialiasing, and colour-fringe (LCD) text. egui-wgpu blends a pixel with one alpha
(`OneMinusSrcAlpha`), so three coverages cannot reach the screen. Both become `[toolkit]` entries after O7.
*Tests:* the style's fields for each stated value; one face's tweak; nothing written where nothing is stated.
*Waits for:* §3.3 for the user's choice; a fact and a field for the composed text (L97), which kde-more.md has not. **S**

## E16 — Motion and the dialog

*Ends:* backlog 2229 (egui's part), 3815, 5858; limits L73, L176 (motion), L218.

- *Setting:* the base style's `animation_time` is `motion_tokens.fast`'s duration (K49: 100 ms): egui uses it for its controls, the
  hover fades and the scroll bars. A role cell takes its part's `transition` where stated. `interaction.tooltip_grace_time`
  is `timings.tooltip_reshow_ms` (K82). Reduced motion arrives as 0, so the connector's own rule for it goes.
- *Our widgets* fade between two states' looks over the part's `transition`, by `Context::animate_bool_with_time_and_easing`: button,
  drop-down, segment, handle and line of the slider, handle of the switch (K50, K54, K34). 0 ms switches at once, as menu
  rows, bar titles, list rows and the progress bar's value do (K51, K55). egui's own widgets switch at once.
- *Marks:* over `checkbox.indicator`'s `transition` our `CheckBox` draws the check along its line from its first point (K52), and
  our `RadioButton` grows its dot (K53).
- *Curves:* linear, `QuadInOut` and the cubics are `emath::easing` functions; any other `Timing` is computed by us.
- *How a panel appears* (`transition` of `menu.panel`, `tooltip.panel`, `popover.panel`; K59, K60). `Area` fades every popup in over the
  context's `animation_time`, and `Popup` has no setting for it. With 100 ms egui's fade is ahead of KDE's at every moment (where another
  theme's would be faster, egui's stays), so the plugin only has to take away: in `on_end_pass` it multiplies the colours of the layer's shapes
  (`epaint::shape_transform::adjust_colors`) by the stated opacity over egui's, by the layer's age
  (`AreaState::last_became_visible_at`). `Order::Tooltip` is the tooltip; a menu or popover is known by the role our functions or
  `native_set_style` recorded in it. A popup without a record keeps egui's fade.
- *Dialog:* `dialog::Dialog::new(id).show(ctx, |ui| ..)` in the widgets crate, returning egui's `ModalResponse`. It is `Modal` with
  `Area::fade_in(false)`, `colors.scrim` as `Modal::backdrop_color` (K63) and our frame. `dialog.placement` sets the area's anchor:
  `Centered` (K65) is egui's own. `dialog.entrance`, `entrance_distance` and `entrance_transition` (K62: 36 px up, 200 ms) set
  movement and opacity; the scrim fades over the same time. For a stock `Window`, `native_entrance(&mut self)` on the
  extension trait, the first statement in its closure.
- *Movement:* the plugin's `on_end_pass` moves the layer's shapes, which is what egui names the hook for
  (`PaintList::transform_after_rounding_range` from the dialog's first shape on, so the scrim stands still; for a window
  `Context::transform_layer_shapes_after_rounding`). Input is not moved.
- *Buttons of a dialog:* `dialog::buttons(ui, accept: &str, reject: &str) -> Option<Choice>`, at the right end, in
  `dialog.button_order` and `button_gap` (K66). Where `dialog.button_icons` is `Some(true)` they carry the icon theme's `dialog-ok` and
  `dialog-cancel` (K67), loaded by name through an `IconProvider` of ours; a set without these names gives no icon.

*Decided:* a wrapper for `Modal` and a call for `Window`, because egui draws a window's title bar itself. The closing of a popup
or a dialog stays egui's: no field states it.
*Tests:* with a clock set by hand: opacity and place at 0, half and the end, for `FadeRise`, `ScaleFade`, `Fade` and `None`; a menu's,
tooltip's and popover's opacity at three moments; half a check mark; with a factor of 0 the first visible pass is the last
look; the scrim never moves. *Waits for:* §2.5, §2.6; E3 and E4 for their widgets, E10's frame, E12's marks. O6, O11. **L**

## E17 — Icons in the user's colours

*Ends:* backlog 493 (egui's part); limits L231.

*Built:* `IconColors::from_theme` of the theme drawn goes into `LoadedIcon` and `IconKey` beside size and tint, and the freedesktop load
passes it to the loader. `final_svg_bytes` stays as it is; the URI is a hash of the final bytes, so a new colour is a new
picture. The three tests that assert the stock colour are turned round. *Tests:* one icon of two classes under two schemes
gives two URIs with the right colours; an icon without the sheet keeps its URI. *Waits for:* §3.4. **S**

## E18 — Spinner

*Ends:* backlog 385 (egui's part).

*Built:* where `spinner.kind` is `Icon`, `Spinner` loads the busy icon by its role through the atlas's icon set and theme, in the
text colour (E17), `spinner.diameter` large (32), and turns it once per `spinner.period_ms` (2000) with `Image::rotate`, clockwise
(K68, K69). The speed setting does not reach it, but reduced motion stops it. Its own icon cache and animation code
serve. Where the theme has no such icon, the arc. `min_diameter` and `stroke_width` are used for the arc only, and only where
`ResolvedTheme::states` says so; else egui's `Spinner`. *Tests:* the angle at a quarter of the period; still under reduced
motion; the arc without an icon theme. *Waits for:* §2.1, §2.2, E17. **S**

## E19 — Date picker

*Ends:* limits L81.

Still true, and deeper than its row says: egui_extras' `DatePickerPopup` is private and has the weekend's red, the circle round
today, the sizes and the day names written in. *Built:* `date_picker::DatePickerButton::new(&mut jiff::civil::Date)` in the widgets crate,
behind a feature `datepicker` (dependency `jiff`, as egui_extras has): our button, a `Popup` in `popover.panel`'s frame, our
drop-downs or arrows for month and year, and a grid of days. KDE's calendar is a table with a tool bar, so a day is a
`list.highlight` row cell, its label `list.item_label`, the day names `list.header_label`, the arrows tool buttons.

*Decided:* our own, not egui_extras' under a style swapped in the context for the call. The swap would give frame and fills, but
the selected day keeps the plain text's colour on the selection's fill, and today's ring stays. *Tests:* the days of a month that
starts on a Sunday and of a February; the keys; a selected day's fill and label; today; no value where the date does not exist.
*Waits for:* E2, E4, E5, E7's look; a fact whether Breeze marks weekends and today, which no row gives (O9). **L**

## E20 — Settled by the layout dump; trials for `[toolkit]`

*Ends:* exceptions 148, 167, 409, 474, 569, 644, 711, 717, 738 by the dump; 267, 548, 615, 698, 723 by a trial each.

- **The dump** of the three showcases under `kde-breeze`, after the values and E3, E7, E10 and E12. 409, 474 and 569 are sums of
  others and should be gone. For 148, 167, 644, 711, 717 and 738 no cause in egui was found by reading: our `Switch` draws
  `switch.label_gap` already. Each key left over gets its cause, and the fix if it is ours, or goes.
- **Text rows on whole pixels** (267, 548, 615, 723): the rounding is in epaint's `text_layout` and in `SizedContainerAtom`'s
  placing, below any widget. Trial O8.
- **A 1 px ring's antialiasing** (698): epaint feathers every edge by 1 px. Trial O8.

*Waits for:* those units. **M**

## E21 — The busy progress bar

*Ends:* no row of the three files; it draws K56. Today our `ProgressBar` has no state for "unknown", and egui's `animate` pulses the
fill and turns an arc at its end.

*Built:* `ProgressBar::busy()`. Where `progress_bar.indeterminate_stripes` is stated, the whole bar is one
`RectShape::with_texture`: a picture of two bands, each as wide as the field says, tiled with `TextureWrapMode::Repeat`, its `uv`
moved by one pair per `progress_bar.indeterminate_period_ms` (800), in reading direction. epaint rounds the bar's ends by itself.
The bands take `progress_bar.fill`'s colour and the field's second one. Without the field it is egui's own animated
bar, as `animate(true)` draws it today. Reduced motion stops either. *Tests:* the `uv` at 0, a quarter and a whole period; the bands' width at 1 and 2 pixels per
point; a known value jumps. *Waits for:* §2.6. **S**

## Each addition of the model, where it is drawn

| addition | unit | drawn by |
|---|---|---|
| `states` (§2.1) | E18, and E6 for `slider.tick_length` | the toolkit's own value where `false` |
| `spinner.kind` `Icon`, 32 px, 2 s | E18 | the icon, turned |
| focus on indicator and handle (§2.3) | E11 | the plugin's ring |
| `marks.check`, `.mixed`, `.arrow` | E12; E3 (menu), E7 (sort) | `marks::shape` |
| `menu.submenu_arrow` | E3, E12 | `menu::SubMenu` |
| `menu.check_style`, `check_column_width` | E3 | `menu::Item::checked`, `chosen` |
| `list.ascending_arrow_up`, `grid_shown`, `alternate_rows` | E7 | `table::Look::title`; `visuals.table` |
| `segmented_control.segment_gap` | E14 | `SegmentedControl` |
| `progress_bar.indeterminate_stripes` | E21 | `ProgressBar::busy` |
| `motion_tokens`, `transition` of controls | E16, E13 | `animation_time`; our widgets |
| `transition` of menu, tooltip and popover panel | E16 | the plugin's fade |
| `dialog.entrance_distance`, `entrance_transition`, `placement`, `button_icons` | E16 | `dialog::Dialog`, `dialog::buttons` |
| `layout.overscroll` | E13 | `kinetic.rubber_band` |
| `toolbar.button_takes_focus` | E4 | `Sense::CLICK` |
| `TextRendering` | E15 | `font_hinting`, `FontTweak` |

## All rows

Of the rows of backlog.md, limits.md and exceptions.md whose `release` names 0.8.3, **91** touch egui: 35 of backlog.md, 29 of
limits.md, 27 of exceptions.md.

| rows | unit |
|---|---|
| backlog 5621, 5631 | E1 |
| backlog 2577, 5654; limits L90, L106 | E2 |
| backlog 2074, 2102, 2600; limits L59, L68, L69, L70, L71, L72; exceptions 189, 196, 203, 209, 221, 227, 236 | E3 |
| backlog 2445 | E3 (size), E12 (shape) |
| backlog 2214; limits L83, L93 | E4 |
| backlog 2613 | E5 |
| backlog 2606; limits L74 | E6 |
| backlog 2530, 2650, 2655; limits L75, L76, L77, L78, L79, L80 | E7 |
| limits L61 | E8 |
| backlog 604 | E9 |
| backlog 2254, 5936; limits L65 | E10 |
| limits L176 | E10 (shadows), E16 (motion) |
| backlog 558, 5875; limits L67 | E11 |
| backlog 191, 821, 2478; exceptions 670, 951, 965, 972 | E12 |
| backlog 1999 | E13, E9 (default button) |
| backlog 2521, 2589; limits L94, L96 | E13 |
| backlog 177, 3737; exceptions 843 | E14 |
| backlog 31, 1649, 2552; limits L97; exceptions 174 | E15 |
| limits L98 | E15 (caret, hinting), E13 (hover fade) |
| backlog 2229, 3815, 5858; limits L73, L218 | E16 |
| backlog 493; limits L231 | E17 |
| backlog 385 | E18 |
| limits L81 | E19 |
| exceptions 148, 167, 267, 409, 474, 548, 569, 615, 644, 698, 711, 717, 723, 738 | E20 |

**How it was counted.** A script took every table row whose last column holds `0.8.3` (103, 79 and 47) and split them by whether the
row says "egui": 34, 29 and 6 do. The other 160 were read one by one. Added, since egui draws the part or shows the difference:
backlog 177, 604, 3737, 3815; limits L176, L218, L231; 21 exceptions. Left out, since the row names egui only to compare:
backlog 3813, 4562, 5605; limits L26, L43, L118. A second script compared this table with that list: none missing, none extra.

Rows that repeat each other: L71 = 2600, L65 = 5936, L67 = 5875 = 558, L75 = 2650, L76 = 2530, L80 = 2655, L90 = L106 = 2577, L94 =
1999, L98 = 1649 + 2521 + 2552, L231 = 493, 965 = 821.

## What the shared part lacks for this lane

- No fact and no field: a submenu's distance from its menu (2600, L71), the fade at a scrolled edge (L96), the underline of composed
  text (L97). No fact: the room round a menu's separator (exceptions 189 to 236; the field is `menu.separator`'s margin). The
  Qt and Breeze sources gathered for kde-more.md hold the first and the last (`qmenu.cpp`, `qcommonstyle.cpp`, `breezestyle.cpp`); a
  row has to be written. Until then these four are not closed.
- `menu.submenu_arrow` is in the model already (`MenuWidget`, an `IconStyle` rule set). Only its values and the shape are new.
- `round_ends: false` should say that the ends are square, half a pen beyond the point (K36, K42), and not flat at the point.
- epaint's corners are whole numbers (`CornerRadius` holds `u8`), so a box egui draws cannot have Breeze's 4.5. No row says it: O4.

## Open

| | not settled by reading | the smallest trial |
|---|---|---|
| O1 | whether the pair of shapes is found in `FullOutput::shapes` in every container, while fading, and in a nested viewport | one context, one `Window`, `Modal`, `Popup` and `Tooltip`; print the shapes |
| O2 | whether the mesh stays within 1/255 at a corner whose radius is smaller than sigma | §4's test with blur 24 and radius 5, before any widget uses it |
| O3 | whether a changed provider answer reloads the fonts when the definitions are equal | install two atlases that differ in the menu's family only |
| O4 | how a corner of 4.5 looks as 4 or 5, and whether the box as a path (`Shape::Path`) is worth it | the check box of E12 drawn all three ways beside Breeze's |
| O5 | whether a shape reserved in the first cell can be filled after the last one when a column clips its cell | a table of two clipped columns with one selected row |
| O6 | whether a layer moved in `on_end_pass` is also moved for a nested viewport, and stays sharp at rest | a `Modal` and a `Window` with a clock set by hand |
| O7 | that LCD and unsmoothed text are out of reach | a `GlyphRasterizer` that returns hard-edged glyphs, and one with a coverage per channel; compare what is drawn |
| O8 | that whole-pixel rows and the soft edge are out of reach | `TextFormat::line_height` with a fraction; `TessellationOptions::round_text_to_pixels` and `feathering_size_in_pixels` changed |
| O9 | how a KDE calendar marks today and weekends | `QCalendarWidget` drawn by the offscreen recipe |
| O10 | whether epaint mitres a right angle at every turn (it cuts a corner sharper than 90 degrees, and rounding may call ours that) | K42's arrow turned in steps of one degree |
| O11 | whether the fade taken away from a popup shows steps in its first frames, when egui's own opacity is near 0 | a menu's shapes at 60 and 144 frames a second against the stated curve |
| - | what 148, 167, 644, 711, 717 and 738 come from | the layout dump (E20) |
