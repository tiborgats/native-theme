# Draft: iced_aw issue: `ContextMenu::operate` hands the open menu the underlay's layout

A draft for the iced_aw repository, not posted; the maintainer decides whether and when it is filed
(docs/todo.md, backlog 3622). Checked against iced_aw 0.14.1, iced_widget 0.14.2 and iced_test 0.14.0 as
published on crates.io.

---

**Title:** `ContextMenu::operate` operates the open menu with the underlay's layout

**What happens.** While a `ContextMenu` is shown (`show` set by a right click, or forced by `ContextMenu::open(true)`),
`Widget::operate` (`src/widget/context_menu.rs`, `impl Widget for ContextMenu`, `fn operate`) diffs the
overlay element and calls `content.as_widget_mut().operate(&mut state.children[1], layout, renderer,
operation)` with `layout`, the layout of the *underlay*. The menu's element never had that layout laid
out for it: its widgets read the underlay's node as their own.

Two consequences:

1. An operation sees the menu's widgets at the underlay's bounds, and the underlay not at all, so a
   `widget::Id` or text selector (`iced_test::Simulator::find`, `iced_selector`) finds a menu entry at
   the wrong place, and the underlay's widgets cannot be found while the menu is open.
2. Where the menu's element expects children in its layout that the underlay's node does not have, it
   panics. For example, iced_widget 0.14.2's `Container::operate` takes `layout.children().next().unwrap()`;
   a menu whose content is a `container` over an underlay whose node has no child (a `Text`, a `Space`)
   panics on the first operation run while the menu is open.

**Reproduction (sketch).**

```rust
use iced::widget::{column, container, text};
use iced_aw::ContextMenu;

let underlay = text("Right-click me");
let menu = ContextMenu::new(underlay, || container(column![text("Copy"), text("Paste")]).into())
    .open(true);
let mut ui = iced_test::simulator(menu);
// Panics inside Container::operate (layout.children().next().unwrap()),
// or, with an underlay whose node has a child, reports "Copy" at the
// underlay's bounds.
let _ = ui.find("Copy");
```

**Expected.** While the menu is open, `operate` visits the underlay with its own layout, and the menu
from `Widget::overlay`'s `overlay::Element` with the layout laid out for it (iced runs operations over
overlays through `overlay::Element::operate`). Nothing panics.

**Suggested fix.** In `ContextMenu::operate`, always operate the underlay with `layout`, and drop the
branch that operates the overlay element there. Nothing else is needed: the context menu's overlay
(`src/widget/overlay/context_menu.rs`, `impl overlay::Overlay`, `fn operate`) already operates the menu's
element with the overlay's own content layout, and iced_runtime 0.14.0's `UserInterface::operate` runs
every operation over the root's overlay after the root, so the menu is visited there, once, at its real
place.
