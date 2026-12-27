# GPUI Kit: a hook for a dock's small buttons — rationale and request draft

- For GPUI Kit's tracker (<https://github.com/longbridge/gpui-kit/issues>, the `repository` of
  gpui-component and gpui-base).
- Status: **a draft, nothing in this file is posted.** The request is sent only with the
  maintainer's approval. Written 2026-12-26 for 0.8.3, from the ruling that made the backlog entry
  2990's dock part `[toolkit]` (`docs/todo.md`, `(backlog 2990)`; limits.md, *gpui's dock buttons
  and Markdown lists*).
- Read against gpui-component and gpui-base 1.0.0 and 1.1.0, where everything below is the same
  except the tab variant setting, which 1.1.0 adds. Paths are within each crate as published on
  crates.io; places are named by item, not by line.
- No native-theme GitHub issue asks for this, so the file has no issue number: it is named after
  the tracker it is for.

## 1. What is wrong

A dock's small buttons — the zoom button, the panel menu's button, a tab's close button and the
buttons that fold a dock — are gpui-component's ghost buttons, filled with `tokens.accent` under the
pointer (`src/button/button.rs`, `ButtonVariant::Ghost`'s hovered colours). native-theme maps
`accent` to the platform's selection tint, so under a desktop theme a hovered dock button turns into
a selection-coloured pill, where the platform draws a flat tool button's own hover (KDE Breeze: the
look `toolbar.button` states per state, which native-theme-gpui's `widgets::Button` already draws
for every flat button it builds itself).

## 2. Why the connector cannot draw them

The buttons are built inside gpui-component's tab bar skin, `TabGroupSkin` (`src/dock/tab_panel.rs`),
which is `pub(crate)`: `render_toolbar` and `dock_toggle_button` call `Button::new(..).ghost()`, the
tab's close button takes a `ButtonCustomVariant` of fixed tokens, and a panel's own buttons from
`Panel::toolbar_buttons` are turned into `.xsmall().ghost()` there too. Nothing outside the crate
can reach one of them.

gpui-base's `TabGroupRenderer` is public, so a renderer of one's own can draw the whole tab bar. It
cannot draw it as gpui-component does, because what the bar needs is crate-private:

| Needed for | Private item (gpui-component) |
|---|---|
| Telling the application that the user folded or unfolded a dock | `DockToggleEvent`'s fields; only `toggle_dock_by_user` and `report_user_toggle` (`src/dock/mod.rs`, `pub(crate)`) make one |
| Following the settings an application makes on `DockSkin` | `SkinShared`: `set_close_button_visible` and (1.1.0) `set_tab_variant` have no public getter |
| The drag preview | `DragPanelPreview`'s field `panel` |
| The panel's title, the zoom decision, the panel menu | `panel_title`, `zoom_control`, `panel_menu` |
| The tooltips and the menu's entries ("Dock.Collapse", "Dock.Zoom In", "Dock.Close") | gpui-component's own `rust_i18n` locale |

The other ways were weighed and refused: swapping the global `Theme` around the bar's layout on
every frame wakes every observer of the theme; setting `accent` itself to the flat button's hover
recolours every other widget that reads `accent`.

## 3. What to ask

One hook, whichever is smallest for upstream; any of them settles it:

1. **A button builder on `DockSkin`** (preferred): a function the skin calls for each small button
   it makes, given the button's role (zoom, menu, close tab, fold dock), returning the `Button` to
   use, so a caller can set a variant (`ButtonCustomVariant`) or a style refinement.
2. **A variant setting on `DockSkin`**, as `set_tab_variant` (1.1.0) is: the `ButtonVariant` or
   `ButtonCustomVariant` its small buttons take.
3. **The private items of §2 made public**, so a `TabGroupRenderer` of one's own can draw the whole
   bar with the same behaviour. This is the largest change for upstream and for us.

## 4. The request, as it would be posted

> **Title:** dock: a way to style the tab bar's small buttons
>
> The tab bar `DockSkin` draws builds its zoom, panel-menu, close-tab and dock-fold buttons as
> ghost buttons inside `TabGroupSkin` (`src/dock/tab_panel.rs`), which is crate-private, so an
> application cannot give them another look. A ghost button is filled with `accent` under the
> pointer; a theme that maps `accent` to the platform's selection tint (to match a desktop such as
> KDE Plasma, whose flat tool buttons hover differently) then shows a selection-coloured pill on
> every hovered dock button.
>
> A `TabGroupRenderer` of one's own does not get there either: drawing the whole bar needs
> `DockToggleEvent` (its fields are private, so an own fold button cannot report the user's toggle),
> the close-button and tab-variant settings (no getters), `DragPanelPreview` (a private field) and
> the crate's translated strings.
>
> Could `DockSkin` take a builder for these buttons, called with the button's role and returning the
> `Button` to use? A setting for the variant they take, like `set_tab_variant`, would do as well.

## 5. Until then

The README of native-theme-gpui says so under *Limits*, *A dock's small buttons*; limits.md holds
the row, and the backlog entry 2990 stays `[toolkit]` until a GPUI Kit release has the hook.
