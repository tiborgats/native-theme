# v0.8.3 (KDE): specification, the egui lane

Status: written 2026-12-14, not yet approved. Part of
[todo_v0.8.3_kde-spec.md](todo_v0.8.3_kde-spec.md), here "the shared part". Read in the code of branch
`v0.8.3-rc1` and in the sources of egui, epaint, emath and egui_extras 0.38.0. Nothing was built or run:
each "egui can" below was read, not tried. What needs a trial stands under "Open" (O1 to O9).
Approved with the plan on 2026-12-15 at 11:17 (the ledger). Built on `v0.8.3-egui` from 2026-12-15: T0 (`b77cc6ee6`),
T2 (`0a9356537`) and every unit E1 to E22 in commits that name it, on 2026-12-15 and 2026-12-16 but for later tails
(E22 to 2026-12-22), partly by a second builder on `v0.8.3-egui-b` (merged on 2026-12-22, `9672814f0`); then rounds A
to AQ, from 2026-12-21, on the rows measured during the build and the datums decided after the units. Not finished.
Checked on 2026-12-26 against egui `067d6b118` (the pushed head; a round was running), with core `80c50b6d6`: every
public item this part names in a code block is in the two crates; of the names in backticks, the ten not found are
egui's, epaint's, egui_extras' or the showcase's. Then rounds AR to BE, the last on 2026-12-28 (`18c8cc699`), with
which the lane converged; merged into `v0.8.3-merge` (`1741df745`) and fixed there by the merge's round M1
(`496a39f72`). Checked again on 2026-12-28 against `496a39f72`: the lane's rows against `docs/todo.md` there, the moves
to 0.8.4 by the triage of 2026-12-27 (scope ruling of 2026-12-27: 0.8.3 fixes only what it brought in) and the reviews
of the merge. What the build did otherwise than written is marked *As built*.

*As built, beyond the units:* the rounds drew the model's later fields (the shared part's §2.6, *As built*), which
this part does not list. Of them, `scrollbar.interaction`, `tab.interaction`, `tab.layout`, `switch.slide_fill`,
`toolbar.layout` and `ThemeContext::title_bar_direction` are read by no library source of the two crates at the head
checked (`window.window_icon_rule` is). At `496a39f72` the same, and `timings.tab_slide` (core round 83) is read
by no connector. Under the presets that state no `checkbox.container` or `radio.container` (all but kde-breeze) a check
box's or radio button's row is at least egui's own 20 high, no longer the indicator's width: under macos-monterey,
macos-tahoe and material-3 it grew (the regression review of 2026-12-28, item 3). Moved to 0.8.4 from the lane's later
work: "The egui showcase's Basic page draws its list by hand" and "egui-widgets keeps a key's wish for a menu's first
row by a count of passes" (`[error 0.8.4]`).

"Connector" is `native-theme-egui`, "widgets crate" is `native-theme-egui-widgets`. A toolkit
function without a crate name is egui's. KDE rows D30, B17 and the like are those of `kde.md`, K1 to K138 and S2 those of
`kde-more.md`. N1 to N10 are the core lane's units in the plan.

## Rules for every unit

- **How a widget of ours is made.** Three ways, the first that draws it right:
  1. *Prepared:* egui's own widget in a scope whose style holds the one look for this pass. The look is chosen
     from `Context::read_response(ui.next_auto_id())`, the state egui itself reads for the same purpose.
  2. *Overlaid:* egui's own widget with one part made transparent, and that part painted by us.
  3. *Assembled* from the public parts egui's `Button` is made of: `WidgetAtom`, and
     `widget_style::AtomLayoutStyle::apply`.
- **An assembled widget speaks for itself.** `WidgetAtom` never calls `Response::widget_info`; egui's `Button` and
  `Checkbox` do it themselves. So a widget we assemble or paint calls it with its role, its label, whether it is enabled and,
  where it has one, its checked or chosen state. A test reads each one's AccessKit node.
- **Not used: egui's `StyleProvider`.** It would give each state its own look in stock widgets, but it is public only
  under the feature `experimental`, which every application would then get. 0.7.2 decided against it (E7 and E15
  of the egui 0.37 rationale in `docs/archive/`), and egui 0.38.0 still has it so.
- **Pressed is not focused.** `Response::widget_state` gives `Active` for both. Our widgets ask
  `Response::is_pointer_button_down_on` for the press and `has_focus` for the focus.
- **Reduced motion.** For any motion but `Full`, `finish` in `style/mod.rs` sets `animation_time` to 0 and switches animated
  scrolling off in every style, after the theme's values. That rule stays. Everything else of ours that moves asks the
  same question, `accessibility().reduce_motion`, and then shows its last state at once, whatever the theme states.
- Every widget falls back to egui's own without an atlas, as today. `unstated` keeps egui's own value.
- Each unit updates its rows in `mapping.toml`, the README's *Limits*, the showcase sample and its Widget Info.
  A new widget replaces the showcase's own code for the same thing.

## Order

Every unit needs N1's names. The third column names units of this lane; the last what the core lane has to deliver. A unit
whose values come later is built and tested with a patched theme, and looked at when they are in.

| unit | what | size | waits for | from the core |
|---|---|---|---|---|
| E1 | every preset maps; text size cap; parts of a nested window | S | - | - |
| E2 | a font of its own per widget, both schemes | L | E1 | - |
| E3 | menus: item, title, frame; tooltip; the drop-down's list | L | E4, E5, E9, E12 | N3, N4 for the look |
| E4 | buttons that are on | M | E9 | - |
| E5 | drop-down: margin by state | S | - | - |
| E6 | range slider, tick marks | M | E9 | N3 for the look |
| E7 | tables: frame, header, rows | L | E2, E8, E9, E12 | - |
| E8 | lines on one side; the side panel's width | S | - | N3 for the look |
| E9 | the window in the background | M | E1 | N5 for the look |
| E10 | shadows; lines on one side of a frame | L | E4, E5, E6, E8 | N4 for the look |
| E11 | focus ring round the indicator or handle | M | E6 | N4 for the look |
| E12 | marks and arrows | M | E9 | N4 for the look |
| E13 | scroll bars | M | E8 | N4 for the look |
| E14 | segmented control and switch by state | M | E9, E10 | N4 for the look |
| E15 | caret, hinting, composed text | S | - | N7 for the user's choice |
| E16 | motion and the dialog | L | E3, E4, E6, E10, E12, E14, E17 | N4 for the look |
| E17 | icons in the user's colours | S | - | N7 |
| E18 | spinner | S | E17 | N4 for the look |
| E19 | date picker | L | E2, E4, E5, E7, E12 | - |
| E20 | trials for `[toolkit]` | S | - | - |
| E21 | the busy progress bar | S | - | N4 for the look |
| E22 | group box; what egui has no widget for | S | E10 | N10 |

The order is the plan's (§2, batches); E1's first step and the trials O1 and O2 come before everything.
E9 comes before the new widgets, so that each is written with `resolved` from the start.

## E1 — Every preset maps; text size cap; parts of a nested window

*Ends:* backlog 5621, 5631. C10's test for this connector.

**First step** (the plan's T0), before the core changes a value:

- **The test:** one test maps every preset in every scheme, contrast and window state, and every reader's test data, through
  `to_theme`. It fails on an error, and on a note that is not in a written list. The readers' data comes through the core's private
  feature `__reader-cases` (shared part §7), switched on for the tests only.
- **The rule:** a line on one edge, a missing least width or a stated shadow never fails the theme. Today `Builder::build`
  fails only for a focus ring egui cannot draw (no ring, an inner line per side, concentric corners); a part's line that does
  not reduce to one is a `Note::Unmapped`, and egui's own stands. It stays so. The test also maps a theme patched with a line on
  one edge of every surface and a shadow of two layers on every panel. E8 and E10 draw them and take their notes off the list.

**Then:**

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

*Tests:* the cap with a face of known box, at 1 and 2 pixels per point; a glyph just under the cap has pixels; three
nested immediate viewports keep their parts in the first pass. *Waits for:* nothing. **S**

*As built (checked 2026-12-28, `496a39f72`):* 5621 is not closed as no longer true: epaint 0.38.0 still asserts a
glyph's width in `TextureAtlas::allocate`, which `ThemeAtlas::text_size_cap` guards, and the entry is `[error 0.8.4]` as
an upstream candidate; 5631's residuals (`ISECT`, the autohinter's CJK and Indic groups, an application's own
hinting) are unchanged, `[error 0.8.4]`, older than 0.8.3 (both retagged 2026-12-27).

## E2 — A font of its own per widget, both schemes

*Ends:* backlog 2577, 5654; limits L90, L106.

Still true: `fonts.rs` installs two faces, from the light theme only, and no cell names another family.

*Built.* For each text style a role cell or a surface reads, the atlas collects family, weight and slant, from all four themes
(each scheme's, for an active window and for one in the background). Those equal to the light theme's body keep
`FontFamily::Proportional`, and the monospace slot keeps `FontFamily::Monospace` where it equals the light theme's monospace.
Each other one gets a `FontFamily::Name` of ours, and the cell's `override_font_id` or `text_styles` entry names it; the
switch's label is among them, and the widgets crate asks `ThemeAtlas::font_family(&TextStyle)` for its family.

- `font_plan_from_system_for(themes: &[&ResolvedTheme]) -> FontPlan` beside today's `font_plan_from_system` for one theme.
  `to_theme` uses all four themes it has.
- A family no face is found for keeps the body's chain and is a `Note::FontFamilyUnavailable`, as today.
- **The public font functions stay as they are.** `window_title_bar_font`, `list_header_font` and `text_role_font` see only a
  `ResolvedTheme`: not whether a face was found, nor whether an atlas is installed. A name nobody bound would be drawn
  as boxes. `ThemeAtlas` gets methods of the same names that take the `egui::Theme` and return the family its provider has, or
  `Proportional`; `ThemeAtlas::role_font_is_italic(theme, role)` says whether the face the role is drawn in still needs the
  synthetic slant, and the free `role_font_weight` and `role_font_is_italic` stay as they are. The window's title and the
  table's header (E7) use these.

*Rests on:* `epaint::text::FontProvider::fonts_for_family`, registered once by the plugin with
`Context::add_font_provider`. Our provider answers for our names only: the widget's face first, then the chain of the family it replaces: the body's,
for the monospace slot the monospace one.

- It is called while the `Context` is locked, so it never asks the context for the atlas. It has a map of its own,
  which `install` fills before it sets a style.
- A family is asked for once until the fonts are loaded again (`Family::new`), and `Context::set_fonts` with equal definitions
  loads nothing. So a name is made of every face of its chain, with weight and slant: another face is another name. The map keeps
  the older names, so text that still uses one is drawn.
- epaint panics on a face it cannot parse (`Family::new`), so the provider hands out only faces `Builder::build` has parsed.
- The provider's faces count in `largest_glyph`; E1's cap would miss them otherwise.

*Decided:* a provider, not entries in `FontDefinitions`, because an application's own later `set_fonts` would drop such
entries and its menus would be drawn as boxes. The reason the old entry gives for waiting is untrue now: an unbound
family draws boxes by default (`MissingGlyphPolicy::Tofu`) and does not panic.

*Tests:* a menu font of another family is the face the galley uses; a dark variant with another family is drawn in it; a second
atlas that differs only in the menu's family shows it; the application's `set_fonts` after the install leaves both; the cap
follows a wide glyph of the menu's face; an installed theme without other families registers nothing new; a dark monospace
text of another family is drawn in it; a role drawn in an italic face of its own needs no synthetic slant. *Waits for:* E1. **L**

## E3 — Menus: item, title, frame; tooltip; the drop-down's list

*Ends:* backlog 2074 (the states KDE states), 2102 (egui's part), 2445 (size; its shape in E12), 2600; limits L59, L68,
L69, L70, L71, L72; exceptions 189, 196, 203, 209, 221, 227, 236.

**Frame (setting).** The `Role::Menu` cell writes `visuals.window_stroke`, `visuals.menu_corner_radius` and
`spacing.menu_margin` from `menu.panel(NONE)`, each from `popover.panel` where the menu states none. `Popup::show` applies
the cell before `Frame::popup` reads it, so every menu that takes our modifier is right. The showcase's `menu_modifier`
goes.

**The drop-down's list (setting).** A new role, `Role::ComboBoxList`, for `ComboBox::popup_style`; our `ComboBox` takes it by itself.

- Its frame is `combo_box.list`'s: fill, line, corners, shadow and padding. A property the list does not state comes from
  `menu.panel`, then from `popover.panel`. KDE's padding is -1 (K131), and `Margin` holds negative numbers: with the line's 1 px
  the rows start at the outer edge, and as egui paints the frame under its contents, a highlight lies over the line.
- *Size:* egui makes the list as wide as the field by itself. The `Role::ComboBox` cell writes `spacing.combo_height`, which
  `ComboBox` reads as the list's greatest height, as `combo_box.max_rows` (10) times the height of a row; unstated, egui's 200. A row's text stands at
  `combo_box.row_padding` from the row's outer edge (K132: 6 above and below, 3 at the sides, so a row of 30), and the row has no
  margin; unstated, the padding is `list.row`'s own.
- Where `combo_box.list` or `combo_box.item` is stated, a row is drawn by `combo_box::row(ui, selected, atoms)`:
  `combo_box.item` at `HOVER` for the current row, with `PRESSED` while it is pressed, a property it does not state from
  `list.highlight(HOVER)` and `list.row`, the text `list.item_label` in every state (K132, K143). KDE knows one current row: the
  one the pointer was on last, the chosen one until then; `row` keeps it for the open list. A stock `selectable_value` row takes
  the cell's hovered look and the chosen row's fill; the README names `row`. Where neither is stated the rows stay as today.

**Item (assembled), in the widgets crate:**

```rust
pub mod menu {
    pub struct Item<'a> { /* .. */ }      // impl egui::Widget
    impl<'a> Item<'a> {
        pub fn new(atoms: impl egui::IntoAtoms<'a>) -> Self;
        pub fn icon(self, icon: egui::Image<'a>) -> Self;
        pub fn icon_selected(self, icon: egui::Image<'a>) -> Self;   // drawn where the label takes another colour than at rest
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
    pub fn section(ui: &mut egui::Ui, text: &str) -> egui::Response;
}
// beside it, in `combo_box`:
pub fn row<'a>(ui: &mut egui::Ui, selected: bool, atoms: impl egui::IntoAtoms<'a>) -> egui::Response;
```

- `Item` reads `menu.item`, `menu.item_label`, `menu.shortcut` and `menu.icon` at rest, hovered, pressed and disabled,
  `menu.icon_text_gap`, and the item's left and right padding apart. Its frame is ours, so the two paddings are the two
  sides of `Frame::inner_margin`. A focused item without a press keeps the hover look; only a press shows the pressed one.
  Its accessibility role is `MenuItem`, with `checked` `MenuItemCheckBox`, with `chosen` `MenuItemRadio`.
- *A checkable item* (`menu.check_style`): for `Indicator` it draws the whole box of `checkbox.indicator`, or the circle and dot of
  `radio`, with their hover line on a hovered item, empty where unchecked (K40). The
  indicator is asked with the item's own `HOVER`, `PRESSED` and `DISABLED` and with `CHECKED` where checked, and changes at once
  (Breeze's `drawMenuItemControl` passes the item's flags and no animation). For `Mark` it draws `marks.check` alone, where
  checked. In every item of a menu that has a checkable one, the indicator's place is `menu.check_column`'s first number from the item's
  leading edge, whatever the item's padding is, and icon and text move by its second (K41: 6 and 19). An item cannot see the
  later ones, so the menu keeps in its data whether the last pass had one. A popup's first pass is its invisible sizing
  pass, so the first one seen is right.
- `SubMenu` draws the same row with the arrow (E12's `marks::shape`) as an `Atom::paint`, in `menu.submenu_arrow`'s size, stroke, colour
  and opacity (K43), and hands the response to egui's own `containers::menu::SubMenu::show`. An open submenu's row shows `OPEN`,
  else `HOVER`. egui opens it as soon as the pointer is on the row. Ours calls `show` for a hover only after
  `timings.menu_hover_open_ms` (K83: 150), at once for a click, a key, or a submenu that is open.
- *The submenu's place* (`menu.submenu_offset`, K84 and K85: `[-4, -4]`). The first number is `MenuConfig::submenu_gap`, which egui
  counts from the menu's edge. For the second egui lifts the submenu by half its frame's margins, 4 under KDE, so it is right there by
  itself. Where the stated number differs, `SubMenu` moves `Response::interact_rect` of the response it hands over by the
  difference, as egui anchors the submenu to it. Unstated: egui's 2 points.
- `BarTitle` is egui's `MenuButton` in a scope prepared from `menu_bar.item`. It knows that its menu is open before it is
  drawn: `Popup::is_id_open` with the id `Popup::default_response_id` gives for the last pass's response.
- `separator` is egui's `Separator::spacing`, with `menu.separator`'s line, its margin above and below (K87: 2 and 2) and its inset
  at both ends (K86: 4).
- `section` is a heading inside a menu (K89): the text in `menu.section_label`, from the separator's inset on, and
  `menu.separator`'s line after it to the other inset. Unstated, it is the weak text of `Ui::weak` before the same line.

**Tooltip and other containers.** `pub fn native_tooltip<'a>(response: &egui::Response) -> egui::Tooltip<'a>` in the
connector: egui's `Tooltip::for_widget` with `popup.frame(Surface::Tooltip)` and `popup.style(Role::Tooltip)`, opened by
`Popup::open` where the widget is enabled, `Tooltip::should_show_tooltip` allows it and the times below do. The base style's
`interaction.tooltip_grace_time` is `timings.tooltip_reshow_ms`, written in this unit, so that egui's own window contains ours. A new sealed trait
for `egui::Response` has `on_native_hover_text(self, text)`. `Window` takes `native_frame(Surface::Window)` as today; `Modal`
gets E16's `Dialog`.

- *The next tooltip.* egui shows it at once within `tooltip_grace_time`. Ours waits `timings.tooltip_reshow_delay_ms` (K82: 20 ms)
  after the pointer's last movement (`PointerState::time_since_last_movement`), and asks for a repaint then
  (`Context::request_repaint_after_secs`). All these functions are public. The 2000 ms of `tooltip_reshow_ms` count from the
  moment the last tooltip was shown (K98); egui counts from the last pass that showed it. So `native_tooltip` keeps that moment, and
  after the 2000 ms waits the whole `tooltip_show_ms`.
- *How long it stays:* after `timings.tooltip_hide_ms` (K82) it closes, until the pointer has left the widget;
  `on_native_hover_text` adds `timings.tooltip_hide_per_char` for its text (40 ms for each character over 100). Unstated: no
  closing by time, no lingering, egui's delay and grace. When the pointer leaves
  earlier it stays `timings.tooltip_linger_ms` longer (K98: 300); a click, the wheel or a change of focus closes it at once. egui
  allows one tooltip in a layer, the first. So the next widget, once its 20 ms are over, says so in the same record, the lingering
  tooltip closes, and the new one opens in the pass after.
- *`tooltip.glides`* (K97: it jumps) needs nothing: egui gives each widget's tooltip its place at once and moves none. A theme that
  stated `Some(true)` would not be obeyed; none does.

*Decided:* stock `on_hover_text`, `Window` and `Modal` stay on egui's one popup style. They all read the context's style, and
egui tells no one which container asks. The README says which call to use instead of calling it a limit.

*Tests:* each state's fill, outline, label and shortcut colour from the shapes of one pass, for `kde-breeze` light and dark; a
row with 8 and 20 px of padding ends 20 px from the edge; arrow keys never show the pressed fill; a title is `OPEN` in the
pass its menu shows; a menu's frame equals `menu.panel`, a list's `combo_box.list`, and without one `menu.panel`; in a list one row is
highlighted, not two, and over the line, the row the pointer left stays the current one, and a newly opened list shows the
chosen one; a list of twelve rows shows ten; the submenu's rectangle 4 px inside its menu, its first row
level with the item; the tooltip equals `tooltip.panel`; with a clock set by hand a second tooltip is closed at 19 ms, open in the pass
after 20, and after the window only at 700; a left tooltip is open at 299 ms and closed at 300, and closed by a click; a text of 300 characters stays 18 s, one of 100 stays 10 s; role and state of each
kind of item; a hovered checked item's box is `checkbox.indicator(HOVER | CHECKED)`. A menu of three items, the last checkable, has all three texts in one column. *Waits for:* E4 (the helper
for the look of a pass), E5, E9, E12; the core's `tooltip_hide_per_char` for that clause alone. **L**

*As built (checked 2026-12-28, `496a39f72`):* the drop-down's open rows take `combo_box.item` and
`combo_box.item_label` alone, with no `list.row`, `list.highlight` or `list.item_label` under them; a property the item
leaves unstated is egui's own (`dde7f7d3d`, 2026-12-28, K862). At `496a39f72` the list's rows stood with no gap
between them under every preset, padded by `combo_box.row_padding` or else `list.row`'s, so the list changed under the
presets that state neither `combo_box.list` nor `combo_box.item` (rows of the text line alone under windows-11): a
must-fix of the regression review of 2026-12-28 (item 1), open at `496a39f72`. Fixed after it (`444d608b8`,
`0912dff6a`, round M3): the list takes `Role::ComboBoxList` only where the theme states `combo_box.list` or
`combo_box.item`, and elsewhere the drop-down's role, as in v0.8.2 (rows at least the field's height, padded as the
field, the base style's gap and popup frame); `combo_box::list_role`, public, gives that role. Exceptions 189, 196, 203, 209, 221, 227 and 236
are `[error 0.8.4]`: KDE's room round a menu separator is built (`180baafd2`) and the kde-breeze keys go at the
close-out capture (189, retagged 2026-12-27, older than 0.8.3).

## E4 — Buttons that are on

*Ends:* backlog 2214 (egui's part); limits L83, L93.

Still true: egui's default `ButtonStyle` writes `selection.*` over every state of a selected button. The outline does follow
the state there, so the fill and the label are what is lost, and the checked tool button's own outline.

*Built, prepared:* `button::Button` in the widgets crate, with `new(atoms)`, `kind(ButtonKind)`, `selected(bool)`,
`enabled(bool)`, `small()`, `min_size(Vec2)` and `image_tint_follows_icon_color(bool)`; `#[non_exhaustive] pub enum ButtonKind
{ Push, Default, Primary, Flat, Tool }`.
It reads `button.body`, `.label` and `.icon`, or `toolbar.button`, `.button_label` and `.button_icon`, at the state asked, with
`CHECKED` where selected. A focus that followed a key asks `FOCUS_VISIBLE`, any other `FOCUSED`; the connector's new
`focus_by_key(ctx, id)` gives the plugin's answer, the one the ring is drawn by. A disabled button opens the `Disabled` cell and
is faded by egui, the crate's default. It writes them into the scope's `widgets.*` and `selection`. `Button::selected` is still called, so a
screen reader hears the state. `toolbar_button_checked` stays for applications that use it. The helper that finds the look of a
pass is built here; E3 and E19 use it.

- A tool button takes `Button::sense(Sense::CLICK)` where `toolbar.button_takes_focus` is `Some(false)`. `Sense::CLICK`
  without `FOCUSABLE` is egui's own way to leave the Tab order.
- An image in the button takes the state's icon colour as its tint where the application says it has one colour
  (`image_tint_follows_icon_color(true)`, off by default, as egui's own `image_tint_follows_text_color`) and the image has
  no tint of its own.
- The box of the whole label, all its lines together, is made even each way where `button.even_label_box` is `true` (K180); its
  lines lie `TextStyle::line_gap` apart (K175), as those of every label our widgets lay. From right to left the contents stand in
  the other order, the first at the right (K246).

*Tests:* push and tool button, on and off, at rest, hovered, pressed, focused and disabled, against the preset; Tab skips a tool
button under `kde-breeze` and stops on it where nothing is stated. *Waits for:* E9. **M**

*As built (checked 2026-12-28, `496a39f72`):* open at `496a39f72`, found by the merge's gate (round M1):
`the_basic_tool_buttons_are_one_size` (E4b, `3464e8407`) fails in the build without default features: under adwaita
the showcase's Copy, Paste, Delete and Save are 43 x 28 and the widgets crate's Edit button 64 x 34. Decided after it
(`812639a67`, round M2): where the theme states `toolbar.text_button_as_push_button` (adwaita, GN-51), a tool button
showing its label alone is drawn as a push button, at the push button's least size (64 x 34 under adwaita), on the
Basic page and in the chrome's tool bar, with a test of that form under adwaita.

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
- `pub fn ticks(self, values: impl IntoIterator<Item = f64>, side: TickSide) -> Self` on both, with
  `#[non_exhaustive] pub enum TickSide { Above, Below, Both }`: for an upright slider left, right and both. Which side is the
  application's choice, as in Qt; without the call there is no mark.
- A mark is `slider.tick_length` long, in `slider.tick`'s fill, as wide as `slider.tick`'s least width, else one point. It stands
  at the handle's centre for its value, as far from the rail as `slider.tick`'s margin says (K130: 1 on the side facing the groove, 0 on the far side; written for marks below or right of it and mirrored for the other side), else at the rail's edge. A
  passed mark, up to and with the value, asks `slider.tick` with `CHECKED` (K129: the accent; the others a separator's grey, all of them
  when disabled); in a range slider the passed ones are those from the low to the high value. Where the theme states no fill there is no
  mark. A value outside the range or not finite is left out. Each side that has marks makes the slider taller by what they reach beyond
  the handle (K130: 3).

*From right to left* (K246) both sliders are mirrored: the lowest value, the fill and the passed marks begin at the right, the
label is at the left, Right lowers and Left raises; an upright slider stays as it is.

*Decided:* our own range slider, assembled, not egui's overlaid, because `slider_core::paint_handle` takes the fill at rest from
the rail's slot, and an opaque handle painted over it would still show egui's outline at its edge. Each handle is a response of
its own, so Tab and a screen reader reach both. *Tests:* both handles' fill and outline by state; handles do not cross; keys
and `SetValue` per handle; a mark for each value, at the handle's centre and 1 px from the rail (K130's margin), on each side; passed and other marks, enabled and
disabled. *Waits for:* E9. **M**

*As built (checked 2026-12-28, `496a39f72`):* a mark stands only where `slider.tick` states its width: where it
states none, no mark is drawn, not one of one point (`09ad2757b`, 2026-12-28).

## E7 — Tables: frame, header, rows

*Ends:* backlog 2530 (egui's part), 2650, 2655; limits L75, L76, L77, L78, L79, L80.

**Stripes and grid (setting):** the `Role::List` cell writes `visuals.table.striped` from `list.alternate_rows`, and
`row_stroke` and `column_stroke` from `list.grid_shown` with `grid_color`. `None` leaves them as today.

**The table of ours** is a layer over `egui_extras::TableBuilder`, in the widgets crate, behind a new feature `tables`
(dependency `egui_extras` 0.38.0, re-exported, off by default):

```rust
pub mod table {
    pub struct Table<'a> { /* .. */ }
    impl<'a> Table<'a> {
        pub fn new(ui: &'a mut egui::Ui) -> Self;
        pub fn focused(self, focused: bool) -> Self;
        pub fn striped(self, striped: bool) -> Self;
        pub fn backdrop(self, backdrop: egui::Color32) -> Self;
        pub fn show<R>(self, add: impl FnOnce(egui_extras::TableBuilder<'_>, &Look) -> R) -> R;
    }
    #[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Sort { Ascending, Descending }
    impl Look {
        /// The inner height of a body row, for `TableBody::row` and `rows`.
        pub fn row_height(&self) -> f32;
        /// The inner height of the header, for `TableBuilder::header`.
        pub fn header_height(&self) -> f32;
        /// How much taller than stated the header is drawn (egui_extras' one cell margin).
        pub fn header_overrun(&self) -> f32;
        /// The room inside the frame and its padding that the columns share.
        pub fn width(&self) -> f32;
        /// The inner width `title` takes for `text`, for `Column::at_least`.
        pub fn title_width(&self, text: &str, sorted: Option<Sort>) -> f32;
        pub fn title(&self, row: &mut egui_extras::TableRow<'_, '_>, text: &str, sorted: Option<Sort>)
            -> egui::Response;
        /// Called once, before the first row.
        pub fn body(&self, body: &mut egui_extras::TableBody<'_>) -> Rows<'_>;
    }
    impl Rows<'_> {
        pub fn row(&self, row: egui_extras::TableRow<'_, '_>, selected: bool,
                   add: impl FnOnce(&mut egui_extras::TableRow<'_, '_>)) -> egui::Response;
    }
}
```

- *Frame:* one `Frame` from `list.container(NONE)` (`FOCUSED` with `focused(true)`) round table and scroll bar, its
  padding between the line and the table; `visuals.table.corner_radius` is its inner radius, less that padding, the top
  right corner square while the vertical bar stands beside the header.
- *The four corners of a scrolled table:* after the body, each corner outside the arc is filled with what lies behind the
  frame (`UiStack::bg_color` of the caller, or `.backdrop(Color32)`), the part's outer shadow layers drawn there again,
  and the frame's line is stroked once, over it. The band goes.
- *Title:* `list.header_label`'s font (E2's method) and colour; a hovered or pressed section's `list.header` fill; the line between
  two titles in `list.header_separator`, on the last column of the title it ends, from the header's top to the line under the
  header: in the column line's gap where there is one, else on the last `separator.width` of that title's cell; none
  before the first title or after the last, with the grid shown or not. The title lays its content by `list.header`'s own
  padding, counted from the cell's outer edge on all four sides, so a header padded otherwise than the rows is drawn as
  stated. With `sorted` it gets `marks.arrow` in the combo box chevron's size and stroke, in `list.sort_arrow`'s colour
  where the theme states one, else the title's: up for an ascending sort where `list.ascending_arrow_up` is `Some(true)`
  (K47), down where it is `Some(false)`, the descending one the other way. Where it is unstated no arrow is drawn, as
  egui's header has none and no source says which way it points; the sort is reported to AccessKit in every case.
- *Row:* egui_extras paints a cell's stripe, hover and selection when the cell is added (`StripLayout::add`), over anything reserved
  before the row. So in our table all three fills are transparent, and `row` draws them itself. `body` keeps a clone of
  the body's painter (`TableBody::ui_mut`), so `row` reserves one shape (`Shape::Noop`) before the first cell, under no cell's clip
  rectangle, and fills it after the last, when `TableRow::response` is known: first the stripe, in the caller's
  `table_stripe_fill`, then `list.row` and `list.highlight` with its margin, corners and outline, at `HOVER`, `PRESSED`, `SELECTED`
  and, where `focused(false)`, `UNFOCUSED_VIEW`. It reports itself to AccessKit as a row with its chosen state, on the first
  cell's node, the only one egui_extras lets it reach; the README names that limit.
- *Heights:* `row_height` is `list.row`'s least height of a table less the cell margin above and below and the row line
  (K152: 30, of which the line is 1), `header_height` the header's stated height less the margin and the line under the
  header, else its line box with its own padding less the margin, the line drawn below that (kde.md B22: 6 + 18 + 5 and
  the line 1); each at least 0, and `header_overrun` says by how much a header stated shorter than the margin and its
  line is drawn taller. The showcase's `TableRows` goes.
- *Which rows are striped:* the body's second, fourth and so on (an odd `TableRow::index`), with a header or
  without, as Qt's views alternate (qtableview.cpp `QTableView::paintEvent`: `alternateBase = (top & 1) &&
  alternate`; the header is no row there). A stock egui_extras table counts its header as row 0 and so stripes the
  first body row; the README says so. `Table::striped` overrides the style for one table, in place of
  `TableBuilder::striped`, which shows nothing here.
- *The line under the header* gets the header's fill painted under it. Where the title draws the line between two
  titles, the column line is kept out of the header (transparent there) and given back to the body.
- *A resize line* takes `splitter.handle`'s colours. egui_extras draws these lines after the body, from `widgets.hovered.fg_stroke`
  and `active.fg_stroke` of the table's `Ui`, and the cells inherit that `Ui`. So `show` sets the two there, and `body` gives the caller's back
  to the body's own `Ui`. `title` does the same in its cell. A header cell an application fills without `title` keeps the splitter's
  colours for a widget under the pointer; the README says so.

*Decided:* a layer, not a table of our own, because widths, resizing, scrolling and virtual rows are egui_extras' and right. `body`
returns `Rows`, so that no row can be drawn without it.
*Tests:* the pixels of the four corners, at rest and half scrolled; every row and section state; a selected and a hovered odd row in a
striped table show their fill; a highlight across clipped columns is whole; a hovered button in a cell has the caller's text colour and the
resize line the splitter's; a selected row of an unfocused view; stripes and grid for `Some(true)`, `Some(false)`, `None`. The showcase's Data,
Basic and Theme Map pages use it. *Waits for:* E2, E8, E9, E12. **L**

*As built (checked 2026-12-28, `496a39f72`):* the column line and the line under the header take their widths from
`list.grid_width` (a later datum) and the bottom side of `list.header(NONE)`'s stroke, not `separator.thickness`; under
a preset that states neither (all but kde-breeze) they are egui_extras' own, no line, where 0.8.2 drew them in
`list.grid_color`, and the resize line is egui's own (the regression review of 2026-12-28, item 4). 2650 and 2655 are
`[toolkit]` (triage of 2026-12-27): egui_extras' own outline still leaves the scroll bar outside and `TableBuilder` has
no `scroll_bar_rect`; the widgets crate's `table::Table` is the way round.

## E8 — Lines on one side; the side panel's width

*Ends:* limits L61.

Still true, and sharper once B19 and S2 are in: a bar with one line alone does not reduce (`Stroke::prevailing`), so `panel_edge`
would lose the line it draws today. *Built:*

- `pub fn edge_strokes_of(part: &PartStyle) -> [Option<egui::Stroke>; 4]` (top, right, bottom, left) and
  `pub fn paint_edges(painter: &egui::Painter, rect: egui::Rect, part: &PartStyle)`, which fills one thin rectangle per stated
  side, inside the box whatever its `align`, which says where the fill ends (`pub fn fill_insets_of(part: &PartStyle) -> [f32; 4]`).
  A connector draws the fill first, on the box inset by 0, half or the whole line's width with its corners' radii less by the
  same, then the line over it; where a toolkit's own widget draws the part, the contract's border colour, and the limit is
  recorded (design run 13, 2026-12-16).
- `panel_edge` reads the one side stated. egui paints a panel's line on the edge that faces the content, which is the side
  B19 states for a bar at the bottom and S2 for a side bar.
- A field and any other box of ours draws its sides with `paint_edges`. Frames egui draws get theirs in E10.
- *Width of a side panel* (`sidebar.width`, K116: 300): egui's panel takes it from the application,
  `Panel::default_size`. The showcase passes the theme's, and the README's example does.

*Tests:* one side at a time, 1 and 2 px, on a panel and a field; the other three sides have no line; the showcase's side panel opens
300 wide. *Waits for:* nothing. **S**

*As built (checked 2026-12-28, `496a39f72`):* 0.8.3 draws some sides (`5966b9d68`); every other per-side stroke keeps
egui's own and is noted `Unmapped`, as at v0.8.2: L61 is `[error 0.8.4]` (retagged 2026-12-27).

## E9 — The window in the background

*Ends:* backlog 604 (egui's part), and with it B17, D41 and the last sentence of backlog 1999.

Today the atlas reads the inactive theme for one fill, `Surface::WindowTitleBar`. *Built:* the atlas compiles the four
themes it is given, not two. The plugin's `input_hook` sees `RawInput::focused` of each viewport before egui builds its root `Ui`, and
sets the base styles of the active or the inactive pair (`Context::set_style_of`); `output_hook` puts the outer
window's back after a nested one. Where the two themes are equal, one compilation serves both.

- **Only our own style is replaced.** Between installs the context's style belongs to the application. The plugin remembers, per scheme,
  the `Arc` that `install`, the text size cap or a swap set last, and swaps only where `Context::style_of` still
  returns that one (`Arc::ptr_eq`). A style the application changed stays, in both states. What an application wants in every state
  belongs in `Builder::style_patch`, which runs on all four; the README says so.
- **Each swap goes through `carry_name_keys` and `capped`,** as an install does. `TextStyle::resolve` panics on a missing key.
- `install` of the atlas that is installed already restores the pair of the window whose pass runs.
- **Who follows the window:** `native_scope`, `native_set_style`, `native_frame`, the free functions `role_modifier` and
  `menu_bar_modifier`, and the widgets crate. They have a context and ask
  `pub fn resolved(&self, ctx: &egui::Context) -> Option<&ResolvedTheme>` on `ThemeAtlas`, or its like for styles.
  `ThemeAtlas::role_modifier`, `menu_bar_modifier`, `surface_frame` and `resolved_for` receive only an `egui::Theme` and keep meaning
  the active window. The focus ring and an icon's load colour stay the active pair's: no ring is drawn in a window without the
  focus, and KDE colours icons from the application's palette. The showcase asks `resolved` in place of its own rule.
- **Maximized, tiled and full-screen windows** (K105 to K107) ask nothing of this connector. The frame of an application's window is
  KWin's, and egui's own `Window` inside it is never maximized. An application that draws its window's frame itself reads
  `window.frame` with its state from the theme.

*Decided:* by the window's own focus, not by an argument at each call, because no application would pass it.
*Tests:* tool bar, default button and selection in a focused and an unfocused viewport, and with one of each in one pass; a
`TextStyle::Name` key resolves before, during and after a loss of focus, set before the install and after it; a spacing the application
changed survives both; a size above the cap stays lowered; no style is set where the state did not change. *Waits for:* E1. **M**

## E10 — Shadows; lines on one side of a frame

*Ends:* backlog 5936 (egui's part), 2254 (egui's part, D31); limits L65, L176 (shadows).

*What egui has:* `epaint::Shadow` holds whole points and one layer, and `tessellate_rect` draws its blur as a straight ramp,
never wider than the box's shorter side. It paints the whole box under the part. So no list of them meets §4.

*Built,* in the connector:

```rust
pub fn shadow_shape(rect: egui::Rect, corners: [f32; 4], layers: &[ShadowLayer], inset: bool, under: Under)
    -> egui::Shape;

/// What a part's shadows are drawn with besides their layers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Under {
    /// Physical pixels per point: `FullOutput::pixels_per_point` in the plugin, `Ui::pixels_per_point` in a widget.
    pub pixels_per_point: f32,
    /// The width of epaint's soft edge in physical pixels (`TessellationOptions::feathering_size_in_pixels`);
    /// 0 where it is off.
    pub feather: f32,
    /// The alpha of what the part draws over its own edge: the fill's, under a stroke `1 − (1 − f)(1 − s)`,
    /// 0 with neither.
    pub cover: f32,
    /// Where, in points, the shadows can be seen: `Ui::clip_rect` in a widget, `ClippedShape::clip_rect` in the
    /// plugin; `Rect::EVERYTHING` for all of them.
    pub clip: egui::Rect,
}
```

A box whose layers reach past `clip` draws only the cells inside it (a pixel wider on each side), each as the whole
box's mesh draws it, and one whose layers reach nowhere into it draws nothing: without it a box larger than any
screen (a hostile theme's knob, `f32::MAX` across) computed cells along its whole outline and never ended. Its key in
the cache then holds the clip's place; a box inside its clip is drawn and kept whole.

`corners` are top left, top right, bottom right, bottom left, as `CornerRadius::PerCorner` lists them. `inset`
picks the inner layers, which are painted over the fill, or the outer ones, painted under it.

- **An outset layer is a mesh of our own** (`Shape::Mesh`, coloured vertices). Its inner ring is the part's outline grown by half
  of epaint's soft edge, the next rings lie outside it, out to three sigma beyond the shadow's own box (the part moved by the
  offset and grown by the spread), not beyond the part. So no pixel inside the part is painted. Rings are for a sigma of two
  physical pixels and more, the range T2 measured. Each vertex has the colour the
  Gaussian's formula gives at its place: along one axis in closed form, across the rounded corners summed. The rings stand
  0.09 sigma apart: T2 measured 0.18 sigma at up to 1.12/255 (the mesh alone 0.26 to 0.39 steps off, the vertices' and the
  pixel's 8 bits adding the rest) and 0.09 sigma at most 0.97/255 (O2). Along the straight sides the vertices may stand
  farther apart than the rings, as the colour does not change along them. A negative spread (K3: -2, K6:
  -3) and a fractional offset (K8: 0.71) need nothing more, as only the formula changes. A part's layers are one mesh, each
  vertex and cell holding them laid over each other, so a pixel is rounded to 8 bits once, as Breeze's shadow is one composited
  image: drawn and rounded layer by layer, K1, K6, K13 and K14 were 1.02 to 1.61 steps off (measured).
- **A layer whose sigma is under two physical pixels,** one without blur among them (K7, K8, K14, K31), is drawn in cells:
  flat quads on whole physical pixels, each holding the formula's mean over its pixel, equal neighbours of a row joined. A cell
  is read at its pixel's centre, so it is the formula's value but for its 8 bits. epaint's soft edge is not used for it: a ramp
  along the edge's normal is 0.043 of the layer's contrast off the pixel's mean where the edge runs at 45 degrees (computed: 1.4
  steps for K7 and K8).
- **The pixels the part's own edge crosses** (their centre less than half the soft edge from the outline) are cells for every
  layer: one cell holds the outset layers laid over each other, its alpha times `(1 − c) / (1 − c·O)`, where `c` is the share
  epaint's soft edge gives the part at that centre and `O` is `Under::cover`. With the part drawn over it, the pixel holds the
  part and the shadow mixed by `c`. An inner layer leaves these pixels clear.
- **An inner layer** is the same mesh, inwards. Meshes are kept in a cache of the thread's, by
  size, corners, layers and `Under`, the least recently used dropped beyond 8 MiB (the iced lane's bound), so a still window
  computes none.
- **Our widgets** paint it under themselves: button, drop-down, the handles of slider and switch, and the expander here (the
  card is a frame, `Surface::Card`, and gets its layers from the plugin); a widget of a later unit (table, segmented control,
  dialog) when it is built. A part's layers are drawn in the states they are stated in (K7: none flat, pressed, checked, disabled
  or in a background window; K8: none on a pressed handle; K31: none on a pressed or disabled segment). An inner layer of a part
  whose label egui draws in the same call (button, drop-down, the expander's header) cannot lie between fill and label: it is not
  drawn and is noted `Unmapped`; on a handle and on a frame it is drawn. No bundled preset states one.
- **Frames egui draws** (`Window`, `Modal`, `Popup`, `Tooltip`, menus, lists) carry one `epaint::Shadow`. `Frame::paint` writes it as
  `Shape::Vec([shadow, box])`, but writes the box alone where the shadow is `Shadow::NONE`. So no frame and no style of the
  atlas has `NONE`:
  - where layers are stated, the carrier is the list's first outset layer as `epaint::Shadow` holds it, in whole points and with
    a spread not below 0. It is never the picture itself, and no note is given for what it cannot hold, since the plugin draws the
    list. Where two parts of one theme would get the same carrier and differ in their layers or in their sides' lines, the later
    one's `blur` is one more, until it is its own;
  - where the theme states that there is none, or states nothing and egui's own frame has none, the carrier is transparent with an
    `offset` that is not zero. It paints nothing, and a frame's margins do not count a shadow (`Frame::total_margin`). Its offset is
    `[n, t]`: `n`, from 1, the part's number in a list of the connector's own, `t` the compiled theme's, so the plugin knows whose
    box it is and of which theme. Neither is a platform's value.
- **The plugin's `output_hook`,** which gets `FullOutput::shapes`, finds exactly that pair, the first being the carrier's own rectangle
  for the second. It puts our layers in the carrier's place where some are stated, and paints `paint_edges`' sides over the box where
  the part states a line on single sides and every corner between two sides whose lines differ is square: such a frame has no
  stroke of egui's, and its inner margin holds each side's line besides the padding, as a field's does (E8). A round corner
  between two differing sides stays `Unmapped`, as in the other two connectors. A stated carrier is sought in the pass's theme
  first, then in the other three, since `surface_frame` keeps meaning the active window (E9); a transparent one names its
  theme. Both are faded as the pair is: by the carrier's opacity, or where that is transparent by the
  box's fill against the recipe's. Where the pair is not found, the carrier is what shows. A frame an application builds
  itself calls `paint_edges`.
- The cells `Role::Menu` and `Role::ComboBoxList` write their own panel's carrier into `visuals.popup_shadow`, which
  `Frame::popup` reads.

*Decided:* the plugin, not a frame function of ours, because `Window`, `Popup` and `Tooltip` take only an `egui::Frame`, and a stock
container should have the right shadow too. *Stays:* where a theme states no shadow (`SHADOWS` not set), egui's own; where the bit is set
and there is no list, none is drawn.

*Tests:* §4's test on the mesh. It runs at 1, 1.25 and 2 pixels per point. The pixels the part's edge crosses are within one
step of the mix above, under an opaque stroke without a fill and under a translucent fill. It is read back on the CPU: the triangles interpolated at each pixel's centre in 8 bits, as
egui's renderers do. (eframe dithers by default, so a window's pixels differ by one more step.) Then: the carrier is replaced in a
window, a menu, a tooltip and a list, at rest and half faded, and in a nested viewport; a frame without a shadow gets its one line, half
faded too, and the transparent carrier changes no pixel and no size; a frame of the application's own with another shadow is left
alone. *Waits for:* E4, E5, E6, E8; O1 and O2 first. **L**

## E11 — Focus ring round the indicator or handle

*Ends:* backlog 558, 5875; limits L67.

*Built:*

- **egui's own check box.** In a `Role::Checkbox` scope, where `checkbox.indicator` states a focus, the plugin rings the box egui painted
  and not the whole widget. A scope can hold a button or a field as well, and egui tells nobody in a release build what a widget is
  (`Context::register_widget_info` fills `WidgetRects::info` only with debug assertions and a debug option on). So the plugin looks at
  what was painted: among the layer's shapes (`Painter::for_each_shape`) the square `RectShape` of `spacing.icon_width` inside the
  focused widget's rectangle, centred on its height, the leftmost where several match (`Checkbox` draws it at the left from right to
  left too; a centred or justified layout moves it inward). Its rectangle and corners are the ring's. Where no such box was painted, the widget is ringed whole, as today.
- **Radio buttons:** a new `Role::Radio`, whose cell holds every value of `radio.*` that egui's radio button draws (fills, lines, the
  dot, the label, the sizes, the gap, the disabled opacity), so `RadioButton` reads none of them a second time, and whose ring is
  `radio.indicator`'s. There the plugin looks for the `CircleShape` in the same place. Our `RadioButton` and the README use the role.
- `register_focus_shape` still wins over both. Our sliders call it with the handle's rectangle; egui's own slider keeps its
  whole rectangle, since nobody can ask where its handle is.

*Decided:* a new role, not a field in the check box's cell, because the radio button has its own fills and marks too.
`Role` is `#[non_exhaustive]`. *Tests:* the ring's rectangle for check box, radio button, slider and both handles of a range,
under `kde-breeze`, from left to right and from right to left; a button, a link and a text field in a `Role::Checkbox` scope are ringed
whole; the whole row where no focus is stated on the part. *Waits for:* E6. **M**

## E12 — Marks and arrows

*Ends:* backlog 191, 821, 2445 (shape), 2478; exceptions 670, 965.

*Built* in the widgets crate: `marks::shape(ctx: &egui::Context, rect: egui::Rect, mark: &MarkShape, turn: f32, stroke: egui::Stroke)
-> Option<egui::Shape>`, `None` for a variant this version does not know (the toolkit's own mark then, noted); `turn` in radians,
clockwise on the screen, about the rect's centre; from `ResolvedTheme::marks`. `rect` is the square the mark's points count in, as large as the part's `IconStyle::size`; the stroke is its
`stroke_width` and colour.

- `Lines` becomes one stroke per list, made by `epaint::tessellator::Path` from our points and mitre normals, since epaint cuts a
  right angle at some turns (O7). epaint ends a line flat at its last point, so a square end (`round_ends` `false`, K36,
  K42) moves the first and last point out by half the pen, and a round one gets a filled circle. Its path asserts two points, so a
  list with fewer is left out and noted (`Note::Unmapped` at the mark's home, through `fills_unmapped`).
- `Boxes` becomes one `RectShape` each, without rounding to pixels.
- `arrow` points down. Right, left and up are the same points turned; right is mirrored where `context.direction` is
  right to left.
- `check_box::CheckBox::new(&mut bool, atoms)` with `indeterminate(bool)` and `enabled(bool)`. It is egui's `Checkbox`, overlaid:
  the mark's colour (`fg_stroke`) transparent, the label's colour given by `override_text_color`, and `marks.check` (K36) or
  `marks.mixed` (K37, three squares) painted over the box, in a square of `checkbox.checkmark`'s size (16, the box's own) with its stroke
  (2). Without marks it is egui's own.
- Our drop-down's chevron (`combo_box.chevron`, K44) and the expander's arrow take `marks.arrow` in their own `IconStyle` (K42: size
  10, stroke 1). Without one the drop-down keeps its chevron, and the expander draws the same chevron instead of `triangle()`, turned as
  today, since no preset's platform draws a triangle (backlog 821). The submenu's arrow is drawn in E3, the sorted title's in E7.
- *The expander from right to left* (`context.direction`): the header we lay out is mirrored, as
  KCollapsibleGroupBox's is (kcollapsiblegroupbox.cpp `paintEvent`; the arrow in `SE_CheckBoxIndicator`'s mirrored
  rectangle): the arrow at the leading end, the right (`arrow_side` `Trailing`: the left), the title beside it, and
  the closed arrow before the title points left, at the title; open it points down. The body keeps its indent at
  the left, as KCollapsibleGroupBox's contents margin does. Over egui's own `CollapsingHeader`, which does not
  mirror, the arrow keeps egui's turn, from right to down.
- *Not reached:* egui has no tree or spin box with an arrow (`DragValue` has none), so K46 has no place here. A stock
  `egui::ComboBox` takes ours through `ComboBox::icon`, a stock `SubMenuButton` through `from_button`.

*Tests:* the mark's points at 16 px against K36 and K37 and at 10 px against K42; a list of one point draws nothing and does not
panic; the arrow closed, half open, open, before and after the title; from right to left the arrow at
the header's right end with the title left of it, the closed arrow pointing left, and the body indented from the
left; sizes and strokes from the theme.
*Waits for:* E9; O7 first. **M**

*As built (checked 2026-12-28, `496a39f72`):* the expander's chevron (exceptions 965) is built (`c152cdb22`); its keys
stay until the close-out capture, the entry `[error 0.8.4]` (retagged 2026-12-27).

## E13 — Scroll bars

*Ends:* backlog 1999, 2521, 2589; limits L94, L96, L98 (hover fade).

Backlog 2521 is partly untrue: `ScrollArea` fades the handle to its hovered colour over `animation_time` (`Ui::delayed_highlight`).
The time is egui's 0.2 s instead of Breeze's. Splitters and panel lines use the same function.

*Built:*

- *Setting:* the `Role::Scrollbar` cell takes `animation_time` and `hover_highlight.easing` from `scrollbar.thumb`'s
  `transition` (K50: 100 ms, linear, which is `Easing::Linear`)
  and `hover_highlight.delay` from its `delay_ms`; a curve egui's `Easing` lacks keeps egui's own and is reported unmapped
  (Breeze's ten steps are one).
- *Layer:* `fn native_scroll<R>(&mut self, area: egui::ScrollArea, focused: bool, add: impl FnOnce(&mut egui::Ui) -> R) ->
  egui::containers::scroll_area::ScrollAreaOutput<R>` on the extension trait. It colours the handle egui painted: it finds the
  handle's `RectShape` in the layer after the area is shown and rewrites its fill and its pen (backlog 1999's S2) from
  `scrollbar.thumb` in the state it works out itself: the focused view's or not (`UNFOCUSED_VIEW`), the pointer on the bar off the
  handle (`HOVER_WITHIN`, S4), on the handle, pressed; the colours fade both ways by the part's `fades` (K199), else over its
  `transition` (K49). Where the shape is not found egui's own handle shows. The contents keep the caller's style. A `ScrollArea`
  shown without `native_scroll` keeps the cell's handle, the unfocused view's, with egui's own fade. A view that shows its
  `ScrollArea` itself, as egui_extras' table does, takes `ScrollBars::begin` and `ScrollBars::paint` round it. A press on a bar
  gives the view the focus (K212): `table::Table` does it itself, an application calls `scroll_bar_focuses_view`. Then `paint_edges` draws `scrollbar.track`'s line on the bar's inner side. The bar's rectangle is that of the response
  `ScrollArea` makes under `output.id.with(0_usize)` for the horizontal and `with(1_usize)` for the vertical bar; another integer
  type gives another id.
- *Setting:* `spacing.scroll.kinetic.rubber_band` from `layout.overscroll` (K80: none). Under reduced motion it is `false` and
  `kinetic.decay_time` is 0, beside `scroll_animation`. Otherwise the glide after a drag stays egui's: §2.6 counts
  it with the wheel as behaviour (K79), so that half of backlog 2589 is a wish, not an error.
- *Setting:* `spacing.scroll.fade.strength` is 0, egui's own way to switch it off, where `layout.scroll_edge_fade` is
  `Some(false)` (K91). Otherwise egui's 0.5 stays.
- *Layer: `layout.scroll_chaining`* (K127: the outer area takes over). egui's inner area leaves the wheel alone once it is at its
  end (`AxisPhysics::wheel` returns `false`), and the outer one takes it. But egui spreads one notch over several passes
  (`WheelState::after_events`), so the rest of the notch that met the inner end went to the outer area, where Qt uses the notch up
  inside (measured while building): `native_scroll` and `ScrollBars` keep the rest of a notch in the view it moved. Only with
  the rubber band on does a touch pad's run-out stay inside. egui has no switch for `Some(false)`, which is reported unmapped;
  no preset states it.
- *Limit:* from right to left the vertical bar stays at the right: `ScrollArea` has no option for the side. `[toolkit]`; the README
  and a limits row say so, and the track's line is drawn on the inner side.

*Decided:* the application says whether the view has the focus, since egui's focus belongs to widgets, not to views.
*Tests:* handle colour focused and not, hovered, half way through the fade; the line's rectangle in both directions; no
overshoot and no fade at the edge under `kde-breeze`; a wheel event at the inner end scrolls the outer area. *Waits for:* E8. **M**

## E14 — Segmented control and switch by state

*Ends:* backlog 177 and 3737 (egui's part); exception 843. Also K18 to K35 and D39, which no row names for this lane: our
`SegmentedControl` draws one frame with dividers, and reads no outline for a segment; our `Switch` reads no outline for the hovered
or focused track and thumb.

*Built* in `SegmentedControl`: where `segmented_control.segment_gap` is stated, each segment is a box of its own, that far from its
neighbour. KDE's -1 lets two neighbours share one line. Each reads `segmented_control.segment` at its state and
`GroupPosition`: fill (selected and pressed the pale grey, hovered as at rest), line, the outer corners only, padding on all sides,
shadow; the label its own colour. Segments with a hovered, pressed, selected or focused look are painted after the others, the
later of two on top (K25). `track` is drawn only where stated; KDE states none. A segment is at least as wide as high where
`segmented_control.segment_at_least_square` is `Some(true)` (K28). The focused segment's blue line is its whole focus look, so no ring is drawn round it (K33). Wrapped (`wrap()`), the rows stand egui's `item_spacing.y` apart, and a segment's place in
the group is its index in the whole control. Without a `segment_gap` the control is one frame with dividers, as before;
either form mirrors from right to left: the order, the outer corners and the arrow keys. Its segments hold text alone, so K29's icon has no place.

`Switch` reads the outlines of `switch.track` and `switch.thumb` at `HOVER` and `FOCUS_VISIBLE`.

*Tests:* places, widths and lines of three segments against K19, K26, K27 and K28, each state, selected beside hovered, right to
left; the other presets' control unchanged; the outline of each state of the switch. *Waits for:* E9, E10. **M**

## E15 — Caret, hinting, composed text

*Ends:* backlog 31 and 2552 (egui's part), 1649; limits L97, L98 (caret width, hinting); exception 174 (egui's part).

All settings. *Caret:* `visuals.text_cursor.stroke.width` from `caret.width` (K73: 1, egui's is 2).
*Hinting:* `typography.rendering.hinting` of `FontHinting::None` writes `visuals.text_options.font_hinting` `false`; `Slight`, `Medium` and
`Full` keep egui's own, as egui has one style of hinting: a `FontTweak::hinting_target` with `light`, or without `preserve_linear_metrics`,
draws every pixel of a word as the default target does (Hack and Ubuntu Light at 9, 10 and 13.5 pt, `e15_what_the_hinting_targets_draw` of
the connector's `tests/text_trials.rs`), and the letters stand by their unfitted advances under each. A limits row says so.

*Composed text* (K92 to K94), where `typography.composition_underline` is stated: under KDE one solid line in the text's own
colour, as thick as the font's underline, rounded, at least 1 px. egui draws two solid lines of 2 px in its caret's colour, the one outside the active part at half strength
(`visuals.ime_composition`). Both become `input.text`'s colour, and their width the `post` table's thickness of the face egui draws the field's
text in, at the field's text size, rounded in points and at least 1, which `skrifa` gives (`Metrics::underline`); a colour or a thickness the
theme states goes first. Unstated, egui's own stays. A kind of `None` draws no line. The wave, the line through and
the bold of K92's other kinds egui cannot draw, as its two strokes are all it has: its own stay and the kind is reported
unmapped. egui's `TextEdit` marks no misspelled word, so `colors.spelling_error` (K96) has no place here.

*Not possible by a setting:* text without antialiasing, and colour-fringe (LCD) text. egui-wgpu blends a pixel with one alpha
(`OneMinusSrcAlpha`), so three coverages cannot reach the screen. Both become `[toolkit]` entries after O5.
*Tests:* the style's fields for each stated value; the same pixels under each hinting but `None`; the two strokes for a face of known thickness; nothing written where
nothing is stated. *Waits for:* no unit. **S**

*As built (checked 2026-12-28, `496a39f72`):* O5 was tried (`e04fc0772`, 2026-12-26): text without antialiasing is
within reach of an application that rasterizes the face itself (a `GlyphRasterizer` with coverages of 0 and 255 alone),
LCD text is not, as egui's painters blend one alpha. No `[toolkit]` entry naming O5 was found in `docs/todo.md`.

## E16 — Motion and the dialog

*Ends:* backlog 2229 (egui's part), 3815, 5858; limits L73, L176 (motion), L218.

A spring is read at the linear progress times the duration (§2.5): egui 0.38's `easing` is `fn(f32) -> f32`.

- *Setting:* the base style's `animation_time` is `motion_tokens.fast`'s duration (K49: 100 ms): egui uses it for its controls, the
  hover fades and the scroll bars. A role cell takes its part's `transition` where stated. `interaction.tooltip_grace_time`
  is `timings.tooltip_reshow_ms` (K82), for stock tooltips; `native_tooltip` keeps the times itself (E3). E3 writes it.
- *Reduced motion:* `finish` runs after these values, so its 0 wins. Each fade of our widgets, the marks, a panel's appearing, the
  dialog's entrance and its scrim ask `accessibility().reduce_motion` too and show their end in the first pass. A preset that
  states no duration gives no 0 of its own, and a reader that reports `Reduced` leaves the durations as they are.
- *Our widgets* fade between two states' looks over the part's `transition`: button, drop-down, segment, handle and line of
  the slider, handle of the switch (K50, K54, K34). One fade per widget id on a clock of ours, not `animate_bool`
  (`motion.rs`: `Fade<T>` and `Blend`, the rules of the iced lane's `fade.rs`, written again here), as shared §2.5's "A
  change of state" says: from the look shown to the new state's look over the transition of the part queried with the new
  state, its `delay_ms` waited first; back to the look it left from where it stands, at the speed it came; several flags at
  once one change. The clock is `ctx.input(|i| i.time)`, with `ctx.request_repaint()` while a fade runs; the first call for an
  id stands at its target. 0 ms switches at once, as menu rows, bar titles, list rows and the progress bar's value do (K51,
  K55). egui's own widgets switch at once.
- *Indicators* (shared §2.5, "How a stated indicator transition is drawn"): over `checkbox.indicator`'s `transition` our
  `CheckBox` draws the check from unchecked along its line from its first point (K52), over the fraction `min(1, c * w)` of
  its length at opacity `c`, `w` `marks.check`'s stroke in logical pixels (2.002 under KDE), so whole from `c` = 0.4995
  (K178); from unchecked to partial the squares appear only at the end; partial to checked and back change at once; on
  unchecking the mark is gone at once while the fill fades out, its overlay inside the line (K178). Our `RadioButton`'s dot
  shrinks and fades together both ways, radius `3 * c` at opacity `c` (K53, K179). The hover line fades in over the same
  transition and is the resting line in the first pass the pointer is off; while the check fades with the pointer on the
  control it is `mix(unchecked line, hovered line, c)`, a hover fade still running keeping its own (K186). Our `Switch`:
  `switch.thumb`'s transition moves the thumb alone; the track is drawn in the unchecked look and the checked look's fill
  over it from the track's leading end to the thumb's far edge; the track's and the thumb's lines change at once (K190).
  What E12 and E14 built is fixed to this.
- *Curves:* linear, `QuadInOut` and the cubics are `emath::easing` functions; `QuartOut` is `1 - (1 - t)^4`; any other
  `Timing` is computed by us. One this crate does not know, or whose parameters draw no curve, changes the look at once and
  records `Note::Unmapped` at the transition's home (shared §2.5).
- *How a panel appears* (`transition` of `menu.panel`, `tooltip.panel`, `popover.panel`; K59, K60). `Area` fades every popup in over the
  context's `animation_time`, and `Popup` has no setting for it. With 100 ms egui's fade is ahead of KDE's at every moment (where another
  theme's would be faster, egui's stays), so the plugin only has to take away: in `on_end_pass` it multiplies the colours of the layer's shapes
  (`epaint::shape_transform::adjust_colors`) by the stated opacity over egui's, by the layer's age
  (`AreaState::last_became_visible_at`). `Order::Tooltip` is the tooltip; a menu or popover is known by the role our functions or
  `native_set_style` recorded in it. A popup without a record keeps egui's fade. The drop-down's list appears as the menu does.
- *How a popup vanishes* (`exit_transition` of `menu`, `tooltip`, `popover`, and `combo_box.list_exit_transition`; K59, K60).
  egui stops painting an `Area` in the pass it closes. Trial O9 first: in `on_end_pass` the plugin keeps a copy of the
  clipped shapes of every layer recorded for `Role::Menu`, `Role::Popover`, `Role::ComboBoxList` and the tooltip order
  (`PaintList::all_entries`); a layer recorded in the last pass and not in this one starts its exit: its kept shapes are
  added to the same `LayerId`, each with its own clip, every colour times `1 - eased(exit, t)` (`adjust_colors`), and a repaint
  is asked until the end. It is a picture and takes no input, as KWin's is. A tooltip layer that closes in a pass in which
  another tooltip layer is recorded does not fade (K97: it jumps). If the trial fails, README *Limits* says, `[toolkit]`, that
  egui removes a closed menu, tooltip, popover and list in the same pass while KDE fades them out (600 ms; the popover
  200 ms), with what was tried, and the dialog's exit stays.
- *Dialog:* in the widgets crate `dialog::Dialog::new(id)`, with `title(text)` and
  `show(ctx, body: impl FnOnce(&mut Ui) -> R, footer: impl FnOnce(&mut Ui) -> F)`, returning egui's `ModalResponse<(R, F)>`. It is `Modal` with
  `Area::fade_in(false)`, `colors.scrim` as `Modal::backdrop_color` (K63) and `dialog.panel`'s frame (K135) without its padding. Inside it the
  title has `dialog.header_padding`, the body `dialog.panel`'s padding and the footer `dialog.footer_padding` (K136: 8 each), the title in
  `dialog.title`; above a footer the body's lower padding is not applied. Where the theme does not state both the header's and the
  footer's, one `panel.padding` goes round the whole dialog, as today. The body is a vertical `ScrollArea` between the two, as
  high as the window leaves room. With `dialog.close_button` `Some(true)` (K136) and an `on_close` the title's line ends in E4's flat tool button with
  the icon of the window's close role. While it scrolls (`ScrollAreaOutput::content_size` higher than `inner_rect`), `dialog.area_line` is drawn under
  the header and above the footer, over the whole width (K136); unstated, no line. `dialog.placement` sets the area's anchor: `Centered` (K65) is egui's own.
  `dialog.entrance`, `entrance_distance` and `entrance_transition` (K62: 36 px up, 200 ms) set
  movement and opacity; the scrim fades over the same time. For a stock `Window`, `native_entrance(&mut self)` on the
  extension trait, the first statement in its closure. `ScaleFade` with a stated transition is drawn as `Fade`: the model
  states no scale to start from (README *Limits*).
- *Leaving* (K62, K189): `Dialog::open(bool)`, called every pass as `egui::Window::open` is. While `open` is false and
  `dialog.exit_transition` runs, the dialog is still drawn, its content as it is: opacity `1 - eased(exit, t)`, moved down
  by `(1 - opacity) * entrance_distance` for `FadeRise` (opacity alone for `Fade` and `ScaleFade`), the scrim at
  `colors.scrim` times the opacity. `Modal` stays, so the window under it gets no pointer and no Tab until the dialog is
  gone. A list, a menu or a calendar open over the dialog closes in the pass it starts to leave. The entrance is the same formula with `opacity = eased(entrance, t)`. Unstated, 0 ms or less motion: gone in the
  pass `open` turns false.
- *Size and keys* (K189): with `dialog.width_from_content` `Some(true)` the width is measured: the three areas laid out in
  egui's sizing pass in the widest room allowed, the panel as wide as the widest took, at least `panel.min_size`. Measured
  in the pass the dialog opens in, which draws nothing, and while it is open in a frame's first pass, which egui discards
  (`Context::request_discard`), when the window leaves more room than it was measured in and that room stands, when the
  scale, the atlas or the scheme has changed, when the body's bar has come or gone with the window's height, and when
  `Dialog::width_key` has changed; not while a pointer button is down, in the pass it is let go or in one with Tab pressed,
  but in the next frame; nor while a popup is open, which would go with its widget's place in the sizing pass, but once it
  has closed. In between the panel is as wide as measured, at most the room, grows in the same frame, by one more pass, to
  what an area takes beyond it, and does not get narrower; a text that got longer wraps. After a discarded pass of an open
  dialog the widgets' places of the last drawn pass are written back (`Ui::interact`), so the widget under the pointer keeps
  its hover. The body scrolls sideways only where the panel is as wide as the room. With `Options::max_passes` 1 an open
  dialog is not measured again. A stated `window_margin` constrains the area to the screen shrunk by it
  (`Area::constrain_to`), and the body's `ScrollArea` gets the screen's height less twice the margin, the header and the
  footer as its greatest height. Escape and a click outside the panel close a dialog that has `on_close`; while a popup is
  open in it, or was when the press went down, they close the popup alone. Enter presses the focused push button (K177); one
  that no widget takes presses the default button (`Dialog::default_button`, or a `Button` of `ButtonKind::Default`), never
  in the pass the dialog opens in, and never by a press held from before, whose repeats egui's own widgets in the dialog do
  not get either. On opening the first widget gets the focus, the default button where that is a push button; the close
  button is in the Tab order whatever `toolbar.button_takes_focus` says. `Dialog::scroll_body(false)` leaves the scrolling
  to a body that scrolls a part of itself. The buttons mirror right to left (at the left end, OK right of Cancel; not
  measured).
- *Movement:* the plugin's `on_end_pass` moves the layer's shapes, which is what egui names the hook for
  (`PaintList::transform_after_rounding_range` from the dialog's first shape on, so the scrim stands still; for a window
  `Context::transform_layer_shapes_after_rounding`). Input is not moved.
- *Repaints:* `Area` asks for one only while its own fade runs, here 100 ms, and with `fade_in(false)` for none. So the plugin calls
  `Context::request_repaint` in every pass in which a stated fade or entrance has not reached its end; an idle application would show
  it half way until the next input.
- *Buttons of a dialog:* `dialog::buttons(ui, accept: &str, reject: &str) -> Option<Choice>`, for the footer, at the right end, in
  `dialog.button_order` and `button_gap` (K66). Where `dialog.button_icons` is `Some(true)` they carry the icon theme's `dialog-ok` and
  `dialog-cancel` (K67), loaded by name through an `IconProvider` of ours; a set without these names gives no icon.

*Decided:* a wrapper for `Modal` and a call for `Window`, because egui draws a window's title bar itself. A popup's and a
dialog's closing follow the model's `exit_transition` (shared §2.5); a stock `Window` closes as egui closes it.
*Tests:* with a clock set by hand: opacity and place at 0, half and the end, for `FadeRise`, `ScaleFade` (opacity alone),
`Fade` and `None`; turning back half-way returns in half the time; a change to a third look starts from the look shown;
several flags at once are one fade; a stated delay is waited; an undrawable curve changes at once and is noted; `QuartOut`
at 0.5 is 0.9375; the mark at `c` 0.1 ends 2.4 px along K36's 12 px path, at 0.25 half of it, from 0.5 all of it, at alpha
`c`; the hover line fades in and leaves at once, and a click on an unchecked box under the pointer draws it at +30 ms as
`mix(#c6c8c9, #3daee9, 0.3)` (kde-breeze, light); half-way through the switch's slide the checked fill ends at the thumb's
far edge; the dialog leaving: at +100 ms of 200 opacity 0.5, 18 px low, the scrim at half its alpha, a click on a button
under the scrim not delivered, at +200 ms nothing drawn and the click delivered; a closed menu fades out as a picture (alpha
0.0625 at +300 ms of 600, gone at +600, `repaint_delay` 0 before and not after); a tooltip that moves does not fade; 0 ms
and less motion gone at once; a 200 x 120 screen keeps the panel 8 from its edges with the body scrolling; Escape and a
click outside close it; the buttons mirror right to left; a menu's,
tooltip's and popover's opacity at three moments; `ViewportOutput::repaint_delay` is 0 in every pass before the end and not after it, for a
popup at 120 ms and a dialog; half a check mark; under `None` and under `Reduced`, with a preset that states durations and one
that states none, the first visible pass is the last look; the scrim never moves; the three paddings of the dialog, 8 between body and buttons, and with neither stated the one of today; its two lines for a body too high for the window, and none for a short one. *Waits for:* E3, E4, E6,
E10, E12, E14, E17; O4 and O8 first, O9 for the popups' exit; the core's `exit_transition`, `window_margin`,
`width_from_content` and `Timing::QuartOut`. **L**

## E17 — Icons in the user's colours

*Ends:* backlog 493 (egui's part); limits L231.

*Built:* The freedesktop load passes `IconColors::from_theme` of the theme drawn to the loader, and `LoadedIcon` keeps it
beside size and tint, so a change of scheme loads anew. `IconKey` carries no colours: they are the theme's. `final_svg_bytes` stays as it is; the URI is a hash of the final bytes, so a new colour is a new
picture. The test that asserts the stock colour of an icon without a colour of its own is turned round, on a fixture
theme that follows the colour scheme.
`IconKey::selected(true)` loads with `IconColors::selected()`, for the picture a selected row or a pressed menu item shows
(`menu::Item::icon_selected`); the showcase's menu items pass it. *Tests:* one icon of two classes under two schemes
gives two URIs with the right colours; an icon without the sheet keeps its URI. *Waits for:* no unit. **S**

## E18 — Spinner

*Ends:* backlog 385 (egui's part).

*Built:* where `spinner.kind` is `Icon`, `Spinner` loads the role `StatusBusy` through the atlas's icon set and theme, which is the cog
`process-working-symbolic` under KDE (§2.2). It is drawn in the text colour (E17), `spinner.icon_size(room)` large where the
room is stated, else `spinner.diameter` (both 32 under KDE), in the middle of a square of `spinner.room` (36), which is what the widget takes in the layout; without a stated room it takes the diameter. It turns once per
`spinner.period_ms` (2000; unstated: once per second, egui's own) with `Image::rotate`, clockwise (K68, K69). The speed setting does not reach it, but reduced motion stops it. Its own icon cache and animation code serve. The kept indicator of the other
kinds is loaded in the theme's colours too (§3.4), its cache keyed by them.

Where the theme has no such icon, the arc, in the same room. Its stroke is `spinner.stroke_width` where
`states(SpinnerStrokeWidth)` is `true`; else our arc with egui's own stroke width, 3.0 (egui 0.38.0 `widgets/spinner.rs`), at `spinner.diameter`;
it holds still under reduced motion, which egui's `Spinner` does not.
`spinner.min_diameter` stays unread, as the widget offers no size it could bound. In a disabled `Ui` it is drawn in
`spinner.disabled_color` in place of egui's fade (K244).

*Its fade* (K68, `spinner.fade`): the spinner fades in from 0 over the fade when it first appears; the new
`Spinner::running(false)` while it is still shown takes it back to 0 over the same fade and keeps its room; where the
application just stops adding it, it is gone at once. Unstated, 0 ms or less motion: at once.

*Tests:* the opacity at +50 ms of the fade is the curve's value at 0.5; stopped, it fades out with its room kept; the icon's and
the widget's rectangles; the angle at a quarter of the period; still under reduced motion; the arc without an icon theme, with
the stroke stated and not. *Waits for:* E17; the core's `spinner.fade` for the fade alone. **S**

## E19 — Date picker

*Ends:* limits L81.

Still true, and deeper than its row says: egui_extras' `DatePickerPopup` is private and has the circle round
today, the selected day's text colour, the sizes and the day names written in; only the weekend's red can be switched off
(`DatePickerButton::highlight_weekends`). *Built:* `date_picker::DatePickerButton::new(&mut jiff::civil::Date)` in the widgets crate,
behind a feature `datepicker` (dependency `jiff`, as egui_extras has, re-exported): our button, a `Popup` in `menu.panel`'s frame
(`Surface::Menu`, recorded as `Role::Menu`, so it appears and vanishes as a menu does: KDE's date field opens
`KDatePickerPopup`, a `QMenu`), and the calendar of K133's Qt Widgets one, put together from `calendar` (shared §2.7) and the
model's other parts, as K187 measured it:

| of the calendar | drawn as |
|---|---|
| the navigation row above the grid: year back, month back, [6] month, year, [6] month forward, year forward, centred | flat tool buttons (E4); the four arrows icons of 16 px by name, `arrow-left-double`, `arrow-left`, `arrow-right`, `arrow-right-double`, through E16's crate-private `IconProvider`, swapped right to left; where the theme lacks a name or the set is not a freedesktop one, the month buttons draw `marks.arrow` and the year buttons are not shown |
| the month and the year | flat tool buttons in `calendar.title`'s text (unstated: the body text). The month opens E3's menu of the twelve names over the button, the current month the active row; choosing one keeps the day, cut to the month's last. The year is checkable; checked, a popup below it holds one number field with the year selected, in the raised box of `calendar.year_popup`, `year_bevel` and `year_field_chars` (K241; unstated: in `Surface::Menu`'s frame); Enter takes a year `jiff` holds, Escape or a click outside leaves |
| the names of the days | **bold** in `colors.window.foreground` on `colors.window.background`, over a 1 px line in `colors.view.foreground` in the row's last pixel row; the free days' names in `calendar.holiday` |
| a day | a cell of 7 x 7 on `colors.view.background`, `list.item_label`, centred |
| a day under the pointer, the chosen day | `list.highlight` at `HOVER` and at `SELECTED` with `list.item_label(SELECTED)`, asked without `UNFOCUSED_VIEW` whether the grid has the focus or not, `calendar.highlight_margin` inside the cell (unstated: `list.highlight`'s margin) |
| a day of another month | `list.item_label(DISABLED)`'s colour, also on a Sunday |
| today | bold, in the visited link's colour (`link.label` at `VISITED`) |
| Sundays of the shown month | `calendar.holiday`, the chosen one too; the text's colour goes today, chosen, Sunday, the later winning. Unstated: as the other days |
| the cell | every row `calendar.cell_min_height` high (unstated: the list row's height); a column at least the widest bold name plus `calendar.cell_extra_width` and at least the advance of "88", then the grid stretched to the picker's width (the widest of the navigation row, the grid and the bottom row), the columns equal |
| the bottom row, no gaps | a framed tool button with `go-jump-today` by name at the leading end (not shown where the set has none; the N key stays); our text field with the date filling the row (the application's `format` and `parse`, default jiff's `Display` and `FromStr`, ISO 8601; Enter takes a text that reads); our combo box of the year's weeks at the trailing end, one entry for every seventh day from 1 January labelled with its ISO week (`week_label`, default "Week {n}"), `*` where the week belongs to another ISO year; choosing one moves the date to that week's same weekday |

A day answers as a button with its date as label and whether it is chosen. Keys with the grid focused: Up, Down a week; Left,
Right, Minus, Plus a day; N today; Return, Enter accept. The locale is the application's: `first_weekday` (default Monday),
`day_names`, `month_names` (defaults egui_extras' own), `free_days` (default Saturday and Sunday), `today`. Not measured, said
in README *Limits*: right to left and scales other than 1.

egui's other pickers: its colour button paints the colour with a 1 px line in the button's fill, from the scope's look, and no row of
this lane names it. egui has no picker for a time, and none of ours draws one.

*Decided:* our own, not egui_extras' under a style swapped in the context for the call. The swap would give frame and fills, but
the selected day keeps the plain text's colour on the selection's fill, and today's ring stays. *Tests:* the days of a month that
starts on a Sunday and of a February; the keys; each row of the table in both schemes; no value where the date does not exist;
under kde-breeze, light and dark, with a fixed `today`: the names' row the window's and bold over its line; a chosen Sunday
#800000 on the highlight, an other month's Sunday the disabled colour, a Saturday's number plain and its name #800000; no holiday
colour where `calendar` is unstated; the chosen and the hovered day the focused looks without the focus; the highlight 2 inside
the cell's left and 1 inside its top, its size the cell's less 5 across and 3 down, made whole; the cell 24 high and as wide as
the calendar's fields say before the stretch, the columns equal after it; month and year in `calendar.title`; the month menu and
the year field set the date (31 January to February: the 28th or 29th); the bottom row sets today, a typed date and a week; the
arrows by name, and without them two `marks.arrow` buttons and no year buttons. *Waits for:* E2, E4, E5, E7's look, E12; the
core's `calendar`. **L**

*As built (checked 2026-12-28, `496a39f72`):* without the arrows' icons the month and the year steps are egui_extras'
own (the year steps `<<<` and `>>>`), mirrored from right to left (`09ad2757b`, `1c46134e8`, 2026-12-28), not
`marks.arrow` with no year buttons.

## E20 — Trials for `[toolkit]`

*Ends:* exceptions 267, 548, 615, 698, 723, by a trial each. What the layout dump settles is the plan's D1 (shared part, §6).

- **Text rows on whole pixels** (267, 548, 615, 723): the rounding is in epaint's `text_layout` and in `SizedContainerAtom`'s
  placing, below any widget. Trial O6.
- **A 1 px ring's antialiasing** (698): epaint feathers every edge by 1 px. Trial O6.
- **Where a centred text's baseline falls** (K188, shared §3.1; a fourth part of O6). Under kde-breeze with the preset's face
  installed in the test, a label at its stated line centred in boxes 30, 32 and 34 high at 7, 9, 10 and 13.5 pt, one pixel per
  point: the ink's baseline row (the last ink row of "H") against `floor(H / 2 + centre_baseline + 0.5)` below the box's top
  (10 pt in 32: row 21; 9 pt in 34: 22; 7 pt in 30: 18; 13.5 pt in a tab of 32: 23); where the face is not Noto Sans the rule's
  ascent and descent are that face's. A text our widgets paint themselves (`painter.galley`) is moved by whole pixels onto that
  row in the widget that paints it, button and tab labels first, each with a test; a text egui places (its `Button`, a `Label`
  in a row): the difference per size, and whether any public setting moves a row inside its line box; none: `[toolkit]` with
  the numbers. Unstated `centre_baseline`: nothing moves. Other scales are recorded, not asserted (K188 was measured at
  scale 1).

  *Built:* `text::centred` for what our widgets paint, `text::settled` for what an egui widget inside one of ours paints (its
  text shapes moved once they are painted), at every scale `floor(s x (H / 2 + centre_baseline) + 0.5)`. A menu row counts from
  its line with the top on a whole point, a half the lower one (K181: at 8 pt row 19, where the row's own middle gives 18); a
  colour list's row from its line 4 below the row's top (K214); a field's text, caret and composed text from the box of
  `input.text_box_height` (K240), its line `input.text`'s, so that Breeze's field is 33 high at 10.5 pt, baseline on row 22. A
  text in another size than its style's (a size cap) is not moved. What stays egui's, with the trial's numbers: README
  *Limits*. Tests: `tests/text_rows.rs`, one per widget at 9, 10 and 13.5 pt and scales 1, 1.25, 1.5 and 2.

*Waits for:* nothing; the core's `TextStyle::centre_baseline` for the baseline alone. **S**

*As built (checked 2026-12-28, `496a39f72`):* the trial's results are `text::centred`, `text::settled` and their tests;
the five groups were not settled into `[toolkit]` rows: their entries are `[error 0.8.4]` (retagged 2026-12-27, older
than 0.8.3), and the layout dump (D1) was not made.

## E21 — The busy progress bar

*Ends:* no row of the three files; it draws K56. Today our `ProgressBar` has no state for "unknown", and egui's `animate` pulses the
fill and turns an arc at its end.

*Built:* `ProgressBar::busy()`, a constructor: a busy bar has no value, and reports none. Where `progress_bar.indeterminate_stripes` is stated, the whole bar is one
`RectShape::with_texture`: a picture of two bands, each as wide as the field says, tiled with `TextureOptions::NEAREST_REPEAT`,
its `uv` moved by one pair per `progress_bar.indeterminate_period_ms` (800), in the reading direction of the theme
(`context.direction`); without a period, or with one of 0 (noted), the bands stand still. epaint rounds the bar's ends by itself.
The first band takes the fill of `progress_bar.fill(INDETERMINATE)`; the second the field's `color`, in a disabled bar
the fill at `DISABLED` too and `disabled_color` (K223). The track and its line
are painted first, the bands over the whole bar (K56), then the line `progress_bar.fill(INDETERMINATE)` states; kde-breeze
states none. Without the field it is egui's own animated bar at 0, `egui::ProgressBar::new(0.0).animate(true)`, with its
accessibility value cleared. Reduced motion stops either (§2.5).

*The value beside the bar* (K237), off unless asked for: `ProgressBar::show_percentage()` and `text()`, as egui's. Where
`progress_bar.label_gap` is stated, the text stands in `progress_bar.label` at `NONE` or `DISABLED`, centred in a box as wide as
the wider of itself and "100%" in whole points, `label_end_inset` before the bar's end; the groove ends `label_gap` before
the box, and the bar is as wide as without the text. Its baseline is on the row of `centre_baseline`. Unstated, it is egui's own
text over the bar. A busy bar has neither the text nor room for it. From right to left text, groove and fill are mirrored; egui
fills from the left. *Its tests:* the three places, both ways; a longer text; the percentage cut, not rounded; both colours;
the row at 9, 10 and 13.5 pt; the unstated place.

*Tests:* the `uv` at 0, a quarter and a whole period; the bands'
width at 1 and 2 pixels per point; still under reduced motion; a known value jumps; the busy bar's node has no numeric value,
with stripes and without; no line lies over the bands under kde-breeze; from right to left the `uv` moves the other way; a
period of 0 is a still bar and a note. *Waits for:* no unit. **S**

## E22 — Group box; what egui has no widget for

*Ends:* no row of the three files; it draws §2.7's parts where egui has something to draw them with.

- **Group box** (K112 to K114). egui's is `Ui::group`: a line and a margin of 6, no fill and no title, and it takes no frame. *Built:* a new
  surface `Surface::GroupBox` (`Surface` is `#[non_exhaustive]`) from `group_box.container`, for `native_frame`, and
  `pub fn group_box<R>(ui: &mut egui::Ui, title: Option<&str>, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R>` in the widgets
  crate: that frame, with the title inside it at the top, in `group_box.title`, placed by `title_align` at `title_padding` from the line's
  inner edge, and the content inside `group_box.container`'s padding, its top `title_padding.bottom` below the title in place of
  `padding.top`; without a title the padding on all four sides (shared §2.7). A preset that states no
  part of it gets `Ui::group` under a plain title.
- **Message, tag, badge, breadcrumb** (K117 to K123, K125, K126): egui has none of them, and neither crate of ours draws one. An application
  that makes its own reads `message`, `tag`, `badge` and `breadcrumb` from the theme, with the public readers `fill_of`,
  `stroke_color_of`, `stroke_width_of`, `radius_of`, `padding_of` and `text_color_of`. The showcase's two banners are such messages and are
  drawn so, in place of a card with coloured text. The README names the four and the readers.
- **A key's label** (`Kbd`): egui has none, and KDE has none (K124). A menu's shortcut is plain text (E3).
- **The drop-down of colours** (K133, K213, K214; `KColorCombo`). egui has a colour button and no list of colours. *Built* in the widgets crate:
  `ComboBox::selected_color` shows a colour in the label's room in place of the text, one in no row too; `color_row` and `color_text_row` are
  the list's rows, and an `Item` with a colour makes `show_index` such a drop-down, with its keys. A row is the text's line and twice
  `swatch.row_inset` high, its highlight `list.highlight` at `SELECTED` (the current row), `HOVER` and `PRESSED`; the text stands at the left in
  both directions, and what the text row's choice does, a colour dialog for one, is the application's. A disabled row is never the current
  one. Unstated, the box fills the label's room and the row's content, square, in the drop-down's own rows.

*Tests:* the group box's frame and the title's place for the three alignments, from left to right and from right to left; unstated, egui's own
group. *Waits for:* E10. **S**

## Each addition of the model, where it is drawn

| addition | unit | drawn by |
|---|---|---|
| `states`: `SpinnerStrokeWidth`, `SpinnerMinDiameter` (§2.1) | E18 | egui's `Spinner` where `false`; the least diameter is not read |
| `states`: `StatusForeground(…)` | - | nothing to build: `info_text_color` and `warning_text_color` return the field, which holds the named default, and egui has no colour of its own for it. The showcase's banners put no text on such a fill (E22) |
| `spinner.kind` `Icon`, 32 px, 2 s; `spinner.room` | E18 | the icon, turned, in its room |
| focus on indicator and handle (§2.3) | E11 | the plugin's ring |
| `marks.check`, `.mixed`, `.arrow` | E12; E3 (menu), E7 (sort), E19 | `marks::shape` |
| `menu.submenu_arrow`, `menu.submenu_offset` | E3 | `menu::SubMenu`, `MenuConfig::submenu_gap` |
| `menu.check_style`, `check_column` | E3 | `menu::Item::checked`, `chosen` |
| `menu.section_label`; the separator's margins | E3 | `menu::section`, `menu::separator` |
| `combo_box.list`, `row_padding`, `max_rows` | E3 | `Role::ComboBoxList`; `spacing.combo_height` |
| `combo_box.item` | E3 | `combo_box::row` |
| `combo_box.swatch` | E22 | `combo_box::ComboBox::selected_color`, `color_row`, `color_text_row`, `Item::color` |
| `timings.tooltip_hide_per_char` | E3 | `on_native_hover_text` |
| `tooltip.glides` | E3 | nothing to build: egui's jumps |
| `list.ascending_arrow_up`, `grid_shown`, `alternate_rows` | E7 | `table::Look::title`; `visuals.table`, `table::Rows` |
| `slider.tick`'s colours (`CHECKED`: passed) and margin | E6 | `ticks` |
| `segmented_control.segment_gap` | E14 | `SegmentedControl` |
| `progress_bar.indeterminate_stripes` | E21 | `ProgressBar::busy` |
| `progress_bar.label`, `label_gap`, `label_end_inset` | E21 | `ProgressBar::show_percentage`, `text` |
| `motion_tokens`, `transition` of controls | E16, E13 | `animation_time`; our widgets |
| `transition` of menu, tooltip and popover panel | E16 | the plugin's fade |
| `exit_transition` of menu, tooltip and popover, `combo_box.list_exit_transition`; `Timing::QuartOut` | E16 | the plugin's picture of the closed layer (O9); `eased` |
| `spinner.fade` | E18 | `Spinner`'s opacity |
| `timings`: tooltip with `tooltip_reshow_delay_ms` and `tooltip_linger_ms`, submenu | E3, E16 | `native_tooltip`, `menu::SubMenu`; `tooltip_grace_time` |
| `timings`: double click, drag distance | - | egui's `InputOptions` are the application's, as `Options` is; the README shows how to set `max_double_click_delay` and `max_click_dist` from the theme |
| `dialog.entrance_distance`, `entrance_transition`, `placement`, `button_icons`, `header_padding`, `footer_padding`, `area_line`, `close_button`, `window_margin`, `width_from_content`, `exit_transition` | E16 | `dialog::Dialog`, `dialog::buttons` |
| `calendar` | E19 | `date_picker::DatePickerButton` |
| `TextStyle::centre_baseline` | E20 | the labels our widgets paint, and those egui's own button, check box, radio button, drop-down or text field paints inside them |
| `input.text_box_height` | E20 | the text and the caret of the spin box's, the editable drop-down's and the date picker's field |
| `layout.overscroll`, `scroll_edge_fade` | E13 | `kinetic.rubber_band`, `fade.strength` |
| `layout.scroll_chaining` | E13 | nothing to build: egui's own way |
| `sidebar.width` | E8 | `Panel::default_size`, given by the application |
| `toolbar.button_takes_focus` | E4 | `Sense::CLICK` |
| `TextRendering` | E15 | `font_hinting`, `FontTweak` |
| `colors.spelling_error` | - | no place: egui's `TextEdit` checks no spelling |
| `group_box` | E22 | `group_box`, `Surface::GroupBox` |
| `message`, `tag`, `badge`, `breadcrumb` | E22 | no widget in egui or of ours; the showcase's banners read `message` |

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
| backlog 191, 821, 2478; exceptions 670, 965 | E12 |
| backlog 1999 | E13, E9 (default button) |
| backlog 2521, 2589; limits L94, L96 | E13 |
| backlog 177, 3737; exceptions 843 | E14 |
| backlog 31, 1649, 2552; limits L97; exceptions 174 | E15 |
| limits L98 | E15 (caret, hinting), E13 (hover fade) |
| backlog 2229, 3815, 5858; limits L73, L218 | E16 |
| backlog 493; limits L231 | E17 |
| backlog 385 | E18 |
| limits L81 | E19 |
| exceptions 951, 972 | the core's value D24; checked in D1's dump |
| exceptions 267, 548, 615, 698, 723 | E20 |
| exceptions 148, 167, 409, 474, 569, 644, 711, 717, 738 | the plan's D1 |

**How it was counted.** A script took every table row whose last column holds `0.8.3` (103, 79 and 47) and split them by whether the
row says "egui": 34, 29 and 6 do. The other 160 were read one by one. Added, since egui draws the part or shows the difference:
backlog 177, 604, 3737, 3815; limits L176, L218, L231; 21 exceptions. Left out, since the row names egui only to compare:
backlog 3813, 4562, 5605; limits L26, L43, L118. A second script compared this table with that list: none missing, none extra.

Rows that repeat each other: L71 = 2600, L65 = 5936, L67 = 5875 = 558, L75 = 2650, L76 = 2530, L80 = 2655, L90 = L106 = 2577, L94 =
1999, L98 = 1649 + 2521 + 2552, L231 = 493, 965 = 821.

**KDE's own rows.** The rows of `kde.md` and `kde-more.md` that §1 takes in, those with the verdict UNSTATED too, reach this lane as the
core's values. Most change only a number a cell reads already. Those that need code here stand in the units above. Without a place in
egui are K15 (a sheet), K17 (a toast), K29 (a segment's icon), K46 (arrows of trees and spin boxes), K71 (a search match: egui marks none),
K95 and K96 (a misspelled word) and K105 to K107 (the window's frame).

## Open

| | not settled by reading | the smallest trial |
|---|---|---|
| O1 | whether the pair of shapes is found in `FullOutput::shapes` in every container, with a stated and with a transparent carrier, while fading, and in a nested viewport | one context, one `Window`, `Modal`, `Popup` and `Tooltip`; print the shapes. **Settled 2026-12-15:** found (`tests/shadow_trials.rs` of the connector, a plugin's `output_hook`). Each of the four gives exactly one top-level `Shape::Vec([Rect, Rect])` from its second pass on (the first is the sizing pass and draws nothing), with a stated carrier (offset `[0, 2]`, blur 8, spread 1) and with a transparent one (offset `[3, 0]`); the first rectangle is the box moved by the offset and grown by the spread, its blur the carrier's. Fading: the painter's opacity multiplies both, so a stated carrier's alpha falls with the box's fill (first drawn pass 0x0E of 0x3C against 0x3C of 0xFF; a closed `Window` fades out over 8 passes to 0x02 against 0x09), and a transparent carrier stays `#00000000` while the fill fades. Nested immediate viewport: the child's output reaches the same hook first, with its `Window`'s and `Popup`'s pairs; the root's output holds none of them |
| O2 | whether the mesh stays within 1/255 at a corner whose radius is smaller than sigma | §4's test with blur 24 and radius 5, before any widget uses it. **Settled 2026-12-15:** within 1/255 with the rings, and the vertices along them, 0.09 sigma apart; not at 0.18 (`tests/shadow_trials.rs` of the connector). The mesh as this part's E10 builds it (each vertex the pixel mean of the blurred shadow box at its place: the straight parts in closed form, the corner's rows by Gauss–Legendre on the angle), drawn as egui's renderers draw it (8-bit premultiplied vertices interpolated at each pixel's centre, 8-bit output), against `native_theme_test_fixtures::shadow`; black at alpha 1 over white, a box of 120 by 80, radius 5, blur 24, spreads -3, 0 and 2, offsets 0 and 3. At 0.18 sigma the worst pixel is 1.015 to 1.122 steps off, 2 to 32 pixels per case over one step: the mesh alone is 0.26 to 0.39 steps off (not the quarter step planned), and the two roundings to 8 bits, the vertex's and the pixel's, add the rest. At 0.09 sigma the worst is 0.910 to 0.970, none over one step, nothing inside the box drawn. The small corner is not the cause: radii 0 and 16 measure the same (0.18 sigma up to 1.189; 0.09 sigma 0.906 to 0.978), and blur 4 at 0.09 sigma 0.616 to 0.997. The rings reach 3 sigma beyond the shadow's own box (spread and offset added), not beyond the part's; the tail cut there costs 0.30 steps. Cost at 0.09 sigma: 20,090 to 23,478 vertices for one layer of that box (5,184 to 6,080 at 0.18), the vertices along the straight sides as close as the rings |
| O3 | how a corner of 4.5 looks as 4 or 5, and whether the box as a path (`Shape::Path`) is worth it | the check box of E12 drawn all three ways beside Breeze's; run with the shared part's first comparison (§6); no unit waits for it |
| O4 | whether a layer moved in `on_end_pass` is also moved for a nested viewport, and stays sharp at rest | a `Modal` and a `Window` with a clock set by hand |
| O5 | that LCD and unsmoothed text are out of reach | a `GlyphRasterizer` that returns hard-edged glyphs, and one with a coverage per channel; compare what is drawn |
| O6 | that whole-pixel rows and the soft edge are out of reach | `TextFormat::line_height` with a fraction; `TessellationOptions::round_text_to_pixels` and `feathering_size_in_pixels` changed |
| O7 | whether epaint mitres a right angle at every turn (it cuts a corner sharper than 90 degrees, and rounding may call ours that) | K42's arrow turned in steps of one degree. **Settled 2026-12-15:** it does not (`o7_epaint_cuts_a_right_angle_at_some_turns` of the widgets crate: `Shape::line` tessellated at one pixel per point, the square at whole coordinates turned about its centre). K42 at pen 1 in its square of 10 is cut at 163 of 360 turns, pointing down (turn 0) among them; K36 at pen 2 in its box of 16 at 146. So `marks::shape` strokes each line from mitre normals of its own (E12) |
| O8 | whether the fade taken away from a popup shows steps in its first frames, when egui's own opacity is near 0 | a menu's shapes at 60 and 144 frames a second against the stated curve |
| O9 | whether a closed popup's last shapes, added again to its layer in `on_end_pass`, are painted above the window's content in a pass in which no `Area` used the layer, and whether a layer that reopens in the same place while its picture fades shows the new content only | a menu closed and reopened, its shapes printed and the picture read back (E16) |
| - | what 148, 167, 644, 711, 717 and 738 come from | the layout dump (D1) |

*As built (checked 2026-12-26, egui `067d6b118`):* O6 was tried on 2026-12-16 (`a249be7e2`, `tests/text_trials.rs` of
the connector), and E20 built on it (`text::centred`, `text::settled`; E20, *Built*). No commit or test of the lane
names a trial of O3, O4, O5, O8 or O9, and no result of them was found here. E16's exit fades are built
(`popups.rs`), which O4, O8 and O9 were to come before; whether its tests answer those questions was not established.
The six exceptions of the last row wait for D1, which is not made (the shared part, §6, *As built*).

*As built (checked 2026-12-28, `496a39f72`):* O4, O5 and O8 were tried on 2026-12-26 (`e04fc0772`, in the
connector's popup tests and text trials): a window entering in a nested viewport moves as in the root and at rest its
shapes equal those of a run with motion reduced (O4); unsmoothed glyphs are reachable for an application that
rasterizes the face itself, a coverage per channel is not (O5); a menu's and a popover's fade-in is within 3/255 of
the curve in its first frames at 60 and 144 frames a second (O8). For O3 and O9 no trial was found. D1 was not made:
of the last row, 644, 711, 717 and 738 were closed on 2026-12-25 with their reasons corrected (core round 59), 167
is `[error 0.8.4]` and 148 `[error 0.8.5]`.
