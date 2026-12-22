# What the documents call a limit, sorted (2026-12-13)

Every sentence that says a connector, a widget, a preset or a reader does not do, cannot do or leaves out something, in
the READMEs of the workspace, the crates' first pages, ROADMAP.md and the comments of the presets and the readers, read at
commit `3f2859885`; nothing was built or drawn. The classes are those of backlog.md: E an error, what a toolkit's own widget
draws wrongly and what nobody has seen included; M cannot be judged without the measurement or source the last column
names; V a fact row ends in the right value; U the cause lies below the widget, or the fix is forbidden; D fixed; F nothing
is wrong. Sizes: S under an hour, M under half a day, L more. A row that stands in backlog.md (by the entry's line there),
exceptions.md or a fact file is counted there; `NEW` stands in none of them. "As in gpui" names the same limit in another
connector, each with work of its own. A way round marked "not tried" is an idea. The id names a row (`limits L59`): its
line in this file at `04b7a6339`, the commit that added `todo_v0.8.3_kde-spec.md`; it stays when lines are added.


## connectors/native-theme-gpui/README.md

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L17 | gpui README, Limits | Upstream's check box, radio, switch, slider and separator draw their own parts | D | - | gpui | - | backlog.md 3165, 3307, 4718 | `widgets::{Checkbox, Radio, Switch, Slider, Separator}` draw the theme's | - |
| L18 | gpui README, Limits | Splitter width is out of reach | E | Untrue: the renderer is public and the showcase uses it; an application gets a 1 px divider | gpui | M | backlog.md 5573 | the entry | 0.8.3 |
| L19 | gpui README, Limits | A button's icon gap is out of reach | E | The gap is the toolkit's although the theme states one | gpui | S | backlog.md 4734 | the entry | 0.8.3 |
| L20 | gpui README, Limits and Native button variants | The flat buttons upstream builds itself hover in `accent` and cannot be reached | E | Close, search and navigation buttons hover in the menu's highlight | gpui | L | backlog.md 2990 | `.ghost()` in gpui-component 0.13.0's own files | 0.8.3 |
| L21 | gpui README, Limits | A `Tab`'s height, radius and text size are out of reach | D | - | gpui | - | backlog.md 3284 | widgets/tab_bar.rs | - |
| L22 | gpui README, Limits | `PopupMenu` rows: outline, pressed look, inset, gap, padding, height, shortcut colour | E | Menus keep the kit's look | gpui | L | backlog.md 3008, 3370, 3499, 4718 | README; menu/popup_menu.rs | 0.8.3 |
| L23 | gpui README, Limits | `AppMenuBar`'s bar and titles | E | The menu bar's fills and the titles' padding are the toolkit's | gpui | L | backlog.md 3499, 4718 | entry 3499, last part | 0.8.3 |
| L24 | gpui README, Limits | A hovered `ListItem` or `DataTable` row's outline, the header's separators, an open `Select`'s fill and frame | E | Breeze's outline and lines and the open drop-down's look are not drawn in upstream's widgets | gpui | M | backlog.md 3499, 3564 | entry 3499, last part | 0.8.3 |
| L25 | gpui README, Limits | `DataTable`'s scroll bar box is 16 px; a selected cell hides its text | E | KDE's 21 px bar is cut; the text of a selected cell vanishes | gpui | M | backlog.md 3499 | the entry | 0.8.3 |
| L26 | gpui README, Limits | A translucent outline laid outside or across the edge shows the fill under it | E | Windows' 1 px outlines lie outside the fill; in gpui the fill runs under them, so the edge has another tone | gpui | M | NEW | snapshot windows-11 button.body: `align: outside`, #0000000f. Way round, not tried: the fill in an inset box of its own, or the colour mixed beforehand as egui does | 0.8.3 |
| L27 | gpui README, Limits | One border colour per box: of a per-side stroke the fourth side's colour is dropped | E | Windows' darker lower edge of buttons, fields and drop-downs is missing, and macos-monterey's darker lower edge of a field will be | gpui | M | NEW | snapshot windows-11 (bottom #00000029); macos.md 103; the rationale's C10 asks for a thin box on that edge, no backlog entry does | 0.8.4 |
| L28 | gpui README, Limits | Any other per-side stroke is `Unmapped` | E | A line on one side only (KDE's status bar, GNOME's side pane, Windows' focused field) is not drawn once the presets state it | gpui | M | NEW | rationale C10, first bullets; goes with the row above | 0.8.3 |
| L29 | gpui README, Limits | Continuous corners are drawn as circles | E | macOS 26's and iOS's corners have another curve than ours | gpui | L | NEW | macos.md 2, 49, ios.md 72, 73 (continuous). The quad is the renderer's, but a path of our own can draw the curve (not tried). The rationale's C2 takes the circle that fits for macOS 49 | 0.8.4 |
| L30 | gpui README, Limits | Corners that differ, or follow their container, are `Unmapped` | F | No bundled preset states such a part: the builders say so for adwaita, KDE, Windows, Material and iOS, and Windows' tab has its own field | gpui | - | - | module texts of presets/*.rs | - |
| L31 | gpui README, Limits | A layered fill is drawn in its fallback colour, a gradient is `Unmapped` | E | As soon as macos-monterey states the gradient of its checked controls, gpui cannot draw it | gpui | M | NEW | backlog.md 5863 is the preset's part. GPUI has a linear gradient of two stops as a background (gpui-pre 0.3.16 color.rs `linear_gradient`) | 0.8.4 |
| L32 | gpui README, Limits, Buttons | A `.primary()` Button has no border | E | Windows' accent button lacks its edge (light above, dark below) | gpui | S | NEW | snapshot windows-11 button.body, primary: per-side stroke. Goes with the button below | 0.8.4 |
| L33 | gpui README, Limits, Buttons | A selected Button has no hover or press style | E | A toggle that is on does not answer the pointer, though GNOME, Windows, Material and macOS 26 state those looks | gpui | L | NEW | snapshots button.body HOVER, PRESSED with CHECKED. Way round: a Button of our own on gpui-base, which also ends the three rows that name it, 5369, 4734, 3148 and 3108's button part | 0.8.3 |
| L34 | gpui README, Limits, Buttons | A checked edge stated at another width leaves fill and label unapplied too | F | No preset states a checked button with another width than its rest edge | gpui | - | - | snapshots button.body CHECKED, light; dark not compared | - |
| L35 | gpui README, Limits, Buttons | One border colour for hover and press; a pressed label apart from the rest one is not drawn | E | On Windows the pressed button's flat edge and paler label, on macos-monterey the pressed label, do not show | gpui | S | NEW | snapshots button.body and button.label PRESSED; goes with the button above | 0.8.4 |
| L36 | gpui README, Limits, Buttons | A hovered label without a stroke or fill that builds the variant is not drawn | F | No preset was found that states one | gpui | - | - | snapshots button.label HOVER: no colour apart from the rest one | - |
| L37 | gpui README, Limits, Buttons | A tinted icon keeps one colour under the pointer and pressed | E | A toolbar button's icon does not change with its state, where macOS and Windows state other colours | gpui | S | NEW | macos.rs `toolbar_icon`, `toolbar_checked_icon`; goes with the button above | 0.8.4 |
| L38 | gpui README, Limits, Focus look | Upstream's ring is 3 px at half strength, or a 1 px line | E | Not the theme's ring | gpui | L | backlog.md 3108; exceptions.md 775 | the entry | 0.8.3 |
| L39 | gpui README, Limits, Focus look | Upstream's five controls show the focus only after a key and until the pointer moves | E | Breeze and WinUI keep the ring | gpui | L | backlog.md 5369 | the entry | 0.8.3 |
| L40 | gpui README, Limits | `geometry::accordion` gives no width of the edge | E | The line is 1 px where ios-13 states a third of a pixel, and the same width where a theme file states another | gpui | M | NEW | README; ios.md 74; macos.md 41 becomes 1, so macOS ends right. Way round: an accordion of our own, as 4718's arrow and 5634's header ask | 0.8.5 |
| L41 | gpui README, Limits | A match is drawn in the row's own text colour | E | Marked letters do not show | gpui, native-theme | L | backlog.md 2461, 4986 | the entries | 0.8.3+0.8.4+0.8.5 |
| L42 | gpui README, Limits | `widgets::Slider` lacks Page Up, Page Down, `SetValue`, `Release` | E | - | gpui | M | backlog.md 5309 | the entry | 0.8.3 |
| L43 | gpui README, Limits | Scroll bounce is the toolkit's, by build target | M | Whether Windows and GNOME stretch or light up at the end of a scrolled area was never read | gpui, docs | S | NEW | Sources to read: WinUI `ScrollPresenter` overpan, GTK `GtkScrolledWindow` overshoot, Qt's `QScroller`; no machine needed. egui's half is backlog.md 2589 | 0.8.3+0.8.4 |
| L44 | gpui README, Limits | `ThemeRegistry` with the same name replaces our colours | F | An application's own act; documented | gpui | - | - | README | - |
| L45 | gpui README, Widget icons | SF Symbols and Segoe Fluent are not served | E | Lucide icons beside native ones | gpui | L | backlog.md 5272; exceptions.md 52, 53 | the entry | 0.8.4 |
| L46 | gpui README, Widget icons | An icon the set has only in several colours is drawn empty | E | A hole where the platform shows a coloured icon | gpui | M | backlog.md 4911 | the entry: an `Icon` that draws an image | 0.8.3 |
| L47 | gpui README, Widget icons | An icon the set lacks is drawn empty; `StarFill` under Lucide keeps the kit's glyph | F | The project's rule: nothing is substituted across sets; the kit's glyph is Lucide's too | gpui | - | - | README | - |
| L48 | gpui README, Widget icons | A freedesktop icon is looked up at 16 px | E | An icon drawn larger than 16 px, or on a scaled display, is the 16 px drawing enlarged, where the theme has one of its own for that size | gpui | M | NEW | icons.rs `WIDGET_ICON_SIZE` = 16. gpui hands the asset source a path without a size; way round, not tried: the size the widget draws at in the path | 0.8.3 |
| L49 | gpui README, Widget icons | The Markdown task box's mark does not go through the resolver | E | The mark is the toolkit's under every set | gpui | M | NEW | README. Goes with the check mark of every platform, backlog.md 191 | 0.8.3 |
| L50 | gpui README, Widget icons | The handle keeps its drawings until the set changes | E | Old icons after the theme's files changed | gpui | M | backlog.md 4626 | the entry | 0.8.3 |
| L51 | gpui README, Features | On desktops but KDE, GNOME, Budgie, macOS and Windows nothing is watched | E | A change of the desktop's settings is not reported | native-theme | M | backlog.md 1155 | the entry | 0.8.4 |
| L52 | gpui README, Native button variants | The label's side of upstream's Switch is the application's to set | D | - | gpui | - | - | `widgets::Switch` does it itself | - |

## connectors/native-theme-egui/README.md and the crate's mapping document

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L58 | egui README, Limits | `Style` slots shared between widgets: an unscoped slider, check box or progress bar takes the scroll bar's colours | D | - | egui | - | - | `Role` scopes (style/roles.rs) give each its own; the README says so | - |
| L59 | egui README, Limits | A menu's shortcut keeps one colour hovered, pressed and disabled; other weak text in the menu takes it too | E | On a highlighted or disabled row the shortcut has the wrong colour | egui | M | NEW | mapping.toml; backlog.md 2074 holds the missing values only. Way round: a menu item of our own, with the pressed look and the paddings below | 0.8.3 |
| L60 | egui README, Limits | One stroke per box: the fourth side's colour is dropped | E | As in gpui: Windows' darker edge is missing | egui | M | NEW | README *Strokes & borders*. Way round: the edge painted as a line of its own | 0.8.4 |
| L61 | egui README, Limits | Any other per-side stroke keeps egui's own | E | A line on one side only is drawn round the whole box, in egui's look | egui | M | NEW | as above; rationale C10 | 0.8.3 |
| L62 | egui README, Limits | Continuous corners are drawn as circles | E | As in gpui | egui | L | NEW | A shape of our own with the curve's points (not tried) | 0.8.4 |
| L63 | egui README, Limits | Corners that differ keep egui's own | F | No bundled preset states such a part | egui | - | - | as in gpui | - |
| L64 | egui README, Limits; egui-widgets README, Rendering notes | A gradient is drawn in its fallback colour, or egui's own | E | As in gpui: macos-monterey's checked controls | egui, egui-widgets | L | NEW | egui has no gradient fill; a mesh of our own can (not tried) | 0.8.4 |
| L65 | egui README, Limits; egui-widgets README, Rendering notes | At most one outset shadow on a frame; no inner one, none on a widget | E | - | egui, egui-widgets | L | backlog.md 5936 | rationale C11 | 0.8.3 |
| L66 | egui README, Limits | A ring of the kind underline or fill is not drawn (a global one makes `to_theme` fail) | E | Windows' focused field is marked by a 2 px line at its lower edge; egui cannot take that mark from the theme | egui | M | NEW | windows.md D22 is the value. The plugin paints the ring itself, so it can paint a line | 0.8.4 |
| L67 | egui README, Limits | A radio button takes the check box's ring | E | - | egui | S | backlog.md 5875 | the entry; `radio.indicator`'s own ring is reported as a note | 0.8.3 |
| L68 | egui README, Limits | An open menu-bar title is filled only where the application swaps the colour | E | A title does not look open while its menu shows | egui | S | NEW | the showcase does it (`menu_bar_modifier`, its own swap); a menu-bar button of our own | 0.8.3 |
| L69 | egui README, Limits | A pressed menu item keeps the hover look | E | Breeze's opaque pressed item does not show | egui | M | NEW | mapping.toml `menu.item(PRESSED).fill`. Way round: an item of our own that paints from the pointer, not from the focus | 0.8.3 |
| L70 | egui README, Limits | A menu item has one padding for both sides | E | Shortcuts and submenu arrows end at the left side's distance from the right edge | egui | S | NEW | README *Menus*; goes with the item above | 0.8.3 |
| L71 | egui README, Limits | A submenu opens 2 points from its menu | M | - | egui, docs | M | backlog.md 2600 | the entry | 0.8.3+0.8.4+0.8.5 |
| L72 | egui README, Key base-style mappings | Every `Window`, `Modal`, tooltip and `ComboBox` list is filled in the menu's colour unless the application frames it | E | A plain `on_hover_text` tooltip has the menu's colour, outline and shadow, not the tooltip's | egui | M | NEW | README table, row `menu.panel(NONE).fill`; style/roles.rs has `Surface::Tooltip`, which an application must hand over itself. Way round: a tooltip call of our own in the extension trait | 0.8.3 |
| L73 | egui README, Limits | `Window` and `Modal` only fade in | E | The stated entrance (`scale_fade` on GNOME, Windows and Material, `fade_rise` on KDE) is not played | egui | M | NEW | snapshots dialog.entrance; mapping.toml. The speeds are backlog.md 3815. Way round, not tried: the area moved or scaled by a transform of its layer | 0.8.3 |
| L74 | egui README, Limits; egui-widgets README, Limits | A slider draws no tick marks | E | Every preset but none states the marks' length, and no connector draws a mark | egui-widgets, gpui, iced | M | NEW | snapshots slider.tick_length in all seven; no reader of it in the three connectors. A setting of our own sliders | 0.8.3 |
| L75 | egui README, Limits, Tables | The frame is the application's | E | - | egui | M | backlog.md 2650 | the entry | 0.8.3 |
| L76 | egui README, Limits, Tables | Tables are striped unless told not to | E | - | egui, native-theme | L | backlog.md 2530 | the entry | 0.8.3+0.8.4 |
| L77 | egui README, Limits, Tables | Titles' colour and font, a hovered or pressed header's fill, the line between two titles, a narrower side padding | E | A table header is lettered and filled in the body's look unless the application draws each title | egui | L | NEW | README *Not drawn from the theme*. A header and a row of our own (the showcase draws both), shared with the row below | 0.8.3 |
| L78 | egui README, Limits, Tables | A pressed row, a hovered row's outline, a hovered selected row, the highlight's margin and corners, an unfocused view's selection | E | Breeze's outline and the paler selection of a background view do not show, and highlights run square to the edge | egui | M | NEW | the same; kde.md D38, macos.md 110 and gnome.md 1.7 give values that will not be seen | 0.8.3 |
| L79 | egui README, Limits, Tables | The line under the header shows what is behind the table; a resize line takes the widgets' stroke | E | A dragged or hovered column line has a button's colour | egui | S | NEW | README *Drawn differently*; goes with the header above | 0.8.3 |
| L80 | egui README, Limits, Tables | A scrolled table leaves a band below it | E | - | egui | M | backlog.md 2655 | the entry | 0.8.3 |
| L81 | egui README, Limits | The date picker's calendar keeps egui's look | E | The showcase shows it unthemed | egui | M | NEW | showcase pages/inputs.rs, `DatePickerButton (the base style)`. Way round: the list's style set inside its popup, or a calendar of our own | 0.8.3 |
| L82 | egui README, Limits | An `EmbeddedView` is not themed | F | A foreign view; its ring is themed | egui | - | - | README | - |
| L83 | egui README, Limits | A selected `Button` has one fill and label in every state | E | A push button that is on does not answer the pointer; for a tool button the application has to ask per frame | egui | M | NEW | README *Buttons*; as gpui's selected Button. Way round: a button of our own in the widgets crate | 0.8.3 |
| L84 | egui README, Limits | A button's image has the label's colour; the application loads the icon per state | E | Icons do not follow the stated colour by themselves | egui | S | NEW | README *Buttons*; goes with the button above | 0.8.4 |
| L85 | egui README, Limits | A disabled primary button takes the push button's outline | E | On Windows it should have none | egui | S | NEW | snapshot windows-11 button.body DISABLED, primary: `none`; goes with the button above | 0.8.4 |
| L86 | egui README, Limits | A flat button with a narrower hover edge grows | F | No bundled preset states one | egui | - | - | README | - |
| L87 | egui README, Limits | `Slider` strokes its handle in the text's colour | D | - | egui | - | - | `native-theme-egui-widgets` `Slider` | - |
| L88 | egui README, Fonts & icons | No substitute for a missing family on macOS and Windows | E | - | native-theme, egui | M | backlog.md 3845 | the entry | 0.8.4 |
| L89 | egui mapping document, `unmappable` rows (174) | `defined_size` of 25 fonts, `font_whole_pixels`, `border_opacity` | F | The size drawn is the scaled one; the other two are worked into other values | egui | - | - | mapping.toml | - |
| L90 | egui mapping document | The family of a widget's own font | E | - | egui | L | backlog.md 2577 | the entry | 0.8.3 |
| L91 | egui mapping document | One length for least and greatest size and both sides; text areas from the field's colours; a hovered open drop-down as the open one; a progress bar's padding | E | On macOS a focused text area gets the field's ring (4 px) where the presets keep the general one (3 px). The other pairs are equal in all seven presets | egui | S | NEW | presets/macos.rs `input.field` and the text area; egui `Role::Input` (class corrected 2026-12-14) | 0.8.4 |
| L92 | egui mapping document | A caret that stops blinking after a time | E | GNOME's stops after 10 s, Windows' after about 4 (windows.md D37); egui's blinks on | egui | S | NEW | snapshot adwaita caret.blink_timeout_ms 10000; mapping.toml. Way round, not tried: the plugin switches the blink off after the time | 0.8.4 |
| L93 | egui mapping document | A checked tool button's hovered outline | E | Breeze's blue outline does not show on a tool button that is on | egui | S | NEW | snapshot kde-breeze toolbar.button HOVER, CHECKED: #3daee9; goes with the button above | 0.8.3 |
| L94 | egui mapping document | The focused view's scroll handle | E | - | egui | M | backlog.md 1999 | the entry | 0.8.3 |
| L95 | egui mapping document | 73 rows only the widgets crate draws | D | - | egui-widgets | - | - | radio_button.rs, segmented_control.rs, expander.rs, links.rs, progress_bar.rs, slider.rs | - |
| L96 | egui mapping document, `[unwritten]` | The fade at a scrolled area's edges | M | egui draws it on every platform; no platform fact records one | egui, docs | S | NEW | mapping.toml: "no platform fact records a scroll-edge fade". Sources to read: libadwaita `_scrolling.scss` (undershoot), WinUI, Kirigami; macOS 26 needs a capture (`tools/os-probe`, CI) | 0.8.3+0.8.4 |
| L97 | egui mapping document, `[unwritten]` | The underline of text being composed (input methods) | M | egui's own colour and width; what the platforms draw was never read | egui, docs | S | NEW | mapping.toml; matters for Chinese, Japanese and Korean input. Sources to read: Qt, GTK, WinUI; AppKit needs a Mac with an input method in use, which CI cannot give | 0.8.3+0.8.4 |
| L98 | egui mapping document, `[unwritten]` | Caret width, hover fade, text hinting | E | - | egui | L | backlog.md 1649, 2521, 2552 | the entries | 0.8.3+0.8.4 |
| L99 | egui src/lib.rs, Limits | Points to the mapping document | D | - | egui | - | - | the rows above | - |

## connectors/native-theme-egui-widgets/README.md

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L105 | egui-widgets README, Rendering notes | `switch.show_state_glyphs` is not drawn | M | No preset states it. macOS, iOS and GNOME have a setting that puts marks on switches; what each draws was not read | egui-widgets, gpui, iced, native-theme | M | NEW | snapshots: empty in all seven. Sources to read: libadwaita `_switch.scss` and the desktop's setting for it; `tools/os-probe` and `tools/ios-host` with the setting on (CI) | 0.8.4+0.8.5 |
| L106 | egui-widgets README, Rendering notes | A switch label's family, weight and slant are not drawn | E | - | egui | L | backlog.md 2577 | the entry | 0.8.3 |
| L107 | egui-widgets README, Rendering notes | An expander's inset shadow is not drawn | E | - | egui-widgets | L | backlog.md 5936 | the entry | 0.8.4 |
| L108 | egui-widgets README, Limits | A bare link has no visited colour | F | It has no address to have visited; `hyperlink` draws it | egui-widgets | - | - | links.rs | - |
| L109 | egui-widgets README, Limits | egui underlines a link on hover or focus whatever the theme states | E | A platform whose links have no line shows one under the pointer | egui-widgets | S | NEW | egui 0.38.0 widgets/hyperlink.rs:49; links.rs module text. The text can be painted by our own widget | 0.8.5 |
| L110 | egui-widgets README, Limits | On macOS the spinner is an arc, not fins | E | - | native-theme, all connectors | L | backlog.md 385 | the entry | 0.8.4 |
| L111 | egui-widgets README, Limits | egui's own widgets and other crates' widgets are unchanged | F | The design: an application opts in | egui-widgets | - | - | README | - |

## connectors/native-theme-iced/README.md and the connector's contract

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L117 | iced README, Limits | iced has no popover and no status bar | E | The connector has style functions for the dialog and the tool bar an application builds, and none for these two, so their stated look reaches nobody | iced | S | NEW | contract/homes.rs (`popover.*`, `status_bar.*`: no row reads them) | 0.8.3 |
| L118 | iced README, Limits | No entrance animation of a dialog | E | As in egui | iced | M | NEW | snapshots dialog.entrance. Way round: a wrapper of our own that fades and scales its content | 0.8.3 |
| L119 | iced README, Limits | No colour of the window's title bar, only light or dark | U | The window system: winit hands iced a flag, and the system draws the bar | iced | - | - | iced_core 0.14.0 window/settings.rs, per contract/homes.rs; design run 6 (kwin v6.8.4 `src/x11window.cpp`, `src/xdgshellwindow.cpp`): KWin 6.8.4 takes a window's scheme as a colour scheme file, by the X11 property `_KDE_NET_WM_COLOR_SCHEME` or the Wayland object `org_kde_kwin_server_decoration_palette`; the second needs `unsafe` | 0.8.3 |
| L120 | iced README, Limits | One colour and width per border; any other per-side stroke is `Unmapped` | E | As in gpui: Windows' darker edge is missing, a line on one side is not drawn | iced | M | NEW | README. Way round: lines of our own over the widget | 0.8.3+0.8.4 |
| L121 | iced README, Limits | Continuous corners are drawn as circles | E | As in gpui | iced | L | NEW | iced's canvas can draw the curve (not tried) | 0.8.4 |
| L122 | iced README, Limits | A gradient falls back or is `Unmapped` | E | As in gpui | iced | M | NEW | iced's `Background` has a linear gradient, which the connector does not use (iced_core 0.14.0 background.rs) | 0.8.4 |
| L123 | iced README, Limits | Corners that follow their container are `Unmapped` | F | No bundled preset states one | iced | - | - | as in gpui | - |
| L124 | iced README, Limits | One outset shadow without spread; none on a card | E | - | iced | L | backlog.md 5936 | rationale C11 | 0.8.3 |
| L125 | iced README, Limits | On tiny-skia a translucent outline may show the fill under it | E | The fill runs under the outline, as in gpui, where the same is an error with two ways round; nothing was tried here | iced | M | NEW | connectors/native-theme-iced/src/mapping.rs, the module text; not seen (class corrected 2026-12-14) | 0.8.3 |
| L126 | iced README, Limits | Buttons and sliders take no keyboard focus | E | An iced application's buttons cannot be reached or seen focused by the keyboard, though every platform's can | iced | L | NEW | iced_widget 0.14.2 button.rs (no `Focusable`), per contract/homes.rs. Way round: a focusable wrapper of our own that draws the theme's ring | 0.8.3 |
| L127 | iced README, Limits | `ComboBox` shows no ring | E | The ring of a field does not appear on it | iced | M | NEW | README; goes with the field below | 0.8.3 |
| L128 | iced README, Limits | The caret blinks 500 ms on and off and never stops | E | The user's blink time, and macOS's own, have no effect | iced | L | NEW | iced_widget 0.14.2 text_input.rs:1693. Way round: a text field of our own | 0.8.3 |
| L129 | iced contract, `UNREAD_COLOURS` | The caret has the text's colour, selected text keeps it, and no selection shows in a field without the focus | E | macOS's blue caret and Windows' white selected text are missing | iced | S | NEW | contract/homes.rs (`colors.caret`, `colors.text_selection.foreground`, `colors.selection.unfocused_background`); goes with the field above | 0.8.3 |
| L130 | iced README, Limits | `focus_ring` draws rings only | E | Windows' line under a focused field is not drawn | iced | M | NEW | windows.md D22; `focus_ring.rs` is ours and can draw a line | 0.8.4 |
| L131 | iced README, Limits | A scroll rail has no line on one edge and no look of its own under the pointer | E | - | iced | M | backlog.md 1999 | the entry | 0.8.3 |
| L132 | iced README, Limits | `Sidebar` and `SelectionList` have square corners, rows no frame | E | - | iced | L | backlog.md 3606 | the entry | 0.8.3 |
| L133 | iced README, Limits | A menu has one radius for panel and row | E | - | iced | M | backlog.md 5693 | the entry | 0.8.4 |
| L134 | iced README, Limits | `iced_aw` draws a menu's highlight outline only under `DrawPath::Backdrop` | E | Under `iced_aw`'s default path `styles::aw::menu` draws no highlight, under the other it outlines the open title too. The showcase goes round it with a row of its own, which the connector does not offer to applications | iced | S | NEW | mapping/styles/aw.rs; the showcase's `menu_row` (class corrected 2026-12-14) | 0.8.3 |
| L135 | iced README, Limits | No shortcut colour in a menu's style | F | The shortcut is the application's own text, and the README gives its colour | iced | - | - | README | - |
| L136 | iced README, Limits | A button does not pass its state to an icon inside | E | Icons keep one colour hovered, pressed and disabled | iced | M | NEW | contract/homes.rs `TOOL_ICON`. Way round: an icon button of our own | 0.8.3 |
| L137 | iced README, Limits | `PickList` and `ProgressBar` have no least width | E | A drop-down is narrower than WinUI's 64, a progress bar than GNOME's 150 | iced | S | NEW | windows.md U41; GNOME's 150 is the entry at 2295. The connector's `at_least` does it for a button | 0.8.4 |
| L138 | iced README, Limits | `reduced_transparency` and `contrast` have no receiver | M | `contrast` is applied by `resolve`. `reduced_transparency` is read by no preset: whether a platform's controls change with it was not measured | iced | S | NEW | Run: `tools/os-probe` on macOS and Windows with the setting on (class corrected 2026-12-14) | 0.8.4 |
| L139 | iced README, iced_aw support | `Card::on_close` ignores the style | E | - | iced | S | backlog.md 3635 | the entry | 0.8.3 |
| L140 | iced README, Fonts | A weight the family has no face of is drawn in another family: on macOS bold text in Menlo | E | Bold titles of an application appear in a monospace font on a Mac unless it copies two functions from the showcase | iced | M | NEW | README *Fonts*; showcase `drawable_font`, `register_weight`. They belong in the connector, as the splitter's renderer does in gpui. backlog.md 5511 is their removal | 0.8.3 |
| L141 | iced README, Quick start; ROADMAP, What remains | A text given no size or font is drawn in iced's default, whatever the theme | E | Every text the application does not set itself is in iced's font at 16 px | iced | S | NEW | README: "iced draws a text given no size at its own default"; `iced::Settings` takes both at start, the connector offers no call that fills them | 0.8.3 |
| L142 | iced contract, `UNREAD_HOMES` | No disabled look of a radio button, slider and drop-down | E | Disabled, the three look enabled | iced | M | NEW | iced_widget 0.14.2 `Status` of each. Our `radio` is a widget of our own and can have it; the slider and the drop-down need one | 0.8.3 |
| L143 | iced contract, `UNREAD_HOMES` | No style function for a flat button | E | An application's flat button has iced's look; the showcase draws the right one in code of its own | iced | S | NEW | contract/homes.rs `FLAT_BUTTON`; showcase `ghost_button` | 0.8.3 |
| L144 | iced contract | Link: no visited colour; table: no header, stripes, grid; menu bar titles; splitter at rest | E | - | iced | L | backlog.md 3606; the link: application's state | contract/homes.rs | 0.8.3 |

## README.md, native-theme/README.md, native-theme-build and the crates' first pages

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L150 | native-theme README, Platform readers | `macos-monterey` "verified on 12 to 15" | E | Untrue: it was verified on 14 and 15; no run had a Mac with 12 or 13 | docs | S | NEW | detect/generation.rs: "verified on 14.8.9 and 15.7.9"; rationale §1.3 | 0.8.4 |
| L151 | native-theme README, Platform readers | KDE's colours apply to the scheme in use and to normal contrast only; the other scheme is Breeze's | M | An application that switches by itself gets Breeze's colours in the other scheme. Whether Plasma names the user's scheme for the other time of day was not read | native-theme | M | NEW | Source to read: plasma-workspace's settings for the automatic light and dark theme | 0.8.3 |
| L152 | native-theme README, Platform readers | Windows 10 gets `windows-11`, with a diagnostic | M | Whether WinUI 3 draws the same on Windows 10 was not read | native-theme | S | NEW | Source to read: Windows App SDK's notes on Windows 10 (corners, fonts). CI has no Windows 10 machine | 0.8.4 |
| L153 | native-theme README, Platform readers; README | Other Linux desktops get `adwaita` without the user's settings | E | Larger text and high contrast are ignored there | native-theme | M | backlog.md 1155 | the entry | 0.8.4 |
| L154 | native-theme README, Preset | `material-3` and `ios-13` have no reader; SF Symbols load on macOS alone | E | The README says both "are chosen explicitly", but `Preset::detect` gives them on Android and iOS. And on iOS the detected icon set is SF Symbols, which load on macOS alone, so an application has no system icons there. The settings are backlog.md 5463, 5464 | native-theme | L | NEW | preset.rs `detect`; detect/icon_theme.rs; `SfSymbolsLoader::load`. The icons may need new `unsafe`: look for a safe call first (class corrected 2026-12-14) | 0.8.4+0.8.5 |
| L155 | native-theme README, Feature flags | The reader needs macOS 11 | E | Below it the reader panics | native-theme | S | backlog.md 1025 | the entry | 0.8.4 |
| L156 | README; native-theme README; src/lib.rs | "every value the theme states and nothing invented" | E | Untrue while numbers without a source are stated | native-theme, docs | S | rationale C5, C7, C9 | the sentence becomes true with them | 0.8.4 |
| L157 | native-theme-build README and src/lib.rs | A bundled set takes no per-desktop names; every role needs an icon in every set | F | The generator's rules | native-theme-build | - | - | - | - |

## ROADMAP.md

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L163 | Full theme geometry in the iced connector | iced's secondary, success, warning and danger classes of check box and progress bar, seven container classes and `button::background` still paint from the palette | E | They have iced's corners and lines, beside widgets with the platform's | iced | M | NEW | ROADMAP *What remains*, first point | 0.8.3 |
| L164 | Full theme geometry in the iced connector | Sizes are read by the application; no helpers | F | The values reach it through `ResolvedTheme` | iced | - | - | ROADMAP | - |
| L165 | Full theme geometry in the iced connector | Most styles keep iced's own shadow | E | - | iced | L | backlog.md 5936 | the entry | 0.8.3 |
| L166 | Upstream receivers | Scroll-bar style honoured by `base_theme()`; base-palette fields; `IconName::ALL`; `DataTable` as `Styled` | F | Our own ways round work | gpui | - | backlog.md 3260, 3383, 2666, 4873 | the entries | - |
| L167 | Upstream receivers | `Tab`, `Size::Size`, button label size | D | - | gpui | - | backlog.md 3284, 3307, 3375 | the entries | - |
| L168 | Upstream receivers | `Theme.shadow` and the dialog's shadow | E | - | gpui | M | backlog.md 3290, 5936 | the entries | 0.8.3 |
| L169 | Upstream receivers | Inner geometry: menu items, select and accordion arrow, resize handle, icon gap | E | - | gpui | L | backlog.md 4718, 4562, 5573, 4734 | the entries | 0.8.3 |
| L170 | Upstream receivers | Style hooks for a menu item and a button's tooltip; `ColorSelect` | E | - | gpui | L | backlog.md 3370, 4867 | the entries | 0.8.3 |
| L171 | Upstream receivers | `Diff`'s code size is the monospace size times the UI font over 16 | E | Code in a Diff is smaller than the theme's monospace size under every preset whose UI font is not 16 px (on KDE, 13 px, by a fifth) | gpui | S | NEW | gpui-component 0.13.0 diff/mod.rs:595. Way round, not tried: the size corrected in the connector for the Diff, or a wrapper with another base size | 0.8.3 |
| L172 | Upstream receivers | A TextView's rule takes the border's colour | E | The line in Markdown text is drawn in the window border's colour where the theme has one for separators | gpui | S | NEW | ROADMAP (read at 0.10.0, not re-read at 0.13.0); windows.md X4: the two differ in the dark scheme | 0.8.4 |
| L173 | Upstream receivers | No scaling dialog entrance | E | `scale_fade` (GNOME, Windows, Material) is played as a plain fade | gpui | M | NEW | gpui-component 0.13.0 dialog/entrance.rs: SlideDown, Fade, FadeSlide, None. Way round: our own animation round the dialog's content | 0.8.4 |
| L174 | Upstream receivers | GPUI's own `.tooltip()` waits 500 ms | D | - | gpui | - | - | gpui mapping.rs `tooltip_show_delay` gives the platform's time for the setter each element has (gpui-pre 0.3.16 elements/div.rs `tooltip_show_delay`) | - |
| L175 | Upstream receivers | One grace time keeps a tooltip visible and shows the next at once | M | What the platforms do between two tooltips was never read; the model has fields for both times, no preset was looked up | gpui, native-theme, docs | S | NEW | gpui-base 0.13.0 tooltip.rs (`grace_period` 300 ms). Sources to read: Qt `QToolTip`, GTK, WinUI `ToolTipService`; AppKit by a recording (`tools/os-probe`). Beside backlog.md 2540 | 0.8.3+0.8.4 |
| L176 | Model completeness | No motion tokens, no shadow geometry | E | - | native-theme | L | backlog.md 3815, 5858, 5936 | the entries | 0.8.3+0.8.4+0.8.5 |
| L177 | Model completeness | No control beyond the 27 widgets | M | - | native-theme | L | backlog.md 4148 | the entry: five of them; the gap map lists over a hundred kinds no toolkit of ours draws, which are wishes | 0.8.3+0.8.4+0.8.5 |
| L178 | Model completeness | No flavour and no density axis | F | New axes | native-theme | - | backlog.md 5929 | the entry | - |
| L179 | In the 0.8.x releases | `ios-26`; reads the readers do not make; accessibility flags; focus rings round box and label; the generation without the `macos` feature | E | - | native-theme | L | backlog.md 944, 5892, 5923, 5784, 5947 | the entries | 0.8.4+0.8.5 |
| L180 | In the 0.8.x releases | Extended-sRGB colours on macOS | E | A colour outside sRGB (a wide-gamut accent) is clipped | native-theme | M | backlog.md 5892 | entry text: "0.7.2 clamps to sRGB" | 0.8.4 |
| L181 | In the 0.8.x releases | The double-click time and the drag distance on Windows need new `unsafe` | E | Untrue, and the drag distance is the toolkit's: the reader's own safe wrapper gives it without new `unsafe`. The double-click half is backlog.md 5892 | native-theme | S | NEW | windows.rs `logical_system_metric`; `SM_CXDRAG` through it, not run (class corrected 2026-12-14) | 0.8.4 |
| L182 | In the 0.8.x releases | The text says errors are work of later releases | E | Untrue with 0.8.3 | docs | S | NEW | ROADMAP *In the 0.8.x releases*, *Model completeness*; to be rewritten at the release | 0.8.4 |
| L183 | Beyond v0.8 | Other toolkits, more icon sets | F | - | - | - | - | ROADMAP | - |

## Comments of the presets

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L189 | presets/macos.rs, `button_checked_mix_with` | macos-monterey: the checked toggle is a gradient, unstated | E | - | native-theme, connectors | M | backlog.md 5863 | the entry | 0.8.4 |
| L190 | presets/macos.rs, `checkbox_checked_pressed`; radio | macos-monterey: the pressed checked box and circle are gradients, unstated | E | Pressed, a checked box keeps its rest fill | native-theme | S | NEW | the comment gives the edges (#0072eb, dark #2277ed), not the stops; run 45198750893. Goes with 5863 | 0.8.4 |
| L191 | presets/macos.rs, `checkbox_unchecked` (dark) | macos-monterey dark: the empty box's gradient is stated as its middle | E | The box is flat where the Mac's goes from 40 to 71 of 255 | native-theme | S | NEW | the comment, run 40348854007. Goes with 5863 | 0.8.4 |
| L192 | presets/macos.rs, `checkbox_unchecked_border`, `checkbox_pressed_border`, `checkbox_disabled_border` | macos-monterey: the box's edge is darker at the top, "which one colour cannot carry" | E | Outdated: the model has a stroke per side. The top edge (#c3c3c3, pressed #b3b3b3) is drawn as light as the sides | native-theme | S | NEW | the comments; `Stroke::sides` as windows.rs uses it. Seen only with the per-side drawing above | 0.8.4 |
| L193 | presets/macos.rs, `slider_fill_pressed` | macOS 12 to 15: a pressed slider's filled part, "not read on macOS 15" | M | - | native-theme | S | NEW | Run: `tools/os-probe`, macOS 15, the slider pressed (CI) | 0.8.4 |
| L194 | presets/macos.rs, `toolbar_button_rest`, `toolbar_button_corners` | macos-monterey: the 1 px ring of a titled toolbar button at rest (#dfdfdf / #414141) is not stated | E | Titled toolbar buttons have no outline where the Mac draws one; a button with an icon alone has none | native-theme | S | NEW | the comment, run 45634379188. Not verified there: whether "Show toolbar button shapes" draws it | 0.8.4 |
| L195 | presets/macos.rs, `toolbar_button_rest` (macos-tahoe) | macOS 26: the 1 px rim of a toolbar button (#3e3e3e at rest, dark) is not stated | M | - | native-theme | S | NEW | "not settled as one fixed layer". Run: the toolbar sheet over two backgrounds (`tools/os-probe`, macOS 26, CI) | 0.8.4 |
| L196 | presets/macos.rs, `checkbox_unchecked_border` (dark) | macos-monterey dark: the faint rim outside the box is left out | E | - | native-theme | S | NEW | macos.md 27: "a shadow of at most 41/255, one flag cannot say it"; a shadow layer can | 0.8.4 |
| L197 | presets/macos.rs, `scrollbar` | The resting overlay handle is not stated | M | - | native-theme | S | macos.md 21; rationale C5 | a run is planned | 0.8.4 |
| L198 | presets/macos.rs, `scrollbar_min_thumb_length` | The least handle length of an overlay bar is the other style's 40 | M | - | native-theme | S | NEW | "no source for the overlay mode". Run: `tools/os-probe`, a long document in the overlay style (CI) | 0.8.4 |
| L199 | presets/macos.rs, `segment_edge` | macos-monterey: a pressed segment's edge, "whose sides were not read" | M | - | native-theme | S | NEW | Run: the pressed segment's sides in `tools/os-probe`, macOS 15 (CI) | 0.8.4 |
| L200 | presets/macos.rs, `expander` | The pressed chevron is not stated | V | - | native-theme | - | macos.md 17 | WRONG, with a value | - |
| L201 | presets/macos.rs, `drop_accent_measurements`; module text | Under another accent than blue the measured colours are dropped; selection, text selection and ring differ from AppKit's | E | - | native-theme, os-probe | L | backlog.md 5821 | the entry | 0.8.4 |
| L202 | presets/macos.rs, `combo_arrow_size` | A chevron of 6 x 10 as a square icon | V | - | native-theme | - | macos.md 113 | settled: the glyph's height | - |
| L203 | presets/windows.rs, `shadow` | One shadow colour, no layer | M | - | native-theme | M | backlog.md 1717, 5936 | the entries | 0.8.4 |
| L204 | presets/windows.rs, `control_fill` | The selected segment's accent pill "has no field" | E | The short accent line under the selected segment, its most visible mark, is missing | native-theme, gpui, egui-widgets, iced | M | NEW | the comment, SegmentedItem.xaml:130-131 (Windows Community Toolkit); windows.md has no row for it | 0.8.4 |
| L205 | presets/windows.rs, `SCROLLBAR_OVERLAY` | Which scroll bars hide "has no source" | V | - | native-theme | - | windows.md D16, V8 | WRONG, with a value | - |
| L206 | presets/windows.rs, `SEGMENT_HEIGHT` | 28 "no source, kept" | V | - | native-theme | - | windows.md D31 | WRONG: 30 | - |
| L207 | presets/windows.rs, module text | No source gives another control's `BackgroundSizing` | M | - | native-theme | S | backlog.md 5806 | the entry | 0.8.4 |
| L208 | presets/windows.rs, `radio` | What the runtime draws from the disabled dot's colour "is not measured" | M | The source names a colour where a brush is asked for | native-theme | S | NEW | Run: a disabled checked radio button in the Windows host of `tools/os-probe` (CI) | 0.8.4 |
| L209 | presets/material.rs, `indicator`, `slider`, `switch` | The hover and press layer round a handle is filled into the box or left out | E | Material lays a circle round the check box (40 px) and the slider's handle; we tint the box itself, or draw nothing. Radio button and switch were not looked up | native-theme, gpui, egui, iced | L | NEW | material.rs:2483 ("its pressed state layer is drawn around the handle"); platform-facts §2.5 (the 40 dp halo). Needs a part in the model; material.md has no row | 0.8.5 |
| L210 | presets/material.rs, `splitter` | The pressed handle's size (12 x 52) and corners "are not stated" | E | The handle does not change its size when dragged | native-theme, connectors | S | NEW | the comment; the handle's part is the divider's. Goes with the grip the rationale's C6 adds | 0.8.5 |
| L211 | presets/ios.rs, `menu` | The menu's corners have no source | M | - | native-theme | S | rationale C5 (an open menu in `tools/ios-host`) | ios.md 46, 98 | 0.8.5 |
| L212 | presets/ios.rs, `indicator` | The pressed box's gradient is dropped | E | WebKit's check box stands in for iOS's (C2, rule 3) and draws a gradient when pressed; the value is known and left out | native-theme | S | NEW | presets/ios.rs cites RenderThemeIOS.mm for it (class corrected 2026-12-14) | 0.8.5 |
| L213 | presets/ios.rs, `indicator` | Hovered, no fill is stated, "a connector draws its toolkit's own hovered fill" | E | iOS changes nothing there, and ios.md states the rest fill for every other control (17, 18) but not for this one (29, marked as fixed) | native-theme | S | NEW | the comment; ios.md 17, 18, 29 | 0.8.5 |
| L214 | All builders, module text | A maximized or full-screen window is drawn as a normal one | M | A window frame of our own would keep round corners and an outline when maximized | native-theme, gpui | M | NEW | Sources to read: libadwaita `_window.scss` (maximized, tiled), KWin's Breeze decoration, WinUI. The model asks for the state (`WindowState`), no preset answers | 0.8.3+0.8.4 |
| L215 | All builders, module text | No control size has data | M | Small, mini and large controls get the normal one's look | native-theme | L | NEW | The probe renders small and mini controls on macOS; the Windows compact sizes and GNOME's classes are in their sources. backlog.md 3183 is the radius alone | 0.8.4 |
| L216 | All builders but Windows and GNOME | One contrast level | E | - | native-theme | L | rationale C8; backlog.md 5892 | macOS and iOS; KDE has none of its own | 0.8.4+0.8.5 |
| L217 | presets/material.rs, module text | The seed runs at the standard contrast level | M | Android lets the user raise the contrast; the medium and high schemes of Material were not read | native-theme | S | NEW | Source to read: Material's colour utilities (`contrastLevel`) and Compose; no machine needed | 0.8.5 |
| L218 | All builders, module text | Reduced motion changes nothing | M | What each platform does with "reduce" was not read | native-theme, connectors | S | NEW | Sources to read: libadwaita, WinUI, Apple's guideline. Goes with the motion tokens, backlog.md 3815 | 0.8.3+0.8.4+0.8.5 |
| L219 | presets/kde.rs, `Z2` | The dialog's size limits are unstated | F | KDE has none; unstated says so | native-theme | - | - | the comment | - |
| L220 | presets/adwaita.rs, `High` | Two values at high contrast | V | - | native-theme | - | gnome.md 1.37 | WRONG, with values | - |

## Comments of the readers, watchers and icon code

| id | file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|---|
| L226 | windows.rs, Sources not watched | Fonts, high contrast, its colours, the caret | E | - | native-theme | L | backlog.md 277 | the entry | 0.8.4 |
| L227 | macos.rs, Sources not watched | Fonts | F | System Settings has no setting for them | native-theme | - | - | the comment | - |
| L228 | kde/mod.rs, Sources not watched | The system's `kdeglobals` and the icon theme's index | F | Not the user's settings; they change with a package | native-theme | - | - | the comment | - |
| L229 | detect.rs, `accessibility_preferences` | A change of high contrast on Windows is not reported, nor of motion before Windows 10 2004 | E | - | native-theme | L | backlog.md 277 | the older Windows versions: F | 0.8.4 |
| L230 | macos.rs, colours | A pattern colour cannot be converted | M | Whether any colour the reader asks for is one was never run | native-theme | S | NEW | Look: existing `tools/os-probe` output, a colour that failed to convert (class corrected 2026-12-14) | 0.8.4 |
| L231 | icons.rs, `load_custom_icon` | Breeze's stylesheet is not yet rewritten | E | - | native-theme | L | backlog.md 493 | the entry | 0.8.3 |
| L232 | freedesktop.rs | An icon a theme has only as XPM is not found | M | Whether a theme in use has such icons was not counted | native-theme | S | NEW | Run: count them in the icon themes installed here (Breeze, Adwaita, Papirus and others); outside this task's reading permission | 0.8.3 |
| L233 | icons.rs, `colorize_monochrome_svg` | Inline styles and `rgb()` fills are not recoloured | F | For one-colour sets, none of whose bundled icons uses them by its doc | native-theme | - | - | the comment; the bundled files were not searched | - |
| L234 | fonts.rs, `substitute_family` | None on macOS and Windows | E | - | native-theme | M | backlog.md 3845 | the entry | 0.8.4 |
| L235 | egui, `menu::SubMenu` | An open submenu stays longer than the theme's close time | D | - (the design's reading was wrong: egui keeps a submenu open while the pointer moves towards it, `is_moving_towards_rect`, but the widgets crate's `menu::SubMenu` sets `MenuState::open_item` in every pass and closes it when `timings.menu_hover_close_ms` (K225) has run out, also while the pointer moves towards it) | egui | - | K225 | the widgets crate's test `a_submenu_waits_before_it_closes` (moving towards the submenu for the whole time) | - |
| L236 | the three connectors, a container disabled as a whole | A dialog's or page's ground, an open menu, a separator and a status bar look enabled | U | No toolkit of the three has a disabled state for them (a spinner in egui's disabled `Ui` has one: `SpinnerWidget::disabled_color`, K244, design run 15); egui's `Ui::disable` fades what is inside by its own rule and has no ground. Breeze's colours are K232's. A calendar is drawn only in its field's popup, which a disabled field does not open | gpui, egui, iced | - | K232 | - | - |
| L237 | the three connectors, the combo box's keys | A combo box's keys are `QComboBox`'s (K185) under every theme | M | Measure Windows, macOS and GNOME: which keys open the list, which choose, and whether Enter then reaches the dialog. Until then Enter reaches it only where the theme states `combo_box.list_enter_reaches_parent` | gpui, egui, iced | M | K185 | Run: the same key list on each platform | 0.8.4 |

## The KDE specification's text line (design run 4, 2026-12-15)

Not read from a comment: the limits that the line height decision of 2026-12-15 leaves (kde-more.md K173 to K176, kde.md
D37).

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' contexts | Hint style medium or full at scale 1 is not followed until a connector tells the display's scale | E | There Qt rounds ascent and descent before it sums them (Hack 13 px 15, not 16; Noto Sans 18 px 24 with 1 between two lines, not 25). The core's part is built (core C15: `ThemeContext::display_scale`, the hint style read from fontconfig); open until each connector gives its context the window's scale and resolves again when it changes (egui: built, its README's *The window's scale*) | connectors | S | NEW | K173; design run 15, Q2 (measured: hint style medium and full at scale 1, 1.25 and 2, Noto Sans and Hack); X11 not run | 0.8.3 |
| reader/kde.rs, the fonts' line metrics | A system font whose face the reader cannot read gets the line of the preset's own face (Noto Sans 1069 and 293 of 1000; Hack 1901 and 483 of 2048), the default the specification names (§3.1) | U | `[unknown]`: no source, fontconfig holds no line metrics and the face is not read. Left are: the feature `system-fonts` off (no face is read at all), no face found, a `CBLC` or `bdat` table, an `EBLC` table with `USE_TYPO_METRICS`, no units per em, no ascent and descent. Each such font is reported (`Theme::diagnostics`, source "font metrics"). A face with an `EBLC` table alone is read since core C15, by the rule measured on three faces; a bold face that is not read takes the regular one's metrics (K184) | native-theme | - | NEW | design run 4 (K175); design run 15, Q1 (measured: FreeType's rule, 70 of 70 face and size pairs) | - |
| the connectors' text | A line that holds glyphs of a fallback face is as high as the style's own line | U | Qt lays the larger metrics of the faces in the line: "Hxg" in Noto Traditional Nushu, whose Latin letters come from Noto Sans, 18 high at 13 px. Which face a toolkit falls back to for which glyph is the toolkit's, so the theme cannot state the line | gpui, egui, iced | - | NEW | design run 15 (measured) | - |
| the connectors' text | Glyph shapes and text widths under hint style medium and full are the toolkit's own | U | At scale 1 Qt draws fitted glyphs with whole-pixel advances ("Hamburgefonstiv" 106 at 13 px in Noto Sans); gpui obeys no hinting, iced reads none, egui has one fitting, on or off | gpui, egui, iced | - | NEW | design run 15, Q2 | - |
| the connectors' contexts | The scale that decides on whole-pixel lines is the window's, not the highest of all screens | U | Qt hints nothing once any of the application's screens has another ratio than 1 (`isDprScaling()`); a connector knows its window's scale. Shows only with hint style medium or full and screens of different scales | gpui, egui, iced | - | NEW | design run 15, Q2; qfontconfigdatabase.cpp | - |
| the connectors' labels and text areas | Lines of a paragraph follow at the line height alone | E | In a face with a gap Qt takes (five installed families, K175) Qt adds the leading between a paragraph's lines: 3 px a line in DejaVu Math TeX Gyre at 13 px. The core's part is built (core C15: `TextStyle::line_gap`); open until each connector lays the labels of its own widgets and its text area by it (egui: its widgets' labels are built; its text area is egui's own `TextEdit`, the next row) | connectors | M | NEW | K175; design run 15, Q3 (measured) | 0.8.3 |
| the connectors' toolkit-drawn text | A text of several lines that a toolkit's own widget lays keeps `line_height`, without `line_gap` | U | No toolkit of the three has a setting for what stands between two lines apart from the line itself; shows only in a face with a gap. Qt Quick's `Text` with a gap was not measured | gpui, egui, iced | - | K175 | design run 15, Q3 | - |

## The KDE specification's widget heights by font (design run 5, 2026-12-15)

Not read from a comment: the limit that the decision on widget heights of 2026-12-15 leaves (kde-more.md K180 to K184).

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' push button | Its label's box is not rounded up to an even height and width | E | Qt rounds the box of the whole label, all its lines together, up to an even number of pixels each way (K180). The core's part is built (core C15: the label states the body's own line, `ButtonWidget::even_label_box` that its box is made even); open until each connector reads it (egui: built): until then a button is 1 px low where its text's height is odd, at one line of Noto Sans 9, 11 and 13.5 pt | connectors | M | NEW | K180: two-line `QPushButton` 50, 52, 56, 58, 60, 66, 68 at 9 to 14 pt, Hack 10 pt 48; `fm.size` of two and three lines (measured, `kde-measure/design-run-5/`) | 0.8.3 |

## The KDE specification's motion, calendar and centred text (design run 6, 2026-12-15)

Not read from a comment: the limits that design run 6 leaves (kde-more.md K186 to K191).

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' month view | The year selector is drawn in `menu.panel`'s frame | E | KDE's is a square raised box of three lines a side, 131 x 28 at 10 pt (K241, measured). The core's part is built (core C15: `CalendarWidget::year_popup`, `year_bevel`, `year_field_chars`); open until each connector draws it (egui: built) | connectors | S | NEW | K241; design run 15, Q7 | 0.8.3 |
| widgets/dialog.rs, `entrance`; the connectors' dialogs | `ScaleFade`'s start scale is not stated | E | A dialog whose entrance is `ScaleFade` with a stated transition is drawn as `Fade`, nothing scaled (no 0.8.3 preset states it); the field (`entrance_scale`) belongs to 0.8.4's specification, with a value | native-theme, connectors | M | NEW | design run 6, R7: the model states no scale to start from | 0.8.4 |
| style.rs, `TextStyle::centre_baseline`; widgets/calendar.rs | The calendar is measured at scale 1 only, the baseline rule at other scales on one control | M | K187's sizes and places are not measured at other scales (all sizes logical); from right to left its places and keys are (K235). K188's formula is measured at scales 1, 1.25 and 2 on a plain combo box (K240) | native-theme, connectors | S | NEW | K187, K188: `kde-measure/design-run-6/` holds scale 1 only, left to right | 0.8.3 |
| the connectors' state changes (`button.body`, `toolbar.button`, `input.field`, `list.container`, `slider.thumb`, `tab`, `combo_box.field`, `checkbox.indicator`, `radio.indicator`; also `scrollbar.thumb`, `list.header`) | Breeze's fades follow state flags and are drawn as one fade to the target look | E | A button's line and fill come at once and only leave in 100 ms; a field and a slider thumb mix from the other flag's look of that moment; a combo box has no fade; the check box's hover line comes back from its hidden progress and its pressed fill is at once: up to 148 colour steps for 100 ms (design run 8's tables) | native-theme, connectors | L | NEW | design run 8: C7, R13; kde-measure/design-run-8/ | 0.8.3 |
| presets/kde.rs, `calendar`; widgets/calendar.rs | The holiday colour's second condition is taken as met | D | No longer true (core C15): the application's own colour scheme is the theme's `Palette`, and with one the days of rest keep #800000 under high contrast; an accent alone is not a scheme | native-theme | - | K187 | highcontrasthelper.cpp `isHighContrastColorSchemeInUse`, kcolorschememanager.cpp `activateSchemeInternal` read, not measured; design run 15, Q5 | - |
| egui connector, `native_scroll`; egui's `DragValue` | A stock `ScrollArea` and a stock `DragValue` keep egui's look | F | The design, as L111: a stock `egui::ScrollArea` outside `native_scroll` draws egui's own handle, with no line and no fades; a stock `DragValue` is egui's number widget, not a spin box (design run 9, ruling 12) | egui | - | NEW | design run 9 | - |

## The KDE specification's fades and scroll bar pen (design run 10, 2026-12-16)

Not read from a comment: the limits that design run 10 leaves (kde-more.md K199, K207).

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' fades (S §2.5, R13) | A state change that arrives while another fade runs is not shown as from Qt's last tick | F | The design: Qt's one 16 ms timer makes it act up to 16 ms earlier (a fade started then runs up to one tick ahead, one turned then up to two, and the event's frame shows the last tick's progress; K207); a connector counts each fade from its own state change on its own frame clock | connectors | - | NEW | design run 10, G1 (`kde-measure/run10-pre/` `g1_timer.py`); design run 11, ruling 1 (`kde-measure/run11-pre/` `h1_button.py`, `h_event.py`) | - |
| presets/kde.rs, `scrollbar.thumb`; the connectors' scroll bar | The handle's line fades linearly from the idle look | E | Breeze's pen is the unpremultiplied mix of the idle colour (WindowText at 0.5) and the opaque hover or focus colour, so the opaque end's weight is `2 o / (1 + o)` (0.18, 0.46, 0.67, 0.75 at 0.1, 0.3, 0.5, 0.6), where the two pens, both at `frame_contrast`, mixed by `o` miss by 6.3 to 8.1 steps as measured (K199). The core's part is built (core C9.5: `ScrollbarWidget::idle_line_weight` 0.5 and `scrollbar_thumb_line_states`); open until each connector draws the handle's line from that helper | connectors | S | NEW | design run 10, "Found outside the groups"; M2 measured it on the pixel the pen covers whole (`kde-measure/run10/` `g9_pen.py`, `out_g9_summary.txt`: `2 o / (1 + o)` within 1.4 steps, light, dark and the test scheme at scales 1 and 2) | 0.8.3 |

## The KDE specification's indicator (design run 11, 2026-12-16)

Not read from a comment: the limits that design run 11 leaves (kde-more.md K211); its F row on Qt's timer is the one above
(design run 10), reworded.

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' check box and radio | The indicator is drawn as one fill and one line | E | Breeze lays the line twice on a checked or partial indicator and the hover line over the line: 43 to 60 steps on the partly covered pixels at rest, 62 to 92 hovered, 11 to 13 on a hovered unchecked one (K211). The core's part is built (core C10: `indicator_passes`, `hover_line_over`); open until each connector draws the passes | connectors | S | NEW | design run 11 M2 (`kde-measure/run11/` `k211_strokes.py`, `out_k211_summary.txt`) | 0.8.3 |
| the connectors' check box | Its hover line lies on the line's own path | U | Breeze's lies 0.0005 px outside it; Qt's rasteriser shows that at scale 2 on 3 to 16 corner pixels by 3 to 4 steps, also during the fade (K211); below any toolkit's rasteriser | connectors | - | NEW | design run 11 M2: the `hover` way against `control`; design run 11b M4: the fade; the mechanism in Qt is not established | - |

## The KDE specification's colour combo box (design run 12, 2026-12-16)

Not read from a comment: the limit that design run 12 leaves (kde-more.md K213, K214).

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' colour combo box | Its rows are drawn as a text combo's (a 0.3 fill over the whole row; the label in Text on the current row), 10 rows for 13, no custom row | E | KDE draws a list row's highlight as a ring 2 / 1 inside the row in four looks, 13 rows, and row 0's text alone or over a custom colour (K213, K214). The core's part is built (core C11: `ColorSwatch::highlight_margin`, `text_inset`, `dark_text_above`, `max_rows`, `text_on`); open until each connector draws its colour list from them | connectors | S | NEW | design run 12 (`kde-measure/kcolorcombo/`) | 0.8.3 |

## The KDE specification's fill extents (design run 13, 2026-12-16)

Not read from a comment: the limits that design run 13 leaves (kde-more.md K215 to K218). L26 (gpui) and L125 (iced on
tiny-skia) close for every part the connector's own painter draws once the first row's work is in; they stay for the parts
upstream's widgets draw, inside the second row.

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' part painters | They read `align` as the line's place against the box | E | A `Center` or `Outside` line is drawn half or wholly outside the part (windows-11 today; kde-breeze from core C12 on); closed when each painter draws the line inside the box and the fill to the extent `align` names | connectors | M (each) | NEW | design run 13 (read: iced `src/paint.rs`, gpui `src/widgets/frame.rs` and `button.rs`, egui `src/mapping.rs`) | 0.8.3 |
| the connectors' toolkit-drawn parts | A part a toolkit's own widget draws ends its fill where the toolkit does | E | Under an opaque line the corner pixels it covers partly differ from Breeze. Fill under the whole line (gpui's quad, iced on tiny-skia): a button up to 20 steps on 56 px, a slider's handle 37 on 96, a selected row 83 on 64, a pressed menu item 71 on 64, a field 7 on 40, a panel on its window 9 on 40, on a contrasting ground 112 on 60. Fill to the line's inner edge (egui's rect, iced on wgpu): 19 on 44, 35 on 73, 64 on 52, 56 on 52, 5 on 28, 7 on 18, 69 on 52 (the worst step and the most pixels over 2 steps in any of the four runs). Under a translucent line the contract's one colour is exact at scale 1 and one tone for Breeze's two at scale 2, about half the first way's figure (a hovered scroll bar handle about 40 of 79; computed, not measured). Each connector lists the parts its own painters do not reach | connectors | by part | NEW | design run 13 (`kde-measure/fill-extent/` `out_summary.txt`, the ways `inside` and `outside`) | 0.8.3 |

## The egui connector's texts (2026-12-16)

Not read from a comment: what the trial of K188's row in egui's own widgets left.

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| egui README, Limits | The row of a text egui's own `Button` or `Label` places | U | At scale 1 it stands 1 px low at 7 pt (Hack, Ubuntu Light) and at 13.5 pt (Hack), and on KDE's row (K188) at 9 and 10 pt; at 1.25, 1.5 and 2 it is 1 px off in some boxes. No setting of egui's moves a row inside its line, `[toolkit]`; the widgets crate's own texts stand on KDE's row | egui | - | NEW | the trial in boxes 30, 32 and 34 high, the figures in the README's entry | - |

## The KDE specification's leftovers (design run 15, 2026-12-16)

Not read from a comment: the limits that design run 15 leaves (kde-more.md K180, K224, K241 to K244).

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| the connectors' number field, its keys and focus | Ctrl with an arrow key and Page Up or Down step 10, a step selects the whole number, and a press on an arrow gives the field the focus, under every theme | M | These are Qt Widgets' (K243); measure Windows, macOS and GNOME. Until then they are kept under every theme, as the combo box's keys (L237) | connectors | M | NEW | K243; design run 15, Q8. Run: the same steps on each platform | 0.8.4 |
| the connectors' number field, a held key | A held Up or Down steps once per key event of the system | F | The design: Qt's own 30 ms timer after 500 ms is its misreading of 30 steps a second as a period (K243) | connectors | - | NEW | design run 15, Q8 | - |
| the connectors' number field, its decimal separator | A number is shown and read with `.` unless the application gives its separator | U | The model has no number locale: KDE's Qt writes and reads a spin box's number in the widget's `QLocale` (hu_HU shows 0,30) and, for a range of 1000 or more, takes group separators in typed text. The separator is the application's to give (iced: `NumberField::decimal_separator`; gpui: `NumberFieldState::decimal_separator`; egui: `SpinBox::decimal_separator`) | connectors | - | NEW | qspinbox.cpp `validateAndInterpret` (qtbase v6.12.1); review of iced's number field, item 4 | - |
| the connectors' number field, its group separator | Typed text is read with `,` between groups of digits, where the range reaches 1000 from zero, unless the application gives its separator | U | The model has no number locale: KDE's Qt reads a spin box's group separators in the widget's `QLocale`. The separator is the application's to give (iced: `NumberField::group_separator`; gpui: `NumberFieldState::group_separator`; egui: `SpinBox::group_separator`) | connectors | - | NEW | qspinbox.cpp `validateAndInterpret` (qtbase v6.12.1), as `prep/number-field-qt-validator.md` describes it | - |
| presets/kde.rs, `message.icon` DISABLED; `icons::gray_icon` | A disabled message's icon is greyed by `qGray`, Kirigami's shader takes 0.2126 r + 0.7152 g + 0.0722 b | F | Nothing draws it today: of the three connectors gpui alone has a message widget, and it has no disabled state. It becomes an error the day a connector's message can be disabled, and needs the weights stated then: a stated colour would paint the emblem's white glyph over. The discs' greys by the shader and by `qGray`: information 154 and 144, success 140 and 115, warning 135 and 142, error 101 and 121, half as far apart as seen (computed, not measured) | native-theme, connectors | M | NEW | K224, K244 | - |
| the connectors' tab bars | The selected tab has a line under it, or the toolkit's own outline, and an accent line with square ends | E | Breeze's selected tab is open at its bottom: a line on three sides, the upper corners 5, the lower square, and an accent line cut from that outline (K249, measured). The core's part is built (core C16: a stroke per side whose bottom has no width, corners that differ, on `tab.tab` and `tab.indicator`); no connector's reader takes such a stroke as one line or such corners as one radius, so open until each draws them (egui: built, `mapping::build::drawn_tab` and the showcase's tab bar, open at the bottom; egui's own `Button` in the tab scope closes the outline) | connectors | M | NEW | K249; the connectors' `stroke_width_of`, `radius_of` read | 0.8.3 |
| a tab bar in document mode that fills its width | The look of Breeze's expanding bar is not stated | F | The model does not know this kind of bar and no connector has one: 34 high, the accent line with square ends over the whole tab, the selected fill Highlight at 0.2, side lines but none at the bar's two ends (K249, measured) | native-theme | - | NEW | K249 (`renderStaticTabBarTab`) | - |
| the connectors' combo box | Its width, and an editable one's arrow | E | Breeze makes a combo box as wide as its widest item and 30 from that text's end to the frame's trailing edge, and centres an editable one's arrow 12 from that edge, a plain one's 11 (K250, measured). The core's part is built (core C17: `ComboBoxWidget::text_end_room`, `edit_arrow_inset`); until a connector reads them its box sized to its rows has another width than KDE's (egui: built, `combo_box::ComboBox` and `show_editable` read both) | connectors | S | NEW | K250 | 0.8.3 |

## The egui connector from right to left (2026-12-16)

Not read from a comment: what mirroring the egui widgets by K246 left.

| file, heading | limit | class | what is wrong | crate | size | already in | checked how | release |
|---|---|---|---|---|---|---|---|---|
| egui-widgets, the text fields | Hebrew or Arabic text stands at the left of its field | U | Qt puts a field's text by the text's own direction (K246); egui's `TextEdit` has one alignment for the field and nothing that tells its text's direction. The left is right for Latin text, the placeholder and an empty field's caret | egui | - | NEW | K246; egui 0.38.0 `widgets/text_edit/builder.rs` (read) | - |
| egui README, Limits, Scroll bars | A vertical scroll bar stays at the right from right to left | U | Breeze's is at the left (K246); egui's `ScrollArea` has no option for the side | egui | - | NEW | K246; the README's entry | - |

## Counts

The second row of design run 13 is sized by part, so it stands in no size column.

| class | rows | NEW | NEW, S | NEW, M | NEW, L |
|---|---|---|---|---|---|
| E | 134 | 84 | 37 | 35 | 11 |
| M | 28 | 21 | 16 | 4 | 1 |
| V | 5 | 0 | 0 | 0 | 0 |
| U | 11 | 8 | 0 | 0 | 0 |
| D | 11 | 0 | 0 | 0 | 0 |
| F | 27 | 5 | 0 | 1 | 0 |
| all | 216 | 118 | 53 | 40 | 12 |

Several NEW rows need one piece of work: a Button of our own for gpui (four rows) and for egui (four), a menu item (three)
and a table header and row (three) for egui, a text field for iced (three), and the border of one side in each connector
(two rows in gpui and egui, one in iced).
