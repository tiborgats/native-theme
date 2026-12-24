# Draft: iced_aw issue: a hovered selected tab loses its selected look in `TabBar` and `Sidebar`

A draft for the iced_aw repository, not posted; the maintainer decides whether and when it is filed
(docs/todo.md, backlog 3622). Checked against iced_aw 0.14.1 as published on crates.io.

---

**Title:** `TabBar` and `Sidebar` style a hovered tab as `Status::Hovered` whether or not it is the
active one, so the active tab's look is lost under the pointer

**What happens.** Both widgets pick a tab's status by testing the pointer before the selection:

- `TabBar` (`src/widget/tab_bar.rs`, `impl Widget for TabBar`, `fn update`): `if cursor.is_over(...)
  { Status::Hovered } else if i == active_idx { Status::Active } else { Status::Disabled }`;
- `Sidebar` (`src/widget/sidebar/sidebar.rs`, the function that draws a tab): `if is_mouse_over
  { Hovered } else if is_selected { Active } else { Disabled }`.

`crate::style::Status` (`src/style/status.rs`) is a plain enum (`Active`, `Hovered`, `Pressed`,
`Disabled`, `Focused`, `Selected`) with no "selected" flag that `Hovered` could carry, and the style
function gets the status alone. So while the pointer is over the active tab, the style function is
called exactly as for a hovered inactive tab, and no style function can draw the active tab as active
under the pointer: the active tab's background, border and text colour switch to the hovered look and the
bar no longer shows which tab is open.

`SelectionList` (`src/widget/selection_list/list.rs`, `fn draw`) tests the selection first (a selected
row is styled `Status::Selected`, hovered or not), and does not have the defect.

**Reproduction.** A `TabBar` (or `Tabs`) whose style function draws `Status::Active` with a coloured
background and `Status::Hovered` with a light one: point at the active tab. Its background turns light,
exactly like an inactive tab under the pointer.

```rust
use iced_aw::{TabBar, TabLabel, style::{Status, tab_bar}};

let bar = TabBar::new(|i: usize| i)
    .push(0, TabLabel::Text("One".into()))
    .push(1, TabLabel::Text("Two".into()))
    .set_active_tab(&0)
    .style(|theme: &iced::Theme, status| match status {
        Status::Active => tab_bar::Style { tab_label_background: iced::Color::from_rgb(0.2, 0.4, 0.8).into(), ..tab_bar::primary(theme, status) },
        _ => tab_bar::primary(theme, status),
    });
// Hover "One": it is drawn with Status::Hovered, its blue background gone.
```

**Expected.** The active tab can keep its look under the pointer: either the selection is tested
first, as `SelectionList` does (the active tab styled `Active`, or `Selected`, hovered or not), or the
style function is told both (for example a hovered status that says whether the tab is selected).

**Suggested fix.** The smallest change: test `i == active_idx` (`TabBar`) and `is_selected`
(`Sidebar`) before the pointer, as `SelectionList` does. Where a hovered active tab should look different
from a resting one, pass the style function both facts instead, for example by styling a hovered active
tab with `Status::Selected` and a resting one with `Status::Active`, documented on the catalog.
