# Draft: iced_aw issue: `Tabs::operate` never visits its own tab bar

A draft for the iced_aw repository, not posted; the maintainer decides whether and when it is filed
(docs/todo.md, backlog 3622). Checked against iced_aw 0.14.1 and iced_test 0.14.0 as published on
crates.io.

---

**Title:** `Tabs::operate` skips the `TabBar`, and under `TabBarPosition::Bottom` hands the content the
bar's layout

**What happens.** `Tabs::layout` (`src/widget/tabs.rs`, `impl Widget for Tabs`) returns a node whose
children are `[tab_bar_node, tab_content_node]` under `TabBarPosition::Top` and
`[tab_content_node, tab_bar_node]` under `TabBarPosition::Bottom`; the widget tree holds the bar's state in
`tree.children[0]` and the contents' in `tree.children[1]`. `Tabs::operate` reports the container and then
operates only `self.children[active_tab]`, with `layout.children().nth(1)` ("TabBar is 0th child,
contents are 1st node"):

1. The tab bar is never operated, although `TabBar` has an `operate` of its own (`src/widget/tab_bar.rs`,
   `fn operate`) that exposes every label to an operation. So `iced_test::Simulator::find("Second")` and
   `click("Second")` fail with `SelectorNotFound` for a tab labelled "Second", and a test cannot switch
   tabs the way a user does.
2. Under `TabBarPosition::Bottom` the second child is the tab bar's node, so the active content is
   operated with the bar's layout: its widgets are reported at the bar's place, and a content whose
   `operate` expects children the bar's node lacks can panic (iced_widget 0.14.2's `Container::operate`
   unwraps `layout.children().next()`).

**Reproduction (sketch).**

```rust
use iced::widget::text;
use iced_aw::{TabLabel, Tabs};

#[derive(Clone, Debug, PartialEq)]
enum Message { Chosen(usize) }

let tabs = Tabs::new(Message::Chosen)
    .push(0, TabLabel::Text("First".into()), text("one"))
    .push(1, TabLabel::Text("Second".into()), text("two"))
    .set_active_tab(&0);
let mut ui = iced_test::simulator(tabs);
assert!(ui.find("Second").is_ok()); // fails: SelectorNotFound
```

With `.tab_bar_position(iced_aw::TabBarPosition::Bottom)` added, `ui.find("one")` reports the text at
the bar's bounds.

**Expected.** An operation visits the tab bar's labels at their places and the active content at its
own, whichever side the bar is on.

**Suggested fix.** In `Tabs::operate`, pick the two child layouts by `self.tab_bar_position` (Top:
bar first; Bottom: content first), and inside the same `traverse` operate `self.tab_bar` with
`&mut tree.children[0]` and the bar's layout, then the active content with its own layout.
