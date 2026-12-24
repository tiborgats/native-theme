# Draft: iced_aw issue: `Card`'s close button ignores the card's class

A draft for the iced_aw repository, not posted; the maintainer decides whether and when it is filed
(docs/todo.md, backlog 3635). Checked against iced_aw 0.14.1 and iced_widget 0.14.2 as published on
crates.io.

---

**Title:** `Card::on_close`'s button is drawn in the default class's `close_color`, never the card's
own

**What happens.** `Card::on_close` (`src/widget/card.rs`) builds the close button at once
(`create_close_button`): an iced `button` around the cancel glyph, styled by a closure that computes
`<Theme as Catalog>::style(theme, &<Theme as Catalog>::default(), Status::Active)` and takes that style's
`close_color` as the button's `text_color`. The card's own `class`, set by `Card::style` or `Card::class`
before or after `on_close`, is never read there.

When the card is drawn, it does hand the button the right colour: it draws the button with
`renderer::Style { text_color: style.close_color }` from the card's own style. But an iced button draws
its content in its *own* style's `text_color` (iced_widget 0.14.2 `button.rs`, `impl Widget for Button`,
`fn draw`: the content is drawn with `renderer::Style { text_color: style.text_color }`), so that colour
is dropped.

The default class is `primary` (`src/style/card.rs`, `impl Catalog for Theme`, `fn default`), whose
`close_color` is white (`backing_with_text(theme, colors::PRIMARY, colors::WHITE)`). So under every class
the close glyph is white: `card::Style::close_color` has no effect at all, and on a light head (the
`light` or `white` class, or a custom one) the glyph is white on it too.

**Reproduction.**

```rust
use iced::widget::text;
use iced_aw::{Card, style::card};

#[derive(Clone, Debug)]
enum Message { Close }

let card = Card::new(text("Head"), text("Body"))
    .on_close(Message::Close)
    .style(|theme: &iced::Theme, status| card::Style {
        close_color: iced::Color::from_rgb(0.8, 0.1, 0.1),
        ..card::light(theme, status)
    });
// The close glyph is drawn white on the light head, not red.
```

**Expected.** The close glyph is drawn in the `close_color` of the card's own style.

**Suggested fix.** Let the card's colour reach the glyph: give the close button a style that keeps the
colour it is drawn with, for example by building the button in `Card::draw`'s place of use from the
card's class, or by drawing the glyph as a `Text` in `style.close_color` and handling its press in
`Card::update` over the close button's layout, so that the class set at any point before `view` returns
is the one used.
