# Draft: iced_aw issue: `Spinner` has no style of its own

A draft for the iced_aw repository, not posted; the maintainer decides whether and when it is filed
(docs/todo.md, backlog 3622). Checked against iced_aw 0.14.1 as published on crates.io.

---

**Title:** `Spinner` has no `Style`, `Catalog` or `style`/`class` setter; its colour comes only from the
parent's text colour

**What happens.** `Spinner` (`src/widget/spinner.rs`) has the setters `width`, `height` and
`circle_radius`, and nothing else (its `rate` field has no setter either). Its `draw` ignores the `theme` argument
(`_theme`) and fills its circle in `style.text_color`, the `renderer::Style` its parent hands down. There is
no `spinner::Style`, no `Catalog` for it in `src/style/` (which has one for most other widgets: `badge`,
`card`, `tab_bar`, `sidebar`, `number_input`…), and no way to give a spinner a colour of its own other
than wrapping it in a widget that changes the text colour it passes down, such as a `container` with a
`text_color`.

So an application or a theme crate cannot style a spinner through iced's catalog the way it styles every
other widget, cannot tell a spinner's colour from the text around it, and cannot give it a background or
a second colour for the track.

**Reproduction.** There is nothing to call: `Spinner::new().style(...)` and `Spinner::new().class(...)`
do not exist. The one way to colour it:

```rust
use iced::widget::container;
use iced_aw::Spinner;

let spinner = container(Spinner::new())
    .style(|_theme| container::Style { text_color: Some(iced::Color::from_rgb(0.2, 0.5, 0.9)), ..Default::default() });
```

**Expected.** A spinner styled as the crate's other widgets are: a `spinner::Style` (at least the circle's
colour), a `Catalog` with a default class that keeps today's look (the parent's text colour), and
`style`/`class` setters.

**Suggested fix.** Add `src/style/spinner.rs` with `Style { circle_color: Option<Color> }` (or a colour
read from the palette), `Catalog for Theme` whose default class returns `None`, so `draw` falls back to
`style.text_color` as now, and `Spinner::style`/`Spinner::class` as `Badge` has them; `draw` then reads
`theme.style(&self.class, Status::Active)`.
