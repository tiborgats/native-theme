# Issue #4: the divider of gpui-component's `Settings` view — rationale

Status: **a draft**, written 2026-12-26 by the gpui lane's writer 12 for 0.8.3. Nothing in
this file is posted: the upstream request (§5) and the reply (§6) go out only with the
maintainer's approval. Not yet checked by a review pass.

It continues `docs/todo.md`, the entry *gpui: Settings and dock splitters draw upstream's
renderer* (backlog 5523), and the limits row *gpui's Settings divider* in
`docs/todo_v0.8.3_correct-values-facts/limits.md`. The upstream requests already drafted for
issue #4 are in [`0004_kde-hand-overrides-upstream-requests.md`](0004_kde-hand-overrides-upstream-requests.md);
the request below would join them.

Sources: gpui-component 1.1.0, gpui-base 1.1.0 and gpui 0.3.0, read in the crates as published
on crates.io (the versions the workspace locks with GPUI Kit 1.1.0). Paths are within each
crate. Nothing was built or run for this document; every statement below is from reading
the sources.

## 1. What a user sees

A `Settings` view has a sidebar listing its pages and, beside it, the open page. Between the
two is a divider the user can drag to make the sidebar wider or narrower. Under every theme,
that divider is drawn as gpui-component draws it: a 1 px line in the theme's `border` colour
and, while the pointer is over it, held or dragging, a rounded bar (a "pill") 3 px thick in
`muted_foreground` that grows from 20 px to 28 px to 44 px long. The theme's splitter
(`splitter.handle` at `splitter.divider_width`), which the connector draws in every resizable
group an application builds with `widgets::h_resizable` or `v_resizable` and in a dock's
splits (`widgets::DockSkin`), does not reach it. Under kde-breeze this is a visible
difference from a Qt application's splitter.

## 2. What stops it

1. **No setter.** `Settings` builds the divider itself: its render builds the sidebar and the
   page inside gpui-component's `h_resizable` (`src/setting/settings.rs`,
   `RenderOnce for Settings`), and `h_resizable` installs gpui-component's own handle look
   (`src/resizable.rs`, `h_resizable` and `resize_handle_appearance`). `Settings`' builder
   methods are `searchable`, `sidebar_width`, `sidebar_size_range`, `page`, `pages`,
   `section`, `with_group_variant`, `sidebar_style`, `default_selected_index`,
   `header_style` and `state` (`src/setting/settings.rs`); none takes a handle renderer.
   `sidebar_style` refines the sidebar element, not the handle that gpui-base places beside
   it.
2. **Private sizes.** The pill's thickness (`INDICATOR_THICKNESS`, 3 px) and its length and
   strength in each state (`indicator`) are private to `src/resizable.rs`; gpui-base's
   handle width and hit band (`HANDLE_SIZE`, 1 px, and `HANDLE_PADDING`, 4 px) are
   `pub(crate)` (gpui-base `src/resizable/resize_handle.rs`).
3. **Shared colours.** The line takes `border` and the pill `muted_foreground`
   (`src/resizable.rs`, `render_resize_handle_with`). Both are global colours that most other
   widgets read too, so setting them for the divider changes everything else.
4. **The pill cannot be hidden without blocking the drag.** An application could try to lay
   an element of its own over the divider. If that element occludes (`occlude`, gpui's
   `HitboxBehavior::BlockMouse`), gpui's hit test stops at it (gpui 0.3.0 `src/window.rs`,
   `hit_test`), so the handle under it is never hovered and never dragged. If it does not
   occlude, the pointer reaches the handle, but the element cannot follow the divider: where
   the divider is lies in the resizable group's own state, which gpui-base keeps keyed in
   the window when the caller gives none (gpui-base `src/resizable/panel.rs`,
   `use_keyed_state` unless `with_state` is called), and `Settings` gives none, so no call
   hands the divider's place to the application.

The dock's outer edge has the same cause: gpui-component's dock skin builds that handle
inside its `render_dock` with gpui-component's look (`src/dock/dock.rs`, `resize_handle`),
which no renderer hook reaches; the connector's `widgets::DockSkin` themes the dock's splits
only. The README's *Limits* names both.

## 3. Options

**A. Ask GPUI Kit for a way in, and keep the limit documented until then.**
- For: the change is small upstream (a setter on `Settings` that passes a
  `ResizeHandleRenderer` to its `h_resizable`, the same `with_handle_appearance` gpui-base's
  group already has); the connector would then pass `widgets::splitter_handle` as it does for
  its own groups; nothing is built twice.
- Against: the timing is upstream's; until then the divider keeps gpui-component's look.

**B. A settings view of the connector's own on gpui-base's resizable group.**
- For: the theme's splitter at once, with no upstream change.
- Against: `Settings` is a large widget (sections, pages, search with its clear button,
  revealing and tinting an item, the stacked layout at 480 px or less, its accessibility);
  rebuilding it to change one line is a rewrite the project does not take for a single part,
  and it would drift from upstream with every release.

**C. Cover the pill with an element of the application's own.**
- Against: §2.4: an occluding cover blocks the drag, and a non-occluding one cannot follow
  the divider. Rejected.

**D. Change the global `border` and `muted_foreground` colours.**
- Against: §2.3: every widget that reads them would change. Rejected.

## 4. Decision

A: the limit stays documented (README *Limits*, the limits row, class U, whose entry is
backlog 5523's), and the request in §5 joins the issue #4 requests to GPUI Kit, sent with
them when the maintainer approves. B is not taken: a rewrite of a whole widget for one part.

## 5. Upstream request — draft, not posted

For GPUI Kit's tracker (<https://github.com/longbridge/gpui-kit/issues>):

> **`Settings`: let the caller choose the divider's look**
>
> `Settings` lays out its sidebar and page in gpui-component's `h_resizable`
> (`src/setting/settings.rs`, `RenderOnce for Settings`), which installs
> `resize_handle_appearance` (`src/resizable.rs`). An application that draws its other
> splitters with its own `ResizeHandleRenderer` (gpui-base's
> `ResizablePanelGroup::with_handle_appearance`) has no way to give the `Settings` divider
> the same look: none of `Settings`' builder methods takes a renderer, the pill's sizes are
> private (`INDICATOR_THICKNESS`, `indicator`), and the colours are the global `border` and
> `muted_foreground`. Could `Settings` take an optional `ResizeHandleRenderer` (say
> `Settings::handle_appearance`) and pass it to its `h_resizable` with
> `with_handle_appearance`, keeping today's look as the default? The same for the handle at a
> dock's outer edge, which `DockSkin::render_dock` builds with `resize_handle`
> (`src/dock/dock.rs`) where no `DockAreaRenderer` hook reaches it, would let a skin that
> themes the splits theme the edges too.

## 6. Reply for issue #4 — draft, not posted

> One more difference from KDE you may notice: in a gpui application's
> settings page, the thin line between the list of pages on the left and the page on the right
> (the one you can drag to make the list wider) does not look like KDE's splitter.
>
> That line is drawn by GPUI Kit, the library the gpui application is built with, not by
> native-theme. GPUI Kit draws it itself every time and gives us no way to tell it how it
> should look: no option for its colour or thickness, and the sizes are kept inside the
> library. Everywhere else, where the application builds such a divider itself, native-theme
> draws KDE's splitter.
>
> We have written a short request to the GPUI Kit developers asking for an option to change
> that line, and we will use it as soon as it exists. Until then this one line keeps GPUI
> Kit's look; nothing else on the page is affected.

## 7. What was checked, and what was not

- Checked by reading gpui-component 1.1.0 (`src/setting/settings.rs`, `src/resizable.rs`,
  `src/dock/dock.rs`), gpui-base 1.1.0 (`src/resizable/panel.rs`,
  `src/resizable/resize_handle.rs`) and gpui 0.3.0 (`src/window.rs`, `hit_test`;
  `src/elements/div.rs`, `should_insert_hitbox`).
- Not checked: no build or run. The cover of §3 C was not tried in code; it is rejected from
  the sources (§2.4). Whether GPUI Fast's hit test stops at a blocking hitbox as gpui 0.3.0's
  does was not read.
- The reply speaks of KDE because issue #4's earlier rationales are about the KDE look
  (`0004_kde-*.md`); the maintainer confirms the wording fits the thread before sending.
