# native-theme-iced

Native desktop theming for [iced](https://iced.rs/) powered by
[`native-theme`](https://crates.io/crates/native-theme) — reads the live OS
theme (KDE Plasma, GNOME, macOS, Windows) or applies any bundled preset and
palette.

![iced theme switching](docs/assets/theme-switching.gif "Theme switching")

[What it does](#what-it-does) · [Compatibility](#compatibility) · [Quick start](#quick-start) · [Styles & widgets](#styles--widgets) · [Metrics, fonts & kerning](#metrics-fonts--kerning) · [Features](#features) · [Accessibility](#accessibility) · [Common recipes](#common-recipes) · [Limits](#limits) · [Showcase & gallery](#showcase)

## What it does

`native-theme-iced` works in two layers (and you can stop at the first):

1. **Theme palette (`to_theme`).** Converts a `native_theme::ResolvedTheme` into
   an `iced::Theme` (Palette + Extended palette), giving built-in Catalog
   widgets platform colours immediately.
2. **Per-widget styles (`styles::*`), metric helpers, and theme-drawn widgets.**
   Because iced's palette has only six colours and iced applies geometry inline,
   `styles::*` supplies exact per-widget colours/borders/radii, metric helpers
   (`button_padding`, `font_size`, `control_line_height`, …) supply sizing, and
   helper widgets (`switch`, `radio`, `focus_ring`, `tab_indicator`,
   `tab_flares`, `tab_selected_line`, `Spinner`) cover details iced cannot express in `Style`.

A value the theme may leave unstated, or state in a form iced cannot draw
(a fill of two gradients or a radial one, concentric corners),
comes back as `Mapped<T>`: `Ok(value)`, or `Err(Unmapped)` whose `home()`
names the theme property (such as `button.body(NONE).stroke.width`). Where the
theme states nothing for a value iced has a default of its own for, iced's
default stays.

`native-theme-iced` re-exports `native-theme` as
`native_theme_iced::native_theme`, so you don't need a separate `native-theme`
dependency in `Cargo.toml`. Its public modules are `styles` (`styles::aw` with
`iced_aw`), `icons` and `spinner` (with `spinner`); the metric helpers, the
part readers (`fill_of`, `stroke_color_of`, `radius_of`, `padding_of`, …), the
helper widgets and `theme_changes` (with `watch`) are at the crate root.

## Compatibility

**Required** — the floors stated in `Cargo.toml`:

| Crate | Required |
|---|---|
| `iced_core` | 0.14 |
| `iced_widget` (feature `widgets`, on by default) | 0.14 |
| `iced_aw` (feature `iced_aw`, off by default) | 0.14 |
| `iced_futures` (feature `watch`, off by default) | 0.14 |
| `iced` (dev-dependency: the showcase) | 0.14 |
| `rust-version` | 1.88.0 |

**Verified** — last versions verified by `scripts/update_compatibility.sh run`:

<!-- compat:begin -->
Verified against iced 0.14.0, iced_aw 0.14.1, iced_core 0.14.0, iced_futures 0.14.0, iced_test 0.14.0 and iced_widget 0.14.2 on 2026-12-31.
<!-- compat:end -->

Newer upstream releases are tested nightly by `.github/workflows/dependency-canary.yml`.

## Quick start

The `native` feature turns on the OS readers, which `Theme::from_system()`
needs; a bundled preset needs no feature:

```toml
[dependencies]
native-theme-iced = { version = "0.8", features = ["native"] }
iced = "0.14"
```

Resolve a theme, pass `to_theme(&resolved)`, `styles::application(&resolved)`
and `settings(&resolved)` (the theme's body text as the default font and size)
to `iced::application`, and keep `ResolvedTheme` in your app state for widget
styles and sizing:

```rust,no_run
use iced::Element;
use iced::widget::{button, column, text};
use native_theme_iced::native_theme::{Preset, ResolvedTheme, Theme, ThemeContext};
use native_theme_iced::{font_size, styles};

struct App {
    theme: iced::Theme,
    resolved: ResolvedTheme,
}

#[derive(Debug, Clone)]
enum Message {
    Save,
}

fn update(_app: &mut App, _message: Message) {}

fn view(app: &App) -> Element<'_, Message> {
    let r = &app.resolved;
    // A text given no size is drawn at the start's, `settings`'s; one that
    // follows a theme change sets its own.
    let size = font_size(r);
    let save = button(text("Save").size(size)).on_press(Message::Save);
    // iced's own style where the theme states a value in a form iced cannot take.
    let save = match styles::button_primary(r) {
        Ok(style) => save.style(style),
        Err(_) => save,
    };
    column![text("Hello").size(size), save].into()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let resolved = Theme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
    let theme = native_theme_iced::to_theme(&resolved)?;
    let background = styles::application(&resolved)?;
    let settings = native_theme_iced::settings(&resolved)?;
    iced::application(
        move || App { theme: theme.clone(), resolved: resolved.clone() },
        update,
        view,
    )
    .theme(|app: &App| app.theme.clone())
    .style(move |_app: &App, theme| background(theme))
    .settings(settings)
    .run()?;
    Ok(())
}
```

To follow the live OS theme (falling back to the current platform's preset if no
reader is available):

```rust,no_run
use native_theme_iced::font_size;
use native_theme_iced::native_theme::Theme;

# fn f() -> Result<(), Box<dyn std::error::Error>> {
let resolved = Theme::from_system_or_default().resolve_current();
let theme = native_theme_iced::to_theme(&resolved)?;
let body = font_size(&resolved); // already scaled by OS text_scale
# Ok(())
# }
```

## Styles & widgets

Every `styles::*` function takes the `&ResolvedTheme`, captures what it needs
by value and returns a `'static + Clone` closure wrapped in `Mapped<T>` (`rule`
and `styles::aw::spinner` return theirs directly, and `scrollbar` returns a
`Scrollbar` value), so you can call it directly in `view()`. A few take a
second argument: `button_toggle` and `toolbar_button` whether the button is
checked, `scrollable` the view's focus (`WidgetState::UNFOCUSED_VIEW` while the
window is inactive, else `NONE`), `segment` whether it is selected and its
`SegmentPosition`, `segmented_control` and `segment_separator` whether the
control is disabled, and the `_over` forms a backdrop (see the table). A
platform paints a hover or pressed colour as a layer over the widget's fill, while iced
replaces the fill per state, so the styles flatten the layer with
`styles::composite_over(layer, base)` (source-over, straight alpha); a layered
state you draw yourself matches them through it.

`link(r, visited)` is `button_link` (`link(r, false)`) or a visited link's
look. `container_status`, `checkbox_status` and `progress_bar_status` take a
`StatusRole` (`Accent`, `Secondary`, `Success`, `Warning`, `Danger`), iced's
status classes in the theme's colours: the role's fill, and on it the
role's text where the theme states it, else the text iced pairs with the
fill; `container_status`'s box takes the theme's corners and line, a
status's `message.container` of its kind's (`Danger` the `Error` kind's),
iced's own class's, no line and corners of 2, where the theme states them
not; the accent's and the secondary role's box is iced's own class's, as
no part of the model is theirs; it returns `Unmapped` for a line or
corners iced cannot draw.
`progress_bar_status`'s fill is the window's text colour where the theme has
the groove in the role's own (`Secondary`'s under `adwaita`), which would
leave the bar looking empty.
`button_background` is iced's `button::background`, the flat button's
look over the window's colour.
`button_danger` is the theme's destructive button
(`button.body(variant=Destructive)`) where it states one other than its push
button, else a button in the error role's fill.

| Closure shape | Functions | Passed to |
|---|---|---|
| `Fn(&Theme, Status) -> Style` | `button`, `button_primary`, `button_danger`, `button_success`, `button_warning`, `button_link`, `link`, `button_background`, `button_toggle`, `toolbar_button`, `button_default`, `text_input`, `text_editor`, `checkbox` / `checkbox_over` / `checkbox_status`, `radio`, `toggler` / `toggler_over`, `pick_list`, `scrollable`, `slider`, `vertical_slider`, `segment`, `expander` | `.style(..)` (and `ComboBox::input_style(..)` for `text_input`); `_over` fades disabled controls over an explicit backdrop |
| `Fn(&Theme) -> Style` | `container_card`, `container_status`, `progress_bar`, `progress_bar_status`, `rule`, `tooltip`, `dialog`, `toolbar`, `toolbar_rule`, `segmented_control`, `segment_separator`, `expander_frame`, `pane_grid`, `pane` | `.style(..)` on containers / rules / progress bars / pane grids / a pane's `Content` |
| `Fn(&Theme) -> menu::Style` | `menu` | `.menu_style(..)` on `PickList` and `ComboBox` |
| `Fn(&Theme) -> theme::Style` | `application` | `iced::application(..).style(..)` |
| `scrollable::Scrollbar` | `scrollbar` | `.direction(Direction::Vertical(..))` |

Pass inline widget sizing from `ResolvedTheme` when constructing widgets:

```rust,no_run
use iced::widget::{Column, checkbox, column, progress_bar, rule, toggler};
use native_theme_iced::native_theme::{ResolvedTheme, WidgetState};
use native_theme_iced::{Mapped, styles};

# #[derive(Debug, Clone)]
# enum Message {}
# fn f(r: &ResolvedTheme, checked: bool, on: bool, value: f32) -> Mapped<()> {
let mut check = checkbox(checked)
    .spacing(r.checkbox.label_gap)
    .style(styles::checkbox(r)?);
if let Some(size) = r.checkbox.indicator(WidgetState::NONE).min_size[0] {
    check = check.size(size);
}
let mut bar = progress_bar(0.0..=1.0, value).style(styles::progress_bar(r)?);
if let Some(height) = r.progress_bar.track(WidgetState::NONE).min_size[1] {
    bar = bar.girth(height);
}
let controls: Column<'_, Message> = column![
    check,
    toggler(on).style(styles::toggler(r)?),
    bar,
    rule::horizontal(r.separator.thickness).style(styles::rule(r)),
];
# Ok(())
# }
```

### Helper widgets

- `widgets::RichText` (feature `markdown`) — a `markdown::Viewer` round the
  application's own that draws a document's bullets (a disc of the theme's
  size and fill, `bullet_gap` before the text), numbers (in their font, at
  `number_align`'s side), list indent and block quotes (their margin, box
  and text) as `rich_text` states them, and whose `style` gives inline code
  `rich_text.code`'s box and `code_label`'s font and colour, each the style's
  it is given where the theme states none (iced's own is a black box, round
  inline code and a code block, which the showcase's viewer and style leave
  out, as no preset states one). Where the theme states the space between blocks (`rich_text.block_spacing`) and a
  list's bullet, `bullet_gap` or `list_indent`, the viewer lays that list,
  its items and the blocks of an item that space apart (`rich_text.layout`'s
  rule at the document's text size where stated: kde-breeze's one block
  margin, half the pixel size rounded down, K797 to K801); where the theme
  states no such space the list is the inner viewer's, unchanged. Every
  other part the theme leaves unstated, and every other item, is the inner
  viewer's. Its `settings` gives the application's `markdown::Settings`
  that style and, where the theme states `rich_text.block_spacing`, the
  same space between every block of the document, headings and code
  blocks too (K834, K835); iced also reads that number as a bulleted
  list's indent where `list_indent` is unstated and as a numbered list's
  gap where the viewer lays no numbers.
- `switch` / `switch_over` — renders exact non-2:1 switch tracks (e.g.
  Material 3 52×32, Adwaita 46×26) and overhanging thumbs (KDE Breeze); a
  size the theme leaves unstated is iced's own `Toggler`'s. Its thumb stands
  `switch.thumb_inset` from the track's end, where unstated half what the
  track is taller. A press toggles
  it. Held, by the pointer or by a key, its track and its thumb are drawn as
  `switch.track(PRESSED)` and `switch.thumb(PRESSED)` state them, or
  `PRESSED` with `CHECKED` while it is on. The thumb is filled as
  `switch.thumb` states it for every state that holds, `HOVER` under the
  pointer too, and as at rest where it states none for them, never as iced's
  own hovered one; the shadows `switch.thumb` states
  in a state lie under the thumb in it, a disabled one's as at rest fading
  with the switch. Where the theme states `button.interaction` `QAbstractButton`
  (kde-breeze, K177) it takes the keyboard focus by Tab and by a press,
  Space and Select toggling it once per key press, at the key's release, as
  Qt's buttons, Escape or the focus leaving
  letting it go untoggled, and Enter left to the application, a dialog's
  default button. Under `GtkButton` (adwaita, GN-89.25, GN-89.26) Tab gives it
  the focus and a press none; a click changes it at the release, as does a
  drag let go on the other half, the thumb not following the pointer;
  Space and Return toggle it at the key's press. Under `WinUiButton` Tab and a
  press give it the focus, a click changes it at the release, and Space alone
  toggles it, at its release, not drawn pressed meanwhile; under `NsButton` Tab gives it the focus and a
  press, which toggles it, none. Elsewhere it takes no key and
  no focus, Tab passing it, as iced's `Toggler`. It draws
  the focus ring round its track, or `switch.container`'s where the theme
  states one. Where `switch.show_state_glyphs` is `true` it draws
  `switch.on_mark` and `switch.off_mark` on the track, under the thumb, in
  the states they have a fill or a line in. Toggled, its thumb slides as
  `switch.thumb`'s transition states, from where it stands when toggled
  back on the way and past its end, inside the track, where the curve
  passes it; where the theme states `switch.slide_fill`
  `BreezeTrack` (K190) the checked fill reaches the thumb's far edge over
  the unchecked one, else the track goes to its new fill, a gradient too,
  and line by `switch.track`'s transition in the state it goes to, and
  the thumb's fill by `switch.thumb`'s, at once
  where it states none or one of 0 ms, as macOS' track for a press, and
  nothing else fades. From right to left off is the right end.
- `switch_with_label` — the same switch with what the application lays beside
  it, its label: the ring of `switch.container` lies round the two. Where the
  theme states none there, the switch draws its track's.
- `widgets::Checkbox` (`Checked`) / `widgets::Radio` — a check box (off, on
  and mixed) and a radio button whose box or circle, mark or dot and label
  are drawn as `checkbox.*` and `radio.*` state them at rest, hovered (also
  while checked), pressed, held by the pointer or by a key, focused and
  disabled; the mark is `marks.check`
  or `marks.mixed` in `checkbox.checkmark`'s size, stroke and colour, else
  iced's own check glyph and, for a mixed box, Lucide's `minus`, drawn along
  its line where `checkbox.check_reveal` states it, over
  `checkbox.check_reveal_transition` at its whole opacity where that is
  stated, and whole at once elsewhere. Where the
  theme states `button.interaction`
  `QAbstractButton` (kde-breeze, K177) they take the keyboard focus by Tab
  and by a press, and a click, Space and Select toggle once per press,
  at the release, a held key letting
  go untoggled by Escape or the focus leaving, Enter left to the
  application. Under `GtkButton` (GN-89.25, GN-89.26) a press gives the focus
  and its release toggles, and Space and Return toggle at the key's press,
  doing nothing on the chosen radio button. Under `WinUiButton` the pointer
  does the same and Space alone toggles, at its release, another key letting
  it go; the keypad's `+` checks a check box that is not mixed and `-`
  unchecks it. Under `NsButton` Tab gives the focus and a left press, which
  toggles, none. Elsewhere a left press
  toggles, as iced's `checkbox` and
  `radio`, and no key does nor Tab focuses them. A click on a mixed box asks
  `true`. They draw the focus ring round the indicator where its part
  states one, and round the indicator with its label where
  `checkbox.container` or `radio.container` states a ring; where neither
  does, the theme's `focus_ring` round the whole control. `checkbox.container` and
  `radio.container` are drawn round both, where the theme states a fill, a
  line or a shadow for them; indicator and label stand in their padding, at
  least their least size, with the line a focus draws under the label
  inside it. The
  indicator's lines are laid one over the other where the theme says so
  (`checked_fill_alpha`, `hover_line_over`), the hover line and the
  label's line fading as the theme's fades state. Toggled, the checked fill
  and line fade by the indicator's transition, as they do under the pointer,
  pressed and focused where the theme states no fades of it, the mixed mark
  standing at their end; on and mixed change at once into each other. A radio
  button's dot grows and fades with them where the theme states
  `radio.dot_reveal` `BreezeGrow` (K179); else it is whole or gone from the
  first frame, and goes from one state's size and look to the next's by its
  own transition (Windows 11's grows under the pointer).
- `widgets::radio_group` — radio buttons in any layout as one group for the
  arrows, where the theme states `button.interaction` `GtkButton`: Down and
  Right go from the focused button to the next one and choose it, Up and Left
  to the one before, Right and Left the other way round from right to left; a
  disabled one is passed over, and at the group's end the key goes on
  (GN-89.26). Under `WinUiButton` Down and Up do so too, Right and Left go to
  the button that lies beside the focused one there, the nearest that shares
  a part of its height, with Ctrl each moves the
  focus alone, and the group is one Tab stop, at its chosen button, Alt and
  the letter of another choosing it and giving it the focus. Under any
  other theme it is its content as it is.
- `widgets::Segmented` — the segmented control: one segment chosen, each
  enabled segment a Tab stop of its own where the theme states
  `button.interaction` `QAbstractButton` (a click, Space and Select choose
  it, at the release; Enter, Return and the arrow keys are left to the
  application) or `GtkButton` (a click chooses it at the release, Space and
  Return at the key's press, and Right and Left move the focus alone,
  GN-89.26) or `WinUiButton` (a click, Space and Enter choose it, at the
  release) or `NsButton` (a left press chooses it at once and gives no focus,
  Space and Select at their release); elsewhere a left press chooses it at
  once, no key does and no
  segment is a Tab stop, as iced's buttons; it is drawn pressed while it is
  held, whatever the theme's interaction (the
  pointer over it, so in the fill of `HOVER` with `PRESSED` and in the label
  the theme states for `PRESSED`; where it states no pressed fill, as
  ios-13, the hovered one stays),
  laid from the right where the theme's direction is
  right to left. Where the theme states `segmented_control.segment_gap`,
  each segment draws `segmented_control.segment` at its position and
  state (`DISABLED` with `HOVER` for a disabled one under the pointer),
  the neighbours the gap apart (KDE's -1: one shared line), the
  highlighted ones over the others, at least as wide as high where
  `segment_at_least_square` says so, over the track where one is stated;
  else it is the control `segmented_control` and `segment` style. In both a
  segment's stated margin is paint alone: its box is drawn that far from its
  place, below zero over its neighbours. Only this
  widget draws a segment's own line, its shadow and its focused look, the
  separator as the states of the two segments beside it state it, in its own
  height, and the line along a segment's bottom
  (`segmented_control.indicator`).
- `widgets::mark` (`Turn`) / `widgets::expander_arrow` — a theme mark
  (`marks.check`, `marks.mixed`, `marks.arrow`) written as an SVG from its
  points, sharp at every scale; the expander's disclosure arrow, its own
  shape where the theme states one (`expander.arrow_shape`), turned by
  `expander.arrow_side` and coloured as `expander.arrow` states it at rest,
  open (`OPEN`) and, where the application says the header is hovered,
  under the pointer (the renderer's own chevron where the theme states no arrow).
- `widgets::NumberField` — the number field: one of Rust's integers or
  floats (`widgets::FieldNumber`), written with `decimals` where that is
  asked for, in `widgets::TextField`'s field, with `marks.arrow` up over
  down in the column `input.step_buttons` states, each in `input.step_arrow`'s
  colour for its button's state, fading as that states (where the theme states
  no buttons, as wide as the arrow at the field's padding; no arrow, the
  renderer's chevrons). Where the theme states `input.step_buttons` `Row`, a
  minus and a plus beside each other, each button as large as that says, the
  minus first in the reading direction, in the renderer's default
  font at `input.step_arrow`'s size; under either glyph the button's box,
  `input.step_button`'s fill and line for its state, inside the field's
  corners, where the theme states one. An opacity stated for an arrow or a
  box that cannot step is the button's own, as at the range's end; in a
  disabled field `input.disabled_opacity` comes over it, unless the disabled
  arrow or box has a look of its own (GN-89.31). Where the theme states
  `input.interaction` `QLineEdit`, as wide as its
  range needs (K161), else `iced_aw`'s 127, unless `width` says otherwise;
  from right to left the column at its left. An arrow steps at the press and
  while it is held by `timings.spin_repeat_delay_ms` and
  `timings.spin_repeat_interval_ms` (once where either is unstated);
  where the theme states `input.interaction` `QLineEdit`, Control makes a step ten, a
  press on an arrow gives the field the focus and one on an arrow that
  cannot step goes on to what is round the field, as Qt's spin box (K243);
  the wheel steps where `input.wheel_steps` says
  so, its parts summed, and under `window_scale` gives the field the focus,
  taking it from another widget; without `window_scale` it gives none.
  Under `GtkEntry` Up and Down step by one and Page Up and Page Down by ten,
  each without a modifier alone, and an arrow that steps gives the field the
  focus; the steps of an arrow or of Up or Down held grow from one to ten as
  GTK's spin button's do (GN-84.11, GN-84.12); Control with Page Up and Page
  Down goes to the range's largest and smallest number, the middle button on
  an arrow steps ten and the secondary one goes to the range's end that way
  at its release (GN-89.28); after a step the caret stands before the number
  (GN-89.27), and a part of a wheel's notch changes nothing. Any text may be
  typed, and nothing is sent until a step, Return or the loss of the focus
  takes it: the number the text begins with, blanks before it skipped, else
  zero, as for an empty text, brought into the range, the caret before it
  (GN-89.30); Tab into the field selects the number, a press does not
  (GN-89.29).
  Under `WinUiTextBox` (E62 to E66) Up and Down step by one and Page Up and
  Page Down by `NumberField::large_step`, 10 unless set, whatever the step, with Control too, and the
  caret then stands at the text's end; an arrow held does not step while the
  pointer is off it and gives no focus; the wheel steps once an event, only
  while the field has the focus, where `input.wheel_steps` is unstated. Any
  text may be typed and nothing is sent until a step, Enter's release or the
  loss of the focus takes it: a number beyond the range is then its end, and
  text that is no number gives way to the value, as all of it does at
  Escape's release. An emptied text is no number, which
  `NumberField::on_clear` tells, the field staying empty until it is given
  one; without that message the value comes back. Both keys are the field's,
  their presses too, so what is round it closes at neither. A focus by a key
  or a press selects the number.
  Where the theme states no `input.interaction`, and under `NsTextField`, whose
  stepper's keys are not read, the field binds no key
  and selects nothing, a step is one whatever the modifiers, and a press on
  an arrow gives no focus and is kept, as `iced_aw`'s `NumberInput` takes
  it; typing is checked as `iced_aw`'s `NumberInput`
  checks it (`iced_aw` 0.14.1 `src/widget/number_input.rs`,
  `check_value`): an edit stands where its text is a number of the range
  as `FromStr` reads it (the field's decimal separator in the place of
  `.`, no more digits after it than the decimals), and that number is sent;
  the empty text, and `-` where the range goes below zero, stand for zero,
  which a step moves from and nothing sends; every other edit is refused;
  Enter and the loss of the focus leave the text as it is. Where the theme
  states `input.interaction` `QLineEdit` (kde-breeze), Up and Down step by
  one, Page Up and Page Down by ten, a step, each event of the wheel (a
  part of a notch too) and a focus from another widget select the number,
  and typing is checked as Qt's spin box checks it: white space typed at
  either end is dropped, and
  the decimal separator typed on the separator steps over it; text no
  further typing makes a number of the range (a letter, an exponent in a
  whole number or one with no digit yet, a space inside, a sign the range
  has no room for, a number beyond its end, more characters after the
  decimal separator than the decimals) is refused, a float reading an
  exponent (`1e2`, pasted, is 100); a number of the range is sent as it is
  typed; other text stays in the field, changes nothing, and gives way to
  the last number at Enter or the loss of the focus. `decimal_separator`
  sets the separator shown and read, `.` where unset; `group_separator` the
  one read between groups of digits where the range reaches 1000 from zero,
  `,` where unset, white space such as U+00A0 or U+202F too. A separator
  that is a digit, a sign, `e` or `E`, and a decimal separator that is white
  space, is refused: the field keeps the one it had, and
  `NumberField::fault` reports it (`NumberFieldFault::Separator`), as the
  egui connector's spin box does. Under
  `QLineEdit`, `GtkEntry` and `NsTextField` Escape is left to what is round
  the field, as Qt's spin box (K270) and GTK's (GN-23) keep the focus at it:
  the text, the number and the focus stay, and a `Dialog`
  round it closes at the first press, the number stepped to already sent, and
  the one typed too but under `GtkEntry`, which has not taken it yet.
- `widgets::number_arrows` (feature `iced_aw`) — for an application that has
  `iced_aw`'s `NumberInput`; `widgets::NumberField` is the platform's whole.
  `iced_aw`'s cannot repeat a held arrow, sum a wheel's parts, take the focus
  from an arrow or the wheel, select the number it stepped to, step by Page
  Up and Page Down or hold a text on the way to a number of its range. It is
  drawn in the theme's field, fading as `input.field`'s fades state, with
  `marks.arrow` up and down at its step buttons, in place of its font's
  letters: in `input.step_arrow`'s colour for the button at rest, under the
  pointer, pressed and unable to step, fading as that states, or in the
  field's text colour where the theme leaves it unstated; the buttons stand
  as `input.step_buttons` says where the theme states it, one over the other
  (`Column`) or a minus and a plus beside each other (`Row`), at the field's
  left from right to left, a long number cut where they start, else where
  `iced_aw` puts them. Where the theme states `input.interaction`, Escape is left to
  what is round it, as Qt's spin box leaves it (K270): the text, the number
  and the focus stay, and a `Dialog` round it closes at the first press,
  where `iced_aw`'s takes the key when it carries its text; elsewhere the
  key is `iced_aw`'s.
- `widgets::menu` (feature `iced_aw`: `Entry`, `CheckKind`, `separator`,
  `section`, `panel`, `bar`, `bar_disabled`, `mnemonic_bar`,
  `mnemonic_bar_disabled`, `context`, `style`) — `iced_aw`'s `Menu`, `MenuBar` and `ContextMenu`
  with rows, separators and headings of the connector's own: a row draws
  `menu.item` and its label, shortcut, icon and submenu arrow as they are
  stated at rest, hovered, pressed and disabled, a check box or radio
  button in `menu.check_column` (the mark alone where `menu.check_style`
  says so, in `menu.check`'s look: what that leaves unstated is the row's
  text colour and the check box's mark's size and line), its text at `menu.label_inset` in a menu with no icon, the
  arrow centred in `menu.arrow_column`, the check mark `menu.check_shape`
  and the arrow `menu.submenu_arrow_shape` where the theme states them, else
  `marks.check` and `marks.arrow`; every row is as wide as the
  widest, the panel's padding and line round them, a shortcut
  `menu.shortcut_gap` from its label at least (kde-breeze 3, K902; else
  `layout.widget_gap`), the rows of a menu with no shortcut ending
  `menu.trailing_padding_without_shortcuts` after their text where stated
  (kde-breeze 14, K902; else the item's trailing padding), and the first entry
  drawn paints the panel, its fill, line and shadow (`iced_aw` paints none
  under `style`), the shadow `iced_aw`'s own round the panel's corners where
  neither `menu.panel` nor `popover.panel` states one. `bar` draws the bar's
  stroke on each side
  `menu_bar.bar` states (adwaita's line along its bottom, on a row of its
  own under the titles, GN-48) inside it and over its fill, and the outer
  shadows the part states round it, under it (no preset states one); an
  inner shadow is reported unmapped. It draws its titles in `menu_bar.item`
  and `item_label`, the open one as such while the pointer is away, none a Tab
  stop, the bar padded by `menu_bar.bar(NONE).padding`, its titles
  `menu_bar.item_gap` apart and a title's menu `menu_bar.menu_offset`'s
  second number below its foot, each where stated (kde-breeze: 0, K809,
  K810), and waits `timings.menu_hover_open_ms` before it opens a submenu
  under the pointer and `timings.menu_hover_close_ms` before it closes one
  the pointer left, wherever it is by then. A menu has one highlighted row:
  the one under the pointer, drawn pressed while the button is down, else
  the one whose submenu is open, but none while that submenu waits to close. `bar_disabled`
  draws a disabled bar: its titles in the disabled look, no menus. `panel` alone lies under its title's foot; pair it
  with `style`, as under `styles::aw::menu` `iced_aw` paints a panel and a
  shadow of its own under the one the entries paint. `Entry::id` names an entry to an operation. Where the theme
  states `menu.interaction` `QMenu` (kde-breeze), a bar's keys are KDE's
  (elsewhere `iced_aw`'s own): in an open menu Down, Up, Home, End, Page Up and Page Down move
  the current row, Return triggers it or opens its submenu, the arrows
  open and close submenus and move to the next title, Escape closes one
  menu. Under `GtkPopoverMenu` (adwaita, GN-89.15 to GN-89.24) the first row is
  current as a menu opens, Down and Up, and Tab and Shift+Tab, go round the
  rows, Return and Space run one or open its submenu at their press, Right
  opens a submenu and Left closes it, and both else go to the neighbouring
  title's menu; Escape closes every menu and, as a row that ran, gives the
  title the focus, as F10 gives it to the first title. A title opens at its
  press and closes at the next, a row runs at the release of any button
  pressed on it, and stays current when the pointer leaves it; the pointer
  only lights a submenu's row where no `menu_hover_open_ms` is stated, a
  click opening it. Under `NsMenu` no row is current at
  first, and a letter makes the first row that begins with it current.
  Under `WinUiMenuFlyout` the first row has the focus as a menu opens,
  its ring showing where a key opened it or moved there; Down and Up wrap,
  Right, Enter and Space open a submenu, Left and Escape close one, in
  either direction, Enter and Space run a row as they are let go, and a
  letter acts as an access key alone. A title opens at the press; Left and
  Right go to the next title, Escape gives the focus to the title, and a
  title with no entries opens nothing. The pointer lights a row and leaves
  the focus, and a row runs at the release of a press that began on it.
  A `panel` in an application's own `MenuBar` takes no key: the
  connector's bar leads them. `context` is a context menu
  over an element, opened by the right button at the pointer (where the
  theme places popups as KDE, `layout.popup_placement` `GlobalRounded`,
  as KDE places it: to the pointer's right, or left right to left,
  sliding in at its own side's window edge and flipping at the other
  and at the bottom, K701 to K703; else as `iced_aw` places it; at the
  window's edges, not the screen's, as iced draws it inside its window;
  a press of a mouse button outside it only closing it where the theme states
  `layout.context_menu_dismissal` `OutsidePressConsumed`, K705, K706; a
  finger's as `iced_aw` has it, which no reading measured), its rows
  and panel a bar's menu's, its keys a bar's menu's and Escape closing
  it; its rows' letters are taken as `fonts::mnemonic_in_context_menu`
  has them, the window bar's titles passed as core asks, a letter no row
  takes used up (K643), as is a shortcut, which neither the list behind nor
  the window gets while the menu is open (K1300). A row's submenu opens
  beside it as in `bar`'s
  menus, by the pointer, a press and the keys, with the same waits; on the
  row's other side where there is no room, and moved up into the window
  (how KDE places and leads a context menu's submenu was not measured:
  the values are its bar's menus'). `Context::id` names its panel as drawn. Under
  `list.interaction` `QtItemView` the right press that opens it reaches a
  `List` or `Table` under it first, which chooses the row under the
  pointer, as KDE's view does before it sends its context menu event
  (K300, K1224); any other widget under the pointer takes that press too
  (a slider takes the focus, an expander's header that acts at the press
  toggles): the press first, then the menu, is Qt's order of events
  (K1185), while what each such widget of KDE's does with a right press
  was not measured.
  Over a focused `List` or `Table` under `QtItemView`
  the Menu key opens it at the current row's or cell's centre as Qt's
  `QRect::center()` takes it, also scrolled out of view, or at the view's
  middle (w / 2, (h − 1) / 2) with none current, wherever the pointer is,
  the choice unchanged (K1185, K1218 to K1220), and once a menu opened
  with none current closes, the first row (a table's first cell) is
  current, nothing chosen (K1220, K1185); under KDE's placement
  to the point's right, right to left too, unless the pointer was last
  seen from 3 px left or above to 2 px right or below of it, then to the
  left of the pointer's x (K1186, K1223; its slide and flip at the
  window's edges not measured; a point above or below the window opens it
  inside the window, at its top or bottom edge, where KDE's opens on the
  screen outside it).
  Shift+F10 opens nothing, as in KDE (K1221).
  A context menu taller than the window is cut to it, 1 px short where
  the theme states QMenu's scrollers (`menu.interaction` `QMenu` and
  `menu.scroller`), with a scroller at each end in `menu.scroller`'s
  fill and `menu.scroller_arrow`'s arrow: a pointer resting on one steps
  a row every `menu.scroll_step_ms` (none where the theme states no such
  time: the wheel and the keys still move the menu), the first step to the
  partly shown row's edge, the
  wheel a row a line, Page Up and Page Down a page, and a key that moves
  the current row scrolls it into view (K1005, K1090, K1091); without
  them it scrolls by the wheel as `iced_aw` does, and under
  `GtkPopoverMenu` Page Up and Page Down scroll it by `menu.page_scroll`
  of its view, by nothing where the theme states no part: the wheel, the
  arrows, Home and End still move it. A bar's menus scroll by
  `iced_aw`'s wheel alone, with no scrollers (Limits).
- Mnemonics (opt-in): `widgets::menu::mnemonic_bar` takes its titles and
  `Entry::mnemonic` a row's label as Qt reads them, `&File` marking the F
  and `&&` a literal `&`; the marks are not shown. Where the theme states
  a mnemonic mode (`typography.mnemonic_underline`, kde-breeze from
  Breeze's `MnemonicsMode`) the marked letters are underlined while Alt is
  held (from `typography.mnemonic_delay_ms` after it went down, where
  stated), always or never as it says, and the keys work under each mode
  but `NoMnemonics`:
  Alt and a title's letter opens its menu with its first row current, and
  in an open menu a row's letter triggers it or opens its submenu. Where
  the theme states no mode, no line shows and no key reacts. A key an
  open menu does not take is used up: it reaches no shortcut of the
  application and no focused widget, as KDE hands it on as a plain key
  that fires no shortcut (K605, K682, K694); an application's own key
  handler, which KDE's window would reach, is not reached either.
  `mnemonic_bar_disabled` draws a disabled bar with marked titles: they
  take no key, the letter going on to the window, and their marks are
  underlined while Alt is held, greyed. Without the opt-in a label shows
  its `&` as written.
- Mnemonics on controls (opt-in): `widgets::MnemonicLine` reads a
  control's label as Qt does, and `Button::mnemonic`, `Checkbox::mnemonic`
  and `Radio::mnemonic` show it, its letter underlined as the theme's mode
  says (a push button's label centred on the pieces Qt draws, its line cut
  2 px inside the button, K707, K708; a label drawn as Qt's separate
  pieces, K637, K638, K640, where the theme states
  `typography.mnemonic_line` `QtBand`). Qt's band lies under the system's
  font hinting the theme read (`typography.rendering.hinting`; medium or
  full at a scale of 1 round the face's descent, and its ascent, which
  lays the baseline the line is placed from, K783, K1024); where it
  read none, as under the bundled presets, which read no system, the line
  is laid as under slight hinting, the one K783's session read, and
  `widgets::mnemonic_line_unmapped` names the hinting. Under a `window_scale` Alt and a
  letter go to the window's controls and the bar's titles as one window
  (`fonts::mnemonic_in_window`): a push button is clicked, the focus kept;
  a check box toggles and takes the focus; a radio button is selected and
  takes the focus; controls sharing a letter take the focus in turn, in
  the order iced lays them out, then the bar's titles (K616 to K622,
  K654). `widgets::group_box_mnemonic`'s letter gives the focus to the
  first widget inside that takes it, a disabled push button, check box,
  radio button or text field of this crate in front stopping it (K619,
  K657); `MnemonicLine::buddy` makes a label whose letter gives the focus
  to its buddy, none to a disabled one (K620, K658); `TabBar::mnemonic`'s
  letters choose their tabs, the focus kept, the current tab's taking the
  key alone (K624, K649). A control in an overlay is one of the window's,
  in a tie at the place of the widget that opens it, where that widget's
  operation hands its content (`iced_aw`'s `ContextMenu`), otherwise
  after the controls under it. Another toolkit's disabled widget
  is passed over or focused as iced's operations meet it; an application's
  own Alt shortcut never joins a tie, iced keeping no list of them.
- The box behind the arrow of `widgets::DropDown` and `widgets::ComboBox`
  (`combo_box.arrow_button`), where the theme states one, stands in the middle
  of the arrow's column, the arrow in its middle; a drop-down's arrow is of
  `combo_box.chevron_shape` where stated, an editable combo box's always of
  `marks.arrow`. Where the theme states `combo_box.edit_arrow_button`
  (windows-11, W-129; adwaita, GN-92.28) an editable box has that one instead:
  as wide as it states, its margin from the field's edges, filled as stated for
  the pointer on the arrow, a press there and the open list, going from one to
  the other along its stated fades or transition, the arrow staying where it is
  and drawn as `combo_box.edit_chevron` states it pressed and with the focus.
  iced's own `PickList` draws neither: `pick_list_handle` is a
  glyph.
- `widgets::DropDown::swatches` — a colour combo box: each option with a
  colour is a box of it, in the field and in its row, where and as round as
  `combo_box.swatch` states. Its rows then take a list's highlight at rest,
  under the pointer, chosen and both. `swatch_texts` marks the options whose
  text stands over their box (a "Custom…" row: the text and the colour dialog
  are the application's), in black or white by the box's colour, and
  `swatch_shown` gives the field a colour that is in no row. Where the theme
  states no swatch the box is square, in the field the field's own padding
  short of the arrow's column, and the rows are another drop-down's.
- `widgets::DropDown::row_icon` — an icon before an option's text in the open
  list, in `combo_box.item_icon`'s size and paint, what that leaves unstated
  from `list.item_icon` and `list.icon_size`, `combo_box.item_icon_text_gap`
  before the text, its row `combo_box.item_icon_room` higher (K993, K1282).
  The field shows the text alone.
- The open list of `widgets::DropDown` and `widgets::ComboBox` is no higher
  than `combo_box.list`'s `max_size`, its padding in it, nor than
  `combo_box.max_rows` rows, and scrolls past the lower of the two. Where
  `combo_box.item_check_placement` is stated the row whose choice the field shows
  has `marks.check` in `combo_box.item_check`'s look, whichever row the
  pointer or the keys are on: in a column before every row's icon and text, its inset from the item's box as in a menu,
  or after the chosen row's text, which is then shortened before it. A
  colour combo box's own rows (`combo_box.swatch`) have none.
- The keys and presses of `widgets::DropDown` and `widgets::ComboBox` are
  those of `combo_box.interaction`. Under `QComboBox` (kde-breeze) they are
  Qt's. Under `GtkDropDown` a drop-down opens at the release of a press, by
  Space and by Enter, with the focus on its first row; no row is lit but the
  one under the pointer, the arrows, Home, End, the page keys and Space mark
  a row, which then has `combo_box.item_check`'s mark, Tab moves the
  focus alone, Enter takes the marked row or the one the pointer went to
  since the last key, and Escape closes the list (GN-86.1, GN-86.2); Up and
  Down on the closed box, which move GTK's focus, go on to the application,
  as Tab does, and the showcase moves none by them. Under
  `NsPopUpButton` it opens at the press, by Space, Down and Alt+Down, on the
  chosen row; Down and Up move, a letter goes to the first row that begins
  with it, Enter takes the row and Escape closes the list; an editable box
  opens by Down alone, not as it is typed in. Under `WinUiComboBox` they are
  WinUI's (windows.md E56 to E61, E103 to E106): a drop-down opens at the
  release of a press, by Enter, Space, F4, Alt+Down and Alt+Up; closed, Up,
  Down, Home, End, letters and, over the focused box, the wheel choose a row
  at once; open, Up, Down, Home, End and the page keys move the focused row
  beside the one under the pointer, Enter and Space take it, a letter chooses
  at once and leaves the list open, Escape brings back the choice of the opening,
  and F4, Alt+Up, Alt+Down and Tab take nothing; Ctrl with Enter or Space on
  the chosen row clears the choice where the application gives
  `DropDown::on_clear`, the list staying open, and the wheel over the box
  does nothing then. The Escape that closed the list is the box's until it is
  let go of. An editable box completes what is typed, opens by
  Down, Up, F4 and its arrow, and takes its text's row at Enter, as the
  field loses the focus, by Tab or otherwise (the window's own loss aside),
  and at F4 from the open list; what it completes or moves to stands in the field
  alone, so an application that filters its rows by `ComboBox::on_input`
  hears what is typed, and the text last taken, which Escape brings back, and
  so does an emptied text as it is taken. Another text written in the place
  of the one there is selected whole. Any other key does nothing in the open
  list and goes on from the closed box. Under `GtkDropDown` an editable box
  is the older `GtkComboBox` with an entry (GN-92.22 to GN-92.35): the press
  on its arrow takes the focus from the field to the arrow and the release
  there opens the list, its first row the current one and alone marked,
  whatever is chosen, from which Up, Down and the pointer go on and which
  Enter takes, a press on a row at once; let go beside the arrow the press
  opens and takes nothing. A press of the left button or a finger anywhere
  beside the list closes it and reaches nothing else, another button's closes
  it and goes on, and as the list closes the field has the focus, all of its
  text selected. The arrow is the focus's next stop after the field: there
  Space, Enter and Alt+Down open the list, in the field Alt+Down alone. In
  both Down and Up take the next and the previous option without opening it,
  none at the ends, and Page Down and Page Up the last and the first, as End
  and Home do on the arrow, the caret then at the start. A typed text is no
  option, where it is one's own text or none at all neither: Down then takes
  the first and Up the last; a text the application sets is the option whose
  text it is. Under
  `WinUiComboBox` the press on the arrow moves nothing and the release gives
  the field the focus, all of its text selected, or with a finger the caret
  at its end, and opens the list or closes the open one (W-127).
- Under `QComboBox`, Enter and Return on the open list of `widgets::DropDown` and
  `widgets::ComboBox` take its row and close it, and reach the window too, so
  that a dialog's default button takes them, only where
  `combo_box.list_enter_reaches_parent` is true (kde-breeze). On a row
  `DropDown::asks` marks, one that asks the application for something, as
  "Custom…" does, they never do.
- `widgets::ComboBox` is ringed round its whole widget by
  `combo_box.edit_focus` where the theme states it (kde-breeze: the
  `QFocusFrame`'s band, for a focus by Tab alone, none once the window is
  made inactive and active again, K948, K949), elsewhere by
  the plain box's ring, `combo_box.field`'s, as `widgets::DropDown` is.
  Where the theme states `combo_box.edit_arrow_focus` too (adwaita, GN-92.28)
  the arrow is a part of its own at the field's end: that ring goes round it
  alone and `combo_box.edit_focus`'s round the rest, each while its part has
  the focus and without curves where the two meet, and none shows while the
  list is open. A press gives the arrow its ring where a key was pressed last
  before it.
  Its field is the text field's, but its corners are `combo_box.edit_field`'s
  where the theme states them and else `combo_box.field`'s, which its rings
  follow too.
  Its list stands where a drop-down's of the same size does where
  `combo_box.edit_list_as_plain` is true (kde-breeze, K909).
- The list of `widgets::DropDown` and `widgets::ComboBox` fades in over
  `combo_box.list`'s transition (`menu.panel`'s in a theme without a list)
  and out over `combo_box.list_exit_transition`, taking no input on its way
  out. Where the theme states `combo_box.list_unroll` the list unrolls from
  the field as it opens, a part of its height cut off at the far end, which
  runs to nothing along that transition, and by `combo_box.list_exit_unroll`
  rolls up again beside its fade, gone when the longer of the two has run.
  A menu of `widgets::menu::bar` and of `widgets::menu::context` unrolls by
  `menu.unroll`, a submenu by `menu.submenu_unroll`, or as its menu where the
  theme states none. Each slides out from its opening edge where
  `content_moves` says so, else only the cut moves; its place and what the
  pointer and the keys meet are the whole panel's from the first frame.
  Each menu fades in over `menu.panel`'s transition and out over
  `menu.exit_transition`, taking no input on its way out.
- Where the theme states `timings.menu_linger_ms`, a menu of
  `widgets::menu::bar` and of `widgets::menu::context` and the list of
  `widgets::DropDown` stay that long after a click ran a row, from the next
  frame on, and take no key, no second click and no move of the pointer
  until they go; the menu's open submenus go at once, though the row was
  one of theirs. The row runs at the release. A key that runs a row closes
  them at once, as does every other closing; the list of
  `widgets::ComboBox`, a text field's, and the menu of `panel` in an
  application's own bar do not wait.
- The bar at the start of a chosen row, where the theme states one
  (`list.selection_indicator`, `sidebar.selection_indicator`,
  `combo_box.selection_indicator`), is drawn over the row's highlight by
  `widgets::List`, `widgets::CheckRow`, `widgets::SideBar`, `widgets::Table`
  (in the row's first cell) and the open list of `widgets::DropDown` and
  `widgets::ComboBox` (on the field's choice, wherever the keys are), at the
  right from right to left. That choice's row in the open list is in
  `combo_box.item`'s fill and `combo_box.item_label`'s colour asked with
  `SELECTED`, at rest, current and pressed, but under `QComboBox`, whose
  current row is the one asked with it.
- `widgets::drop_down_rows_unmapped` — where the theme states
  `combo_box.list`, the rows of that list are `combo_box.item` and
  `combo_box.item_label` alone, no list view's (K862); this names what
  they leave to iced, for an application that reports what it can't draw:
  a row's text colour (then the one iced hands the list), the current and
  the pressed row's highlight (then none), the rows' text size (then the
  renderer's) and `combo_box.row_padding` where `combo_box.item`, whose margin
  and padding stand in for it, and then `list.row` leave a side without
  padding too (then iced's button padding there).
  Empty under every preset.
- The parts that change along the theme's motion: where the theme was resolved
  for full motion and states `fades` or a `transition` of a part, its fill and
  its line go from one state's to the next's along them in a button, a text
  field, a check box, a radio button and a switch, and in a drop-down's field
  and rows, a menu's rows and its bar's titles, a segment, an expander's header
  and the box round its arrow, the rows and the frame of a list, a table and a
  side bar, a table's headers, a tab, its indicator and the scroll buttons, a
  slider's groove, filled part, handle and dot, a radio button's dot, a scroll
  bar's groove and handle, a number field's step buttons and a splitter's line under `widgets::pane_grid_splits`. A part at rest asks
  for no frame.
- `widgets::transitions_unmapped` — the theme's transitions the widgets do
  not draw, by their names, for an application that reports what it can't
  draw: one whose timing's parameters draw no curve (a piece's of
  `progress_bar.indeterminate_motion` too), and, where the theme
  was resolved for full motion, one of a part the widgets draw without
  motion (Limits); under less motion a connector animates nothing but a
  hiding scroll bar's way out where the theme still states it, so that
  is no gap. Such a part changes at once and keeps its whole look. A part that states its `fades`, or that it has none,
  is drawn by them and its `transition` is not read: the popover, the
  tooltip and the list come in, and a switch's track and thumb change, at once, and a
  fade they state is named by `widgets::fades_unmapped`. A check box's or a
  radio button's check alone runs by its indicator's transition all the
  same.
- `widgets::fades_unmapped` — the theme's fades the widgets do not draw as
  stated, by their names: one whose curve draws none, under full motion one
  that names a property its part does not mix (a part mixes its fill and its line; a
  check box's and a radio button's indicator and box, and a tab, their
  focus too; an icon its colour and its opacity), every one of a part drawn by its transition alone (the
  popover's, the tooltip's and the list's panel, a switch's track and thumb, a
  progress bar's fill) and, under full motion, of a part drawn without
  motion (Limits). What is named changes at once. Empty under every preset.
- `widgets::group_box` — content under a title in `group_box.container`'s
  box, the title on one line inside the line, shortened with "…" to its room,
  at the side `group_box.title_align` names (mirrored from right to left) and
  `group_box.title_padding` in from it, lettered in `typography.body` where
  the theme states no letters for `group_box.title`; `WidgetState::DISABLED`
  asks for the box of disabled controls. Where `group_box.title_placement` is
  `Above` (macos-sequoia, macos-tahoe) the title stands on top of the box,
  `group_box.title_padding` in from its side and over its edge. Of a theme
  that states nothing of a group box (ios-13 and material-3) it is
  `iced_aw`'s `LabeledFrame` with the `iced_aw` feature, and the title over
  the content with no box without it.
- `widgets::group_box_checkable` — a group box whose title is a check box of
  the theme, in `group_box.title`'s letters, as Qt's checkable `QGroupBox`:
  it asks for the other state by a click, Space, and Alt with its title's
  letter, which toggles it on its turn too (K619, K650); the closure that
  builds the content is told whether its controls are enabled, which they are
  not while the box is unchecked (K1177).
- `widgets::labeled_frame` / `widgets::slide_bar` (feature `iced_aw`) —
  `iced_aw`'s `LabeledFrame` with the group box's line and its width, its
  corners square (it draws the line as five thin quads, each rounded by no
  more than half its width), and its `SlideBar`, which has no style, with the
  slider's groove, without `iced_aw`'s own black line where the theme states
  none for it; a line the application gives the bar stays there.
- `radio` — draws `radio.dot` at its exact theme diameter and `radio.indicator`
  width.
- `focus_ring` / `focus_ring_with` / `focus_rings_with` — paints the theme's
  outer + optional inner focus ring around any `Focusable` widget (honouring
  `focus_ring.trigger` keyboard-only rules, `offset_sides` at the left and
  right edges, `timeout_ms`, after which it goes until the next key,
  `transition`, along which it comes, `exit_transition`, along which it
  goes, and `travel`, how far outside its place its two edges begin and end
  on those ways).
- `tab_indicator` / `tab_indicator_line` & `tab_flares` — draws active tab
  indicators and WinUI 3 outward folder-tab bottom corners.
- `tab_selected_line` — the selected tab's line over an `iced_aw` `TabBar` or
  `Tabs` in `styles::aw::tab_bar`, whose one border has no place for it: the
  indicator (adwaita, kde-breeze, material-3) and an outline on some of the
  tab's sides alone (kde-breeze, windows-11).
- `widgets::TabBar` — a tab bar drawn as `tab.*` states it: the bar's fill,
  each tab in its state (the selected one under the pointer as the theme's
  rules give it), the selected tab's top corners, the indicator line of
  every tab whose `tab.indicator` states one for its own state (adwaita's
  hovered and pressed unselected tabs too, GN-78), cut from the same
  outline, and its outward corners, the line between two tabs where
  `tab.separator` states one for the states of both, the tabs
  `tab.item_gap` apart and at least
  `tab.tab(NONE).min_size`, each tab's box drawn its stated margin from its
  place (paint alone, below zero over its neighbours), inside the bar's line
  and padding, the line
  open under the selected tab (kde-breeze: the line under the tabs, the
  first tab 1 in, K813, K814). A bar with no pages under it (`alone`) outlines
  each tab in `iced_aw`'s own `TabBar`'s grey line where the theme states a
  tab's line for no state. It is one Tab stop; a press on a tab
  chooses it without taking the focus, and where the theme states
  `tab.interaction` `QTabBar` (kde-breeze, K231) Left and Right move the
  selection (swapped from right to left), as Qt's `QTabBar`; under
  `GtkNotebook` (below) GTK's keys; elsewhere no key does, as `iced_aw`'s
  `TabBar`. A focused bar shows `tab.tab`'s
  focus indicator on its selected tab: an underline under the label
  (kde-breeze, for every focus the bar takes, by Tab and by the
  application's call, K1009; a click gives none) or a ring inside the tab. Under
  `tab.interaction` `QTabBar` the wheel over the strip chooses the tab
  before or after the selected one, a line at a time, as `QTabBar` was read
  to (not measured). More tabs than fit scroll sideways by a
  touchpad's stroke without a bar, whole tabs alone, the selected one kept
  in view. A selected tab whose line the theme leaves out at its bottom
  (kde-breeze) is open to its page: where the application draws a line
  right under the bar, `page_line` with its width lets the tab's fill and
  side lines run on over it. `trailing` stands at the far end, `width`
  defaults to `Fill`, and `TabBar::shrink_width` gives the width it takes
  at `Shrink`. Where the theme states `tab.layout` `GtkNotebook`
  (adwaita, GN-46, GN-77), the bar is laid as GTK's notebook: the line
  under the tabs takes no room, the tabs standing over its row; tabs that
  do not fit take one scroll button at each end (`tab.scroll_button`,
  `tab.scroll_arrow`), the bar's full height, each arrow the icon
  `scroll_arrows` gives (the chosen set's `ChevronStart` and `ChevronEnd`; none
  where none is given) pointing to its own end, and between them only
  whole tabs, widened to fill the room.
  Where it states `tab.interaction` `GtkNotebook` (adwaita, GN-81), a left
  press on a scroll button chooses the next or the previous tab at the
  press, never going round, the button that would choose none disabled
  (its arrow faint, no hover); held, it steps again after 500 ms and then
  every 250 ms, going on in its pressed look while the pointer is off it
  (GN-82); a release steps no tab and ends it wherever it lands, also one another
  widget takes (not one an open overlay takes, which iced never hands the
  bar), as do the window losing the focus and the buttons going; a middle press only focuses the bar, a right press chooses the
  first or the last tab; every press gives the bar the focus, a disabled
  button's too, with no ring; with the focus Left and Right (swapped from
  right to left) and Control with Page Up and Page Down go round, Home and
  End go to the ends; the wheel chooses no tab; the strip moves, by whole
  tabs, only for a tab that was not shown. Tabs do
  not close: the bar draws no close button, which several presets state
  (`tab.close_button`, `tab.close_icon`);
  `iced_aw`'s `TabBar` with `styles::aw::tab_bar` stays for that.
- `widgets::SideBar` (`ListRow`) — a side bar's panel and rows drawn as
  `sidebar.*` states them: the panel's fill and its line, on the edge
  towards the content alone where the theme states it for every side alike
  and on the sides stated where it states them one by one, each row in its
  state with its corners and line, an icon at `sidebar.icon_inset`, the
  label `sidebar.icon_text_gap` after it, section headings between the rows
  (`section_text`, lettered as `sidebar.section_header` states one, as a
  row where the theme states none; `section`, the application's own
  element), `sidebar.width` wide where stated, a part of the window's
  width as the innermost `window_scale` knows it, else of the room the bar
  is laid in. Where the theme states
  `sidebar.interaction` `KPageView` (kde-breeze), the keys, presses, pairing
  and wait below are KDE's page list's; under `GtkListBox` they are
  `AdwSidebar`'s (GN-89.13, GN-89.14): a `List`'s below, but that Tab leaves
  the bar, that Down on the last row and Up on the first give the focus to
  the next control and the one before, the choice staying (under
  `window_scale`; else the key goes on), and that the Menu key and Shift+F10
  open the context menu round the bar at the chosen row; under
  `NsOutlineView` they are AppKit's, as of a `List` below; under
  `WinUiNavigationView` Up, Down, Home and End move the current row alone,
  Enter and Space choose it, and a click chooses and focuses at its release;
  `sidebar.selects_at_press` states by itself when a row is chosen, as a
  list's does; elsewhere a left press or a finger
  on a row chooses it, two pair as iced's own click, and no key is bound
  (Limits). A press chooses a row and
  takes the focus, as a press on its scroll bar does where the theme
  states `KPageView` (K212; elsewhere a press on the bar takes
  no focus, as on iced's `Scrollable`); a right or middle
  press as a list's, as KDE's page list's (K300, K467): it chooses the
  row and goes on to what is round the bar (the middle one's going on: not
  measured); under the rows and on its frame's column it takes the focus
  and changes nothing else (K538, K539). A
  press scrolls nothing; the double-click interval and 100 ms later the
  bar shows the chosen row whole, as a list does (K466, K503). Up,
  Down, Home and End move the selection and scroll it into view; Page Up
  and Page Down by the whole rows the bar shows less one, as a list's,
  with Control too (K469), one row where the bar shows no more than one
  whole row, its top at the bar's top, none where it shows one and a part
  (K506, K507). Rows past the panel's end scroll in the crate's
  scroll area, inside the panel's line and padding. The rows are
  drawn unfocused while the bar lacks the focus, and the panel draws no
  focus ring where the theme states none (kde-breeze); where the theme
  states a focus for `sidebar.item` and the bar's keys, that ring goes round
  the current row inside the item's margin instead, by its own offset. A row
  is at least `sidebar.item`'s least height, its margin round it. While the bar holds
  the focus its current row, the chosen one, is framed by
  `sidebar.item_focus` as a list's current row is by `list.item_focus`, in
  the row's state, `DISABLED` too on a disabled row; kde-breeze frames an
  unselected current row alone (K278). Ctrl+Space or a Ctrl+click on the
  chosen row, at its release on the row (a list's and a table's
  `on_deselect` too, as KDE's views of one chosen row, K447), leaves it
  chosen and unselected, the page unchanged and no
  message sent, as KDE's page list does (K278): the bar keeps that state
  itself and frames the row, in dark a #23262a line, its leading side 24
  from the row's edge past a 16 px icon; a second Ctrl+Space or Ctrl+click,
  Space (sending the row's choice, the same page; on a selected row Space
  does nothing; kde-more.md K360), a press on a row, a key that moves to
  another row, or another `selected` select it again; Enter and Return
  change neither the selection nor the page, and go on to the application,
  as KDE's page list lets them go on to the dialog's default button after
  its activation, which the side bar has no message of (K360, K364); a
  key that cannot move, Up, Home or Page Up on the first row, Down or End
  on the last, leaves it unselected, the page unchanged (K301). A
  disabled chosen row is drawn unselected and framed too, in dark a
  #222528 line (the list's colour, K275, K311: KDE's page list draws,
  passes over and frames its disabled item as the list does; the frame of
  a row disabled from the start not measured, KDE's page list making one
  named by code current and unselected, K311).
- `widgets::List` (`ListRow`) — where the theme states `list.interaction`
  `QtItemView` (kde-breeze), its keys, presses, pairing, current row and wait
  below, and the table's, are KDE's views'. Under `GtkListBox` (GN-89.1 to GN-89.9) a row is
  chosen at the click's release, which gives the focus and shows a part-shown
  row whole, and not once the pointer has left the row pressed;
  Up, Down, Home, End and the page keys choose, with Control, and with
  Control and Shift, they move the current row alone, Space and Enter choose
  it, Ctrl+Space turns its choice over, and Tab and Shift+Tab choose the next
  row and the one before, leaving the list at its ends; a list of several
  rows, and a table, take GTK's list view's keys and presses but for a plain
  key after Ctrl+Down (Limits): a press gives its row the focus, and its
  release, wherever it is, selects it, Shift with a moving key selects the
  range, Space and Ctrl+Space turn the current row's choice over, and with
  Shift they select it beside the others. Under `NsTableView` Up, Down
  and the letters a row begins with choose, End scrolls alone, Shift and
  Command with a click select several, and a part-shown row pressed is
  shown whole after `row_reveal_wait_ms`, where stated. Under
  `WinUiListView` the same keys as GTK's choose, a page being the rows
  shown, Control with them moves the current row alone, Space and Enter
  choose it and Ctrl+Space turns its choice over; a click chooses, shows the
  row whole and gives the focus at its release, the right button gives the
  focus alone, several rows are selected as in WinUI's mode Extended, where
  one is selected Shift adds nothing to a key (E109), Tab comes back to the
  chosen row, of several to the first (E41), with none chosen to the row the
  focus left (E107), and
  Shift+F10 and the Menu key's release open the context menu round the list
  at the current row. Any other key goes on. `list.takes_focus_at_press` `false` lets a press
  choose without the focus. `list.selects_at_press` states by itself when a
  row is chosen: `true` at the press, `false` (macOS 27, MAC-57.22) at the
  release on the same row. Elsewhere a left press or a
  finger on a row chooses it, two pair as iced's own click, the current row
  is the chosen one and no key is bound (Limits). A list view as `list.*` states it: the
  frame `list.container`, its line turning `FOCUSED`'s with the focus and
  `HOVER`'s under the pointer (no ring where the theme states none,
  kde-breeze; where it states a focus for `list.row` and the view's keys,
  that ring goes round the current row instead, a table's whole row too, by
  its own offset, once a key gave the focus or moved it); the rows inside the frame's line and padding, each its
  `list.row` and `list.highlight` in its state, selected, hovered, pressed
  and `UNFOCUSED_VIEW` while the list lacks the focus, the label in
  `list.item_label`'s colour; a row's icon at `list.icon_inset`,
  `list.icon_size` large, in `list.item_icon`'s colour and opacity, the
  label `list.icon_text_gap` after it. The current row, the one the keys
  act on, is the chosen one, else the one last current, kept where the
  application clears the choice and while the focus is away; where none is
  current and the list gains the focus (Tab, Shift+Tab, the application,
  the window's activation) the first not disabled, unselected, and none
  after a press on no row, under the rows or on the scroll bar; with a row
  current such a press keeps it (K267, K271, K273, K275, K276). A press
  of the right or the middle button acts as one of the left, in a list
  and in a table, on a row and on no row, and then goes on to what is
  round the view, so a `mouse_area`'s `on_right_press` round it still has
  it, as KDE's view sends its context menu event after choosing the row,
  at the press: on the chosen row it leaves the choice, and its release
  changes nothing (kde-more.md K293, K300, K380; the middle one's going
  on: not measured; a press of another button outside the view takes no
  focus away from it: not measured). Escape leaves a focused list or table
  the focus, its current row and its choice (K381), and goes on to what is
  round it, so a dialog round it closes (K445). `iced_aw`'s
  `ContextMenu` keeps the
  right press from the view it wraps, which then chooses no row. With no
  row current a list's Left and Right choose the first row as Up and Down
  do (K293, K349); with a row current the list passes them on, changing
  nothing, with Control too (K790). With
  `ListRow::key` (a table's `Table::row_keys`) the current row moves with
  its row where rows are added or removed before it, stays where they are
  added or removed after it, and where its own row is removed the first
  row not disabled after it, else the new last row, is made current and
  chosen, and the view scrolls the least that shows wholly the place that
  row itself held before the removal (the first row after the removed
  rows, or the row before them where none follows), none where that place
  is wholly in view, then as far as the rows left allow, as KDE's views do
  (K275 (7), K285, K297, K298, K354). The new current row then stands as
  many rows above that place as were removed before it: it can lie out of
  view above, by one row for one removed above the view, by n for n, and
  also where the current row lay below the view and at least as many rows
  were removed before it as the view shows whole; in a disabled view too
  (K288; several rows removed or inserted at once as one, K285); where
  none of the rows is kept none is current until a key (K273, K275,
  K277); without a key for every row, or with two rows of one key, it
  keeps its number (see Limits);
  while the list holds the focus it
  is framed by `list.item_focus` in the row's state and `FOCUSED`
  (`FOCUS_VISIBLE` after a key), over its highlight, in the row inset by
  the part's margin, beginning the row's leading padding before the label
  where it has an icon (kde-breeze dark: a #23262a line round an unselected
  current row). A table frames its current cell so, the cell's box without
  its grid lines, its column the one last pressed or moved to by a key
  (Left and Right along the row, mirrored from right to left, Shift not
  measured and ignored; Home and End to its ends); the table chooses rows,
  as a KDE table selecting rows (K274), and a press on its header gives it
  the focus and changes nothing else, the current cell and the choice kept
  (K274, K276). A key with Control turns the row of the cell it reaches
  over, clearing the choice where that row is chosen and choosing it where
  not (K274, K275, K277; Ctrl+Page Up and Ctrl+Page Down as without
  Control, K290); a list's Control with Down, Up, Home, End and the page
  keys chooses as without (K277, K290). A press
  chooses a row and takes the focus, and where the theme states
  `QtItemView` a press on the scroll bar takes the focus too, as on
  a Qt view (K212; the table's likewise); Up, Down, Home, End, Page Up and Page
  Down move the selection from the current row and scroll it into view
  (a row taller than the view, here and in a side bar and a drop-down's
  list, with its top at the view's top: probe Q10, K540), a
  key that stays on the current row choosing nothing, and with no row
  current each chooses the first row (the table's first cell); Space
  chooses the current row (K271). Control with Space toggles the current
  row's choice and Control with a press on the chosen row clears it, the
  row staying current, through `List::on_deselect` and
  `Table::on_deselect`, the message of a cleared choice (without it they
  leave the choice as it is; K271, K273); in a table Control with a press
  on any cell of the chosen row clears it, the cell pressed made current
  (K274). A table keeps Tab, as KDE's: Tab and Shift+Tab, Control with
  them too, move its current cell along the rows, wrapping round, and
  choose its row (K271, K274), passing over a disabled row's cells; a wrap
  onto a disabled row leaves Tab to what is round the table (K275, K277).
  The pointer lights a table's one cell under it where the theme states
  `QtItemView` (`kde-breeze`, K217), else all a press there selects,
  its row or its column, and nothing in a table that selects nothing.
  A row with an icon on a theme that states no
  icon size or gap is reported (`Unmapped`), not drawn at a size of ours.
  A row `ListRow::enabled(false)` disables (a table's, `Table::disabled_rows`)
  keeps the view's ground, with no line of its own, its parts asked with
  `DISABLED`, never `SELECTED`, `HOVER` under the pointer (a table's on
  the hovered cell alone) where the theme says the view behaves as Qt's
  (`QtItemView`, `KPageView`: `kde-breeze`) and none
  elsewhere, the grid round it the view's (K275); a press on it chooses
  nothing and keeps the current row; Up and Down pass over it, and Home,
  End, the page keys and a table's Control with Home and End stop at the
  nearest row not disabled short of their target (K274, K275; see Limits).
  A current row disabled later stays current, ringed in `list.item_focus`
  asked with `DISABLED` (kde-breeze dark #222528), Space and Control with
  Space choosing nothing on it, a table's Left, Right, Home and End doing
  nothing (K275, K277).
  `List::selection` and `Table::selection` select several rows in place
  of the one chosen row, the connector keeping the anchor and the rows a
  Control press left, each following its row by the rows' keys, as a KDE
  view under `ExtendedSelection` (K281, K1172, K1173; probe Q77): Shift
  with a press or a moving key selects the range from the anchor, beside
  the rows a Control press or Ctrl+Space left, with no anchor from the
  current row, with none current from the row at the view's top (in a
  table, nothing where no cell lies at the view's top left corner, right
  to left with the columns narrower than the view, K1266); a
  Control press and Ctrl+Space turn one row over; Control with a key
  moves the current row alone; Space adds the current row and keeps it;
  Ctrl+A selects every row not disabled, making none current where none
  was; a table's Tab and Shift+Tab move and select as Right and Left,
  wrapping to the next and the previous row, and with Control move as
  they do, wrapping round inside the table, the selection kept (K1274);
  Ctrl+Shift+Home and Ctrl+Shift+End act as Ctrl+Home and Ctrl+End
  (K1275); Space on a selected row changes nothing and Ctrl+Space turns
  the current row alone over (K1273); a plain left or middle press on a
  selected row keeps the selection, and its release on that row selects
  it alone (K446, K474, K1261); a right press on a selected
  row keeps the selection and is the anchor, on another selects it alone,
  and with Shift or Control moves the current row alone, the context menu
  opening each time (K1224, K1263, K1267, K1270); the
  middle button presses as the left (K1261); the current row removed
  makes the row above current, unselected, and hands over the rows then
  selected, the removed one dropped and the others followed by their keys
  (K1262); each selected row is drawn as a lone one (see Limits for
  what was not measured). `Table::column_selection` selects columns, one at
  most or several, as a KDE table under `SelectColumns` (K1182, K1183,
  K1258: a row-selecting table with rows and columns traded, a header's
  press making row 0's cell in its column current, a disabled one too,
  and selecting the column, with Shift the columns from the anchor's and
  with Control turning it over where several are selected, K1264,
  K1265; a right press as on rows, but selecting its column alone,
  with Shift or Control too, where one at most is selected, K1276; the
  headers have no resize handle, whose press KDE leaves unchanged,
  K1277), and `Table::no_selection` nothing, the current cell ringed
  while focused and a header's press moving it (K1184). Not measured, and
  kept as iced reads it: Ctrl+A on a layout of another script, read at
  the key in A's place as iced's own text widgets read their shortcuts
  (K1271). Qt's right-to-left table clearing its selection on a row
  header's press (K1272) does not apply: iced's table has no row
  header.
- `widgets::CheckRow` — a list's row whose item can be checked, as a
  `QListView` draws one: the box `list.item_check`'s margin from the row's
  leading edge, centred across it, the text the margin before the text
  after it (K822, K1007); the box the check box's indicator, hovered
  anywhere on an enabled row, drawn alike in a selected row; the row
  drawn as a `List`'s, `UNFOCUSED_VIEW` unless `view_focused`. A click on
  the box toggles the check without pressing the row (K1007). Where the
  theme places no box (every bundled preset but kde-breeze, and right to left
  under it, not measured), a `widgets::Checkbox` labelled by the text in
  `checkbox.label`'s font, size and line, as high as a `List`'s row, a
  click anywhere on it toggling the box.
- `widgets::Table` (`Column`, `Sort`) — a table view as `list.*` states it
  for a table: the frame as `List`'s; the column headers in `list.header`
  by state (`SELECTED` over a selected row), their bottom line, a
  `Column::titled` column's title in `list.header_label`'s font of that
  state (kde-breeze: bold over a selected cell) without its column moving;
  where the theme lays the header as Qt's `QHeaderView`
  (`list.header_line_placement` `AliasedClipped`, kde-breeze) a column sized
  to its title asks its padding, the title's text as wide as in the bold
  copy of its font (the ceiling of its advance) and, on every column of a
  table that sorts (`on_sort`) or has a sorted column, the sort arrow's
  room (K1117); elsewhere a table that sorts keeps that room on every
  column too, so no column moves at a sort; a column sized to its title is never narrower than
  `list.header_min_section_size` where stated (kde-breeze, K1117, K1146);
  the line between two titles in `list.header_separator`, the title aligned by
  `list.header_align` and the sort arrow `marks.arrow` at `list.sort_arrow`'s
  size and stroke (kde-breeze 10 and 1.0, K817; else the chevron's), turned by
  `list.ascending_arrow_up`; where the theme states no `marks.arrow`, no way
  for it, or a size of it with no stroke, the widget draws a chevron of its
  own, in `list.sort_arrow`'s size and colour (else the title's text's),
  turned by `list.ascending_arrow_up` (else up for ascending and down for
  descending); the arrow stands
  `list.sort_arrow_gap` from the title, `layout.widget_gap` where that is
  unstated;
  the cells highlighted one by one, square, the grid in `list.grid_color`
  where `list.grid_shown`, `list.grid_width` wide (else
  `separator.thickness`; where the theme states neither, the line between two
  columns and the one under the headers alone) and a header's section line
  `list.header_separator(NONE).min_size[0]` where stated (kde-breeze 1 and
  1, K818), its line
  at the last column's far edge where `list.grid_line_after_last_column`
  (else between two columns alone, as iced's own table), the stripes
  where `list.alternate_rows`; `grid` and `stripes` set both. Where
  `list.striped_highlight_fills_row` is `true` a highlight in a table that
  shows stripes or grid lines is the whole cell's box with square corners. The headers
  stay above the cells, which scroll both ways, and follow their horizontal
  scroll; a click on a header (pressed and released on it) sends
  `on_sort`, and a press of any mouse button on one gives the table the
  focus. From right to left a table wider than its view opens on its
  first column, at the right. Home and End alone leave the row, Control
  with them chooses the first or the last (`QTableView`'s keys). The width
  the columns leave free goes to the `Fill` columns; where there are none
  it stays free, as a `QTableView`'s header and iced's own table leave it,
  unless `stretch_last(true)` gives it to the last column, as a
  `QTreeView`'s header does. The rows then end at the last column, as
  Breeze's (K256), where the theme states `list.rows_end_at_last_column`
  `true`; where it states `false` or nothing each row runs on
  to the view's far edge, its stripe, its highlight and the grid's line at
  its foot, nothing drawn below the last row. The headers' row beyond the
  last column is `list.header_rest`, the last section keeping its line;
  columns that fill the view end at its edge.
- `TabBar`, `SideBar`, `List` and `Table` each have `enabled(false)`: every
  part, the scroll bars, the table's headers and its grid among them, is
  drawn as the theme states it with `DISABLED`, the chosen row or tab too,
  what is under the pointer with `HOVER` only where the theme says it
  behaves as Qt's (`list.interaction` `QtItemView`, `sidebar.interaction`
  `KPageView`, `scrollbar.interaction`, `tab.interaction` `QTabBar`: `kde-breeze`); the
  view takes no press, no key and no turn of the wheel, and is no Tab stop,
  nor is a control in it. A label a theme letters
  disabled as enabled is dimmed by `colors.disabled_opacity`, and where that
  is 1 (`material-3`, `windows-11`, the macOS presets) it takes
  `colors.disabled_text`, an icon of one colour beside it too; so does an
  expander's title, its arrow in `widgets::Button::expander_header`, and a
  segment's label. Where the opacity dims the opaque fill under it too (the
  accent button and the side bar of `adwaita`), a label, a tick or an icon of
  one colour is faded as one with it, over what lies under that fill, and
  does not show the faded fill through. A chosen row, tab, cell or segment
  keeps its selected label where the disabled text could hardly be read on
  its fill (the macOS presets' accent fills, and `macos-monterey`'s grey
  ones in dark).
- `pick_list_handle` — draws the platform's open chevron handle.
- `widgets::pane_grid_lines` — a `PaneGrid` with the splitter's line at rest
  between its panes, `splitter.divider_width` wide in
  `splitter.handle(NONE).fill`, where iced draws a split only while it is
  hovered or dragged; give each pane's `Content` `styles::pane`, the
  window's fill, so the line shows in the gaps alone.
  `widgets::pane_grid_leeway` is the leeway for the grid's `on_resize`
  where the theme states `splitter.grab_width`.
- `widgets::pane_grid_splits` — the same with the mark in the middle of each
  split where the theme states one (`splitter.grip`), by the split's state.
  It takes the grid's `State` and the leeway its `on_resize` took, which
  iced's `PaneGrid` keeps to itself; without a leeway the marks and the
  lines are the disabled ones. The marks are drawn in a layer over the grid, so they lie
  over a pane while it is dragged too: `PaneGrid` draws that pane in a layer
  of its own and tells the application alone (`on_drag`) that it is dragged.
- `widgets::match_highlighted` — a text with every occurrence of a searched
  word, in either case, on `colors.find_highlight`, the letters in their own
  colour (K71); plain where the theme states no such colour.
- `widgets::TextField` / `widgets::TextArea` — iced's `TextInput` and
  `TextEditor` with the theme's caret (`colors.caret`, `caret.width`, and its
  blink: `blink_on_ms`, `blink_off_ms`, `fade_ms`, over which it fades at the
  end of each, and `blink_timeout_ms`, after which the caret stays shown), the selected text in `colors.text_selection.foreground`,
  a selection kept in the inactive selection colours while the window is in
  the background, and the focus ring of the field's own part (kde-breeze's
  field: the `QFocusFrame`'s band, for a focus by Tab alone, none once the
  window is made inactive and active again, K948, K949). Where the
  theme states `input.caret_typing` and `text_area.caret_typing`, typing
  holds the caret as they state (kde-breeze: the field's blink starting
  again, shown, at each key's press, a repeat's too, and at each release, a
  modifier's press leaving its phase, K806, K954, K955; the area's shown at a
  press, its blink keeping its phase, K807), or as
  GTK's do (GN-86): in an entry (`Unaffected`) a letter leaves the blink and
  its end as they are and an arrow starts it again, in a text view
  (`RestartsAtKey`) every key but a modifier does, the caret's next fade
  then a whole cycle less one fade after the key; a press of the pointer
  leaves the phase and puts the end off, and a blink that has ended starts
  again at a letter and at a press, in an entry only at one that moves the
  caret. Elsewhere the
  blink starts again at each change of text, cursor or focus, as iced's.
  `TextArea::read_only` takes no edit (no key, paste, cut or input method
  changes its text) and draws no caret where the theme states
  `caret.shown_in_read_only` `false` (kde-breeze, K803); iced's
  `TextInput` has no read-only state, so the field has none. Where the
  theme states `caret.direction_mark` `QtFlag` (kde-breeze, K808), a field's
  line of both directions and an area's line holding a right-to-left
  character (a wholly Hebrew paragraph flagged, K1094) draw the caret where the text
  before it ends, flagged at its top against the paragraph's direction only
  where the characters on both sides of the caret are resolved against it,
  else the paragraph's way, at the text's end the way of the text before it
  (K1031), in K808's device pixels at scales 1 and 2 (no flag at another
  scale, which K808 did not measure); the area finds the directions by
  Unicode's bidirectional algorithm and lays the caret's line again for its
  place, since iced's `text_editor` keeps its laid text to itself, and flags
  a wrapped paragraph as on one line (K1031). The caret after the space a
  line wraps at stands at the next line's start, never at the end of the
  line before (K1093), at the start of the next word's run (cosmic-text
  0.15 starts no line with a word against the paragraph's direction, so
  K1093's caret at a line's full width or right text end does not occur);
  after two spaces a line wraps at, which K1093 did not read, the caret
  stands where iced stands it. There, too, End stays on the visual line
  the caret is drawn on: on a visual line that wraps at one space it stops
  before the space (K1093), on a wrapped paragraph's last visual line it
  goes to the paragraph's end (K1147 to K1149); with a selection End goes
  as from a caret at the cursor alone, on the visual line Qt shows the
  cursor on, the anchor playing no part, and drops the selection (K1158
  to K1162): End collapses the selection to the cursor and presses at
  Qt's place at the next redraw request, from the caret iced reports
  there; iced_winit 0.14.1 performs that request's messages and lays the
  window again before it draws (three rounds at most), so no frame shows
  the collapsed cursor. Where no place is found there, iced's own End from
  the collapsed cursor. Where Qt's place lies outside the box, an
  `Action::Scroll` brings it inside before the press; on a line wholly
  above the box, the scroll comes first and the press at the next redraw
  request, and so it does after a wheel or a scroll in End's own batch of
  events, whose caret iced reports only at that redraw. A paragraph a
  triple click chose goes to the paragraph's end and drops the selection
  (K1160), by `Action::Move(Motion::Right)`, which collapses iced's line
  selection to its end. A word a double click chose, not moved on, or a
  selection extended with Shift, whose highlight starts before its anchor
  and its cursor, keeps iced's own End. A single
  press past the line's trailing end puts the caret before the space in a
  left-to-right paragraph, after it in a right-to-left one (K1095), the
  press's own action changed before the application performs it, so no
  frame shows iced's place; the press is iced's own after a double or a
  triple click and such a selection extended with Shift, where iced's
  highlight does not start at the caret it reports, and where the caret is
  more lines from the press than the box shows, and one. Where the theme states `input.interaction`
  `QLineEdit` (kde-breeze), Tab and Shift+Tab into a field select all its
  text, the wrap-round both ways too (K957, K1157), where the application
  moves the focus for the keys with `widgets::focus_next_by_tab` and
  `widgets::focus_previous_by_tab` (below); a move that lands on the field
  already focused changes nothing (K1163); a focus by code, iced's own
  `focus_next` and a press leave iced's caret at the end. Where
  `input.interaction` (a field) or `text_area.interaction` (an area)
  states `QLineEdit`, Ctrl+Insert copies, Shift+Insert pastes and
  Shift+Delete cuts, as Qt's line edit and text edit do, and under
  `WinUiTextBox` too (E67);
  Shift+Delete with nothing selected deletes nothing, and a read-only
  area takes Ctrl+Insert alone (K1171).
  Where the
  theme states `input.interaction` (the field) and `text_area.interaction`
  (the area), `QLineEdit` (kde-breeze), both leave Escape to their parent,
  as Qt's text fields do (elsewhere Escape is iced's own): they keep the focus,
  their text, caret and selection, and a `Dialog` round them closes at the
  first press, where iced's give up the focus. They do so under `GtkEntry`
  and `NsTextField` too, whose platforms keep the focus at Escape (GN-23 in
  an entry, F2I-1.7, F2I-2.5), and under `WinUiTextBox`, whose Escape was not
  read (E67), by the connector's choice, as in GTK's text view. Under
  `NsTextField` Home and End move no caret (F2I-1.1, F2I-2.1); Up and Down
  move the field's to the text's start and end (F2I-1.5), and in the area Up
  on the first line moves it to the line's start (F2I-2.4), and Shift with
  Home and End selects to the text's start and end (F2I-2.3).
  Their builders
  pass through to iced's; an application that gives the area a highlighter of
  its own uses iced's `TextEditor` in `styles::text_editor` instead.
- `widgets::focus_next_by_tab` / `widgets::focus_previous_by_tab` — Tab's
  and Shift+Tab's moves of the keyboard focus, for an application that
  runs its own operation for those keys (iced has no Tab navigation of its
  own): iced's `focus_next` and `focus_previous`, but wrapping straight
  round from the last widget to the first and back, as Qt does (K933,
  K1157), where iced's leave none focused; a move that lands on the
  widget already focused, its only one, changes nothing (K1163). The field they
  reach learns that Tab or Shift+Tab brought the focus, so a
  `widgets::TextField` of a theme stating `input.interaction` `QLineEdit`
  selects all its text (K957); an application that wants K957 uses them,
  for example `iced::advanced::widget::operate(focus_next_by_tab())` for
  Tab, inside `operation::scope` to keep the move in a dialog.
- `widgets::MainWindow` — a window's menu bar and top tool bars over its
  content (`MainWindow::new(r, content).menu_bar(..).tool_bar(..)`). Where
  the theme states `window.tools_area_placement` `QtMainWindow`
  (kde-breeze), it draws the window's tools area as Qt's `QMainWindow` under
  Breeze paints it (K950, K951): `window.tools_area`'s fill over the rows 0
  to F under the bars and its bottom line on row F over them, F the lowest
  tool bar's last row, or the row under the menu bar alone (which an opaque
  content covers), or row 0 with neither; above scale 1 on rule R's device
  rows (at 2, under a menu bar 30 high, rows 59 and 60); on row 0 device
  rows 0 and 1 at 2 and row 0 alone at 1.25 and 1.5 (K950, K1016), at
  another scale above 1, not measured, rule R's. kde-breeze's tool
  bar and menu bar draw no line of their own, so a tool bar outside the
  window's top shows none. Elsewhere it is a column of its parts. Under
  that placement a `widgets::Dialog` whose theme states
  `dialog.interaction` `QDialog` draws the same line on its panel's row 0,
  as Qt's `QDialog` does (K950); kde-breeze's dialog is Kirigami's and draws
  none.
- `widgets::TextLine` — one line of text in a text style of the theme: the
  label of a button, a tab, a segment, a row or a table's header, in the
  text colour round it unless `color` sets one, ending in "…" where it lacks
  room. Under `widgets::window_scale`, where the theme states
  `typography.text_metrics` `QtFontMetrics` (kde-breeze), its baseline
  stands on the pixel row the platform rounds it to (the style's
  `centre_baseline`), where iced's `text` stands one row higher at some
  sizes; elsewhere it stands where iced's `text` does. Where the theme
  states `QtFontMetrics`, a one-line label of a push button without an
  icon, of a tab or a progress bar's value text in its box starts where
  KDE's Qt starts the pen of a text it centres, on its advance as Qt gives it (`fonts::qt_centred_pen_x`,
  K325, K350), where iced centres its own width in a push button (up to
  0.07 px apart for Noto Sans at 9 to 19 px, enough to put about one
  label in five on another quarter pixel at a scale of 2) and starts it
  at the left of Qt's natural width in a tab. Left to right, a button's
  icon and the label after it lie where Qt lays them: a push button's
  content centred on whole pixels and its text centred in its natural
  width made even (`fonts::qt_push_button_with_icon_x`), a toolbar
  button's text a whole pixel after its icon, as a `QToolButton`'s with
  its text beside its icon (`fonts::qt_tool_button_with_icon_x`; measured
  on one not auto-raised), where iced's row centres the two unfloored. A
  label alone in a tool button, a button's icon and label from right to
  left (not measured) and a text centred elsewhere stand where iced lays
  them.
- `widgets::Button` (`ButtonKind`, `Icon`, `text_icon`) — a push, flat or
  tool button in its kind's `styles` function. Where the theme states
  `button.interaction` `QAbstractButton` (kde-breeze, K177) it takes the
  keyboard focus by Tab and by a press, Space holds it pressed
  and clicks at the key's release, Escape or the focus leaving cancels, as
  Qt's buttons, and Enter presses it once per key press. Under `GtkButton`
  (adwaita, GN-89.25, GN-89.26) it takes the focus alike, Space and Return
  click at the key's press and a click at its release; under `WinUiButton`
  Space and Enter both hold it pressed and click at the key's release, another
  key letting it go; under `NsButton` the keys are Qt's and a press gives no
  focus. Where the theme states `button.takes_tab` `false`, Tab passes by this
  button, `Checkbox`, `Radio`, the switch, `Segmented`, `Slider` and a
  `DropDown`. Under no interaction it
  answers as iced's `button`, a left press and its release over it, no
  key, and no focus: Tab passes it. Where the theme states
  `toolbar.button_focus` a tool button takes the focus by nothing, by Tab
  alone or by Tab and a press, as stated, and Space and Enter press the
  one that has it as above. It draws the theme's
  focused line and focus ring (`focus_ring.trigger`), its shadow in each
  state, and an SVG icon (`Button::icon`, `Button::icon_only`) at the
  theme's icon size in the icon colour the theme states for each state, or
  in the label's (`Icon::in_text_color`), or in its own colours
  (`Icon::in_own_colors`), turned to its grey where the state's icon style
  states `Grayscale` and lightened where it states `Lightened` (an own-colour
  icon through `icons::lightened_icon`, the label's colour through
  `icons::lightened`, a stated colour as it is: kde-breeze's hovered and
  pressed tool button, K268). It needs a renderer that draws SVGs and images,
  which the `widgets` feature makes iced's own do. A button of
  `button.body` draws its frame inside the body's margin at rest, its box
  that much larger, as Breeze draws its frame 1 inside the box Qt sizes (K262: a
  box at least 84 wide round a frame of 82), so a dialog's footer padding
  and button gap reach the boxes (K261); `widgets::button_margin` lays an
  application's own iced `button` in a kind's margin alike (a primary button's
  `button.body(NONE; variant=Primary).margin`). Each kind pads its content
  by its own body at rest and keeps it at least that body's `min_size`;
  `widgets::button_kind_padding` and `widgets::button_kind_content_min_size`
  give an application's own iced `button` the same padding and floor, and
  `widgets::button_kind_body` the body and home they read. Where the theme
  states `toolbar.text_button_as_push_button` `true` (adwaita, GN-51), a
  toolbar button that shows its text and no icon is drawn as a
  `ButtonKind::Plain` one, `button.body`'s and `button.label`'s look,
  padding and least size in every state. Where it states
  `toolbar.text_button_stroke` (macOS 15, MAC-54.2), a toolbar button that
  shows its text, an icon beside it or not, has that line in each state in
  which `toolbar.button` states none, and is no larger for it; an
  application's own iced `button` in `styles::toolbar_button`, which does not
  know what it shows, has `toolbar.button`'s alone. A tool button is at least
  `toolbar.button(NONE).min_size` each way, one showing its icon alone too
  (adwaita's 34 x 34 round a 16 px icon, GN-51), and one showing its icon
  alone is `toolbar.image_button_width` wide where the theme states it, the
  icon in its middle, no padding beside it and wider only for a wider icon
  (MAC-60.59: 40 on macOS 15, 36 on 27), and one of `widgets::Button` as wide
  as it is high whose corners reach half its side is a circle, whatever curve
  they state; a tool button pads its
  content by `toolbar.button(NONE).padding` inside its line and draws its
  box inside `toolbar.button(NONE).margin`, which takes the pointer, as
  Breeze's 34 x 34 tool button draws a 32 x 32 frame (K149), so a
  kde-breeze `widgets::tool_bar` of them is 46 high (B21); a text-only one
  is 30 high at 10 pt (its line + 12), a bar of them 42, and each in a
  `widgets::tool_item`, in the bar's row or in a row nested in it, beside
  an icon button it keeps its height, 2 below the icon button's top, half
  the room left in whole pixels with the odd one below it, as Qt's tool
  bar places it, where the theme states `toolbar.item_centring`
  `OddPixelBelow` (K266: at 9 pt 29 high, 2 below, not 2.5), else at the
  exact half;
  `widgets::tool_button_padding` and `widgets::tool_button_margin` lay an
  application's own iced `button` in `styles::toolbar_button` alike, one
  that shows its icon alone `widgets::tool_button_icon_box`.
  `Button::expander_header` is an expander's header in
  `styles::expander` that a pointer's press toggles at once without giving
  it the focus; where the theme states `button.interaction`
  `QAbstractButton` it is a Tab stop and a press of any button toggles it and Space and Enter toggle
  it at the key's press, as KDE's `KCollapsibleGroupBox` was read to (not
  measured), elsewhere a left press alone and no key; ringed by `expander.header(FOCUSED)`'s focus where
  the theme states one, else the theme's `focus_ring`; its
  `widgets::expander_arrow` in `expander.arrow(PRESSED)`'s colour while it is
  pressed, where a rule states one. Where the theme states
  a box round the arrow (`expander.arrow_button`), the arrow stands in its
  middle, the box drawn in the header's state at its margin from the edge.
- `widgets::own_colors_icon` / `text_icon` — an SVG icon alone, in its own
  colours or in the text colour round it.
- From right to left (`ThemeContext::direction`) each widget of the crate is
  the left-to-right one mirrored, every part as far from the other edge: a
  check box and a radio button stand at the right of their label, a
  slider's least value and a progress bar's empty end at the right, Right
  lowering and Left raising, a drop-down's arrow at the left, a menu's
  check marks, icons and labels from the right and its shortcuts and
  submenu arrows at the left, a menu bar's first title the rightmost, a
  table's first column and a tab bar's first tab the same. Letters, marks
  and icons are not turned, but the submenu's and a collapsed header's
  arrow point left; a text being edited (`TextField`, `TextArea`,
  `ComboBox`) starts at the left, as Latin text does under KDE.
- `widgets::Slider` (`TickSide`) — a horizontal or vertical slider whose
  groove, filled part, handle and tick marks are drawn as `slider.*` states
  them at rest, hovered (the handle while the pointer is over the handle),
  pressed, focused and disabled, with the handle's shadow, the focus ring
  round the part that states it (`slider.container` the whole slider,
  `slider.thumb` the handle; the theme's `focus_ring` round the whole where
  neither says anything) and the dot in its middle where the theme states one (`slider.thumb_dot`).
  Where the theme states `slider.interaction` `QSlider`
  (kde-breeze, K918 to K921) Tab focuses it and a press of any button too,
  the arrows move it by the single step (from right to left Left raises it,
  along either orientation), Page Up and Page Down by the page step, Home
  and End to the ends; a left press on the groove moves it one page step
  towards the pointer and, while held, again 500 ms later and then every
  50 ms, past the pointer up to the range's end (K1014, K1033), one in the
  handle's square box, its corners outside the round handle and the
  thumb's margin included (K1015), holds the handle where it was taken
  (the handle is hovered over that same box, K1113, K1114), a
  middle press puts the handle under the pointer and holds it,
  and a notch of the wheel over it moves it three single steps, a page step
  with Ctrl or Shift, its parts adding up in single steps (K919 measured a
  page step of 10 single ones; one that is no whole number of single steps
  counts as its share of them, not measured). The steps are
  `single_step` and `page_step`, Qt's documented defaults 1 and 10 where
  the application sets none; a drag and a middle press round the value to
  `step`. A sideways notch to the left (winit's positive x, X11's button
  6) moves it three single steps down, one to the right three up, a page
  step with Shift, on either orientation (K919, K1013); a touchpad's
  pixels alone move nothing (K1013); a turn on both axes at once, not
  measured, moves it by its vertical part, and Ctrl with a sideways turn,
  not measured, by a page step as Shift.
  Under `WinUiSlider` Tab and a left press focus it, the press putting the
  value at the pointer and holding it, the arrows move it by `single_step`
  (`step` where unset), Home and End to its ends, and the page keys and the
  wheel nothing. Under `NsSlider` Tab alone focuses it, Right, alone or with
  Option, then raises a horizontal one by 5 % of the range and Page Up and
  Page Down go to its ends; the
  rest is iced's own. Under `GtkScale` (adwaita, GN-93.1 to GN-93.3) Tab and a
  press of any of the three buttons focus it, the press's focus showing its
  ring only where a key was pressed last before it. The arrows, `+` and `-` move it
  by `single_step` (`step` where unset), with Ctrl by `page_step` (ten steps
  where unset), Page Up and Page Down by `page_step`, with Ctrl towards their
  side, and Home and End go to its ends; from right to left Left raises the
  value and Right lowers it; with Shift none of them does a thing but the `+`
  typed with it. A key that changes nothing at an end is used up all the same.
  Each step of the wheel over it moves it by `page_step`, without the focus
  too, and a view round it does not scroll; the sideways wheel goes on. A left
  press beside the handle puts the handle at the pointer, on no step, and holds
  it, one on the handle holds it where it was taken; with Shift, or for the
  middle button, a press beside it moves the value one page step towards the
  pointer, with Shift again after 750 ms and then every 250 ms; the right
  button held there creeps it, a twentieth of the step in each frame. A handle
  held still for 1.2 s before it is dragged goes 13.5 px for the pointer's 60
  (the one way measured; that every other is as much slower, and that it is so
  from 1.2 s on and not sooner, is the connector's reading). A vertical one's
  least value is at its top there.
  Elsewhere it is iced's own `slider`: no Tab stop, a left press puts the
  value at the pointer and holds it, giving no focus (with Ctrl it changes
  nothing, as iced's sets a default value), Up and Down with the pointer
  over it and the wheel with Ctrl move it by `step` (`shift_step` with
  Shift), and no other key does. Disabled, it answers nothing and is no
  Tab stop. `ticks(values, side)` draws a mark
  under each value, in `slider.tick(CHECKED)`'s colour up to the value.
  The handle is centred in its space, `slider.thumb`'s size with its margin
  on both sides, whose ends are the slider's (kde-breeze: 20 across, 23 with
  marks on one side, 26 with both, the end marks 10 inside); the slider is
  at least as thick as `slider.container` states, the groove and the handle
  in its middle (windows-11: 32); with marks
  above (left of) the groove alone, the groove lies 1 px nearer them and the
  slider's edge cuts them, as Breeze draws them. Where
  the theme states no corners for the groove or the filled part, they are
  iced's own. Where `slider.disabled_opacity` is below 1 a disabled slider
  fades over the window's colour or `backdrop`'s, but for a part the theme
  states another look for while disabled.
- `widgets::scroll` (`Scroll`, `ScrollArea`) — iced's `Scrollable` with bars
  of the theme's look: the groove (`scrollbar.track`, kde-breeze's line on
  its inner edge, at the left from right to left; painted in the middle of
  its width where `scrollbar.track_painted_width` is narrower, the handle and
  the pointer keeping the whole; beginning and ending `scrollbar.track`'s
  margins inside the bar's two ends, the top and the bottom one of an upright
  bar, the left and the right one of a flat one, the handle running within
  it, `scrollbar.track`'s padding there from its ends, and the pointer
  keeping the whole), the handle at least
  `scrollbar.min_thumb_length` long, `scrollbar.thumb`'s margins at the bar's
  ends counted in that length and held by a press but not drawn, in
  `scrollbar.thumb`'s state off the bar,
  on the groove, on the handle and held, its shadows round it in the states
  that state them (macOS 15's line of one pixel), each in iced's own corners
  and the handle in iced's own colour where the theme states none, the groove and the
  handle as wide as the theme states them in each of these states (a bar
  that widens under the pointer grows from the area's edge, by the part's
  `transition`, and moves no content), the handle as far from the area's edge
  as `scrollbar.thumb`'s margin on that side says in each of them (the right
  one, the left one from right to left, the bottom one of a flat bar), in the
  middle of the groove where the theme states none, the groove and the
  handle going to their state's look by their `fades`, else their
  `transition`, beside the content or, under
  `scrollbar.overlay_mode`, over it while the pointer is there, or, where
  the theme states both `scrollbar.reveal` and
  `timings.scrollbar_auto_hide_ms`, that long after the content last moved
  (`Scroll`), or also the pointer left the bar's own strip (`ScrollOrBar`) or
  last moved over the area (`ScrollOrPointer`); a bar that shows stays while
  the pointer is on it or holds its handle. Such a bar comes by
  `scrollbar.reveal_transition` and goes by `scrollbar.hide_transition`, its
  groove and its handle at one opacity, turned round from where it stands by
  what shows it. `view` is
  `NONE` where the area itself holds the keyboard focus (a list),
  `UNFOCUSED_VIEW` otherwise. A press on the handle holds it, in a floating
  bar one beside it too, at any place across the bar; a press on the
  groove moves the handle's middle there and holds it; a handle as long as
  its run has no way to go and moves nothing; where
  `layout.scroll_chaining` is `Some(true)` the wheel goes on to the area
  round it as soon as the inner one stops moving. `width`, `height`, `id`
  (for iced's `scroll_to` and `snap_to`) and `on_scroll` are the
  `Scrollable`'s.
- `widgets::ProgressBar` — a progress bar filled to a value of 0 to 1, in the
  theme's groove and fill, as high as `progress_bar.track`'s least height and
  no narrower than its least width (`width`). `label` shows the value's text
  at its end in `progress_bar.label` (`typography.body`'s letters where the
  theme states none for it), centred in the room of "100%" or its
  own where the theme states `progress_bar.label_layout` `QProgressBar`
  (K237), else in its own, `label_gap` from the groove (`layout.widget_gap`
  where unstated) and `label_end_inset` from the bar's edge; where it
  states `GtkProgressBar`, above the groove, which is then as long as the
  bar;
  `enabled(false)` draws the parts as stated with `DISABLED`. Where the theme
  states no corners for `progress_bar.fill`, the filled part takes the
  groove's. A filled part
  shorter than the bar is high is, where the theme states
  `progress_bar.short_fill` `BreezeCut` (kde-breeze, K924), the end of one
  that long cut at the value, else one part of its own length, as iced's
  own bar draws it, and never shorter than `progress_bar.fill`'s least width
  where the theme states one, at the value 0 too. A new value is shown by
  `progress_bar.fill`'s transition, and the bar fills from the right under a
  right-to-left theme. In the bar of an unknown value (`None`) the fill moves
  as the theme states (`progress_bar.indeterminate_motion`: a block that slides, a fill
  that grows and shrinks, or pieces each in its own time), from the right
  under a right-to-left theme, resting at each end of the bar for
  `progress_bar.indeterminate_rest_ms` as long as that least width; where it
  states none the bar is filled whole, in
  the stripes the theme states (`progress_bar.indeterminate_stripes`), moving
  one pair in `progress_bar.indeterminate_period_ms` in reading direction a
  whole physical pixel at a time. They stand still, a fill that moves then
  filling the whole bar, under reduced or no
  motion unless the theme states they move whatever the motion is
  (`progress_bar.indeterminate_ignores_motion`, kde-breeze's). They stand
  still under every motion preference too where the period is unstated or
  0, and while the bar is out of view. Disabled, the bar looks as
  Breeze's, whose stripes are then one colour.
- `Spinner` (feature `spinner`, default) — the theme's busy icon turning, the
  icon set's animated loading indicator, or a rotating arc (see
  [Animated spinners](#animated-spinners)).
- `widgets::Popover` / `popover` — any content in `popover.panel`'s box and
  `popover.text`'s colour, fading in over the panel's transition and, where
  `Popover::open(false)` closes it, out over `popover.exit_transition`; where
  it draws an arrow and the theme states a `popover.entrance_scale` other than
  1, growing from that part of its size with its arrow and its content, the
  arrow's tip in its place, and shrinking back to it; without an arrow it
  keeps its size and fades alone. While
  it fades out it takes no input, and while it grows the pointer meets it
  where it will stand; once gone it lays out as nothing. `popover`
  is one always open. Where it stands is the application's;
  `Popover::beside` names the side of its anchor it is on, and where the theme
  states the size of `popover.arrow` the popover then points at the anchor with
  it, a triangle in the panel's fill or its own, with the line the arrow
  states.
- `widgets::AnchoredPopover` — a control, the trigger, with a `Popover` over
  the window beside it: `AnchoredPopover::new(&resolved, trigger, content,
  Position::Bottom)?.open(open).on_dismiss(Message::Close)`. It stands on the
  side named where the window has room there for the panel and the theme's
  arrow, else on the other side, else on one across; it is moved along the
  trigger to stay in the window, its arrow at the trigger's middle. Where no
  side has the room it lies over the trigger as far as it must, without an
  arrow. A press elsewhere, which reaches what lies there too, and Escape send
  the message; the application closes the popover.
- `widgets::Tooltip` — a control and the text that explains it, in
  `tooltip.panel`'s box and `tooltip.text`, wrapped inside the panel's
  greatest width, on the side `iced`'s `tooltip::Position` names. It keeps the
  theme's times: shown after `timings.tooltip_show_ms` at rest (sooner where
  another was shown less than `tooltip_reshow_ms` before, or hidden less than
  that before where `tooltip_reshow_from` is `Closed`), gone
  `tooltip_linger_ms` after the pointer has left or `tooltip_hide_ms` after it
  was shown (later by `tooltip_hide_per_char` for a long text), and at once at
  what `tooltip.dismissal` says: under `QToolTip` (kde-breeze) a press, the
  wheel, the window's loss of the focus and the control's gaining or losing
  it, but no key (K930), and after a key that came while one still waited
  (K1284), or after the window was not the active one, the next waits for a
  move of the pointer (K974); under `GtkTooltip` (adwaita) a press, a key and
  the wheel, and the next move on the control brings it back (GN-92.19 to
  GN-92.21); under `WinUiToolTip` (windows-11) the left button's press that
  the control takes, Ctrl alone at its release, the control's losing the focus
  and its moving in the window, until the pointer has left the control (W-125,
  W-126); and where nothing is stated a press, a key, the wheel and the
  window's loss of the focus. It fades in
  over the panel's transition and out over `tooltip.exit_transition`. One
  stands at a time: of two controls with a tooltip, one inside the other, the
  inner one shows its own while the pointer is on it; under `WinUiToolTip`,
  once anything but Ctrl hid it, the outer one's comes after the pointer's next
  move (W-126).
  `Tooltip::gap` is its distance from the control, which no theme states.
- `widgets::Dialog` — a dialog over the window it belongs to, put at the root
  of the view: the window dimmed by `colors.scrim`, over it `dialog.panel` in
  the middle with a title, the content, which scrolls where it has no room,
  and a row of buttons. The panel stands half the room it leaves in from
  each edge in whole pixels, the half rounded up, and the title beside the
  close button half the header's room left down, the odd pixel above it, as
  Kirigami's (K269). It is as wide as its widest part where
  `dialog.width_from_content` says so, inside the panel's least and greatest
  size and `dialog.window_margin` from the window's edges; each area has its
  own padding, counted from the panel's outer edge where
  `dialog.header_footer_from_outer_edge` says so and else from its line's
  inner edge, and `dialog.area_line` parts them while the content scrolls,
  or, where `dialog.area_line_placement` is `FooterOverMore`, stands on the
  last row above the buttons' alone while more of the content lies below,
  or, where it is `FooterAlways`, always in a row of its own above them, and
  the colour of the one above the buttons runs out to nothing over
  `dialog.area_line_shade` above it where the theme states that;
  `dialog.button_row`'s fill, where stated, lies under the buttons' area.
  It comes in by `dialog.entrance`, a `ScaleFade` growing, its texts too,
  from `dialog.entrance_scale` about its middle by its curve, its opacity
  along `dialog.entrance_fade_transition` where the theme times it apart,
  the scrim along `dialog.scrim_transition` where it times that,
  and leaves the same way back over `dialog.exit_transition`
  (`Dialog::open(false)`); while it grows the pointer meets it where it
  will stand. While it is there the
  window behind takes no input, and a focus the application sets as it
  opens it stays. Its keys and focus are the rule `dialog.interaction`
  states. Under `QDialog` (Qt Widgets, K234, K584 to K586, K932 to K934) it
  opens with the focus on its first control, or, where that is a push
  button, on the button of `ButtonKind::Default` if it has one; Tab stays
  in the dialog, the content, the buttons and the close button, going from
  its last control to the first and Shift+Tab back; Enter that no control
  takes presses the button of `ButtonKind::Default`, Ctrl+Return before any
  control sees it; Escape sends `Dialog::on_dismiss`'s message; an arrow
  key on a push button with the focus moves it along the Tab order, going
  round, Left and Right swapped from right to left (K959). Under
  `KirigamiDialog` (kde-breeze; K189, K234, K377, K939, K940) it opens with
  the focus on none of its controls; opened again it gives the focus back
  to the control that had it as it closed, but one that was on a footer
  button to the footer's default button (`ButtonKind::Default`), else its
  first of the `Accept` role, and in a footer with none, as one Close
  button, to the footer itself, which draws no ring; none where none had
  it (K939 measured an OK and Cancel footer and a lone Close one, K1011
  Cancel alone, Cancel with Apply, OK with Save and Cancel and an
  accepting button of the application's before OK; a footer with a default
  button is not measured). Tab
  stays in it, the buttons, the close button and then the content; Return
  and the keypad's Enter, Ctrl, Shift or Alt with either too, press no
  button, a focused one neither (K1012); Escape and a press and release
  outside the panel send `Dialog::on_dismiss`'s message; Left and Right on
  a footer's button go to the button on that side on the screen, stopping
  at the row's end (K958). Under both, where the theme states
  `button.interaction` `QAbstractButton`, Space presses a focused button at
  its release (K956, K957); under both the control that had the focus gets it back, a
  `TextField` with its caret or selection. Where the theme states no rule it
  binds no key: it opens with no control focused, Tab goes as iced's
  `focus_next` does, past the last control to none, Enter, Escape, the
  arrows and a press outside send nothing, and no control gets the focus
  back. From right to left the footer is mirrored and the Tab order kept. The close button beside the title
  (`dialog.close_button`) sends `Dialog::on_dismiss`'s message under every
  rule. Buttons that do not fit beside the others go to a further row; where the theme
  states `dialog.button_row_stacks` `true` all stand in a column instead, each as wide as the row,
  `dialog.button_stack_gap` apart, and so do more of them than `dialog.button_row_max` at every width.
  Where the theme states `dialog.button_row_shares` `Equal` the row is divided into as many equal shares as it
  has buttons, `min_shares` or more, fewer buttons in the trailing ones, one that needs more than its share as wide as
  it needs and those after it sharing the rest; where it states `dialog.button_row_shares` `EqualUpToNatural`
  (kde-breeze, K1070) a row by roles stays one instead, each button at most an equal share of it, its label
  shortened with "…", at the dialog's own width too, except a row with an action of the application's own, which never narrows.
  `dialog_button_order` gives the buttons'
  order. The buttons stand at the end `dialog.button_align` names, the
  trailing one where it names none. `Dialog::buttons(r, &buttons,
  on_press)` lays a row by roles instead (`DialogButton::new(role, label)`,
  with an icon and an id where the application gives them): in the order
  `DialogWidget::button_places` gives (kde-breeze's Help, Reset, Yes, No,
  the accepting buttons, Apply, Discard, the rejecting ones and the
  application's own actions, K375, K378), else in the application's; a
  press sends the button's index in `buttons`; the default button is none
  where `dialog.default_button` states none (kde-breeze, K377), the first
  of the role it names (K374), else the one the application marks
  (`DialogButton::default_where_unstated`). In a column an accepting button
  is uppermost and a rejecting one lowest, in one of three or more with
  `dialog.button_stack_cancel_gap` over it where the theme states it. Each is drawn by
  `dialog_button_theme(r)`, the theme with what `dialog.button` states in the
  place of `button.body`'s; make the buttons of `Dialog::footer` with it. The
  title stands along the dialog as `dialog.text_align` states;
  `dialog_text_align(r, holds)` gives the same place for the content's own text and
  icon, which are the application's widgets. `StartWithBody` asks whether the dialog has a body text, or the check
  box that keeps it from being shown again, and `StartWithContent` how many lines that text has and whether the dialog
  holds another control: the application says so in a `DialogHolds`, there and by `Dialog::holds`; where it does
  not, a dialog whose content takes no room has none of them, and every other one has all.
- `dialog_button_icon(r, accept)` — the icon of a dialog's accepting or
  cancelling button (`dialog-ok`, `dialog-cancel` of the icon theme) where
  `dialog.button_icons` states one; `Ok(None)` elsewhere, and
  `Err(Unmapped("context.display_scale"))` where the display's scale takes
  the icon's size in its pixels out of the whole pixels 1 to 65535 an icon
  is looked up at.
- `status_bar`, `tool_bar`, `card`, `dialog` — any content in
  the theme's box of that part (`status_bar.bar`,
  `toolbar.bar`, `card.container`, `dialog.panel`), drawn by `part_box`,
  padded by the part's padding inside its stroke, in the part's text colour
  (a card's text is the colour around it). A status bar and a tool bar
  draw the stroke the theme states, its content inside each side's line:
  kde-breeze states the status bar's top side alone (B19) and the tool
  bar's bottom one (B21), the edge that parts it from the window; a theme
  that states a frame gets it all round. `dialog` is the panel alone: where it
  stands, what dims the window behind it and its buttons are the
  application's (`widgets::Dialog` has them all).
- `dialog_middle(r, panel)`, `dialog_header(r, title, close)` — where an
  application's own dialog stands as `widgets::Dialog` does (K269): the
  panel in the middle of all its room, where the theme states Kirigami's
  placement (`layout.overlay_dialog_placement`, kde-breeze's, K412) at
  `Math.round((room − size) / 2)` each way, a whole pixel with the half
  rounded up, where iced's centring leaves it on the half, else at the
  exact half; the title at the header's leading end
  and the close button at its trailing one, `dialog.title_close_gap`
  (kde-breeze 4, K833; else `layout.widget_gap`) apart at
  least, from right to left where the theme's direction is, the header as
  high as the higher of the two rounded up to a whole pixel, each centred
  down it in whole pixels, the title with the odd pixel above it, the
  button with it below.
- `tool_item(item)` — an item of a tool bar's row: inside `tool_bar`, as
  high as the bar's row, its highest tool item's, in whatever row of the
  bar holds it (a group at each end with a space between too), the item
  at its own height half the room left down, in whole pixels with the odd
  one below it where the theme states `toolbar.item_centring` (K266), as
  Qt's tool bar gives its items one rect and places a tool button in it; its own height `Shrink`, so the rows round it need
  none; outside a `tool_bar`, the item as it is. The room above and below
  the item presses nothing. An item of the bar not wrapped in one does
  not count to the row's height. A line between tool items
  (`tool_separator`, or a `rule::vertical`) stands as high as the bar's row in any row of it,
  but in a row whose height the application sets to `Length::Shrink`:
  iced lays a rule there, or a row holding one, as high as the row's
  other items, none where it holds nothing else, so give a row holding
  the rule that height too.
- `tool_separator(r, enabled)` — the line between two groups of items in a
  tool bar's row, `toolbar.separator`'s in its fill, width and margin
  (kde-breeze: 1 wide, 4 before it and 3 after, K239), asked with `DISABLED`
  in a bar that is not enabled; `separator.color` and `separator.thickness`
  where the theme states no fill or no width.
- `close_button(r, on_press)` — a flat button showing the icon set's
  `WindowClose` icon, for a card's or a dialog's head; in a freedesktop theme
  that has both, `window-close-symbolic` at rest and `window-close` while it
  is hovered or pressed. `Ok(None)` where the theme's icon set has no such
  icon (another set's is never put in its place), and
  `Err(Unmapped("context.display_scale"))` where the display's scale takes
  the icon's size in its pixels out of the whole pixels 1 to 65535 an icon
  is looked up at.
- `part_box` — any content on a part's box (`popover.panel`,
  `card.container`, …): its shadows (every layer, inset ones and spread
  included), fill, stroke and corners as the theme states them, and its text
  colour; pad the content by the part's padding (`padding_of`) to keep it
  off the stroke.
- `widgets::box_at_least` — any widget laid out at least as wide and as high
  as a `min_size`, its own box grown to it: iced's `PickList` at
  `combo_box.field(NONE).min_size` and its `ProgressBar` at
  `progress_bar.track(NONE).min_size`, which have no setter for a least size.
- `window_scale` / `window_scale_ruled` / `window_scale_ruled_at` / `window_scale_changes` — hand the part painter the
  window's scale, which it draws shadows on. Wrap each window's `view` in
  `window_scale`, with the scale `iced::window::scale_factor` gives times the
  application's own `scale_factor` where it sets one; a daemon keeps one per
  window id. The wrapper also leaves one widget focused where a press of
  another button than the left gives a widget the focus (a `Table`'s header):
  iced's fields lose it to a left press alone. The theme is resolved for the
  same scale (`ThemeContext::display_scale`) and, on Linux, with what draws
  the window (`ThemeContext::with_display_backend`, which the window's handle
  tells), anew at each change: KDE lays
  its text lines by it where it hints fonts medium or full, and
  `close_button` and `dialog_button_icon` look their icons up at the
  display's pixels by it (at scale 1 where it is unset). `window_scale_at`
  takes the window's client origin on the screen in physical pixels too,
  where the application knows it (a window without decorations: iced's
  `window::position` times `window::scale_factor`, again at each
  `window::Event::Moved`): where the theme's `layout.popup_placement` is
  `PopupPlacement::GlobalRounded` (kde-breeze's), a drop-down's list and a
  menu then lie, at every scale, on the physical pixel KDE places them on
  under X11. `window_scale_ruled` states the resolved theme's
  `layout.raster_rule` beside the scale (`window_scale_ruled_at` states it
  beside the scale and the origin): under `RasterRule::QtRaster`
  (kde-breeze's) the part painter lays a part's brush and pen as Qt's raster
  engine does, a line narrower than a device pixel as Qt's thin pen, below
  scale 1 a widget's painting inside its device span, above 1 a table's rows
  on whole device rows, a part's sides that lie between two physical pixels
  on the nearest one, a mark's and an icon's square drawn as pixels on
  whole device pixels, and the arrows with Qt's pen (kde-more.md K215, K252,
  K388, K389, K409, K751, K160; at 0.7 a far edge on a decimal half is not
  stated, K409, and none is claimed). Where the rule is `None` (every other
  preset), and under `window_scale` and `window_scale_at`, which state none,
  iced draws them its own way: no Qt pixel.

```rust,no_run
use iced::widget::{Space, container};
use iced::window::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use iced::{Element, Subscription, Task, window};
use native_theme_iced::native_theme::{DisplayBackend, ResolvedTheme, Theme};
use native_theme_iced::{Mapped, widgets::part_box};

#[derive(Debug, Clone)]
enum Message {
    ScaleChanged(window::Id),
    Shown(Option<DisplayBackend>, f32),
}

struct State {
    theme: Theme,
    resolved: ResolvedTheme,
    scale: Option<f32>,
}

fn subscription(_: &State) -> Subscription<Message> {
    native_theme_iced::window_scale_changes().map(Message::ScaleChanged)
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ScaleChanged(id) => window::run(id, |window| {
            let handle = window.window_handle().ok()?;
            display_backend(handle.as_raw())
        })
        .then(move |backend| {
            window::scale_factor(id).map(move |scale| Message::Shown(backend, scale))
        }),
        Message::Shown(backend, scale) => {
            state.scale = Some(scale);
            let mut context = state.theme.context().clone().with_display_scale(scale);
            if let Some(backend) = backend {
                context = context.with_display_backend(backend);
            }
            state.resolved = state.theme.resolve(&context);
            Task::none()
        }
    }
}

// What draws the window on Linux; `None` on the other systems.
fn display_backend(window: RawWindowHandle) -> Option<DisplayBackend> {
    match window {
        RawWindowHandle::Xlib(_) | RawWindowHandle::Xcb(_) => Some(DisplayBackend::X11),
        RawWindowHandle::Wayland(_) => Some(DisplayBackend::Wayland),
        _ => None,
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let page = match popover(&state.resolved) {
        Ok(popover) => popover,
        Err(unmapped) => iced::widget::text(unmapped.to_string()).into(),
    };
    native_theme_iced::window_scale_ruled(
        state.scale,
        state.resolved.layout.raster_rule,
        container(page).padding(24),
    )
}

fn popover(r: &ResolvedTheme) -> Mapped<Element<'_, Message>> {
    let content = Space::new().width(300).height(200);
    part_box(&r.popover.panel, "popover.panel", Some(&r.popover.text), content)
}
```

### `iced_aw` support

Enable feature `iced_aw` for `styles::aw::{card, menu, tab_bar, sidebar,
selection_list, spinner, badge, labeled_frame, date_picker, color_picker,
time_picker}`:

```toml
[dependencies]
native-theme-iced = { version = "0.8", features = ["iced_aw"] }
iced_aw = "0.14"
```

```rust,no_run
use iced::widget::{Container, container};
use native_theme_iced::styles;

# fn f(resolved: &native_theme_iced::native_theme::ResolvedTheme) -> native_theme_iced::Mapped<Container<'static, ()>> {
Ok(container(iced_aw::Spinner::new()).style(styles::aw::spinner(resolved)))
# }
```

A `Badge` takes its fill, line, corners and label colour from
`styles::aw::badge(r, kind)`; its padding (`badge.container`'s, 3 and 7 inside
the line under kde-breeze, where `Badge::padding` takes one number for all
four sides: wrap the label in a padded container) and its label's font are the
application's. The pill is a badge's of one line: the style is told no height.
Where the theme states no badge (every bundled preset but `kde-breeze`) it is
`iced_aw`'s own of the kind: `badge::info`, `success`, `warning`, `danger`.
The pickers draw their arrows and the marks of their buttons in `iced_aw`'s own
font, which the application loads: `.font(iced_aw::ICED_AW_FONT_BYTES)` on its
`iced::application`. `widgets::date_picker(r, picker)` lays a `DatePicker` by
the theme's direction: from right to left its calendar mirrored, as KDE's.
Where the theme states `calendar.interaction` `KDatePicker` (kde-breeze), its
day table with the focus also takes KDE's keys: Minus and Plus the day before
and after, N today, Return and the keypad's Enter choose the date as OK does,
Page Up, Page Down, Home and End nothing (K925); a press on an arrow leaves
the focus on the day table (K330). They are shown and closed by the application
(`show_picker`): by their OK and Cancel buttons, as a shown picker lies over
the element it is wrapped round.

The model's other parts of Kirigami's small controls (`message`, `tag`,
`breadcrumb`) have no widget in iced or `iced_aw`; `widgets::part_box` draws
their boxes, and `widgets::message_label_align` gives the place of a
message's text between its icon and its buttons (`message.label_align`), for
the `align_x` of the application's text or container.
`widgets::message_icon(r, kind, state)` is a message's icon from the theme's
icon set as `message.icon` states it, with the second picture of WinUI's
centred on it (`message.symbol`).

> Note: `iced_aw::Card::on_close` styles its built-in close button with the
> default card class rather than `.style(..)`: put `widgets::close_button` in
> the card's head instead of calling `on_close`.

## Metrics, fonts & kerning

- **Padding & minimum heights:** `button_padding`, `input_padding`,
  `text_area_padding`, and `combo_box_padding` (feature `widgets`, default) add
  the border stroke width so content sits inside the border as native toolkits
  expect; a side the theme does not state keeps iced's own default padding for
  that widget; a per-side stroke that does not reduce to one adds no width.
  iced's size setters take the extent itself, so a platform minimum passed to
  `Button::height` would make the button exactly that tall: a single-line
  control reaches its minimum height through `control_line_height`, and a
  button its minimum size through `at_least_axes` + `button_content_min_size`, a
  floor under its label, no floor on an axis the theme states none for, and its box
  through `widgets::button_margin`, the room round its kind's frame (a plain
  button's `button.body(NONE).margin`: Breeze's frame stands 1 inside its
  box, K262):

```rust,no_run
use iced::widget::{Column, button, column, container, pick_list, text, text_input};
use native_theme_iced::native_theme::{ResolvedTheme, WidgetState};
use native_theme_iced::widgets::{ButtonKind, button_margin};
use native_theme_iced::{
    Mapped, at_least_axes, button_content_min_size, button_padding, combo_box_padding,
    control_line_height, input_padding, pick_list_handle, styles,
};

# #[derive(Debug, Clone)]
# enum Message { Name(String), Save, Choose(String) }
# fn f(r: &ResolvedTheme, value: &str, options: &[String], selected: Option<&String>) -> Mapped<()> {
let size = r.input.text(WidgetState::NONE).size_px;
let padding = input_padding(r)?;
let mut field = text_input("Name", value)
    .on_input(Message::Name)
    .size(size)
    .padding(padding)
    .style(styles::text_input(r)?);
if let Some(min) = r.input.field(WidgetState::NONE).min_size[1] {
    field = field.line_height(control_line_height(r, size, min, padding));
}
let floor = button_content_min_size(r)?;
let save = container(
    button(at_least_axes(text("Save"), floor))
        .on_press(Message::Save)
        .padding(button_padding(r)?)
        .style(styles::button(r)?),
)
.padding(button_margin(r, ButtonKind::Plain)?);
let combo_size = r.combo_box.label(WidgetState::NONE).size_px;
let combo_padding = combo_box_padding(r)?;
let mut choice = pick_list(options, selected, Message::Choose)
    .text_size(combo_size)
    .padding(combo_padding)
    .handle(pick_list_handle::<iced::Renderer>(r))
    .style(styles::pick_list(r)?);
if let Some(min) = r.combo_box.field(WidgetState::NONE).min_size[1] {
    choice = choice.text_line_height(control_line_height(r, combo_size, min, combo_padding));
}
let _form: Column<'_, Message> = column![field, save, choice];
# Ok(())
# }
```

- **Text scaling:** `ResolvedTheme` text sizes (`font_size`, `mono_font_size`,
  widget labels, and every typography slot) are already scaled by
  `ThemeContext::text_scale`. Because iced fixes its renderer's default text
  size at startup, pass `.size(...)` explicitly on text-bearing widgets, from
  the widget's own label where the theme states one (`button.label`,
  `input.text`, `combo_box.label`, …).
- **Kerning (`advanced-shaping`, default):** Enables `iced_core`'s
  `advanced-shaping` feature, which makes `Shaping::Advanced` (kerning + font
  fallback) the default of every text that sets no shaping of its own, as Qt,
  GTK, WinUI and AppKit shape theirs; iced's own default, `Shaping::Auto`,
  shapes all-ASCII text without kerning. A text stays unkerned where you set
  `.shaping(..)` to `Basic` or `Auto`, and everywhere with
  `default-features = false` unless you list `advanced-shaping`.

### Fonts

Build each `iced::Font` from a theme text style with `font` (feature
`system-fonts`, default): the family iced's font database holds for it
(`system_font_family`, such as macOS's `.SF NS` for the stated "SF Pro", or on
Linux the family fontconfig substitutes for one the system lacks), its weight
(`to_iced_weight`), its slant, and its width class where the style states one.
iced's `Family::Name` takes a `&'static str`, so `font` leaks each distinct
family name once and reuses it. It selects a face on each call, so build the
fonts when the theme changes, not per frame:

```rust,no_run
use iced::widget::{Button, button, text};
use native_theme_iced::native_theme::{ResolvedTheme, WidgetState};

# fn f(resolved: &ResolvedTheme) -> native_theme_iced::Mapped<Button<'static, ()>> {
// On a theme change:
let label = resolved.button.label(WidgetState::NONE);
let button_font = native_theme_iced::font(&label)?;
// In your view:
Ok(button(text("OK").font(button_font).size(label.size_px)))
# }
```

iced 0.14 (cosmic-text 0.15) takes a face only where the family has one at
exactly the weight, style and width asked for, and otherwise draws the text in
the next of the platform's fallback families that has one: on macOS
cosmic-text's list has the monospace Menlo second, so bold text asked of the
system font would be drawn in Menlo Bold. So `font` gives a font iced can
draw: where the family has no face at the weight but a variable face of it
covers that weight, it files a copy of that face at the weight in the font
database iced draws text from (`iced_graphics::text::font_system`), and iced
draws the variable font at the true weight; where none covers it, the font
asks for the family's nearest weight iced can ask for, in the family's style
nearest the one stated. A family iced's font database does not hold is asked
for as it is, and iced draws it in cosmic-text's own fallback.

`settings` gives the settings an application starts with: the theme's body
text (`typography.body`) as the default font and its size as the default text
size, iced's own settings otherwise. iced fixes both when it makes its
renderer, so a text that sets no font or size of its own keeps the start's
after the theme changes: set them on each text where the theme can change.

```rust,no_run
# fn f(resolved: &native_theme_iced::native_theme::ResolvedTheme) -> native_theme_iced::Mapped<()> {
let settings = native_theme_iced::settings(resolved)?;
// iced::application(..).settings(settings)
# let _ = settings;
# Ok(())
# }
```

Without `system-fonts`, build the `Font` from the style's `family` yourself,
leaking each distinct family once and reusing it.

## Features

| Feature | Default | Enables |
|---|---|---|
| `widgets` | yes | `styles`, padding/size helpers, the `widgets` module and helper widgets (`switch`, `radio`, `focus_ring`, `tab_indicator`, `tab_flares`, `tab_selected_line`, `pick_list_handle`); implies `svg-rasterize`, which draws an icon in its own colours and turns it to its grey or lightens it |
| `spinner` | yes | `Spinner` widget (implies `widgets`) |
| `iced_aw` | no | `styles::aw` for `iced_aw` widgets (implies `widgets`) |
| `markdown` | yes | `widgets::RichText`, iced's Markdown in the theme's `rich_text` (implies `widgets` and `system-fonts`; `iced_widget/markdown`) |
| `material-icons`, `lucide-icons` | yes | Bundled Material Symbols and Lucide icon sets |
| `system-icons` | yes | Platform icons (freedesktop, SF Symbols, Segoe Fluent; implies `material-icons`) |
| `svg-rasterize` | yes | In-process SVG rasterizer (`resvg`) |
| `system-fonts` | yes | `system_font_family`, `font` and `settings`; `font` reaches iced's font database through `iced_widget` |
| `advanced-shaping` | yes | Kerning and fallback shaping by default via `iced_core/advanced-shaping` |
| `native` | no | OS theme readers (`Theme::from_system`); without one (or native-theme's per-platform `kde`, `portal`, `macos`, `windows`), `Theme::from_system()` returns `Error::FeatureDisabled` on KDE, macOS and Windows, and the `adwaita` preset on GNOME and Budgie (with a diagnostic that the desktop's settings are not read) and on another Linux desktop |
| `watch` | no | `theme_changes()` subscription via `iced_futures`; it watches only with a reader feature |
| `serde`, `toml` | no | Forwarded to `native-theme` (`Theme::from_toml`, `ThemePatch::from_toml`, etc.) |

Use `default-features = false` if you only want `to_theme` (e.g.
`default-features = false, features = ["advanced-shaping"]`).

## Accessibility

A theme is resolved for a `ThemeContext`; `Theme::from_system()` reads the
OS's into it, and an application sets its own with `Theme::with_context` or the
context's `with_*` methods before it resolves.

- **`text_scale`** scales every text size of the resolved theme; an iced
  `Theme` has no text size, so size each text from the theme (see
  [Text scaling](#metrics-fonts--kerning)).
- **`motion`**: `Spinner::view` holds the spinner still, without its fade, when
  passed `true`;
  pass whether the motion is other than `MotionPreference::Full`, and forward
  it to animations of your own.
- **`display_scale`** is the window's, which the OS's read does not tell:
  hand it over as the example of `window_scale` does
  (see [Helper widgets](#helper-widgets)).
- **`display_backend`** is what draws the window on Linux, X11 or Wayland,
  which no read tells either: the same example takes it from the window's
  handle. X11's font size holds the system's text scale already, so a window on
  X11, through Xwayland in a Wayland session too, must not apply it again.
  Where it is not told the session's type decides, and a program that runs
  through Xwayland in a GNOME Wayland session gets the text scale twice. iced
  lends the handle once the window is open, so its first frames can be drawn
  before; an application that reads the theme again resolves it with the scale
  and the backend it was told.
- **`reduced_transparency` and `contrast`** have no receiver in iced's theme:
  the resolve takes the theme's own colours for a raised contrast where they
  are stated. The macOS presets give their panels and the title bar a
  translucent look only where the context's `backdrop_blur` is on, which an
  application sets that itself blurs what lies behind them, and
  `reduced_transparency` is off; one that draws translucent surfaces of its
  own reads `reduced_transparency` for these.

**Keyboard focus.** iced's text input and text editor draw a focused border
and no ring. Wrap a field in `focus_ring(&resolved, corner_radius, field)` to
draw the theme's ring round it while it holds the focus, an inner ring too
where the theme states one, and none while the window has lost the keyboard
focus; where the platform shows its ring for keyboard focus only
(`focus_ring.trigger`: KDE, Windows, Material), only after a key press; where
the theme states how long it stays without a key (`focus_ring.timeout_ms`), it
goes then and comes back with the next key, while a ring a click showed stays.
Where the theme states how it comes (`focus_ring.transition`) and how it goes
(`focus_ring.exit_transition`), or the part's own ring does, the ring, or the
line, of every widget here fades in along the one and out along the other, at
once where that one is unstated or 0 ms and under less motion, a ring's edges
coming in from as far outside their places as `focus_ring.travel` states; a list's, a
table's and a tab bar's goes with the row or the tab that takes the focus
next, in one step.
iced moves the focus by Tab only if the application does: send
`iced::widget::operation::focus_next()` on Tab and `focus_previous()` on
Shift+Tab, as the showcase does.

## Common recipes

### Apply user overrides to the OS theme

```rust,no_run
use native_theme_iced::native_theme::{Color, Theme};

# fn f() -> Result<(), Box<dyn std::error::Error>> {
let theme = Theme::from_system()?.with_accent(Color::from_hex("#ff6600")?);
let resolved = theme.resolve_current();
let iced_theme = native_theme_iced::to_theme(&resolved)?;
# Ok(())
# }
```

### Runtime theme change (`watch` + `native`)

```toml
[dependencies]
native-theme-iced = { version = "0.8", features = ["native", "watch"] }
```

```rust,no_run
use iced::Subscription;
use native_theme_iced::native_theme::{ResolvedTheme, Theme};
use native_theme_iced::{Spinner, spinner, theme_changes};

struct State {
    resolved: ResolvedTheme,
    theme: iced::Theme,
    spinner: Option<Spinner>,
}

#[derive(Debug, Clone)]
enum Message {
    ThemeChanged,
}

fn subscription(_state: &State) -> Subscription<Message> {
    theme_changes().filter_map(|changed| changed.ok().map(|_| Message::ThemeChanged))
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::ThemeChanged => {
            let Ok(theme) = Theme::from_system() else { return };
            let resolved = theme.resolve_current();
            let Ok(iced_theme) = native_theme_iced::to_theme(&resolved) else { return };
            state.spinner =
                spinner(&resolved, resolved.icons.set, resolved.icons.theme.as_deref()).ok();
            state.theme = iced_theme;
            state.resolved = resolved;
        }
    }
}
```

native-theme's watcher clears its detection caches before it reports each
change, so the read sees the OS as it is now. Read again with the entry point
the application used: one that pinned a preset with
`Theme::from_system_with_preset` reads with it again. The watcher runs while
`subscription()` returns `theme_changes()` and stops when it no longer does.
KDE Plasma, GNOME and Budgie, macOS and Windows are watched; on another Linux
desktop, or without a reader feature, the subscription yields
`Error::WatchUnavailable` once and ends, as it yields `Error::ReaderFailed`
where the watcher cannot start and `Error::PlatformUnsupported` on a platform
other than Linux, macOS and Windows.

### Windows: the title bar's scheme, and settings no event reports

On Windows iced gives a window's title bar the theme's scheme when the window
opens and when the theme's mode changes, but winit gives it the system's again
each time Windows reports a changed setting. An application that shows a scheme
of its own sets the title bar with `native_theme::set_title_bar_scheme`, which
takes the window's handle: with each theme it shows, its own choices and the
events of `theme_changes()` alike, when the system's scheme changes
(`iced::system::theme_changes()`) and at each activation of a window. Only an
activation names its window: the example sets the window opened last at the
others, and an application with more windows sets each of them.

Windows also reports some settings to no watcher: the animation switch, the
caret's blink time, the double-click time and a few more. A user changes them in
the Settings window and comes back, so read `UnwatchedSettings` before the first
theme and again at each activation, and read the theme again where the two
differ. The read is a task here, which iced runs on its executor, so that a slow
one does not hold the window. On the other platforms `UnwatchedSettings` holds
nothing, and no window has a handle the title bar could be set by.

```rust,no_run
use iced::window::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use iced::{Subscription, Task, window};
use native_theme_iced::native_theme::watch::UnwatchedSettings;
use native_theme_iced::native_theme::{ResolvedTheme, Scheme, Theme, detect, set_title_bar_scheme};
use native_theme_iced::theme_changes;

struct State {
    unwatched: UnwatchedSettings, // read before the theme
    reading: Option<iced::task::Handle>,
    resolved: ResolvedTheme,
    theme: iced::Theme,
}

#[derive(Debug, Clone)]
enum Message {
    ThemeChanged,
    SystemSchemeChanged,
    Activated(window::Id),
    UnwatchedRead(UnwatchedSettings),
}

fn subscription(_state: &State) -> Subscription<Message> {
    Subscription::batch([
        theme_changes().filter_map(|changed| changed.ok().map(|_| Message::ThemeChanged)),
        iced::system::theme_changes().map(|_| Message::SystemSchemeChanged),
        window::events().filter_map(|(id, event)| {
            matches!(event, window::Event::Focused).then_some(Message::Activated(id))
        }),
    ])
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ThemeChanged => read_theme(state),
        Message::SystemSchemeChanged => show_title_bar(state),
        Message::Activated(id) => {
            let (read, handle) =
                Task::perform(async { UnwatchedSettings::read() }, Message::UnwatchedRead)
                    .abortable();
            // Kept, so that a newer read ends an older one still under way.
            state.reading = Some(handle.abort_on_drop());
            Task::batch([show_title_bar_of(id, state.resolved.context.scheme), read])
        }
        Message::UnwatchedRead(now) if now != state.unwatched => {
            state.unwatched = now;
            read_theme(state)
        }
        Message::UnwatchedRead(_) => Task::none(),
    }
}

fn read_theme(state: &mut State) -> Task<Message> {
    detect::invalidate_caches();
    if let Ok(theme) = Theme::from_system() {
        let resolved = theme.resolve_current();
        if let Ok(iced_theme) = native_theme_iced::to_theme(&resolved) {
            state.theme = iced_theme;
            state.resolved = resolved;
        }
    }
    show_title_bar(state)
}

fn show_title_bar(state: &State) -> Task<Message> {
    let scheme = state.resolved.context.scheme;
    window::latest().and_then(move |id| show_title_bar_of(id, scheme))
}

fn show_title_bar_of(id: window::Id, scheme: Scheme) -> Task<Message> {
    window::run(id, move |window| {
        if let Ok(handle) = window.window_handle()
            && let RawWindowHandle::Win32(handle) = handle.as_raw()
            && let Err(error) = set_title_bar_scheme(handle.hwnd, scheme)
        {
            eprintln!("{error}");
        }
    })
    .discard()
}
```

### Role icons & custom icons

`IconRole` implements `IconProvider`, so both built-in roles and
[`native-theme-build`](https://crates.io/crates/native-theme-build) enums
(`IconGenerator::new().crate_path("native_theme_iced::native_theme")`, so the
connector stays the one dependency) load through
`icons::custom_icon_to_svg_handle` / `icons::custom_icon_to_image_handle`, from
the set the theme names (a freedesktop icon from its icon theme). The colour
tints a bundled icon, an SF Symbol or a Segoe glyph, and a freedesktop icon
only where it leaves its foreground to the caller (a symbolic icon), so a
full-colour one keeps its own palette. An icon the set does not have is `None`; nothing is substituted. The
last argument is the size the system set's loader takes (at most
`native_theme::icons::MAX_ICON_SIZE`), `None` for its default:

```rust,no_run
use iced::Element;
use iced::widget::image;
use native_theme_iced::icons::{custom_icon_to_image_handle, custom_icon_to_svg_handle};
use native_theme_iced::native_theme::ResolvedTheme;
use native_theme_iced::native_theme::icons::IconRole;
use native_theme_iced::widgets::own_colors_icon;
use native_theme_iced::{icon_sizes, to_color};

# #[derive(Debug, Clone)]
# enum Message {}
# fn f(resolved: &ResolvedTheme) {
let (set, icon_theme) = (resolved.icons.set, resolved.icons.theme.as_deref());
let (Some(fg), Some(size)) = (resolved.colors.window.foreground, icon_sizes(resolved).toolbar)
else {
    return;
};
let colour = Some(to_color(fg));
let role = IconRole::ActionCopy;
let _icon: Option<Element<'_, Message>> =
    match custom_icon_to_svg_handle(&role, set, icon_theme, colour, None) {
        Some(h) => Some(own_colors_icon(h, Some(size))),
        None => custom_icon_to_image_handle(&role, set, icon_theme, colour, None)
            .map(|h| image(h).width(size).height(size).into()),
    };
# }
```

`icons::role_icon_to_svg_handle(&resolved, role, size)`, and
`icons::themed_icon_to_svg_handle(&resolved, &provider, size)` for any
`IconProvider`, take the set, the icon theme and the text colour from the
resolved theme. They hand the theme's colours for the classes of a
freedesktop icon's `current-color-scheme` style sheet (`ColorScheme-Text` and
the others, `IconColors::from_theme`), with which KDE recolours Breeze's icons
in the user's colour scheme, to the icon's load
(`native_theme::icons::load_custom_icon_with_scheme`), which writes them into the
icon where its icon theme follows the colour scheme (`FollowsColorScheme`, as
Breeze's does); the functions above keep a style sheet's stock colours. Each
colour is a different SVG, and iced's cache keys a handle by its bytes.

### Animated spinners

`spinner(&resolved, icon_set, icon_theme)` builds a `Spinner` at
`spinner.diameter`, in the middle of a square of `spinner.room` where the theme
states one. `Spinner::in_place(side)` puts it in the middle of a square of the
application's size instead: where the theme states `spinner.max_diameter` it
fills that up to this size, and where it states none but that the stroke
grows with the spinner (`spinner.stroke_scales`) all of it, no smaller than
`spinner.min_diameter`, the arc's stroke with it where `spinner.stroke_scales`
says so; elsewhere it stays as large as it is. `spinner.kind` says what it draws:

- `Icon`: the icon set's icon of the role `StatusBusy`, in the theme's colours,
  turning;
- `Arc`: an arc in `spinner.color` with round ends, turning, and growing and
  shrinking as it turns where the theme states `spinner.arc_motion`;
- `Spokes`: the wheel of spokes `spinner.spokes` states, in `spinner.color`,
  turning;
- unstated: the icon set's animated indicator.

A set without the icon or the indicator (SF Symbols and Segoe have no
indicator) gets the arc. Under an arc lies, where the theme states
`spinner.ring_color`, the full ring of its circle. What turns, turns once per
`spinner.period_ms` where
the theme states it, else once a second or, an indicator, at its set's pace. An
SVG that turns is rasterised once and its pixels turned, at the window's scale
where `window_scale` states it, raised to a whole one. iced's software renderer
turns a picture whose pixels do not divide the window's logical ones (an image,
or an SVG at a diameter that is no whole number) up to one of its own pixels off
its middle in a scrolled page, so that it circles by as much.

It fades in over `spinner.fade` when it appears. `running(false)` fades it out
and keeps its room empty; an application that leaves it out of its view takes
it away at once.

Under less motion it stands still, an arc that grows at its longest, and
appears and goes at once; where the theme states `spinner.ignores_motion` it
turns on. `Spinner::is_moving` says whether it needs the timer.

`spinner` is `Unmapped` where the theme states no window text colour, a period
of 0, or a kind or a wheel the connector cannot draw. Build it once per theme
and icon set, and redraw on a timer while it shows:

```rust,no_run
use native_theme_iced::native_theme::{MotionPreference, ResolvedTheme};

# fn f(resolved: &ResolvedTheme, start: std::time::Instant) -> native_theme_iced::Mapped<iced::Element<'static, ()>> {
let spinner = native_theme_iced::spinner(
    resolved,
    resolved.icons.set,
    resolved.icons.theme.as_deref(),
)?;
let reduce_motion = resolved.context.motion != MotionPreference::Full;
Ok(spinner.view(start.elapsed(), reduce_motion))
# }
```

For manual playback, use `icons::animated_frames_to_svg_handles_for` and
`icons::spin_rotation_radians` with an `Image`'s `Rotation::Floating` (so the
widget's layout box does not shift while rotating); rasterise an SVG first, as
iced's `tiny-skia` renderer shrinks a rotated `Svg` instead of turning it.
`animated_frames_to_svg_handles_for`
colours each frame as its set is coloured; `animated_frames_to_svg_handles`
puts every frame through the monochrome colouriser, which suits only a bundled
set's frames.

## Limits

Where `iced` 0.14 (or `iced_aw` 0.14.1) has no receiver for a theme token:

- **Missing widgets & chrome:** iced has no built-in popover, status bar,
  tool bar or dialog: `widgets::Popover`, `widgets::AnchoredPopover`,
  `widgets::Dialog`, `status_bar`,
  `tool_bar`, `card` and `dialog` draw the theme's box round any content. It
  has no custom window title-bar colour (only a light/dark window flag).
  The window manager draws the title bar: `iced_core` 0.14's
  `window::Settings` holds whether the window has one and its icon, no more,
  so `ThemeContext::decoration_direction` is not read, nor what the theme's
  `window` states of the title bar and the frame: `title_align`,
  `caption_layout`, `window_icon_rule`, `frame_borders`, `tiled` with its
  `line` and `line_inset`, `inactive_content_opacity` and
  `fullscreen_title_bar`; `widgets::window_states_unmapped` names what the
  theme states of an inactive and of a tiled window, for an application that
  draws its own title bar and frame.
  `styles::dialog` and `styles::toolbar` style app-built containers with
  iced's one border and one shadow.
- **Parts not drawn:** a tree view (`tree`: its rows' levels, its arrow and
  its branch lines) has no widget in iced, `iced_aw` or this crate, whose
  lists and tables have rows of one level. Four more parts the theme states
  have no widget here that shows them:
  `list.drop_indicator` (no list takes a drag and drop),
  `toolbar.handle` (no tool bar is movable), and
  `toolbar.extension_button` and `toolbar.extension_arrow` (no tool bar
  moves the tools it has no room for into an overflow menu). No other kit
  of this repository draws them either. And some values have no widget that
  reads them: `toolbar.menu_arrow_room` (no tool button has a part of its
  own that opens a menu), `message.fill_corners` and
  `message.icon_centred_up_to` (`styles::container_status` is the style of
  an application's own container: iced's one border has one radius for the
  line and the fill, and the icon stands where the application lays it),
  `tag.remove_gap` (`iced_aw`'s badge has no remove button),
  `switch.label_side`, `label_gap` and `label_gap_stretches` (`switch` has no
  label, and the application lays the one of `switch_with_label`),
  `expander.content_indent`, `expander.content` and `input.helper_text` (the application lays
  what stands in an expander and under a field), and
  `colors.link_visited` (a link here does not know it was visited). The
  fields are public: an application that lays such a thing reads them.
- **Misspelled words:** iced 0.14 checks no spelling, and its text input
  and editor mark no word (`iced_core`'s `text::Span` has an `underline` but
  no colour for it, and `rich_text` draws it in the text's own, iced_widget
  0.14.2 `src/text/rich.rs`, `draw`), so `colors.spelling_error` is not
  drawn.
- **Passwords:** a secure field hides each character as "•" (U+2022), which
  iced fixes in its `TextInput` (iced_widget 0.14.2
  `src/text_input/value.rs`, `Value::secure`), `widgets::TextField`'s inner
  widget too, so `input.password_mask` (kde-breeze's "●", U+25CF, K823) is not
  drawn. Nor does it show a typed character for a while first:
  `input.password_reveal_ms` is not read (kde-breeze's is 0, as iced's).
- **A scrolled area's edge and end:** iced's `Scrollable`, which
  `widgets::scroll` wraps, holds the offset to the content (iced_widget
  0.14.2 `src/scrollable.rs`, `State::scroll`) and fades no edge, so
  `layout.overscroll` and `layout.scroll_edge_fade` are not read: nothing
  scrolls past its end, and no content fades at an edge. The theme states
  whether an edge fades, not how far the fade reaches, and iced has no
  such length of its own; no preset states a fade.
- **Mnemonics:** the connector gives no automatic mnemonics: the
  application writes `&` in a label as in Qt. KDE applications get theirs
  from KXmlGui's automatic choice of letters, which is KDE's application
  framework's, not Qt's widgets' or the Breeze style's. A mnemonic's line
  lies where iced's own underline lies, one pixel row: the model states no
  place for it, and Qt's (2.5 pixels below the baseline under Noto Sans)
  is the face's; Qt antialiases a title's line over two rows. A menu of
  `widgets::menu::panel` in the application's own bar or context menu
  takes no key. With a focused text field KDE's bar takes no key on a
  title a click lit; iced tells a widget nothing of another's focus, so
  the bar takes them where it holds the keyboard focus.
- **A bar's long menu:** a menu-bar menu taller than the window scrolls
  by `iced_aw`'s wheel alone, with none of QMenu's scrollers, steps or
  keys (K1005, K1090, K1091): `iced_aw` keeps an open menu's offset
  private (`MenuState::scroll_offset`), and its rows are its own `Item`s.
  A context menu scrolls as QMenu does; its scrollers' arrows are
  `marks.arrow`, on K1005's chevrons, where `menu.scroller_arrow` states
  a pen, as kde-breeze does (K42's), and else the renderer's own chevron.
- **Tooltips:** one that another control's replaces is gone as the other
  shows, where the theme states `tooltip.glides` too: the theme states
  whether a tooltip moves over to the next control, not how long that takes
  nor along which curve. And iced tells a widget nothing of
  another's focus: under `tooltip.dismissal` `QToolTip` a focus that moves
  between two other controls hides no tooltip, where Qt's does (K930).
- **A dialog's entrance:** a `ScaleFade` is drawn as a fade where the theme
  states no `dialog.entrance_scale`. A list opened in a dialog or a popover
  that still grows opens where that will stand, at its own size: iced lays an
  overlay out at a translation alone.
- **The caret after a dialog:** iced's focus puts a text input's caret at the
  text's end, and no operation of iced's reads where it was. So iced's own
  `text_input` that gets the focus back has its caret there; a
  `widgets::TextField` has it where it was.
- **A scroll bar that comes and goes:** iced 0.14 has no opacity for a group
  of primitives, so the groove and the handle fade each by itself, and the
  groove shows through the handle on the way.
- **Fading panels:** iced 0.14 has no opacity for a group of widgets, so a
  popover's, a drop-down list's and a dialog's fade reaches what this crate
  draws in it (the panel, its line and shadow, the crate's widgets and their
  icons) and the text in the colour the panel hands down. A colour the
  application sets itself (`text(..).color(..)`), iced's own widgets' boxes
  and the text of a `widgets::TextArea`, whose colours iced's editor keeps,
  are there whole from the first frame to the last. And iced draws nothing
  the view no longer holds: a popover or a dialog the application takes out
  of its view, rather than closing it by `Popover::open(false)` or
  `Dialog::open(false)`, is gone at once.
- **The menu of an application's own bar does not fade:** the menu of
  `widgets::menu::panel`, which an `iced_aw` bar of the application opens,
  comes and goes at once and does not unroll, as nothing of it lives on
  between frames: `menu.panel`'s transition, `menu.exit_transition`,
  `menu.unroll` and `menu.submenu_unroll` are drawn by
  `widgets::menu::bar`'s and `widgets::menu::context`'s menus alone. What
  fades out there is a picture of the closed menu: it is gone at once where
  the window changes its size. A new
  view while a menu is closed makes its title anew, and one while a submenu is
  closed the row that opens it: the fade of either then ends at once.
- **The theme's motion tokens:** `motion_tokens` reach nothing: iced 0.14's
  theme carries colours alone, and iced's own widgets change their looks at
  once. This crate's widgets take each part's own transition.
- **Parts drawn without motion:** kde-breeze's box in a
  `widgets::CheckRow` and in a menu's
  row, of which no measurement says whether Breeze moves it as it does a check
  box's. A part that no bundled preset
  moves (a badge, a card, a separator, an icon of most kinds, …) changes at
  once under a theme that states a motion of it. Where the theme was resolved
  for full motion `widgets::transitions_unmapped` names such a transition
  (kde-breeze, with `iced_aw`: `menu.exit_transition`, which the date
  picker's calendar does not take) and `widgets::fades_unmapped`
  such fades; under less motion a connector animates nothing, and neither
  names them. In a part that does move, the label, the icons and the corners
  change at once, and so does a splitter's line under
  `widgets::pane_grid_splits` whose `splitter.handle` states a translucent
  fill, as iced's own line would show through the one on its way.
- **A fading part with an inner shadow:** iced 0.14 has no opacity for a
  group of primitives, so a part fading with an inner shadow is laid as one
  picture of its fill, shadow and line at full strength, faded once, only
  where the window's scale is stated with Qt's raster rule
  (`window_scale_ruled`, kde-breeze) and not for Qt Quick's scene graph,
  with a line of one width and colour all round, and where its cells can be
  laid within the 8 MiB the shadows' cells may take. Elsewhere (every other
  preset, a line whose sides differ, a box too small for its pen's path,
  a large rounded part at a high scale) its fill, shadow and line each fade
  on their own, and the fill shows under the line and through the shadow.
  Of the presets macos-golden-gate alone states an inner shadow, the upper
  row of the line under a table's header, whose fill is opaque.
- **Strokes, corners, fills, shadows:** what the crate's own widgets and
  `part_box` paint keeps, where the window's scale is stated
  (`window_scale`), each side of a stroke in its own width and colour round
  the corners, two sides meeting on the line from the box's corner to the
  inner one; a fill of one linear gradient, with plain layers under and over
  it; and the continuous corner (`CornerCurve::Continuous`): each physical
  pixel one colour, the same on `wgpu` and `tiny-skia`. A gradient that runs
  neither straight across nor straight down is iced's own, whose line is as
  long as the larger of the box's two sides seen along it where CSS's is as
  long as both (on a square at 45 degrees half as long), its corners
  circular. In a tree not wrapped
  they draw the gradient's colour halfway along, the stroke as below and the
  circular corner. Under Qt's raster rule (kde-breeze) a stroke whose fourth
  side differs is drawn in the other three's colour by Qt's pen.
  `[toolkit]` On iced's own widgets (`styles::*`) `Border` holds one colour,
  one width and circular corners (iced_core 0.14.0 `src/border.rs`)
  (a per-side stroke of one width whose sides are solid, at least three of them
  one colour, is drawn uniform in that colour via `Stroke::prevailing`; any
  other, a line on one edge among them, is drawn as no line, a border 0 wide
  with the stated corners, and never fails the theme; `styles::toolbar`
  draws a stroke of one line all round, or one a per-side stroke reduces to
  so, as its container's border and no rule under the bar, and of any other
  per-side stroke the rule under the bar is its bottom side), and a continuous
  corner is circular there. Concentric radii return `Unmapped` everywhere.
  The styles of iced's button (the plain, default, primary, checked, flat and
  toolbar's one and a segment), check box, radio button, toggler, text field,
  text area and drop-down menu, of a segmented control's track and of
  `iced_aw`'s menus hand iced a fill's linear gradient of up to the 8 stops
  iced holds, which `wgpu`
  draws with noise of its own (iced_wgpu 0.14.0
  `src/shader/quad/gradient.wgsl`), a slanting one along iced's shorter line
  as above; every other style gives its colour
  halfway along. Other layered fills use their fallback solid colour, and
  gradients that come to no one linear gradient (two of them, a radial one)
  return `Unmapped`. On iced's own widgets
  `Shadow` supports one outset layer without spread (inset and additional
  layers are dropped), and `iced_aw`'s card has none. Borders are
  pre-composited for `wgpu`'s fill clipping; on `tiny-skia`, translucent
  `Center`/`Outside` strokes of `styles::*` may show fill underneath.
  On `tiny-skia` a pixel a box's edge crosses is mixed by its cover taken
  to a quarter of the pixel on each axis, not by its area (tiny-skia 0.11.4
  samples a pixel 4 times on each axis): a side on a whole logical pixel
  at a scale of 1.25, 1.5, 1.75 or 2 lies on a quarter, where that is exact
  (computed, not drawn), but a round corner's rim, and a side at an eighth
  of a pixel, miss the area's mix, the hovered Primary button by a mean of
  19.8 steps of 255 on its edge with its sides at eighths. Where the theme
  states no `layout.raster_rule`, the parts this crate paints itself hand
  their quads to the renderer snapped as iced's own are
  (`Quad::default().snap`, iced's `crisp` feature): `wgpu` lays each side
  on the device pixel nearest it at the window's real scale, `tiny-skia`,
  which reads no snap, where it lies, as it does iced's own. Where the
  window's scale is stated with Qt's raster rule (`window_scale_ruled`,
  kde-breeze), the parts this crate paints itself lay their fills and lines
  as Qt's raster engine paints them or as cells of their exact cover, on
  both renderers: what is left to iced's quads there is the parts Qt
  Quick's scene graph draws (its own anti-aliasing, measured, K269), a
  per-side line that runs round no rounded corner over an inner shadow,
  and iced's own widgets.
  `part_box` draws every shadow layer within one colour step of the CSS
  box-shadow on `wgpu` and `tiny-skia` alike, through iced's default feature
  `web-colors` (without it `wgpu` blends in linear light and misses by
  more); and a part's line inside its box whatever its `StrokeAlign`, over a
  fill that is a shape of its own and ends where the alignment says: under
  the whole line, at its centre line or at its inner edge.
  `widgets::Button`, `widgets::TextField`, the track of a segmented control
  whose theme states no `segment_gap` and a menu's panel draw their style
  function's answer. Where the theme states no `layout.raster_rule` (every
  bundled preset but kde-breeze) that is iced's one quad of a fill and a
  border, and the fill ends where iced ends it: at the line's inner edge on
  `wgpu` and under the whole line on `tiny-skia`. There a translucent line,
  whose colour holds the fill already, is laid over the fill twice, as in
  iced's own button of the same style. Under Qt's raster rule they end the
  fill under an opaque line where the theme's part lays the line at that
  state (kde-breeze's button and field at the centre
  line, K215), and at a translucent
  line's inner edge; a style function of the application's own, with no
  part of the theme behind it, is filled under the whole of an opaque line.
  The segments of a theme that states `segment_gap` are parts of the
  crate's own and end it where `align` says (kde-breeze's at the inner
  edge, K216); those of a theme without one, a menu bar's title and an
  expander's header draw no line. The other parts end their fill where iced
  does: those iced's own widgets and `iced_aw`'s draw, `widgets::TextArea`
  and the number field among them, at the line's inner edge on `wgpu` and under
  the whole line on `tiny-skia`. Under kde-breeze's opaque lines that shows
  on the pixels the line covers partly, the rim of a round corner, where
  Breeze shows what lies behind the part (kde-more.md K215). With the fill
  under the whole line a button is up to 20 steps of 255 off on 56 pixels,
  a text field 7 on 40, a pressed menu item 71 on 64; with it ending at the
  inner edge, 19 on 44, 5 on 28 and 56 on 52.
  A pixel the box's edge crosses holds the fill and the line over it and
  the shadow mixed by the areas they cover in it, as the shadow lies under
  no part of the box (a line on one side alone counts as none there). A
  part with an outer shadow and no inner one, its line laid inside the box
  (`StrokeAlign::Inside`) over an opaque fill, is drawn as the box in the
  line over the fill and the fill inside the line, so that pixel holds one
  opaque shape. Over a translucent fill, on an edge
  that falls between pixels, that pixel can need more than an opaque
  shadow, as iced lays the fill and the line over it each by its own cover:
  it holds an opaque one, with kde-breeze's dark card shadow under an
  opaque inside line over a fill of 0.5 1 step of 255 too light at a cover
  of 0.5 (drawn). At a round corner, where the cover takes every value, it
  misses by at most `(f + a - 1)² / (4 f)` of the shadow's contrast, `f`
  the fill's alpha and `a` the shadow's: with that shadow (`a` about 0.61)
  about 1.5 steps at `f` 0.5, 13 at 0.8, 18 at 0.9 and 23 as `f` nears 1
  (computed, not drawn or measured; no shipped preset draws such a part).
  It needs the window's scale (`window_scale`): a tree not wrapped, or a scale
  of `None`, draws as at scale 1, which at 1.25 and 2 misses by up to 25
  steps (KDE's shadows, measured). In a scrolled `scrollable` its shadow
  misses by up to 28 steps (KDE's shadows at 1.25, scrolled by 1, 2, 3 and
  7 px, the worst at 2), since iced 0.14 tells a widget neither the scale
  nor the scroll's offset in physical pixels. A shadow whose cells would
  take more than the painter's cache of 8 MiB is not drawn: `part_box`
  returns `Unmapped` for one that does at scale 1 (a blur above 144 px),
  and one that a larger window scale brings past it is left out without a
  report, since iced gives a widget's drawing no way to report (KDE's
  window shadow, K6, is drawn up to a scale of 3, its other shadows up to
  7 and beyond). An opacity other than 1 returns `Unmapped` from
  `part_box`. In a tree not wrapped in `window_scale` a per-side line that
  does not reduce to one line all round is drawn, by `part_box` and every widget of the crate, where its drawn
  sides meet no rounded corner, or run on round each they meet in one width
  and one colour over an opaque fill (the selected tab of kde-breeze and of
  windows-11, three sides and two round corners). Any other is not drawn: the fill, the
  stated corners and the shadows stay, and no error is returned (a band
  ending square would stand outside the rounded fill). Bundled presets have
  such parts, whose lines so need the wrapper: among them windows-11's
  focused text field, its lower side wider and in the accent, and
  macos-golden-gate's selected tab and, in dark, its panels of a menu, a
  popover and a dialog, their left and right sides in another colour than
  the upper and lower.
- **Several drawings in one layer on OpenGL:** where iced draws with `wgpu`
  on OpenGL, of several drawings in one layer (a `canvas`, a `qr_code`) the
  last alone is shown: `iced_aw`'s colour picker shows its strip of hues and
  not its square of shades. `wgpu` copies a layer's drawings to the window
  with the last one's clip still on (wgpu-hal 27.0.4 `src/gles/queue.rs`,
  `ResolveAttachment`; mended by wgpu's pull request 11205, in no release up
  to 31.0.1). A `Spinner` drawn in lines ends with a transparent pixel
  clipped to no less than its layer, so that it and every drawing before it
  are shown; a drawing after the layer's last spinner hides them as before.
- **Whole pixels:** iced shares out a row's width in fractions, so a widget
  can start between two pixels. Under `window_scale_ruled` or
  `window_scale_ruled_at` where the theme
  states `layout.raster_rule` `QtRaster` (kde-breeze), the crate's widgets
  draw a part's sides that lie so on the nearest physical pixel, as iced's
  own quads round theirs (`rule`, a container, `styles::*`), so a part can
  be a pixel narrower than its neighbour of the same layout width; under
  `window_scale` and every other preset they are left where they lie, to
  iced's renderer. A side
  on a whole logical pixel stays there, as a KDE widget's do: at a
  fractional scale (1.25: x = 81 is 101.25) it lies across a physical pixel
  and is drawn there anti-aliased, its line over two pixels at their shares.
- **Below scale 1:** a line narrower than a physical pixel is drawn as
  KDE's Qt draws it there: a straight line (a focus underline, the tab's
  line, a separator, the grid, a slider's mark) on the one physical pixel
  that holds the place it is drawn at (a grid line's middle, a header's
  bottom line's middle) at its share of the colour, a slider's
  mark across the slider from the pixel that holds its first pixel at
  scale 1 to the one that holds its last, under the groove, and a frame's
  line as Qt's antialiased pen, a band one physical pixel wide half a
  logical pixel inside the edge, over the fill up to the pen's centre in
  one colour, a shadow without blur (the combo box's, a button's) a ring
  of that pen under it; what a widget draws (its frame, fill, shadow, focus
  line and marks, each row's and header section's) is cut by its physical
  span, taken from the window's origin, and a side bar's frame line by its
  own column's; a row's or a cell's fill fills each physical row of its
  span whole, never a blend with the next row's (K508); a table's
  selected row's edge rows take the tint the theme states for the scale,
  the edge and the share of the device row the row covers
  (`list.selected_edge_fills`; kde-breeze K747 to K751), above 1 too,
  its rows then on whole device rows under Qt's raster rule
  (`window_scale_ruled`, `layout.raster_rule`); the share is counted from
  the window's top with the scroll of the crate's own `widgets::scroll`
  taken off, and inside iced's own `Scrollable`, whose offset the
  connector is not told, from the cells' place, so a tint there can be
  the wrong one or none. A list
  row's hover box and a list's focus rect are cut to the row inset by
  the row highlight's own margins, under kde-breeze (its margin 1) the
  row's rect less 1 on each side, as KDE's (probe G9, K450, K451),
  under a theme whose highlight states no margin the row's rect; on a
  tab bar's last row KDE draws the current tab's outline and its base
  line, the connector neither; a dialog's title at 0.8 is not placed as
  KDE places its ink. The ground of iced's own container under a
  `styles::*` container style (the tool bar's, a card's, a dialog's, a
  tooltip's, a pane's) lies where iced puts its quad, not on the span:
  blended across the edge pixel on tiny-skia, on wgpu one pixel longer
  where KDE's rounding of a half falls short (0.7, x 12, 13 wide: KDE
  8..17, iced 8..18); the connector's own widgets (`widgets::tool_bar`,
  `status_bar`, `card`, `dialog`, `Tooltip`, `Segmented`, and `part_box`
  for any part) draw those surfaces on the span. A drop-down's open list, a window of its own in
  KDE, starts on the physical pixel nearest its place from the window's
  origin, where KDE on X11 rounds its place on the screen (K558) and is
  a pixel off it where the two roundings differ, unless the application
  states the window's client origin through `window_scale_at` (a window
  without decorations: iced gives only a window's outer position; under
  Wayland nothing gives it), and is as many
  physical pixels wide and high as nearest its size, what is in it laid
  in that box (K132-cont: 150 wide is 113 physical pixels at 0.75); under
  a theme that states Kirigami's placement (`layout.overlay_dialog_placement`)
  a dialog stands in the middle of the window's size as KDE lays a window
  (801 is 802 at 0.6) where it covers the window, `window_scale`'s room,
  and in the middle of a smaller room as given, its border drawn as Qt Quick draws a rectangle's,
  over the part of each pixel it covers (K412, K269 (3)); a menu of
  `widgets::menu::bar`, and one of `widgets::menu::panel` in an
  application's own `MenuBar` styled by `widgets::menu::style`, is laid as
  the drop-down's list, its rows moved with its panel and as much wider,
  the pointer meeting them where they are drawn, and a bar's menus open
  the submenu of the row drawn under the pointer; in the menu of
  `widgets::menu::panel` in an application's own bar, which row's submenu
  the pointer opens follows where `iced_aw` laid the rows, less than a
  physical pixel off. The line after a header's last section is the
  header's empty rest's own, on its first column, at every scale. From
  right to left a header's sections, their titles and arrows, are drawn
  one column right of their mirrored place, as `QHeaderView` draws them,
  the line between two cut to the section (below 1 shown only where its
  column lies in the section's physical span). Above 1, in both
  directions, the separators and the bottom line cover the physical
  pixels whose centre lies in their logical column or row moved half a
  logical pixel left or up, a section's bottom line cut to the section,
  as KDE draws them (read at 1.25, 1.5, 1.75, 2, 3 and 4).
- **Focus & interaction:** iced's own `Button` and sliders do not take keyboard
  focus, and iced's sliders have no disabled state and draw no tick marks, so
  the theme's focused line and ring reach only `widgets::Button`, and the
  slider's focus, its disabled look and its marks only `widgets::Slider`;
  iced's `Checkbox` draws a glyph of its icon font, has no mixed state and
  takes no focus, and iced's `Radio` has no disabled state and takes no
  focus, so the theme's marks, a mixed box, the indicators' focus ring and
  a disabled radio button reach only `widgets::Checkbox` and
  `widgets::Radio` (and `styles::checkbox`, `styles::radio` and
  the `radio` helper keep iced's own look for those). iced has no mark for a
  mixed box: where the theme states no `marks.mixed` (all but
  `kde-breeze`), a mixed `widgets::Checkbox` draws Lucide's `minus`, the
  mark of gpui-component's, at the share of the box iced's check takes, and
  on the checked box where the theme states no mixed one either
  (`material-3`, the macOS presets).
  iced's button tells its content no status,
  so `expander_arrow` takes the hovered state from the application, and in
  iced's own button, not in `Button::expander_header`, a disabled header's
  arrow keeps the colour the theme states for it at rest.
  `iced_aw` 0.14.1's `NumberInput` has a public `ignore_buttons` setter
  but keeps the field private, so `number_arrows` paints its arrows at the
  step buttons' places whether they show or not: do not call
  `ignore_buttons(true)` on a number input drawn with `number_arrows`.
  A held key steps a `widgets::NumberField` at each of the keyboard's own
  repeats, where Qt steps every 30 ms by a timer of its own; the theme carries
  no number locale, so a number is read and written with `.` and its digits'
  groups read with `,` unless the application gives
  `NumberField::decimal_separator` and `group_separator`; without `window_scale` the wheel steps a `NumberField` and
  gives it no focus; a held arrow the pointer leaves stops, also before its
  first repeat, where Qt goes on repeating while the pointer rests (kde-more.md K243).
  iced's `ComboBox` does not expose `Focusable` to `focus_ring` and its
  `PickList` has no disabled state, so the theme's ring round an editable
  combo box and a disabled drop-down reach only `widgets::ComboBox` and
  `widgets::DropDown`; iced's own
  `TextInput` and `TextEditor` blink the caret 500 ms on and 500 ms off and
  never stop, so the theme's `caret` reaches only `widgets::TextField` and
  `widgets::TextArea`. In an empty `widgets::TextField` aligned to the
  centre or the right, the caret stands where the placeholder puts it, as
  iced draws its own, while an input method's preedit stands where iced
  reports it, aligned by the empty value (iced_widget 0.14.2
  `src/text_input.rs`, `input_method`), and iced's preedit state is private,
  so the two can stand apart. Composed text is drawn by iced_winit in a layer
  of its own with a 2 px line at its foot, a fixed height with no setting,
  where KDE's line is the font's underline thickness, at least 1 px.
  `focus_ring` supports `Ring` indicators only
  (`Fill`/`Underline` return `Unmapped`; the heavier line under WinUI's
  focused field is no focus mark but `input.field(FOCUSED)`'s own stroke,
  which `widgets::TextField` and the crate's other fields draw side by side,
  and iced's own `TextInput` as one line all round), and draws a ring one width and
  colour all round: a per-side ring stroke that `Stroke::prevailing` does not
  reduce, a line on one edge among them, is drawn all round in its widest
  painted side's width and colour, which `focus_ring_width` gives too.
  A field's, a combo box's, a check box's, a switch's and a segment's
  keyboard-only ring or focus line is gone once the window is made
  inactive and active again (K949; K1009, K1010); a tab's and a
  row's focus mark stays, as KDE's tab bar and list draw theirs for every
  focus, the window's own included (K1009); a button's, a radio
  button's and a slider's stays, as their behaviour after the window's
  reactivation is not measured.
- **A press that leaves the focus:** where `list.takes_focus_at_press` is
  `false` a list and a table take no focus at a press, but a text field
  that holds it still lets it go: iced's `TextInput` drops its focus at any
  press beside it, whatever the press falls on. So under `WinUiListView` and
  `WinUiNavigationView`, whose row takes the focus at the release (E40), a
  press let go beside its row leaves the focus nowhere.
- **Keys no reading gives on GNOME, macOS and Windows:** under `GtkListBox`,
  `NsTableView`, `NsOutlineView`, `WinUiListView`, `WinUiNavigationView`,
  `GtkPopoverMenu`, `NsMenu`, `WinUiMenuFlyout`, `GtkDropDown`,
  `NsPopUpButton` and `WinUiComboBox` a key the platform was not read with
  goes on to the window, but from an open menu or
  a drop-down's open list, which has the keyboard: there it does nothing,
  and only Ctrl or the logo key with a letter goes on. Some such keys act by
  the connector's choice, as the platform's own were not read: Enter and Up
  in the menus of `NsMenu`, Enter in
  `NsPopUpButton`'s open list, Page Up in `GtkDropDown`'s, and in its
  editable box's Tab, Home, End and the page keys. The time after
  which AppKit's typed letters begin anew is not read either, so a letter begins
  anew where no row goes on with it, or after another key or a press.
- **The release after the press that closes GNOME's editable list:** under
  `GtkDropDown` a press of the left button beside the open list of
  `widgets::ComboBox` closes it and reaches nothing else, but its release, the list gone, goes on to what
  lies under the pointer; iced hands an overlay no event once it is closed.
- **GNOME's keys the connector does not copy:** under `GtkListBox` a disabled
  row is passed over, where GTK gives it the focus and the choice
  (GN-89.10), and a press held longer than the double-click time still
  chooses at its release, where GTK's list box forgets it (GN-89.9). In a list
  of several rows, and in a table, a plain Down after Ctrl+Down goes on to the
  next row, where GTK's list view selects the row Ctrl+Down left current and
  does not move, and Shift+Down ranges to the next, GTK's to that row
  (GN-89.2, GN-89.3). Enter on a row has no message of its own. In a `bar`'s menu cut to its window under
  `GtkPopoverMenu`, Home, End and the page keys do nothing, as `iced_aw`
  keeps its scroll to itself; a `context` menu scrolls by them. A bar takes
  the focus from the widget that holds it, as F10 is pressed or a menu opens,
  only under `window_scale`.
  Each radio button of a `widgets::radio_group` is a Tab stop of its own, a
  radio button outside one takes no arrow, and a switch's thumb does not
  follow the pointer that drags it.
- **Fields on Windows:** iced's text field keeps no history of its text and
  this crate adds none, so Ctrl+Z and Ctrl+Y (E67) do nothing under
  `WinUiTextBox`. A field
  emptied under `NumberField::on_clear` knows that it is empty by its own
  state alone: one that a view makes anew shows the number the application
  gives it.
- **A language's own letters typed on Windows:** under `WinUiComboBox` a typed
  letter finds the rows that begin with it under any accent
  (`native_theme::win_ui_search_key`), in every language. Windows keeps a
  letter apart where the user's language has it as one of its own (E149), so
  in Hungarian "o" finds "ó" there but not "ö", which it finds here too.
- **Keys and timers under a theme that states no interaction model:**
  the widgets iced has no counterpart of, `widgets::List`,
  `widgets::Table`, the side bar and `widgets::NumberField`, run a
  platform's model only where the theme states it (`list.interaction`,
  `sidebar.interaction`, `input.interaction`: KDE's `QtItemView`,
  `KPageView` and `QLineEdit`, which kde-breeze states, or another
  platform's, which a theme file or patch may). Where it states none
  they keep only their API: a left press or a finger on a row chooses it
  (a right or a middle press chooses nothing, a Ctrl+click clears no
  choice), the current row
  is the chosen one, a number field holds the application's range and
  step, and its arrows step by one at a press, Control or not, and give no
  focus; they bind no key (no arrows, Home,
  End, page keys, Space or Tab along a table's cells), wait no time after
  a press, and pair presses over the view as iced's own click kinds them
  (iced_core 0.14.0 `mouse::click`: the same button, a finger's as the
  left's, at most 300 whole ms and under 6 px apart; the press after a
  double click a triple, which chooses its row as a plain press does, as
  iced's `mouse_area` takes only a double as one, and the next a double
  again). The menus' keys, presses and releases (`menu.interaction`
  `QMenu`), the drop-down and the combo box (`combo_box.interaction`
  `QComboBox`), a field's Escape and Enter and its width
  (`input.interaction`), a text area's Escape (`text_area.interaction`)
  are likewise KDE's only there, else `iced_aw`'s or iced's own: a bar's
  menus open and close as `iced_aw`'s `MenuBar` has them (within its
  50 px safe margin of them a press keeps them open, and the pointer moved
  past it closes them), and a row acts at a
  release over the row the press went down on, as `iced_aw`'s `MenuBar`;
  its `PickList` takes no key and its
  `ComboBox`'s list only Enter, Up, Down, Tab and Shift+Tab, moving as
  iced's does (wrapping at the ends, a held key's repeats moving too),
  the list showing while the field holds the focus and a row taken giving
  the focus up, as iced's; a field's Enter, with any modifier, submits
  and is taken, as iced's `TextInput`'s; a number field is `iced_aw`'s
  127 px wide. A number field typed into checks its text as Qt's spin box does
  only under `QLineEdit`, and reads it as it is taken only under `GtkEntry`
  and `WinUiTextBox`; elsewhere it checks it as `iced_aw`'s
  `NumberInput` does, by `FromStr` and the range, the empty text and a
  `-` alone standing for zero, and it neither selects its number nor puts
  the last one back. The button-like widgets' keys and presses
  (`button.interaction`) are KDE's under `QAbstractButton`, GTK's under
  `GtkButton`, WinUI's under `WinUiButton` and AppKit's under `NsButton`, where
  the keys, which no source gives, are this crate's own, but that an
  expander's header keeps under every one but `QAbstractButton` what it does
  without one, no other's being measured, and the tab bar's arrows and
  wheel (`tab.interaction` `QTabBar`) are KDE's only: where the theme states none
  a button clicks at a left press and its release, a check box, a radio
  button and a switch toggle at a left press, a segment and an
  expander's header act at a left press, a press gives none of them the
  focus, and no Space, Select or Enter presses them; a tab bar chooses at
  a left press and binds no key and no wheel line. A dialog binds keys only
  under `dialog.interaction`, and `widgets::Slider` is iced's own slider
  without `slider.interaction`, and under `NsSlider` in what was not measured
  of it: the wheel, a press and a drag, Left, Up and Down, Right from right
  to left and on a vertical slider, and a key with a modifier but Option with
  Right. Under `GtkScale` a
  touchpad's smooth scrolling, not measured, goes on to the view round it.
- **A view's current row after its rows change:** without row keys a
  `widgets::List` or `widgets::Table` is told only its rows as they are
  now: its current row keeps its number where rows are added, removed,
  reordered or replaced (KDE's current item follows its item through a
  removal, an insert, a sort and a move, its selection state kept and the
  view not scrolled, and is dropped where the rows are replaced,
  kde-more.md K275 (7), K289, K273 (5)); with `ListRow::key` or
  `Table::row_keys` it does as KDE's.
- **The scroll after a press on a row:** a press on a row of a
  `widgets::List`, a `widgets::Table` or a `widgets::SideBar` scrolls
  nothing; the double-click interval (`timings.double_click_ms`) and
  100 ms after the press the view scrolls the least that shows the
  current row whole, as KDE's views do (kde-more.md K348, K303; probe
  Q6, K503: 475 to 527 ms at 400, on a coarse timer): so a pressed row
  shown in part is shown whole then, and a sort, a move or an insert made
  before that moment is followed by the scroll to the row's new place,
  also one wholly out of view. A press on the current row and one with
  Control or Shift or of the right or middle button start
  it, a press on a disabled row or under the rows starts none; any key
  the focused view receives, also one that changes nothing (F5, a lone
  Shift), and any change of its scroll (the wheel, a drag of the handle,
  also one dragged back, a press on the groove, the application's) end
  it, and nothing is shown at its end (kde-more.md K362, K363); a change
  of the rows does not end it, nor the focus leaving the view (Tab out of
  a list, the application's, another window activated), nor a press and
  release on the handle that moves nothing, nor the application setting
  the value the view is at, nor a key sent while another widget holds
  the focus. A table keeps Tab, which so ends it; a Tab a list leaves to
  what is round it ends it at the next frame where the list still holds
  the focus then (iced moves the focus on Tab only where the application
  does). An application that moves it through a subscription gets that
  message in a later turn of iced's loop (iced_winit 0.14.0 `src/lib.rs`),
  so a frame drawn before it (with iced's `unconditional-rendering`, or for
  another widget's animation) ends the wait though the focus then leaves
  the list. KDE counts the interval from the press; the connector counts
  from the first frame iced draws after the press, as iced's mouse events
  carry no time, and tells a double click by a frame it draws at the
  interval's end. Where the theme states `list.interaction` `QtItemView` or
  `sidebar.interaction` `KPageView`, presses pair as Qt pairs them, whatever they fall
  on (probe Q11): a press of the same button as the last press anywhere,
  less than the interval after it and within the theme's
  `timings.double_click_distance_px` of it along each axis (kde-breeze's
  5 logical pixels; where a theme states none, less than iced's own click
  distance, 6, away), is a double-click press, unless the last was one itself
  (K500, K505, K537, K541, K549, K550). A double-click
  press of the left button on the row (a table's cell) the last fell on
  is a double click: it ends the wait with nothing shown, starts none,
  and leaves the current row and the choice as they are, also where a key
  moved the current row during the wait (K501, K504, K553); one of
  the right or the middle button there changes nothing and leaves the
  first press's wait running (K552); one on another row is a press
  there (K502, K549), and one on a disabled row does nothing. Any
  other press on a row is a press and starts the wait anew (K502,
  K537). KDE's view also tells the application of a double click and
  of a click on a disabled row at its release (K551, K552); the
  connector's views have no such message. The 100 ms past the interval
  are Qt's: every theme that states the interval gets them
  (`UiTimings::row_reveal_wait_ms`), of the presets kde-breeze alone. A key's press ends the
  wait, its release does not (K444). A second press on another cell of a
  table's row, 100 px from the first, is a press there, no double click:
  the wait runs and the row is scrolled whole, with Control or Shift held
  too (K728).
  Not measured: two taps of a finger on one row (the connector takes them
  for a double click). A theme that
  states no interval: no wait, and a press scrolls nothing; a change to
  such a theme ends a wait.
- **Several selected rows, not measured:** `List::selection`,
  `Table::selection` and `Table::column_selection` do the following where
  no probe read KDE's view: the middle button with Shift or Control
  extends or turns over as the left one; Space keeps the anchor and the
  rows a Control press left, so a later Shift range runs from the earlier
  anchor; a selection the application changes or clears keeps the anchor;
  a table's Shift press that selects nothing for want of a cell at the
  view's top left corner sets no anchor; Shift+Space and Ctrl+Shift+Space
  do nothing; a Shift range after a plain right press keeps the rows an
  earlier Control press left outside it; a plain press on a selected row
  released elsewhere, or after a key, changes nothing at the release; a
  column-selecting table's Shift with Home, End and the page keys, and
  its plain press on a selected column, act as on rows; a
  column-selecting or selecting-nothing table makes the next row current
  where the current row is removed.
- **Keys onto a disabled row:** a list's Home, End, Page Up and Page Down
  where the row they would reach is disabled: KDE's list does nothing,
  even with enabled rows on the way (kde-more.md K275 (2), (3)), while
  KDE's table goes to the nearest enabled row short of it. The list's is
  taken for a KDE defect and not copied: both views go to the nearest
  enabled row short of the key's target.
- **A disabled first row:** a table taking the focus while its first row
  is disabled: KDE's table makes no cell current, and Down, Up and Space
  then do nothing, so the keyboard reaches no row (kde-more.md K275 (2));
  KDE's list makes its first enabled row current. The table's is taken for
  a KDE defect and not copied: the table makes the first enabled row's
  first cell current, unselected, and with none current a moving key makes
  it current and selected.
- **Scrollbars, lists, menus, icons:** iced's own `Scrollable`
  (`styles::scrollable`, `styles::scrollbar`) cannot draw a line on one edge
  of the groove, paint the groove narrower than it is
  (`scrollbar.track_painted_width`) or shorter than its view
  (`scrollbar.track`'s margins at its ends), keep the handle from its ends
  (the track's padding, the handle's own margins), tell the pointer on the
  groove from the pointer on the handle, draw a bar in another width under the pointer (it
  keeps the one at rest), or hold the handle to a least length (iced keeps
  2 px); the scroll area `widgets::scroll` draws its own bars with all seven;
  `iced_aw`'s
  `Sidebar` and `SelectionList` styles (`styles::aw::selection_list`) have
  no border radius, and a `SelectionList` row's highlight is a square,
  unframed quad (`widgets::SideBar` and `widgets::List` draw their rows'
  corners and lines); iced's own `table` has no style setter: its
  lines take the theme's grid colour from `table_theme` in a `themer` round
  it, one line through the header and the rows, the header's fill and the
  rows' height are those of the cells an application gives it, its ground
  and frame those of a container round it, and it has no stripes and no
  states, all of which `widgets::Table` draws; iced's
  `markdown::view` draws a code block in a black box in every theme, with no
  setter, and its text in the body's font: a `Viewer` of the application's
  own draws it as the theme does (the showcase's, on the view's ground in
  `typography.monospace`); its `Style` takes no size for inline code, which
  stays its paragraph's whatever `rich_text.code_label` states, and its own
  lists and quotes take no marker, gap, indent or box, which
  `widgets::RichText` draws; `iced_aw`'s
  `TabBar` draws the selected tab under the pointer as an unselected one
  (its `Hovered` status), and a tab's border all round or not at all, so
  kde-breeze's selected tab has none there; `widgets::TabBar` draws both;
  `[toolkit]` iced's menu `Style` has one radius for both the popup and its
  highlighted row (`overlay::menu::Style::border`), so `styles::menu` gives
  the row's where the theme states it, else the menu panel's, and never the
  popover's; `widgets::DropDown` and `widgets::ComboBox` round the two apart,
  the panel in the popover's corners where the menu states none;
  `iced_aw` draws a menu's highlight outline only under `DrawPath::Backdrop`;
  neither iced's nor `iced_aw`'s menu style has a shortcut, a disabled
  label, a separator or a bar title's colour: the rows of `widgets::menu`
  draw them, and under `DrawPath::Backdrop` (an application's own bar) the
  open path's row is still `iced_aw`'s `path` quad. In `widgets::menu` a menu is as
  wide as `menu.width_columns`' rule makes it (kde-breeze, K897) only where
  each of its labels and shortcuts can be measured as Qt does (one line in
  one face of the family asked for, left to right), else as its widest row. In it, a
  submenu's panel lies `menu.submenu_offset`'s second number below the row
  that opened it, but no higher than its top padding and line above that
  row (`iced_aw` lays a submenu's first entry no higher than the row); a
  `panel` in an application's own bar that `iced_aw` cuts to a slice,
  taller than its window, is drawn without the panel's shadow (`bar` draws
  it, from the overlay's layout, which a `panel` alone cannot read); only
  `bar` and `context` wait before they open a submenu or close one, a `panel` in an
  application's own bar opens it at once and closes it as `iced_aw` does,
  which closes every menu once the pointer is 50 pixels off them (in `bar`
  only where the theme states no `timings.menu_hover_close_ms` or no
  `menu.interaction` `QMenu`); `bar` closes its menus on a click
  on no item (beside the items in the panel's side padding, in its top or
  bottom padding, above a submenu's first row), as Qt's menu does, where a
  `panel` in an application's own bar closes them only beside a row that
  publishes a message (`iced_aw` decides on an entry's whole box); `bar`
  acts on the release as Qt's menu does: a press dragged to another row
  of its menu acts on that row, one released in another menu does nothing
  (released outside the deepest open menu after a press in it, it closes
  them, as over no item), where a `panel` in
  an application's own bar acts only on the row pressed and closes the
  menus at any release after a press on a row that publishes; a bar title
  takes its look as a whole: from `menu_bar.item` and `menu_bar.item_label`
  alone, its label at rest where they leave its colour out under the pointer
  or with its menu open and iced's own flat button's colours elsewhere, if the
  theme states a fill, a line, corners or a label colour of a title in any
  state, else from `menu.item` and `menu.item_label`, as a menu's row;
  iced's own `Button` does not pass its hovered and pressed states to an SVG
  or image icon inside it, so an icon in the theme's colour for each state
  needs `widgets::Button`, which colours an SVG icon alone (an image takes no
  colour); on `wgpu` the translucent pixels of an SVG in its own colours are
  darker than they are in iced's own `Svg`, as `iced_wgpu` lays its
  premultiplied pixels as straight ones, and in the connector's widgets where
  no `widgets::window_scale` states the scale, under which they draw such an
  icon as an image of its pixels (`widgets::own_colors_icon` alone); and
  iced's own `PickList` and `ProgressBar` have no setter for a least size, so
  they keep the platform's only inside `widgets::box_at_least`
  (`widgets::DropDown` and `widgets::ProgressBar` keep it by themselves), and
  `[toolkit]` `iced_aw`'s `TabBar` keeps none for a tab, whose height is its
  label's and whose `tab_width` is a fixed extent (`widgets::TabBar` keeps
  both).
  iced's `PickList` and `ComboBox` lay their menu's rows out at an infinite
  width, so a long label runs under the arrow and out of the menu uncut, and
  paint the first and last highlighted rows over the menu's line; the
  theme's list (`combo_box.list`, `item`, `row_padding`,
  `first_row_padding` (K982: kde-breeze's first row 1 higher), `max_rows`) reaches
  only `widgets::DropDown` and `widgets::ComboBox`, which shorten a long
  label with "…" and keep the rows inside the line where the list's padding
  is not negative. `widgets::ComboBox` shows the rows the application
  passes: it filters nothing, as Qt's editable combo box keeps its list
  whole (`options.iter().filter(|o| o.to_lowercase().contains(&typed))`
  is one way an application filters).
- **Right to left:** iced 0.14 has no layout direction: a `row`, a
  `column`'s alignment and a `scrollable` stay as the application builds
  them, so it orders and aligns them itself, and the crate's widgets alone
  are mirrored. iced aligns a text being edited by the widget, never by the
  text's own direction, so a Hebrew or Arabic line in a `TextField`, a
  `TextArea` or a `ComboBox` starts at the left, where KDE starts it at the
  right. `iced_aw`'s `Menu` opens toward the side with more of the window,
  whatever the direction: to the left where its bar is in the window's
  right half, as a bar from right to left usually is, else to the right.
  `iced_aw`'s `LabeledFrame` starts its title at the left.
- **Date, colour and time pickers (`iced_aw`):** `styles::aw::date_picker`
  fills the seven colours and sizes `DatePicker`'s style has; `iced_aw` 0.14.1
  lays and draws the rest itself, so that its calendar
  - opens at once unless wrapped in `widgets::date_picker`, which fades it
    in over `calendar.popup`'s transition (kde-breeze's the menu's 150 ms,
    K859): what `styles::aw::date_picker` gives it, its buttons, and what
    another style reads from its theme, while a colour another style sets
    itself is whole from the first frame;
  - closes at once: `iced_aw` makes the calendar only while its picker shows
    it (`src/widget/date_picker.rs`, `overlay`), from a style and a size the
    picker keeps to itself, so nothing is left to draw along
    `menu.exit_transition`, by which the theme closes a popup it states;
    `widgets::transitions_unmapped` names it under full motion for this,
    though the widgets' menus draw it;
  - does not mirror from right to left, unless wrapped in
    `widgets::date_picker`, which mirrors every part as KDE's calendar,
    the arrows keeping their pictures and changing places with their
    meaning, the arrow keys as from left to right;
  - names the months and weekdays in English only;
  - stands over the window alone, so a calendar's box on a page
    (`calendar.container`) has nothing to stand round;
  - draws every day as a pill that fills its cell, in one fill at rest, and
    tells no day as today: of `calendar.day` and `calendar.day_label` the
    picker takes the fill and the colour of a day at rest, chosen and under
    the pointer and the colour of another month's, while the day's size,
    line and corners, today's look, another month's fill, the fill and the
    colour of a pressed and of a disabled day and the number's
    size and weight are not drawn; `widgets::calendar_days_unmapped` names
    those the theme states (`iced_aw` 0.14.1
    `src/widget/overlay/date_picker.rs`, `day_table`). A chosen day that the
    theme shows by a line of its own and no fill (windows-11) has
    `list.highlight(SELECTED)`'s fill in that line's place, its number in
    `list.item_label(SELECTED)`'s colour where its own is that fill's;
  - has no days that can't be chosen: every day is a choice, so the theme's
    look of a refused day (`calendar.refused_day_fill`, and the line over it,
    `refused_day_strike`) is not drawn;
  - draws the weekdays' names as the days' numbers, in a day's colour at rest
    and the same font and size: a size, a weight and a colour of their own
    (`calendar.weekday_label`) are not drawn, and
    `widgets::calendar_days_unmapped` names them;
  - lays its days itself, so the rule the theme lays them by on device
    pixels (`calendar.table_placement`) is not read, and holds no rows of
    dates to choose at once below them (`calendar.popup_date_actions`);
  - has no month menu and no year field: its arrows step a month or a year
    at a time, so the theme's year field and its popup (`calendar.year_*`)
    are not drawn, and the month menu's keys and place
    (`calendar.interaction`, K927, K945 to K947) have no menu to run on;
  - takes its keys as `iced_aw` binds them, unless wrapped in
    `widgets::date_picker`, which adds the day table's keys
    `calendar.interaction` states (K925); the day table has the focus only
    where `iced_aw` gives it (a press on it, the pointer over it, Tab), and
    a press on an arrow keeps it there and its release gives it there
    (K330), but where the focus was elsewhere or on nothing, `iced_aw` puts
    it on the arrow's month or year row while the press is held, which KDE
    leaves where it was: `iced_aw` keeps its focus to itself and moves it
    only by its own events.

  Nor does it draw a holiday's colour (`calendar.holiday`), bold weekday
  names on their own row with the line under them, a name or a day where
  Breeze centres it (in its cell less a pixel), today's look or a today button, the
  theme's cell size and highlight inset (`calendar.cell_min_height`,
  `cell_extra_width`, `highlight_margin`: each day is a pill), the month and
  year in `calendar.title`, the theme's arrow icons or week numbers, and it
  has no date field to type into; the hovered and the chosen day have
  `list.highlight`'s fill but not its line. Its month's and year's arrows
  and names are not the tool buttons KDE's are (K272): `iced_aw` draws the
  arrows as its icon font's glyphs in the style's text colour, a pixel
  larger under the pointer, and the names as text, with no line under the
  pointer and no fill pressed (`toolbar.button`) and the arrows not
  lightened (`toolbar.button_icon`); its style has no field for them. A
  picker's OK and Cancel are iced's own primary buttons, always drawn in
  iced's disabled look though they work (`iced_aw` makes them anew for each
  frame, and iced draws a button that has had no event yet so), and the
  colour picker's text is in iced's own
  palette: neither takes a style. No picker's style has a shadow, so
  `popover.panel`'s and `menu.panel`'s are not drawn; what a picker focuses
  by its own keys keeps `iced_aw`'s mark; and the colour and the time picker
  take no text size: theirs is the application's default one. The colour
  picker's bars, saturation and hue areas and the clock's hand, dots and
  chosen number (on its fill in iced's palette's strong primary) are
  `iced_aw`'s own: no part of the theme's model is theirs. None of the date,
  the time and the colour picker closes on Escape: `iced_aw`'s overlays take
  no such key.
  - A press on a blank part of a shown picker goes through to what lies under
    it: give the element the picker is wrapped round, and what it covers, no
    message while it is shown.
  - The clock and the colour picker's two areas are kept drawn until the
    pointer moves or a value changes in them, so a theme changed while one is
    shown leaves them in the old colours: put the picker into a `column!`
    under every second theme, and iced starts it again from its value, as it
    does where a widget's place holds one of another kind (a `keyed_column`
    of one child does not).

  KDE has no clock face: its time picker is two number fields, which an
  application builds from two `widgets::NumberField`s. `SlideBar` has no style and no status: it looks
  the same at rest, under the pointer and held.
- **An operation over an open menu bar:** `iced_aw` 0.14.1's `MenuBar`
  looks, for an operation, into every submenu of its open menu, one never
  opened yet too, which ends the application with an index out of bounds.
  Under `window_scale`, and in a bar of `widgets::menu`, an operation does
  not go into the submenus: it reaches the open menu's own rows and no
  submenu's, opened or not. Without either, an application that runs one
  (`iced::widget::operation::focus_next()` on Tab) while a `MenuBar` of its
  own is open meets the fault: leave the operation out while a menu is
  open, or put the window in `window_scale`.
- **An operation over an open context menu:** `iced_aw` 0.14.1's
  `ContextMenu` takes, while its menu is open, an operation through the
  menu's content with the layout of the widget under it, which ends the
  application where the content nests deeper than that widget. Under
  `window_scale`, in this crate's widgets and in `widgets::menu::context`
  an operation goes through the widget under the menu instead, and through
  the menu's content where the menu stands. While a `ContextMenu` stands
  open inside another overlay (a `MenuBar`'s row, a `DropDown`'s list,
  another `ContextMenu`'s content), an operation under `window_scale`
  leaves the window's overlays out and goes through the window's own
  widgets alone. Without them an application's own operation meets the
  fault: leave it out while such a menu is open. A `ContextMenu` its
  `open(true)` holds open meets it with them too, and `window_scale` runs
  operations of its own, at each key press among others: under
  `window_scale` leave `open(true)` out, and let the right press open the
  menu.
- **Where a text's baseline falls, hinting:** iced cuts a glyph's place down
  to a whole device pixel where KDE rounds it, so a centred text of iced's
  own (`text`, `text_editor`, `iced_aw`'s `NumberInput`) stands one pixel
  higher than Breeze's at some sizes (kde-breeze at scale 1: at 9 and
  13.5 pt, not at 7 and 10). The connector's stand on Breeze's row under
  `window_scale` where the theme states `typography.text_metrics`
  `QtFontMetrics` (elsewhere where iced's do): `TextLine`, the label an application gives a button, a
  tab, a segment, a row or a header, and each line of a `Tooltip`;
  `TextField`'s, `NumberField`'s and `ComboBox`'s text and placeholder by
  `input.text_box_height`; `DropDown`'s label and the rows of both lists, a
  menu's rows and headings, a dialog's and a group box's title and a
  progress bar's text by their style's `centre_baseline`. They do so in
  `widgets::scroll` too at every place they are scrolled to; in iced's own
  `Scrollable`, which tells them of no offset, up to a device pixel off at a
  scale of 1.25 or 1.5. iced's texts are always greyscale and hinted,
  whatever `typography.rendering` states of either, and a glyph's coverage is
  always its alpha, so DirectWrite's correction
  (`typography.rendering.coverage` under windows-11) is not drawn.
- **A text's width where KDE sizes a widget by it:** a `widgets::DropDown`
  whose theme states `combo_box.text_end_room` (kde-breeze) is as wide as
  its widest row or placeholder as KDE's Qt measures a text
  (K251: the glyphs' boxes in whole pixels on a pen
  in 1/64 px, read from the font by
  `native_theme::fonts::qt_bounding_width`). Where the theme states
  `typography.text_metrics` `QtFontMetrics` (kde-breeze), a `TabBar`'s label and a
  text-only tool button's are as wide as Qt's natural width of their text
  (`fonts::qt_natural_width`), the tool button with
  `toolbar.button_label_spaces` advances of the space beside it, read in
  the face the text is asked in whatever the text
  (`fonts::qt_space_advance`; K257, K258). Where the width cannot be read,
  a text takes its advance (a tool button's rounded up to a whole pixel),
  which can be a few pixels off Qt's: under a
  renderer whose paragraph is not iced's own, for a text with a glyph from
  a fallback face (all of its glyphs too, as under a family that is not
  installed) or that runs right to left, in a face the rule
  cannot be followed in (one without `glyf` outlines, a CFF font, a face
  with variation axes drawn at another instance than its default, whose
  varied outlines FreeType rounds in steps not measured: Adwaita Sans
  asked bold, which cosmic-text draws at `wght` 700), and for a glyph the
  face lacks. A face with variation axes asked at its default instance
  (Adwaita Sans Regular) is measured as Qt measures it (K323, M45,
  `fonts::TextWidthFace::at_default_instance`). The space has causes of its
  own, whatever the text: where the family asked for is not installed
  (the face its text falls back to gives the space) or the core cannot
  read the face (such a face as above), it is that face's own advance,
  rounded to a whole pixel, halves up; under a renderer whose paragraph is
  not iced's own, for a text that shows no glyph, and in a face without a
  space glyph, no space stands beside the text at all, and the button is
  two spaces narrower than Qt's (6 px at 10 pt in Noto Sans). A drop-down's, a tab's and a
  tool button's text is measured at the scale the `widgets::window_scale`
  round it states while it lays them out, and at 1 outside one. At 1 Qt hints the outlines lightly, so there a text holding a glyph
  FreeType's auto-hinter does not file under a Latin script (arrows, box
  drawing, Indic scripts) takes its advance too. cosmic-text shapes each
  word on its own, breaking the line at every break of UAX #14 (a space,
  after a hyphen, a dash, a slash, between ideographs), so a pair of
  glyphs the face kerns across such a break ("-T" in Noto Sans) is drawn
  unkerned; the width is read from the whole line shaped again in the
  same face by harfrust, cosmic-text's shaper, as Qt shapes it, so such a
  pair counts kerned, as Qt counts it ("Pre-Test": 45 at 9 pt, 48 at
  10 pt, as Qt). A line whose characters belong to more than one script
  is boxed item by item, as Qt boxes it (K323, M45: Latin, Greek and
  Cyrillic, the core's `fonts::qt_text_items`, each item shaped alone,
  `fonts::qt_bounding_width_items`; "Echo Ελλάδα" 77 at 10 pt where one
  item gives 76), a U+200F an item of its own; a line of a script or a
  bidi control that split was not measured for takes its advance, and so
  does such a line's natural width (a tab's, a tool button's). The width is shaped in the language
  KDE's Qt shapes in (`fonts::qt_shaping_language`, K260), but cosmic-text
  0.15 shapes the glyphs it draws in none (its `shape.rs` sets no language
  on the buffer, and harfrust's `guess_segment_properties` guesses none):
  a face's `locl` forms, such as Noto Sans's Serbian and Macedonian б
  under an `sr` or `mk` locale, are drawn in their general form, though
  counted in Qt's.
- **Lines of a paragraph:** what a font asks for between two lines of a
  paragraph (`line_gap`, 0 for Breeze's own fonts unless hinting rounds
  them) a `Tooltip` lays, and a `widgets::TextLine` between the lines its
  own line breaks make, as the label of a button, a check box or a tab.
  iced's `text` and `text_editor` take one line height, so a text of
  several lines in iced's own `text` stands at `line_height` from line to
  line. A `widgets::TextArea`'s `line_height` holds a gap above 0 already
  (`text_area.text`'s line is KDE's text edit's, whose every line holds
  it); one below 0, which KDE takes between the lines a paragraph is
  wrapped into and not between two paragraphs, is not drawn: iced lays
  every line of its editor at the one `line_height` (iced_graphics 0.14.0
  `src/text/editor.rs`, `Editor::update`, one `cosmic_text::Metrics` for
  the whole text).
- **Hinted glyphs:** where KDE hints fonts medium or full, the lines follow
  `ThemeContext::display_scale`; the glyphs' shapes and widths are iced's.
- **Contrast and transparency:** see [Accessibility](#accessibility).

## Showcase

```sh
cargo run -p native-theme-iced --example showcase-iced --features iced_aw
# With live OS theme watching too:
cargo run -p native-theme-iced --example showcase-iced --features iced_aw,watch
```

The showcase requires `iced_aw`: its window menus are
[`widgets::menu`](#helper-widgets), which opens them with `iced_aw`'s `MenuBar`.
Shows every iced widget, and a tab of `iced_aw`'s, each
styled through `styles::*`, with live theme/palette switching, a colour map,
and an inspector that says which native value every part of a widget comes
from. `--features watch` follows the OS theme's changes. A widget it does not
show is listed, with a reason, in `docs/showcase-exceptions.toml`;
`scripts/check_widget_coverage.py` fails on one that is neither.

## Gallery

### Linux

| Light | Dark |
|---|---|
| **KDE Breeze**<br>![KDE Breeze Light](docs/assets/linux-kde-breeze-light.png "KDE Breeze, light") | **KDE Breeze**<br>![KDE Breeze Dark](docs/assets/linux-kde-breeze-dark.png "KDE Breeze, dark") |
| **Material 3**<br>![Material Light](docs/assets/linux-material-3-light.png "Material, light") | **Material 3**<br>![Material Dark](docs/assets/linux-material-3-dark.png "Material, dark") |
| **Adwaita + Catppuccin Latte**<br>![Adwaita with Catppuccin Latte, light](docs/assets/linux-catppuccin-latte-light.png "Adwaita with the Catppuccin Latte palette, light") | **Adwaita + Catppuccin Mocha**<br>![Adwaita with Catppuccin Mocha, dark](docs/assets/linux-catppuccin-mocha-dark.png "Adwaita with the Catppuccin Mocha palette, dark") |

### macOS

Captured on GitHub's `macos-26` runner (macOS 26.7.2); `macos-monterey` covers
macOS 12–15 (so its pair shows that preset drawn on macOS 26), `macos-tahoe`
is macOS 26's own look. `macos-golden-gate`, macOS 27's, has no pair here.

| Light | Dark |
|---|---|
| **macOS Monterey**<br>![macOS Monterey Light](docs/assets/macos-macos-monterey-light.png "macOS Monterey, light") | **macOS Monterey**<br>![macOS Monterey Dark](docs/assets/macos-macos-monterey-dark.png "macOS Monterey, dark") |
| **macOS Tahoe**<br>![macOS Tahoe Light](docs/assets/macos-macos-tahoe-light.png "macOS Tahoe, light") | **macOS Tahoe**<br>![macOS Tahoe Dark](docs/assets/macos-macos-tahoe-dark.png "macOS Tahoe, dark") |

### Windows

Captured on GitHub's `windows-2025` runner (Windows Server 2025, build 26100;
GitHub has no x64 Windows 11 image). It reports the same metrics, fonts and
system colours as Windows 11 25H2, except that animations and drop shadows are
off on Server.

| Light | Dark |
|---|---|
| **Windows 11**<br>![Windows 11 Light](docs/assets/windows-windows-11-light.png "Windows 11, light") | **Windows 11**<br>![Windows 11 Dark](docs/assets/windows-windows-11-dark.png "Windows 11, dark") |

## Links

- [API reference on docs.rs](https://docs.rs/native-theme-iced)
- [Showcase source](examples/showcase-iced.rs)
- [CHANGELOG](../../CHANGELOG.md)

## License

Licensed under any of

- [Apache License, Version 2.0](https://www.apache.org/licenses/LICENSE-2.0)
- [MIT License](https://opensource.org/licenses/MIT)
- [0BSD License](https://opensource.org/license/0bsd)

at your option.
