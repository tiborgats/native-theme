# Rationale: `iced_aw`'s `Card` close button and the connector (backlog 3635)

Written in iced round 62 (2026-12-26) after the ruling that backlog 3635 is `[toolkit]`. Nothing here is
posted; the maintainer decides whether and when the upstream draft
(`iced-aw-upstream_card-close-button-class.md`) is filed.

## Facts checked

Read in iced_aw 0.14.1 and iced_widget 0.14.2 as published on crates.io (the versions Cargo.lock pins).

1. `Card::on_close` builds its close button at once (`src/widget/card.rs`, `Card::on_close`, which calls
   `create_close_button`). The button's style closure computes the card style of
   `<Theme as Catalog>::default()` and uses that style's `close_color` as the button's `text_color`. The
   card's own `class` (set by `Card::style` or `Card::class`) is not read there.
2. When the card is drawn (`impl Widget for Card`, `draw`), it hands the button a `renderer::Style` whose
   `text_color` is the card's own `close_color`. An iced button draws its content in its own style's
   `text_color` instead (iced_widget 0.14.2 `src/button.rs`, `impl Widget for Button`, `draw`), so that
   colour never reaches the glyph.
3. The default card class is `primary`, whose `close_color` is white (`src/style/card.rs`, `impl Catalog for
   Theme`, `default`, and `primary`). So the close glyph is white under every class, and white on a light
   head.
4. The connector cannot reach the closure: it is built inside `on_close` from iced_aw's `Catalog`, and the
   connector's style for the card is its `class`, which the closure does not read.
5. The connector already tells applications what to do (README, the note under `iced_aw` support): put
   `widgets::close_button` in the card's head instead of calling `on_close`. The iced showcase does so.

## Options

| Option | For | Against |
|---|---|---|
| A. `[toolkit]`: keep the README's advice, file the upstream draft | No code of ours replaces an `iced_aw` widget; the fix belongs where the defect is; the advice already gives a themed button | Until upstream changes, `on_close`'s own button stays white |
| B. A `Card` of our own in the connector | The close glyph themed for every caller | Builds and keeps a copy of an `iced_aw` widget for one glyph's colour; drifts from upstream; the advice in A already gives the same look with one line in the head |
| C. A theme-side workaround (a `Catalog` default that is the connector's) | No new widget | iced_aw's `Catalog` is implemented for iced's `Theme`, whose default class the connector cannot change for one widget without changing it for every card |

## Decision

A (the ruling of 2026-12-26, P15c's verdicts): the row is `[toolkit]`, what was tried and what stopped it
is written above (4 and 5), and the upstream request is the draft beside this file. It is closed when
iced_aw's close button reads the card's class (or the colour the card draws it with).

## What the merge step changes

- `docs/todo.md`: the entry `(backlog 3635)` becomes `[toolkit]`, closed when upstream reads the card's
  class.
- backlog.md 3635 and limits.md L139: class U, no release (the entry names what was tried).
