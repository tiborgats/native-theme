# Draft: iced_aw issue: `SelectionList` reports its rows to an operation in list-local coordinates

A draft for the iced_aw repository, not posted; the maintainer decides whether and when it is filed
(docs/todo.md, backlog 3622). Checked against iced_aw 0.14.1, iced_core 0.14.0 and iced_test 0.14.0 as
published on crates.io.

---

**Title:** `SelectionList`'s `operate` places its option texts at the list's origin, not on screen

**What happens.** The list inside a `SelectionList` (`src/widget/selection_list/list.rs`,
`impl Widget for List`, `fn operate`) exposes each option to an operation as a virtual `Text` with the
layout `Layout::with_offset(Vector::new(0.0, option_height * i as f32), &text_node)`, `text_node` a
`Node` with a size and no position. The offset is the row's place inside the list alone: the list's own
`layout.bounds()` origin (read just above it for the width) is never added. Every option is reported as
if the list stood at (0, 0) of the window, scrolled to its top, while `draw` paints row `i` at
`bounds.y + option_height * i` in the list's real bounds.

So an operation that reads bounds (`iced_test::Simulator::click` points the cursor at the centre of the
target it finds) finds the right text at the wrong place: in any layout where the list is not at the
window's top left, `click("an option")` presses elsewhere, and the option is not chosen.

**Reproduction (sketch).**

```rust
use iced::widget::{column, text};
use iced_aw::SelectionList;

let options = vec!["One".to_string(), "Two".to_string()];
let view = column![
    text("A heading that moves the list down"),
    SelectionList::new(&options, |_, chosen| chosen),
];
let mut ui = iced_test::simulator(view);
// Points the cursor at the option's reported bounds, near the window's top,
// over the heading: no message is produced.
let _ = ui.click("Two");
assert_eq!(ui.into_messages().collect::<Vec<_>>(), vec!["Two".to_string()]); // fails
```

**Expected.** The texts are reported where they are drawn: row `i` at `bounds.x`,
`bounds.y + option_height * i`.

**Suggested fix.** Add the list's origin to the offset:
`Layout::with_offset(Vector::new(bounds.x, bounds.y + option_height * i as f32), &text_node)`. Scrolling
needs nothing more: the list is the content of iced_widget's `Scrollable`, which hands the operation its
translation (`Operation::scrollable`) before it visits the content, as it does for any other content.
