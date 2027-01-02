//! Per-widget geometry for gpui-component widgets, from the 0.8.0 model.
//!
//! Every builder is a function of a 0.8.0 [`ResolvedTheme`] and returns a
//! [`StyleRefinement`] the application applies with
//! `gpui_component::StyledExt::refine_style`, or a size or a length, or the
//! [`Unmapped`] source it lacks where the theme leaves a
//! value it needs unstated. The four layout metrics, [`widget_gap`],
//! [`container_margin`], [`window_margin`] and [`section_gap`], are read
//! from the resolved theme's layout. [`title_bar_inactive`] takes, beside
//! the theme, the same theme resolved for an inactive window
//! (`ThemeContext::window_active` false), where the model states an inactive
//! title bar.
//!
//! Each widget applies the caller's refinement after its own geometry at the
//! cited upstream line, so the values here win. The text sizes are the
//! model's, which the theme's text scale (`ThemeContext::text_scale`) has
//! already scaled; widths, paddings, radii and icon sizes are not scaled, as
//! in the platform toolkits. Every builder that sets a text size also sets
//! the text's line box, the line its style states in logical pixels, else
//! the platform's line height `typography.line_height_multiplier` times the
//! size, and the font's family, weight and style. Every value is the theme's, with two
//! conversions the receiving widget forces: [`tooltip_content`] turns the
//! platform's outer tooltip width into the inner box its text wraps in, and
//! [`scrollbar_gutter`] turns the scrollbar groove width the base layer
//! installs into the strip a non-overlay bar needs beside the content. A
//! stroke is drawn as the crate's README says under *Limits*.
//!
//! **Padding is per side, and only what is stated.** A builder that pads sets
//! a side (`pt`, `pr`, `pb`, `pl`) only where the theme states it; an
//! unstated side leaves the widget's own padding in place.
//!
//! **Control heights.** [`button`], [`input`], [`select`], [`combobox`],
//! [`menu_item`] and [`list_item`] share one rule. Each applies the
//! platform's line height as the control's line height, so text lays out
//! with the platform's metrics, and takes its stated height (`h`) at a text
//! scale of 1 or less, in place of upstream's own (for a Select or Combobox
//! trigger, `h_8` for `Size::Medium`, `sizing.rs:256-257`, `:281-284`).
//! Above 1 each takes the stated height as a minimum and an automatic
//! height, so layout grows the control around its drawn text and padding;
//! the rule takes the scale from the theme's context. The stated height is a
//! least one: where a theme states the text's line, the vertical padding and
//! the stroke too and they come to more, that sum takes its place, as under
//! KDE, whose field is at least 28 high and 32 at its 10 pt font.
//! `tests/seams.rs` lays
//! each control out under every native preset, at its platform's DPI, and
//! checks that the text lies inside it at text scales 1, 1.1 and 2. Where
//! the theme states no height, the builder sets the line height alone and
//! the control keeps the toolkit's own height. A [`button`] takes its stated
//! height as a minimum and an automatic height at every text scale, as
//! [`crate::widgets::Button`] does, and one whose theme
//! states a top or bottom padding side alone an automatic height, so
//! that padding is drawn. The rule is for single-line
//! controls. A `DataTable` row and header follow it through
//! [`data_table_size`] and [`list_header_height`], which compute the growth
//! themselves, a `Size` being a fixed height.
//!
//! Geometry, with one exception that is not geometry: fourteen builders also
//! carry the platform's text colour. A builder carries it only where the
//! carried colour actually reaches the text and upstream's state colours
//! (disabled, muted) still win — either because upstream labels the very
//! element the refinement lands on with a token of its own one refinement
//! earlier and applies its state colours after the refinement or on a child,
//! or dims the disabled control by an opacity,
//! or because upstream sets no colour on that element at all, so there is
//! nothing to displace. [`status_bar`] and [`dialog_description`] displace
//! `muted_foreground`, [`tooltip`] displaces `popover_foreground`; nine
//! displace `foreground`: [`input`], [`text_area`], [`text_area_xsmall`],
//! [`list_item`], [`radio`], [`select`], [`combobox`], [`accordion_title`] and
//! [`title_bar`], whose bar upstream labels with it before it
//! refines, its window controls inheriting it (`title_bar.rs:531-534`); [`dialog_title`]
//! and [`toolbar`] displace nothing (`dialog/title.rs:39-46` and
//! `toolbar.rs:243-257` set no colour). They carry it so a source that
//! states a colour of its own is honoured rather than silently overridden.
//!
//! [`checkbox`] is the one upstream paints from `foreground` that still takes
//! no colour, because the first half of the rule fails for it: a
//! `Checkbox::label` is re-coloured by its own wrapper, so a carried colour
//! would never arrive (gpui-component 1.2.0 checkbox.rs, `RenderOnce for
//! Checkbox`).
//!
//! `tests/seams.rs` lays real gpui-component widgets out headlessly, with and
//! without a builder's refinement, and checks what arrives: the heights of
//! [`button`], [`input`], [`select`], [`combobox`], [`list_item`] and
//! [`progress`]; [`tooltip`] and [`tooltip_content`] keeping a tooltip's text
//! inside its bubble, its wrapped lines at the platform's line height; and,
//! under every native preset at its own DPI, the drawn left padding of an
//! [`input`], a [`select`] and a [`combobox`], an [`input`]'s right padding,
//! a Textarea refined by [`input`] with its padding cleared, six single-line
//! controls -- a Button, an Input, a Select, a Combobox, a ListItem and an
//! application-drawn row under [`menu_item`] -- at their stated height with
//! their text inside them at text scales 1, 1.1 and 2, and a `DataTable` row
//! under [`data_table_size`] holding its cell's text at the same scales. It
//! also checks that [`select`] and [`combobox`]
//! keep upstream's right padding beside a stated arrow column and apply a
//! stated one without it, and that a Markdown `TextView` under
//! [`list_marker`], [`blockquote`] and [`paragraph_gap`] lays kde-breeze's
//! list indent, quote margin and block spacing. The other builders rest on
//! the source citations in their doc comments.
//!
//! Upstream citations in this module are verified against gpui-component 1.2.0,
//! gpui-base 1.2.0 and gpui 0.3.0, unless a citation names another version.

use gpui::{Hsla, Pixels, StyleRefinement};
use gpui_component::Size;
use gpui_component::dialog::DialogEntrance;
use native_theme::{ResolvedTheme, StatusKind, StyleQuery, WidgetState};

use super::{Mapped, Unmapped, builders, toggles};

/// The builders of the form `fn(&ResolvedTheme) -> Mapped<T>`, each with
/// its doc comment, and, for the tests, the comparison of each with the
/// internal mapping.
macro_rules! builders {
    ($($(#[$doc:meta])* $name:ident -> $ty:ty;)*) => {
        $(
            $(#[$doc])*
            pub fn $name(r: &ResolvedTheme) -> Mapped<$ty> {
                builders::$name(r)
            }
        )*

        /// Each builder of the form `fn(&ResolvedTheme) -> Mapped<T>` against
        /// the internal mapping's function of its name: the names compared
        /// and those whose values differ.
        #[cfg(test)]
        fn compare_with_builders(r: &ResolvedTheme) -> (Vec<&'static str>, Vec<&'static str>) {
            let mut names = Vec::new();
            let mut differ = Vec::new();
            $(
                names.push(stringify!($name));
                if $name(r) != builders::$name(r) {
                    differ.push(stringify!($name));
                }
            )*
            (names, differ)
        }
    };
}

builders! {
    /// `Button` (gpui-component `src/button/button.rs:774-805` → refined at
    /// `:851`): `button.body(NONE)`'s least width (`min_size[0]`), stated
    /// padding sides, corners and stroke, and `button.label(NONE).weight`;
    /// its margin round the frame, so the box is the frame and the margin
    /// (kde-more.md K180, K262: Breeze draws the frame 1 inside its box),
    /// each side the theme states; a side it leaves unstated is not set, so a
    /// margin the caller gave the Button stands there. gpui lays the margin
    /// outside the Button's own box, so a press there does not reach it,
    /// where Qt's takes it (README Limits; `widgets::Button` takes it).
    /// The label's text size is set on an inner element (`:875-884`):
    /// upstream work.
    ///
    /// Height by the control-height rule (module doc), through `h`, from
    /// `button.body(NONE).min_size[1]`; where the theme leaves it unstated
    /// the button keeps the toolkit's own height, or, where it states a top
    /// or bottom padding side, takes an automatic height, so layout grows the
    /// button around its label's line, that padding and its border.
    ///
    /// A plain button's: a primary, flat or link button has the line its own
    /// variant states, and none where it states none, which
    /// [`widgets::Button`](crate::widgets::Button) draws (4261).
    button -> StyleRefinement;
    /// The text of a `Button`'s label, passed as the button's child:
    /// `button.label(NONE)`'s family, size, weight and style, and the
    /// platform's line height.
    ///
    /// gpui-component sets the label's size from the `Size` enum on the
    /// content element (`button_text_size`, `src/sizing.rs:337-343`, applied
    /// at `src/button/button.rs:884`) after the button's own refinement
    /// (`:851`), so a size given to [`button`] would be shadowed; that size
    /// is `text_sm` at `Size::Medium`, 0.875 of the platform font. The
    /// content element's children are the one public route under it
    /// (`:907`): a label passed as a child, built like upstream's own label
    /// element (`:898-906`) and refined with this. The name upstream derives
    /// from `.label()` (`:858-862`) is then given explicitly.
    ///
    /// It carries the line height [`button`] gives the button, so it is
    /// complete on a Button that does not take [`button`] (a `ButtonGroup`'s
    /// child). No colour: the label takes the button's state colours (idle,
    /// hovered, pressed, disabled, selected) from the root, as `.label()`'s
    /// does. Labels of Buttons that gpui-component's own widgets build are
    /// out of reach.
    button_label -> StyleRefinement;
    /// `Toggle` (`src/button/toggle.rs:224-229` → `:271`): [`button_label`]'s
    /// text — `button.label(NONE)`'s family, size, weight and style and the
    /// platform's line height.
    ///
    /// gpui-component sets `text_sm` on a `Size::Medium` Toggle's root before
    /// the caller's refinement (0.875 of the platform font), so this size
    /// wins. Only the text: a `Toggle` is `Ghost` by default (`:23-24`), a
    /// flat button, so upstream's own frame stands. One that is on takes
    /// [`toggle_checked`] after it, or [`toggle_segment_checked`] in a
    /// segmented group.
    toggle -> StyleRefinement;
    /// `Input` root (`src/input/input.rs:970-986` → `:992`):
    /// `input.field(NONE)`'s stated padding sides, corners and stroke width,
    /// and `input.text(NONE)`'s font, its colour included.
    ///
    /// Height by the control-height rule (module doc), through `h`, from
    /// `input.field(NONE).min_size[1]`. The rule and the padding are a
    /// single-line field's: gpui-component 1.0.0's `Input` is single-line,
    /// its several lines are a `Textarea`, which takes [`text_area`].
    ///
    /// The stated padding sides reach the root: upstream pads a single-line
    /// field (`input_px`/`input_py`, `input/input.rs:971`) before the
    /// refinement at `:992`, so the refinement wins, and the field's text
    /// element has no padding of its own to double it. One exception: an
    /// `Input` with a suffix takes its end padding from upstream *after*
    /// the refinement (`input/input.rs:1016`, `this.pe(self.size.input_px(), cx)`),
    /// so there the platform's end side does not arrive.
    ///
    /// When refining an `InputGroup` or `NumberInput` frame, clear the padding
    /// sides: the inner Input already pads (`input/group.rs:285-307` and
    /// `input/number_input.rs:217-224` each render an `Input`, which pads
    /// itself at `input/input.rs:970-972`).
    ///
    /// The text is `input.text(NONE).color`. `Input` sets `foreground` on the
    /// root before `refine_style` (gpui-component 0.12.0
    /// `input/input.rs:950-951`; it takes only the fill from `input_style`,
    /// `:841`), so the refinement's colour wins, and gpui-base paints the
    /// field's text in the colour the root hands down (gpui-base 0.12.0
    /// `input/base/element.rs:3790-3793`); without the refinement it is
    /// `foreground`. gpui-base halves that colour's alpha in a disabled field
    /// (`:3792-3793`):
    /// [`input_fill`] for a disabled field gives it `input.text(DISABLED).color`
    /// to halve.
    input -> StyleRefinement;
    /// A `Textarea` root (`src/input/input.rs:970-986` → `:992`), of
    /// upstream's default `Size::Medium` (**Padding**). gpui-component
    /// 1.0.0's multi-line field is the `Textarea`: `Input::new` takes a
    /// single-line state alone (`input/input.rs`, `Input::new`;
    /// `Input::from_state` is the crate's).
    ///
    /// [`input`]'s refinement for the multi-line field:
    /// `text_area.field(NONE)`'s stated padding sides, corners and stroke
    /// width in place of the input's, the input's font, `input.text(NONE)`,
    /// at the platform's line height, its colour included as in [`input`],
    /// and no height -- the rows the field's state holds size it (gpui-base
    /// `input/base/state.rs`, `InputBaseState::auto_grow`).
    ///
    /// **Padding.** Upstream pads a multi-line field's editor, inside the root,
    /// by its `Size`'s `input_px` and `input_py`, from render, where no caller
    /// reaches it (`input/input.rs:753-775`), and pads no multi-line root
    /// (`:970-972`). A `Textarea` renders its `Input` at its own `Size`
    /// (`input/textarea.rs:172-177, 205`), `Size::Medium` unless the caller
    /// sizes it (`:74`), whose editor padding is 10 across and 8 down
    /// (`sizing.rs`, `Size::input_px`, `input_py`); this refinement assumes
    /// that default, so a textarea sized otherwise keeps its own size's
    /// editor padding under the root's ([`text_area_xsmall`] is the one for
    /// `Size::XSmall`). This refinement pads the root by the rest of each
    /// stated side, so a side at least the editor's sits the stated distance
    /// inside the border; a stated side below it stays the editor's, the one
    /// part of the platform's padding no seam reaches; an unstated side is
    /// upstream's own.
    text_area -> StyleRefinement;
    /// [`text_area`] for a `Textarea` the caller sizes `Size::XSmall`
    /// (`Textarea::with_size`), as [`crate::widgets::TextField::area`] sizes
    /// it: the root padded by the rest of each stated side past that size's
    /// editor padding, 4 across and 0 down (`sizing.rs`, `Size::input_px`,
    /// `input_py`), so the stated sides from 4 across and from 0 down sit the
    /// stated distance inside the border, where [`text_area`]'s
    /// `Size::Medium` keeps a side below 10 across or 8 down the editor's. An
    /// unstated side is `Size::Medium`'s 10 across or 8 down, as
    /// [`text_area`]'s is.
    text_area_xsmall -> StyleRefinement;
    /// The code `Editor`'s line height: `typography.monospace`'s stated
    /// line, else the platform's `typography.line_height_multiplier`, alone,
    /// over the `relative(1.5)`
    /// upstream sets on the editor's `Input` first (`src/input/editor.rs:178`);
    /// the `Editor` refines the caller's style last (`:196`), so this one
    /// wins.
    ///
    /// The font is upstream's choice and already the platform's: the editor
    /// is lettered in `Theme::mono_font_family` at `mono_font_size`
    /// (`:176-177`), which [`to_theme`](super::to_theme) fills from
    /// `typography.monospace`. Its fill and its gutter's are the highlight
    /// theme's.
    editor -> StyleRefinement;
    /// Inline code in a `TextView`, for `TextView::inline_code_style`
    /// (`src/text/compat.rs`): `rich_text.code`'s fill (a fill stated as none
    /// is transparent), line, corners and padding sides, and
    /// `rich_text.code_label`'s colour, family, size, weight and slant, each
    /// where stated (kde-breeze: no fill, no line, no side padding, the fixed
    /// font in the view's text colour, kde-more.md K192, K746). Where the fill
    /// is unstated, the fill the connector installs as `Theme::muted`, which
    /// upstream gives a code block (`src/text/mod.rs`,
    /// `with_code_background`), where upstream's own inline code takes
    /// `Theme::accent`, the item highlight.
    inline_code -> StyleRefinement;
    /// A block quote in a `TextView`, for `TextView::blockquote_style`
    /// (`src/text/compat.rs`; gpui-base `text/style.rs`,
    /// `with_blockquote_style`): `rich_text.quote`'s fill (none:
    /// transparent), its line (none: no line, which takes away upstream's
    /// 2 px bar at the leading side) and its padding sides, and
    /// `rich_text.quote_label`'s colour, family, size, weight and slant, each
    /// where stated; what is unstated stays upstream's. And the quote's
    /// margin sides where stated (kde-breeze's 40 at either side, K745):
    /// upstream lays the quote `w_full` and refines it after
    /// (gpui-base `text/node.rs`, `BlockNode::Blockquote`), so with a side
    /// margin the width goes back to `auto` and the margins narrow the
    /// quote inside the text's width. A quote inside a quote takes its right
    /// margin again, where Qt keeps one (K796; the README's Limits).
    blockquote -> StyleRefinement;
    /// A list item's marker in a `TextView`, for `TextView::list_style`
    /// (`src/text/compat.rs`; gpui-base `text/style.rs`, `with_list_style`):
    /// the colour of `rich_text.bullet`'s fill where it is the colour
    /// `rich_text.number` states too, as one style colours both kinds of
    /// marker; nothing where either is unstated or they differ (upstream's
    /// `muted_foreground` then). Where the theme states
    /// `rich_text.block_spacing`, as a list of the theme's needs (the
    /// model's `RichTextWidget::block_spacing`), the marker's column takes
    /// `rich_text.list_indent` as its least width and `rich_text.bullet_gap`
    /// as its trailing padding, each where stated: gpui-base lays the column
    /// `min_w` 1.4 body sizes, `pr` 0.3 of that, and refines it after
    /// (`text/node.rs`, `render_list_item_row`), so an item's first line
    /// starts its text at the indent, the marker `bullet_gap` before it. A
    /// continuation paragraph and a nested list keep upstream's 1.4 body
    /// sizes, the items a quarter body size apart, and the marker is the
    /// glyph "•" or the number, not the theme's disc (the README's Limits).
    list_marker -> StyleRefinement;
    /// For `TextViewStyle::paragraph_gap` (gpui-component `src/text/style.rs`,
    /// folded onto the theme's style by `TextView::style`):
    /// `rich_text.block_spacing`, the space between two blocks at the
    /// theme's body font, or `None` where the theme states none and the
    /// view keeps upstream's `0.75` rem. The gap is a `Rems`, which gpui-base
    /// turns into pixels by the window's rem size as it lays the view out
    /// (`text/node.rs`, `paragraph_gap().to_pixels(window.rem_size())`), so
    /// the caller divides this by that rem size (`Window::rem_size`).
    paragraph_gap -> Option<Pixels>;
    /// An unselected `InputToken` chip's paint (`src/input/token.rs`,
    /// `InputToken::render`, which refines the caller's style last):
    /// `tag.container(NONE)`'s fill, line (none stated draws none) and
    /// corners, and `tag.label(NONE)`'s colour, each where stated; nothing
    /// else, as the chip stands in a line of text. Upstream fills it with
    /// `Theme::muted`; a selected chip takes
    /// [`input_token_selected`] instead.
    input_token -> StyleRefinement;
    /// A selected `InputToken` chip's text, `colors.text_selection.foreground`:
    /// upstream fills the chip in `Theme::selection`, which is
    /// `colors.text_selection.background`, and letters it in
    /// `Theme::foreground` as an unselected one.
    input_token_selected -> StyleRefinement;
    /// A menu row the application draws with its own elements
    /// (`src/menu/menu_item.rs:151-153` → `:159`): `menu.item(NONE)`'s stated
    /// padding sides, `menu.icon_text_gap` between the icon and the text, and
    /// `menu.item_label(NONE)`'s font, without its colour.
    ///
    /// No gpui-component widget takes this style: upstream's `MenuItemElement`
    /// is crate-private in a private module (`src/menu/menu_item.rs:10-11`,
    /// `src/menu/mod.rs:6`) and `PopupMenu` builds its own rows, so the
    /// receiver the v0.5.8 documentation named does not exist. A whole menu
    /// in the theme's look is `widgets::Menu`.
    ///
    /// Height by the control-height rule (module doc), through `h`, where
    /// `menu.item(NONE).max_size[1]` is stated, an exact height being stated
    /// as both the item's least and greatest height; else at least
    /// `menu.item(NONE).min_size[1]` where that is stated.
    menu_item -> StyleRefinement;
    /// `ListItem` (`src/list/list_item.rs:213-215` → `:221`): the row's inset
    /// (`list.row(NONE)`'s stated padding per side; the highlight's margin is
    /// the highlight's inset, not the content's) and `list.item_label(NONE)`'s font, its colour included.
    ///
    /// The colour is carried because upstream labels the row with
    /// `foreground` (`:217`) just before it applies this refinement; it is
    /// what honours a theme that states a row colour of its own.
    ///
    /// Height by the control-height rule (module doc), through `h`, where
    /// `list.row(NONE).min_size[1]` is stated.
    list_item -> StyleRefinement;
    /// Application-built `Tooltip` (`src/tooltip.rs:126-131` → `:132`):
    /// `tooltip.panel`'s stated padding sides, corners, fill and stroke, and
    /// `tooltip.text`'s font, its colour included.
    ///
    /// No width: `tooltip.panel.max_size[0]` is the bubble's outer width,
    /// which the application gives the bubble or the text. For a tooltip
    /// without a key binding either is the same bubble: the box the text
    /// sits in has no minimum width and clips (gpui-component 0.10.0
    /// `src/tooltip.rs:134-144`), so `Tooltip::new(text)` given that width as
    /// its `max_w` wraps its text inside the bubble, and the conversion
    /// [`tooltip_content`] makes is not needed (`tests/seams.rs`). With a key
    /// binding beside the text the two differ: [`tooltip_content`] holds the
    /// text to the inner width and the bubble grows past the platform's width
    /// by the key and the gap before it, while a `max_w` on the bubble keeps
    /// it within the platform's width and wraps the text beside the key. A
    /// tooltip with a key binding therefore keeps to the platform's width
    /// only as `Tooltip::new(text)` given it as its `max_w`.
    ///
    /// The colours are carried because upstream paints a tooltip as a
    /// popover: its text `popover_foreground` (`src/tooltip.rs:121`), its fill
    /// `tokens.popover` (`:120`, `:122`) and its border `border` (`:124`),
    /// all before this refinement, and a platform's tooltip need not look
    /// like its popover.
    ///
    /// The edge is `tooltip.panel.stroke.width` wide, over upstream's
    /// `border_1` (`:123`). The drop shadow is upstream's `shadow_md`
    /// (`:125`) where `tooltip.panel` states no shadows of its own -- its two
    /// layers (`TOOLTIP_SHADOW`) in `colors.shadow` -- and none where it
    /// states that it has none; stated shadow layers are a geometry the
    /// builder has no form for, reported as `tooltip.panel.shadows`.
    tooltip -> StyleRefinement;
    /// The element an application passes to `Tooltip::element`
    /// (`src/tooltip.rs:134-144`): `tooltip.panel.max_size[0]` less the
    /// bubble's own horizontal paddings and its edge,
    /// `tooltip.panel.stroke.width` on each side ([`tooltip`]), which is the
    /// inner box the text wraps in.
    ///
    /// Given to the content, the width is what the text wraps at, and the
    /// bubble grows to exactly the platform's width around it. For a tooltip
    /// without a key binding it is not needed: gpui-component 0.10.0 gives
    /// the box the content sits in a zero minimum width and clips it
    /// (gpui-component 0.10.0 `src/tooltip.rs:134-144`), so the same width on
    /// the bubble wraps the text too, into the same bubble
    /// (`tests/seams.rs`). Up to 0.9.1 that box was a bare `div()`, a flex
    /// item with an automatic minimum size, and gpui measures text under
    /// `AvailableSpace::MinContent` without wrapping it -- a wrap width is
    /// taken only from a *definite* available width (gpui
    /// `src/elements/text.rs:674-681`) -- so the bubble stopped at the
    /// platform's width and the text carried on past it. With a key binding
    /// the width here counts the text alone: the key and the gap before it
    /// are laid beside it, and the bubble grows past the platform's width by
    /// them. [`tooltip`] on `Tooltip::new(text)` given the platform's width
    /// as its `max_w` keeps to the width, the text wrapping beside the key
    /// (`tests/seams.rs`).
    ///
    /// A side the platform does not state is upstream's own `px_2`
    /// (`src/tooltip.rs:129`), which is 0.5 rem (gpui-macros
    /// `src/styles.rs:949-950`), converted at the font size this connector
    /// installs as the rem: `typography.body.size_px` (`font_size` in
    /// [`to_theme`](super::to_theme), which gpui-component's `WindowState`
    /// root plugin sets as the window's rem size, `src/root.rs:1057`).
    ///
    /// Never negative: a platform that states a width narrower than its own
    /// paddings leaves nothing for the text rather than a width gpui would
    /// reject.
    ///
    /// Verified against a real `Tooltip` in `tests/seams.rs`.
    tooltip_content -> StyleRefinement;
    /// `Popover` (`src/popover.rs:371` → `:376`): `popover.panel`'s stated
    /// padding sides, corners and stroke. An unstated side keeps upstream's
    /// `p_3` (`:371`).
    ///
    /// The edge is `popover.panel.stroke.color` at
    /// `popover.panel.stroke.width`, the popover's as the theme states it.
    /// Upstream draws no border on a popover: its edge is a 1px ring of
    /// `foreground` at low alpha in the shadow (`styled.rs:154-156`,
    /// `:320-328`), outside the surface (`:181-185`), and it stays, so the
    /// border lies inside it. With `Popover::arrow(true)` the border opens at
    /// the arrow's base: upstream paints the background over 1 px on either
    /// side of the surface edge there (`popover.rs:400-403`,
    /// `arrow_join_bounds` `:489-503`), and strokes the arrow's two slopes in
    /// the ring's colour, not the theme's (`:404-411`).
    popover -> StyleRefinement;
    /// `StatusBar` (`src/status_bar.rs:97-99` → `:105`): `status_bar.bar`'s
    /// stated padding sides, its stroke on each side the theme states and
    /// none on the others, in place of upstream's line along the top
    /// (`border_t_1`; the datums decision §11, kde-breeze's top, kde.md B19;
    /// sides of different colours `Unmapped`), and `status_bar.label`'s
    /// font, its colour included.
    ///
    /// The colour is carried because upstream labels the bar with
    /// `muted_foreground` (`:104`), one line before it applies this
    /// refinement, and `ThemeColor` has no field for a status bar's text. An
    /// unstated side keeps upstream's `px_2 py_1` (`:98-99`).
    status_bar -> StyleRefinement;
    /// `Dialog` (`src/dialog/dialog.rs:794-804, 909-913` → `:918`); width
    /// through [`dialog_max_width`] and `Dialog::max_w`. The radius is the
    /// dialog's own (`dialog.panel.corners`), which upstream would otherwise
    /// take from `radius_lg` (`:912`). The fill and the edge are the
    /// dialog's own too, `dialog.panel.fill` and `dialog.panel.stroke`, over
    /// the window's `background` and `border` tokens upstream paints the
    /// dialog with before the refinement (`:909`, `:911`); the edge's width
    /// on every side, where upstream draws one (`:910`, `border_1`), 0 where
    /// the stroke is stated as none (0.8.0 spec §10, rule 2). The sizes are
    /// `dialog.panel`'s, each where stated. The shadow is `dialog.panel`'s
    /// stated list, an empty one included; since 1.0.0 upstream sets its own
    /// `dialog_shadow` before the refinement (gpui-component #4768,
    /// `RenderOnce for Dialog`), so a stated list reaches the surface. Where
    /// none is stated upstream's stays.
    ///
    /// `max_h` (`dialog.panel.max_size[1]`) does not reach upstream's
    /// `Dialog`: it clamps the dialog to what is left of the viewport *after*
    /// applying this style -- the view's height less twice the `lg`
    /// spacing token and the layer's offset (`:762-791`), set by `max_h` at
    /// `:923`, after the refinement at `:918`. `min_h` and the paddings still
    /// arrive, because `min_h_24()` runs before the refinement. Kept here for
    /// an application-drawn dialog and for the day upstream takes a `max_h`
    /// prop (`docs/archive/todo_v0.5.9_gpui-kit-0.6.4-spec.md`).
    ///
    /// `min_w` (`dialog.panel.min_size[0]`) arrives too: upstream sets the
    /// dialog's width after the refinement (`w` at `:921`), a property
    /// apart, so the dialog keeps upstream's width and is at least the
    /// stated width wide. It holds in a window narrower than that width plus
    /// twice the `lg` spacing too: upstream's shrink-to-fit width
    /// (`:757-789`) stops at it, and gpui-base's positioner keeps the
    /// dialog's left edge inside the window (gpui-base
    /// `src/positioner.rs:405-407`).
    ///
    /// Upstream reads the four padding sides back out of this style
    /// (`dialog/dialog.rs:796-808`), starting from 16px on each side, so an
    /// unstated side keeps that 16px. It also reuses them as gaps: the gap
    /// between the dialog's sections is `max(top, 8px)` (`:916`), and a
    /// `DialogContent`'s gap is the bottom padding (`:954`). A platform that
    /// states 32 top and 24 bottom, as GNOME does (docs/platform-facts.md
    /// §2.22), therefore also spaces the sections by 32 and the content by 24.
    dialog -> StyleRefinement;
    /// For `Dialog::centered` (`src/dialog/dialog.rs`): `Some(true)` where
    /// `dialog.placement` is `DialogPlacement::Centered`, centred both ways
    /// in the window; `None` where the theme states no place, and the dialog
    /// keeps upstream's, a tenth of the window down.
    dialog_placement -> Option<bool>;
    /// For `Dialog::entrance` and `AlertDialog::entrance`
    /// (`src/dialog/dialog.rs:643`, `src/dialog/alert_dialog.rs:297`): the
    /// entrance closest to `dialog.entrance` that gpui-component draws, or
    /// `None` where the theme states none, so the dialog keeps upstream's
    /// default, `DialogEntrance::SlideDown`.
    ///
    /// `ScaleFade`, `FadeRise` and `Fade` become `DialogEntrance::Fade`, a
    /// fade in place as the dialog opens and out as it closes, over the
    /// motion tokens' `duration_normal` both ways
    /// (`src/dialog/dialog.rs:652-662`, `:664-674`), the first two as
    /// approximations:
    ///
    /// - `ScaleFade` loses its scale: gpui-component has no scaling entrance
    ///   (`src/dialog/entrance.rs:14-27`).
    /// - `FadeRise` loses its rise: gpui-component has no rising entrance,
    ///   and its `FadeSlide` settles from just above the final position, the
    ///   opposite direction.
    ///
    /// `None`, no motion, becomes `DialogEntrance::None` (gpui-component
    /// 0.10.0 `src/dialog/entrance.rs:14-27`); another style is not mapped.
    /// Reduced motion skips every entrance and every exit upstream
    /// (`src/dialog/dialog.rs:640-642`, `:652-655`).
    dialog_entrance -> Option<DialogEntrance>;
    /// `InputGroupButton` (`src/input/group.rs:622-625` → `:628`): the
    /// platform's button radius, `button.body(NONE).corners`, and nothing
    /// else.
    ///
    /// gpui-component scales a control's radius with its size — an in-group
    /// button is `XSmall` and gets `radius / 2`, `Button` does the same for
    /// its small and large roundings (`src/button/button.rs:741-743`) — where
    /// the theme states one radius per widget, whatever its size. [`button`]
    /// already restores it for a `Button`; this does the same for the button
    /// nested in a field, whose height, width and padding the group sets so
    /// that it fits, and which [`button`]'s own height would push out of the
    /// field.
    input_group_button -> StyleRefinement;
    /// `DialogFooter` (`src/dialog/footer.rs:56` → `:60`): `dialog.button_gap`
    /// between the buttons.
    dialog_footer -> StyleRefinement;
    /// `DialogTitle` (`src/dialog/title.rs:42-43` → `:45`): `dialog.title`'s
    /// font, its colour included, at the platform's line height in place of
    /// upstream's `relative(1.25)` (`:44`).
    ///
    /// The colour is carried because upstream sets none on the title
    /// (`:39-46`), so it takes the dialog's text colour and the platform's
    /// `dialog.title.color` displaces nothing; it is what honours a source
    /// that states a title colour of its own.
    dialog_title -> StyleRefinement;
    /// `DialogDescription` (`src/dialog/description.rs:49` → `:51`):
    /// `dialog.body`'s font, its colour included.
    ///
    /// The colour is carried because upstream labels the description with
    /// `muted_foreground` (`:50`), which is not the platform's dialog body
    /// colour.
    dialog_description -> StyleRefinement;
    /// The frame and the fill of a list view: `list.container(NONE)`'s stroke
    /// width and colour and its corners, a clip to that radius, and its fill.
    ///
    /// Neither `List` (`src/list/list.rs`, `RenderOnce for List<D>`) nor
    /// `Tree` (`src/tree.rs`, `RenderOnce for Tree`) paints a border or a
    /// fill of its own: each refines a plain `div()` and leaves both to the
    /// application, where `DataTable` draws one from `Theme::radius` and
    /// `Theme::border` when it is `bordered` (`src/table/data_table.rs:311-315`).
    /// Apply this to a `List` or a `Tree` — both are `Styled` and the
    /// refinement lands on that outer `div` — or to the box an application
    /// draws around one, and the three agree. There is no tree theme in the
    /// model: a tree is a list view, and reads `list`.
    ///
    /// The fill is this builder's because nothing upstream paints one: a
    /// `ListItem` fills only a hovered and a selected row
    /// (`src/list/list_item.rs:237-245`, `:270-277`), and `ThemeColor::list`
    /// has no reader outside the theme schema's fallbacks
    /// (`src/theme/schema.rs:988-989`, `:1024`).
    ///
    /// The clip keeps the rows inside the frame; how it meets the rounded
    /// corners depends on the core. GPUI Fast clips the children of a rounded
    /// box that clips both axes to its curved padding edge (gpui-fast 0.1.15
    /// `src/fast/rounded_clip.rs:68-104`), so a row's square fill is cut at
    /// the curve. Official GPUI clips them to the frame's rectangle (gpui-pre
    /// 0.3.12 `src/window.rs:2453-2461`, `ContentMask`: "only rectangular
    /// content masks are supported"), so a square fill at a corner shows past
    /// the curve there. The application rounds a fill that meets the frame by
    /// its inner radius, the corner radius less the stroke width:
    /// [`list_item`] sets no radius.
    list -> StyleRefinement;
    /// Declarative `Table` (`src/table/table.rs:133` → `:136`):
    /// `list.item_label(NONE)`'s font, without its colour; the rows are inner
    /// elements, out of the caller's reach, which only upstream can change.
    table -> StyleRefinement;
    /// `Progress` (`src/progress/progress.rs:144-145` → `:146`):
    /// `progress_bar.track(NONE)`'s height (`min_size[1]`, an exact height
    /// being stated as its least and greatest), corners and least width
    /// (`min_size[0]`); the fill copies the caller's radii (`:107-109, 153,
    /// 164`), so height and radius are exact.
    progress -> StyleRefinement;
    /// For `GroupBox::content_style` (`src/group_box.rs:107`), applied to the
    /// content surface (`:172-177`), which 0.9.1 nests in a column that also
    /// holds the optional footer (`:167-168`): `card.container(NONE)`'s
    /// stated padding sides, corners and stroke, and its fill.
    ///
    /// The fill is `card.container(NONE).fill` on every variant: the
    /// refinement comes last (`:177`), over the Fill variant's `group_box`
    /// token (`:145`), and on a Normal or Outline box, which paints none of
    /// its own (`:144`, `:146`). A card whose stroke or corners the theme
    /// leaves unstated gets no border or no radius from the refinement, and
    /// the group box keeps gpui-component's own. A group box, a frame with
    /// its title inside, is [`group_box`].
    group_box_content -> StyleRefinement;
    /// A group box on gpui-component's `GroupBox`, of the `Normal` variant,
    /// which draws nothing of its own: [`GroupBoxStyles::root`] for the box,
    /// [`GroupBoxStyles::title`] for `GroupBox::title_style`, and for
    /// `GroupBox::content_style` [`GroupBoxStyles::content`] under a title,
    /// [`GroupBoxStyles::content_untitled`] without one. gpui-component sets
    /// each before the caller's (group_box.rs, `RenderOnce for GroupBox`).
    ///
    /// The frame is `group_box.container(NONE)`'s fill, line, corners and
    /// shadows, round title and content both; the title stands inside it in
    /// `group_box.title(NONE)`, aligned as `group_box.title_align` says in
    /// the theme's reading direction, `group_box.title_padding` from the
    /// line and from the content; the rest of the content's padding is the
    /// container's. Where `group_box.title_placement` is `Above` the title
    /// stands on the frame, which is then the content's, `title_padding.bottom`
    /// under the title, and the content keeps the container's padding at its
    /// top too. Whatever the theme leaves unstated stays the group
    /// box's own, so for a theme that states none of it all four are empty.
    group_box -> GroupBoxStyles;
    /// `Tag` (tag.rs, `RenderOnce for Tag`, which sets the caller's style
    /// last): `tag.container(NONE)`'s stated fill, line, corners, shadows
    /// and padding sides, and `tag.label(NONE)`'s font, line and colour. A
    /// tag that answers the pointer, is checked or is removed is
    /// [`widgets::Tag`](crate::widgets::Tag); a tag that tells a status is
    /// [`status_tag`]'s.
    tag -> StyleRefinement;
    /// For `AccordionItem::title_style` (`accordion.rs`,
    /// `AccordionItem::title_style`, applied after the row's own `py` and
    /// `px` by `refine_style`): `expander.header(NONE).min_size[1]` as the
    /// title row's least height at every text scale, the height automatic,
    /// so the row grows with its text (KDE: the text's height and 2 above and
    /// below, at least 20, kde.md D24, which kde-breeze states by its font:
    /// 22 at KDE's default, kde-more.md K201); `expander.header(NONE).padding`'s
    /// stated top and bottom, which displace the row's own, its left and
    /// right staying upstream's `px`, the item's content's too, so that the
    /// two stand in line ([`widgets::Expander`](crate::widgets::Expander)
    /// draws all four); and `expander.header_label(NONE).color` as its text.
    ///
    /// The title's colour is carried because upstream sets `foreground` on an
    /// open item's title row before the refinement (`:354` → `:356`)
    /// and none on a closed one's, and dims a disabled one by an opacity:
    /// the platform's colour displaces `foreground` there and nothing here;
    /// it is what honours a source that states a colour of its own.
    accordion_title -> StyleRefinement;
    /// The edge of an `Accordion` and of each of its `AccordionItem`s:
    /// `expander.container(NONE).stroke.color`, which each takes through
    /// `Styled`.
    ///
    /// A bordered `Accordion` (upstream's default, `src/accordion.rs:41`)
    /// draws one rounded card around its items, and each item but the last a
    /// line under it, both in the `border` token and before the caller's
    /// refinement (`:117-122` → `:123` on the Accordion, `:442-444` → `:446`
    /// on the item), so the platform's colour wins on both. Only the colour:
    /// where no edge is drawn -- an unbordered Accordion, the last item -- it
    /// colours nothing. Its width is set only where the stroke is stated as
    /// none, 0 (0.8.0 spec §10, rule 2): a width on every side would frame each
    /// item, so upstream's `border_1` and `border_b_1` stand
    /// (gpui-component 0.10.0 `src/accordion.rs:108-114`, `:380-384`).
    accordion -> StyleRefinement;
    /// For `AccordionItem::hover` (`src/accordion.rs:258-261`): the title
    /// row's fill under the pointer, `expander.header(HOVER).fill` where a
    /// rule states it for `HOVER`, which the item lays over the row there
    /// (`:379-382`), or nothing where none does, so the row stays as it is at
    /// rest. gpui-component draws no hover of its own (`:255-257`), and none
    /// on a disabled item (`:379`).
    accordion_hover -> StyleRefinement;
    /// For `AccordionItem::content_style`, set after the content's own
    /// padding (accordion.rs, `RenderOnce for AccordionItem`):
    /// `expander.content(NONE)`'s fill, laid over the item's own, and its
    /// stated padding sides; empty where the theme states neither. The lower
    /// corners stay square, as the one refinement does not know the last
    /// item; [`widgets::Expander`](crate::widgets::Expander) rounds them as
    /// the frame.
    accordion_content -> StyleRefinement;
    /// `Checkbox` (`src/checkbox.rs:332-346` → `:347`): `checkbox.label_gap`
    /// between the indicator and the label, and `checkbox.label(NONE)`'s
    /// font, without its colour; the indicator is an inner element, out of
    /// the caller's reach: upstream work (ROADMAP.md, *Upstream receivers for
    /// the gpui connector*). The text size replaces upstream's
    /// `input_text_size` (`:339-342`: XSmall `text_xs`, Small and Medium
    /// `text_sm`, Large `text_base`).
    ///
    /// No colour, although upstream does label the row with `foreground`
    /// (`:338`) before this refinement: a `Checkbox::label` is wrapped in a
    /// div that sets `foreground` itself (`:406-411`), so a carried colour
    /// would never reach it. [`radio`], whose label child sets no colour of
    /// its own, carries it.
    ///
    /// The platform's line height lands on the row, over upstream's
    /// `relative(1.)` (`:337`); the label column sets its own
    /// `relative(1.25)` (`:399`), which stands, and on which upstream centres
    /// the indicator (`:354-355`).
    checkbox -> StyleRefinement;
    /// `Radio` (`src/radio.rs:224-238` → `:239`): [`checkbox`]'s metrics, and
    /// the colour [`checkbox`] cannot take, `checkbox.label(NONE)`'s. It reads
    /// the checkbox's homes, which serve the checkbox and the radio:
    /// platform-facts §2.5 defines radio metrics as the checkbox's with a
    /// circular indicator, so reading them for a radio is what the platform
    /// states rather than one widget's value standing in for another's. The
    /// text size replaces upstream's `input_text_size` (`:235-238`), the same
    /// ladder as [`checkbox`]'s.
    ///
    /// The colour is carried for the same reason as [`list_item`]: upstream
    /// labels the row with `foreground` (`:229`) before applying this
    /// refinement, and dims a disabled one's label by an opacity on the label
    /// column (gpui-component 1.2.0 radio.rs, `RenderOnce for Radio`). The line
    /// height, as for [`checkbox`], lands on the row (over `:231`), and the
    /// label column keeps its own `relative(1.25)` (`:264`).
    radio -> StyleRefinement;
    /// `Select` (`src/select.rs:674-684` → `:685`): the trigger's frame
    /// [`select`] and [`combobox`] share, and `combo_box.label(NONE)`'s font,
    /// its colour included; the arrow is an inner element, out of the
    /// caller's reach here: `widgets::DropDown` draws every part of
    /// `combo_box`, the arrow and its column included.
    ///
    /// The frame is `combo_box.field(NONE)`'s. Height by the control-height
    /// rule (module doc), through `h`, from its `min_size[1]`: at a text
    /// scale of 1 or less the stated height replaces upstream's own `h_8` for
    /// `Size::Medium` (`input_size`, `sizing.rs:256-257`, `:281-284`), which
    /// the trigger sets before the refinement (`select.rs:682` → `:685`,
    /// `combobox.rs:1098` → `:1101`); at least `min_size[0]` wide. Its
    /// `margin`, the room round the frame (kde-more.md K250, K254), is the
    /// trigger's margin on each side the theme states (a side it leaves
    /// unstated is not set, so the caller's margin stands), so its box is the frame and the margin round it
    /// (32 high at kde-breeze's 10 pt) in a flex container, while in a block
    /// the margin folds through to the blocks round it; a caller that paints
    /// under the trigger paints inside the margin. gpui lays each side of the
    /// margin, and the least height, on a device pixel before layout, halves
    /// toward zero (gpui 0.3.0 `taffy.rs`, `to_taffy`, `util.rs`
    /// `round_to_device_pixel`), so at a scale of 1.25 or 1.5 the box can
    /// stand up to one and a half device pixels from Breeze's fractional
    /// height (README, Geometry & variants).
    ///
    /// The stated padding sides reach the trigger: upstream pads it
    /// (`input_size`, `select.rs:682`, `combobox.rs:1098`) before the
    /// refinement (`select.rs:685`, `combobox.rs:1101`), so the refinement
    /// wins, and no inner element pads again. The right side is the exception
    /// where the theme states `combo_box.arrow_area_width`: the platform then
    /// measures its right side to a separate arrow column (WinUI's 38px
    /// column, Breeze's 20px one; docs/platform-facts.md §2.24), and this
    /// trigger has none (`widgets::DropDown` has) — its caret sits inside the padded row
    /// (`select.rs:733-734` in the row at `:697-740`, `combobox.rs:724-725`
    /// in the row at `:1112-1132`). A right side measured to a column the
    /// trigger does not have is not applied, and upstream's own right padding
    /// (`input_px`, `select.rs:682`, `combobox.rs:1098`) stands. Without an
    /// arrow column the stated right side is measured to the text, and is
    /// applied like the others.
    ///
    /// The edge is `combo_box.field(NONE).stroke.width` wide, over upstream's
    /// `border_1` (`select.rs:674`, `combobox.rs:1090`): a platform whose
    /// trigger has no line at rest (adwaita's 0, `docs/platform-facts.md`
    /// §2.24) draws none.
    ///
    /// The colour is carried for the same reason as [`list_item`]: upstream
    /// labels the trigger with `foreground` through `input_style`
    /// (`src/input/input.rs:214`, applied at `select.rs:678`) before applying
    /// this refinement, and dims a disabled one by an opacity, which
    /// [`combo_box_fill`] replaces with the platform's own and its text
    /// colour (gpui-component 1.2.0 select.rs, `Render for SelectState`).
    select -> StyleRefinement;
    /// `Combobox` (`src/combobox.rs:1084-1100` → `:1101`): [`select`]'s
    /// metrics, and `combo_box.label(NONE)`'s font, its colour included.
    ///
    /// The metrics are the height and the padding sides, and the right side
    /// follows the same rule: beside a stated `combo_box.arrow_area_width` it
    /// is upstream's own, because the caret sits inside the padded trigger
    /// (`combobox.rs:724-725`, in the row at `:1112-1132`).
    ///
    /// The colour is carried as [`select`]'s: upstream labels the trigger with
    /// `foreground` before the refinement and dims a disabled one by an
    /// opacity (gpui-component 1.2.0 combobox.rs, `render_trigger_container`),
    /// for which [`combo_box_fill`] has the platform's own and its text
    /// colour.
    combobox -> StyleRefinement;
    /// `TitleBar` (`src/title_bar.rs:509` → `:534`): the normal window's
    /// title font, `window.title(normal)`, its colour included; the bar's
    /// height, `window.title_bar(normal).min_size[1]`, where the theme states
    /// it (kde-breeze 28, kde-more.md K914, K1036), in place of upstream's
    /// `TITLE_BAR_HEIGHT`, which it sets before it refines (`:509`), and
    /// upstream's own where it states none. The refinement has no window
    /// state: every preset that states the height states the same for a
    /// maximized window (kde-breeze, K988, K1050).
    ///
    /// Upstream labels the bar with `foreground` before it refines (`:531-534`), so the
    /// carried colour displaces it, and the window controls, which inherit the bar's text
    /// colour, draw their icons at rest in it too. It is worth carrying: a colour scheme is
    /// free to contrast the title with the window's own text.
    ///
    /// Where the theme places the window's icon first at the bar's leading end
    /// (`window.window_icon_rule`, [`crate::icons::window_icon`]), its box and the icon's
    /// size stated, the leading padding is none: the icon's box, empty where the window
    /// has no icon, stands at its own margin from the bar's corner.
    ///
    /// Where the theme states KWin's decoration (`window.window_icon_rule`
    /// `KWinDecoration`) the bar is filled flat with `window.title_bar(normal).fill`,
    /// as KWin's Breeze decoration fills it (kde-more.md K1037), in place of upstream's
    /// gradient, so a translucent title or caption colour is laid over the colour the
    /// theme states; unstated (an unread scheme colour), upstream's own, as
    /// is the title's colour where unstated ([`title_bar_unmapped`] names
    /// both). An inactive window's bar is this builder's of the theme
    /// resolved for an inactive window, under [`title_bar_inactive`].
    title_bar -> StyleRefinement;
    /// A toolbar row (docs/platform-facts.md §2.13), the application's own or
    /// gpui-component's `Toolbar`: its height the content's, at least
    /// `toolbar.bar(NONE).min_size[1]` where the platform states one -- KDE's
    /// and GNOME's toolbars size to their content and state none
    /// (platform-facts.md:1390), and a fixed height would be an invention
    /// there, so the refinement sets the height to `auto`, and replaces the
    /// `min_h_8` gpui-component's `Toolbar` sets at its Small size
    /// (toolbar.rs:253-255) with the stated height where the theme states one
    /// and with `auto`, the content's height, where it states none; an
    /// application that wants a fixed height or a floor sets one after the
    /// refinement --, `toolbar.item_gap` between items where the theme states
    /// one, `toolbar.bar(NONE)`'s stated padding sides and its fill, and the
    /// toolbar button's label, `toolbar.button_label(NONE)`, its colour
    /// included. An unstated side or gap is left to the application.
    ///
    /// The edges are `toolbar.bar(NONE).stroke`'s, inside the bar, on each
    /// side the theme states and on none it does not, cut by nothing (the
    /// datums decision §11): one stroke round the bar is a frame, a per-side
    /// one its sides alone, kde-breeze's its bottom (kde.md B21). Neither
    /// gpui-component's `Toolbar` nor gpui-base's draws an edge of its own
    /// (`toolbar.rs:243-257`). Sides of different colours are `Unmapped`:
    /// gpui's border has one colour.
    ///
    /// The text colour displaces nothing: neither gpui-component's `Toolbar`
    /// nor gpui-base's sets a colour on the row (`toolbar.rs:243-257`); it is
    /// what honours a source that states one of its own.
    toolbar -> StyleRefinement;
    /// `Spinner::with_size` (`src/spinner.rs:53-65` → `Icon`,
    /// `src/icon.rs:265`; 0.6.4 merged the two sizing arms 0.6.0 had at
    /// `:166` and `:195`): `spinner.diameter`.
    spinner_size -> Size;
    /// `DataTable::with_size`: `list.row(NONE).min_size[1]` as `Size::Size`,
    /// or upstream's own Medium row height where the theme states none. Above
    /// a text scale of 1 the row is at least `list.item_label(NONE)`'s line
    /// box at the platform's line height, rounded up, upstream's own top and
    /// bottom cell padding (`Size::table_cell_padding`, `src/sizing.rs:89-94`)
    /// and the row's 1 px bottom border (`border_b_1`,
    /// `src/table/state.rs:4315`): the control-height rule (module doc),
    /// computed here because upstream gives every row this height
    /// (`src/table/state.rs:4284`, `:4313`), its border inside it, and clips
    /// each cell to it (`:3092-3098`).
    ///
    /// Under `Size::Size` gpui-component sets the row height verbatim
    /// (`src/sizing.rs:57-64`) and the cells no text size (`:323-333`), so
    /// they inherit — refine the table's container with [`table`] and they
    /// take `list.item_label(NONE)`'s font. The Medium cell padding stands
    /// (`:89-94`). At `Size::Medium` the cells are `text_sm`: 0.875 of the
    /// platform font.
    data_table_size -> Size;
    /// For `DataTable::header_row_height` (`src/table/data_table.rs:182`):
    /// `list.header(NONE).min_size[1]`, grown above a text scale of 1 as
    /// [`data_table_size`] grows a row, or `None` where the theme states none,
    /// so the header keeps the body rows' height, which upstream gives an
    /// unset header (`src/table/state.rs:1973-1977`) and [`data_table_size`]
    /// sets.
    ///
    /// It grows with `list.item_label(NONE)`'s size, the font the header's
    /// text is drawn in: a `Size::Size` header cell sets no text size
    /// (`src/table/state.rs:3537` through `render_cell`,
    /// `src/sizing.rs:323-333`), so it inherits the container's, which
    /// [`table`] sets.
    list_header_height -> Option<Pixels>;
    /// For `DataTable::bordered` (gpui-component 1.2.0
    /// `src/table/data_table.rs`), on unless the caller turns it off:
    /// whether `list.container(NONE).stroke` states a line. Without it the
    /// `DataTable` draws no line, and its corners and its header's are
    /// square, as [`list`] gives a `List` or a `Tree` none the theme does
    /// not state. With it the line is gpui-component's, 1 px in
    /// `Theme::border` round `Theme::radius`, neither of which a caller can
    /// change; [`widgets::ViewFrame`](crate::widgets::ViewFrame) draws the
    /// theme's own line round a table, which then takes none.
    data_table_bordered -> bool;
    /// `Icon::with_size` for toolbar icons:
    /// `toolbar.button_icon(NONE).size`; gpui-component's own default,
    /// `Size::Medium`, where the theme leaves it unstated.
    icon_size_toolbar -> Size;
    /// `Icon::with_size` for small icons (`icons.sizes.small`).
    icon_size_small -> Size;
    /// `Icon::with_size` for large icons (`icons.sizes.large`).
    icon_size_large -> Size;
    /// `Icon::with_size` for dialog icons (`icons.sizes.dialog`).
    icon_size_dialog -> Size;
    /// `Icon::with_size` for panel icons (`icons.sizes.panel`).
    icon_size_panel -> Size;
    /// The strip a vertical scrollbar needs beside the content it scrolls:
    /// the platform's groove width as right padding where its scrollbars are
    /// not overlays (`scrollbar.overlay_mode` false), and nothing where they
    /// are.
    ///
    /// gpui-component overlays its scrollbar on the scroll area whatever the
    /// platform does — `Scrollable` "renders the original element as the
    /// scroll area and overlays scrollbars" (`src/scroll/scrollable.rs`) —
    /// and gpui-base draws the vertical track flush with that area's right
    /// edge, at the track width this connector installed for it (gpui-base
    /// `src/scrollbar.rs:1591-1621`). Where the scrollbars are not overlays,
    /// [`apply`](super::apply) also asks for an always-visible bar, so a
    /// content element that fills the scroll area runs underneath it; where
    /// the theme states no track fill as well, that content shows through the
    /// bar, a row's hover fill and text or cells that reach the edge among
    /// it; the gutter keeps it clear of the bar. The width is read back from
    /// [`super::base_layer::scrollbar_geometry`], the one that was written
    /// onto gpui-base, so the two cannot drift apart.
    ///
    /// Apply it to the element the container scrolls, not around the
    /// container: `overflow_y_scrollbar` keeps the caller's own element as the
    /// scroll content (`src/scroll/scrollable.rs`, `Scrollable::render`), so
    /// padding on it is padding inside the scrolled box and the bar lands
    /// beside it.
    scrollbar_gutter -> StyleRefinement;
    /// For `Dialog::max_w` (`src/dialog/dialog.rs:613`):
    /// `dialog.panel.max_size[0]`, or `None` where the theme states no
    /// maximum width, and the dialog keeps gpui-component's own.
    dialog_max_width -> Option<Pixels>;
    /// An `Input`'s height rule alone: the line height and height [`input`]
    /// sets, from `input.field(NONE).min_size[1]`, and nothing else of its
    /// refinement.
    ///
    /// A single-line `Input` takes it through `StyledExt::refine_style`, the
    /// caller's style, which `Input` refines its root with last
    /// (`src/input/input.rs:992`). Above a text scale of 1 the rule's height
    /// is automatic, so the field then grows around its own drawn text and
    /// padding -- upstream's, unless the caller also gives it the platform's.
    input_height -> StyleRefinement;
    /// The fill and label colour of a disabled `Button`:
    /// `button.body(DISABLED).fill` and `button.label(DISABLED).color`, the
    /// whole button faded by `button.disabled_opacity`
    /// (docs/platform-facts.md §2.1.6: the data makes the mechanism the
    /// platform does not use an identity), the label with an opaque fill as
    /// one ([`input_fill`]); and the border colour
    /// `button.body(DISABLED).stroke.color` where a rule states it for
    /// `DISABLED`, else unset, so [`button`]'s border at rest, which upstream
    /// replays over its disabled style, stands (0.8.0 spec §10, rule 0). Apply it
    /// after [`button`], to a Button built disabled, only.
    ///
    /// Colour, not geometry, carried because no `ThemeColor` field reaches
    /// it: upstream paints a disabled button in its variant's own fill, text
    /// and border at half strength (gpui-component 1.2.0
    /// `src/button/button.rs`, `ButtonVariant::disabled`), a literal of its
    /// own. Its disabled style replays the caller's refinement over its
    /// own, so the refinement's colours win there -- and at rest
    /// too, which is why an enabled Button must not take it. A border
    /// [`button`] gives no colour, its stroke at rest being one gpui cannot
    /// draw as a single line, is upstream's halved one, which
    /// `button.disabled_opacity` then fades again; every preset gives one.
    button_disabled -> StyleRefinement;
    /// The fill, text colour and pen of a toolbar Button that is on
    /// (`Button::selected(true)`), over
    /// [`variants::toolbar_button`](super::variants::toolbar_button):
    /// `toolbar.button(CHECKED).fill` where a rule states it for `CHECKED`,
    /// else gpui-component's own selected ghost's, `secondary_active`
    /// (gpui-component 0.10.0 `button/button.rs:1346`), as [`apply`](super::apply)
    /// installs it; lettered, under a stated checked fill,
    /// `toolbar.button_label(CHECKED).color`, else `button.label(CHECKED).color`,
    /// each where a rule states it for `CHECKED`, else the variant's own
    /// foreground: never another state's (0.8.0 spec §10, rule 0a). The pen is
    /// `toolbar.button(CHECKED).stroke.color` where a rule states it, at
    /// [`toolbar_button_rest`]'s width. A selected Button takes no hover or
    /// press style (gpui-component 0.10.0 `src/button/button.rs:733`,
    /// `:758`), so the pen stays under the pointer and pressed. Apply it
    /// after [`toolbar_button_rest`], to a selected toolbar Button only:
    /// upstream replays the refinement at rest too.
    toolbar_button_checked -> StyleRefinement;
    /// The rest look of a dialog's default Button where the theme gives it
    /// one of its own: `button.body(DEFAULT).fill` where a rule states it for
    /// `DEFAULT`, and a border in `button.body(DEFAULT).stroke.color` where a
    /// rule states it, else `button.body(NONE).stroke.color`
    /// (docs/platform-facts.md §2.3). `None` where the theme states no fill:
    /// the default button is then the primary one, `.primary()`. Apply it
    /// after [`button`], which sets the border's width, over
    /// [`variants::default_button`](super::variants::default_button):
    /// upstream applies the refinement at rest, under the variant's hover and
    /// press styles. An enabled Button only: a disabled one takes
    /// [`button_disabled`] instead, since upstream replays a refinement in the
    /// disabled state too.
    default_button_rest -> Option<StyleRefinement>;
    /// The text colour of a selected `ListItem` (`ListItem::selected(true)`):
    /// `list.item_label(SELECTED).color`. Apply it after [`list_item`], to a
    /// selected row only.
    ///
    /// Colour, not geometry, carried because no `ThemeColor` field reaches
    /// it: upstream marks a selected row by its fill alone, `list_active` (or
    /// `accent`), painted after the refinement
    /// (`src/list/list_item.rs:270-277`), and leaves its text the
    /// `foreground` it set before the refinement (`:217` → `:221`) -- or
    /// [`list_item`]'s `list.item_label(NONE).color` -- which a platform that
    /// letters its selected rows in a colour of their own (Breeze's white on
    /// its accent) does not. A row that is not selectable is muted after the
    /// refinement (`:247-249`), so its colour still wins.
    ///
    /// The fill is `list_active` only while gpui-component's
    /// `Theme::list.active_highlight` is true (gpui-component 0.9.1
    /// `list_item.rs:258-259`), its default (gpui-base 0.9.1
    /// `list_settings.rs:15`), which this connector leaves alone. An
    /// application that turns it off gets `accent`, lettered
    /// `accent_foreground`, both set by upstream after the refinement (0.9.1
    /// `:260-262`), so this builder's colour does not reach that row. Apply
    /// it only while `active_highlight` is on.
    list_item_selected -> StyleRefinement;
    /// `Link` (`src/link.rs:75-99`): whether `link.label(NONE)` is
    /// underlined, its decoration an underline or none, stated (another
    /// decoration is not mapped), and its font: its family, size, weight and
    /// style.
    ///
    /// Upstream underlines a link at rest (`text_decoration_1`,
    /// `link.rs:83-84`) before the caller's refinement (`:99`). Where the
    /// platform draws its links without an underline, the refinement sets
    /// the underline's thickness to zero, so none is painted; where it
    /// underlines them, upstream's underline stands. The underline's colour,
    /// and the one upstream adds on hover and press (`:86-96`), are
    /// upstream's: the model states neither. The text colour is
    /// `ThemeColor::link`. The fill is `link.container(NONE).fill`: upstream
    /// paints none (`link.rs:79-99`), so it displaces nothing.
    link -> StyleRefinement;
    /// Space between adjacent widgets, `layout.widget_gap`.
    ///
    /// The four layout metrics have no receiver to map them into:
    /// gpui-component's `Theme::spacing_tokens()` returns
    /// `SpacingTokens::default()` with no field behind it (gpui-component
    /// `theme/mod.rs:650-652`), so its readers get that default whatever a
    /// theme says: a `Dialog`'s viewport margin (gpui-component
    /// `dialog/dialog.rs:762`), a `GridLayout`'s gap (gpui-component
    /// `grid_layout.rs:65`) and, through `Theme::semantic_tokens`, a
    /// `Questionnaire`'s metrics (gpui-component
    /// `questionnaire/components.rs:88-89`, `:1242`). `None` means the
    /// platform specifies nothing (platform-facts §2.20).
    widget_gap -> Option<Pixels>;
    /// Padding inside containers, `layout.container_margin`, as
    /// [`widget_gap`] is read.
    container_margin -> Option<Pixels>;
    /// Padding inside the main window, `layout.window_margin`, as
    /// [`widget_gap`] is read.
    window_margin -> Option<Pixels>;
    /// Space between major content sections, `layout.section_gap`, as
    /// [`widget_gap`] is read.
    section_gap -> Option<Pixels>;
    /// `Calendar` (time/calendar.rs, `RenderOnce for Calendar`, which refines
    /// the caller's style last): `calendar.container`'s stated fill, line,
    /// corners, shadows and padding sides, a calendar's box on a page. What
    /// it leaves unstated stays the Calendar's own, and a calendar a date
    /// field opens lies in the popup's panel instead
    /// ([`widgets::DateField`](crate::widgets::DateField)).
    calendar -> StyleRefinement;
}

/// What [`group_box`] gives a `GroupBox`, part by part.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct GroupBoxStyles {
    /// The box itself: the frame, and no space of the box's own between the
    /// title and the content where the theme states theirs; that alone where
    /// the title stands above the frame.
    pub root: StyleRefinement,
    /// The title, for `GroupBox::title_style`.
    pub title: StyleRefinement,
    /// The content under a title, for `GroupBox::content_style`: at its top
    /// the theme's distance from the title. Under one above the frame it is
    /// the frame too, with the container's padding at its top.
    pub content: StyleRefinement,
    /// The content of a box without a title, for `GroupBox::content_style`:
    /// the container's padding on every side, and the frame where a title
    /// stands above it.
    pub content_untitled: StyleRefinement,
}

/// A `Tag` that tells a status of `kind`: `badge.container`'s stated fill,
/// line, corners, shadows, padding sides, least size and most height of the
/// kind, and `badge.label`'s font, line and colour, as [`widgets::Badge`](crate::widgets::Badge) draws
/// one; empty where the theme leaves the badge unstated.
pub fn status_tag(r: &ResolvedTheme, kind: StatusKind) -> Mapped<StyleRefinement> {
    builders::status_tag(r, kind)
}

/// A `TitleBar` of a window that is not the active one: gpui-component's
/// gradient drawn from the title bar's fill, `window.title_bar(normal).fill`,
/// of `inactive`, the theme `r` resolved for an inactive window
/// (`ThemeContext::window_active` false), over the window's fill of `r`,
/// `window.frame(normal).fill`, and the inactive title's colour and frame
/// line. While gpui's `Window::is_window_active` is false (gpui
/// `src/window.rs:3663`; gpui redraws the window when that changes,
/// `:2519-2536`), refine the bar with [`title_bar`] of `inactive`, not of
/// `r`, which gives it the inactive title's font, colour and height and,
/// under KWin's decoration, the inactive fill flat, and then with this, so
/// that no value of the active window lies under the inactive bar. 0.8.2's
/// order, [`title_bar`] of `r` and then this, draws the same colours, as
/// this sets the fill, the title's colour and the line itself,
/// gpui-component's own where `inactive` leaves one unstated.
///
/// The bar's foot is the line gpui-component draws in `title_bar_border`
/// (`src/title_bar.rs:525-526`): this gives it the bottom line of
/// `inactive`'s `window.title_bar(normal)`, transparent where it states
/// none is drawn (kde-breeze, kde-more.md K914), else its
/// `window.frame(normal)` line, gpui-component's own `window_border` where
/// `inactive` states none gpui draws in one colour. The client frame
/// gpui-component's `Root` draws round a client-decorated window
/// (`WindowBorder`, `src/window_border.rs`) reads the installed
/// `window_border`, which knows no window's activation, so an inactive
/// window's frame keeps the installed theme's line.
///
/// Colour, carried because neither `TitleBar` nor `ThemeColor` knows of a
/// window's activation: upstream paints every bar the same, a gradient from
/// `title_bar` mixed with `background` down to `title_bar`
/// (`src/title_bar.rs:27-42`, painted at `:527-530` and refined at `:534`).
/// The refinement's fill is that gradient drawn from the inactive fill in
/// place of `title_bar`, over the window's fill as `background`, so an
/// inactive bar has the active one's shape, and a theme whose inactive pair
/// is the active one draws the same bar in both states. Where `inactive`
/// states KWin's decoration (`window.window_icon_rule` `KWinDecoration`) the
/// fill is the inactive fill flat, as [`title_bar`] of `inactive` fills it,
/// as it fills the active one (kde-more.md K1037). Where `inactive` leaves
/// the fill unstated, a scheme colour the reader could not read, it sets
/// gpui-component's own gradient, from the `title_bar` and `background`
/// tokens the connector installs from `r`, under either rule; where it
/// leaves the title's colour unstated, the installed `foreground`, `r`'s
/// `colors.window.foreground`. [`title_bar_inactive_unmapped`] names each
/// half of the inactive bar the theme leaves so, and each other half is
/// drawn as stated. A separate builder, not a parameter of [`title_bar`], as
/// [`button_disabled`] and [`button_checked`] are for a Button's states:
/// [`title_bar`]'s signature stays, and an active bar takes nothing more.
pub fn title_bar_inactive(r: &ResolvedTheme, inactive: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::title_bar_inactive(r, inactive)
}

/// `Sidebar` (sidebar/mod.rs, `Styled for Sidebar`) in a window
/// `window_width` wide (`Window::viewport_size`, less the shadow a window
/// draws itself, gpui-component's `window_paddings`): its width, `sidebar.width`,
/// a fixed one or the theme's part of the window's within its bounds, in
/// logical pixels, the one unit it unfolds to with an animation
/// (`sidebar_expanded_width`); empty where the theme states none. Its fill,
/// text and the line on the edge towards the content come through the
/// theme's tokens; its items' sizes are fixed inside it, and
/// [`widgets::Sidebar`](crate::widgets::Sidebar) draws the theme's.
pub fn sidebar(r: &ResolvedTheme, window_width: Pixels) -> Mapped<StyleRefinement> {
    builders::sidebar(r, window_width)
}

/// The homes of `r`'s title bar the theme leaves unstated, where the
/// reader could not read a scheme colour (core's
/// `OsColors::kde_title_bar_unread`, `kde_title_text_unread`):
/// `window.title_bar(normal).fill`, the bar's fill, which [`title_bar`]
/// and the installed `ThemeColor::title_bar` then leave gpui-component's;
/// `window.title(normal).color`, the title's colour, which [`title_bar`]
/// leaves gpui-component's; `window.title_bar(normal).stroke.color`, the
/// bar's own bottom line, where it is stated in gradients alone; and
/// `window.frame(normal).stroke.color`, the window's frame line, which the
/// installed `window_border`, and `title_bar_border` where the bar states no
/// line of its own, then leave gpui-component's (a per-side line gpui cannot
/// draw in one colour too). No colour stands in for any of them. Empty
/// where the theme states all of them.
#[must_use]
pub fn title_bar_unmapped(r: &ResolvedTheme) -> Vec<Unmapped> {
    builders::title_bar_unmapped(r)
}

/// The homes of the title bar of `inactive`, the theme resolved for an
/// inactive window, that it leaves unstated, at the inactive keys:
/// `window.title_bar(normal).fill, inactive`,
/// `window.title(normal).color, inactive` and, for the line along the bar's
/// foot, `window.frame(normal).stroke.color, inactive`, where the bar states
/// no line of its own (a line gpui cannot draw in one colour too), or
/// `window.title_bar(normal).stroke.color, inactive`, where its own is
/// stated in gradients alone. An inactive window's
/// bar, built by [`title_bar`] of `inactive` and [`title_bar_inactive`],
/// keeps gpui-component's own there, never the active window's value, and
/// draws the others as `inactive` states them. Empty where `inactive`
/// states all three.
#[must_use]
pub fn title_bar_inactive_unmapped(inactive: &ResolvedTheme) -> Vec<Unmapped> {
    builders::title_bar_inactive_unmapped(inactive)
}

/// The fill and label colour of a toggle Button that is on
/// (`selected(true)`): filled with `button.body(CHECKED).fill` and
/// lettered in `button.label(CHECKED).color`, each where a rule states it
/// for `CHECKED`, else unset, so gpui-component's own selected fill and
/// label stand (gpui-component 0.10.0 `button/button.rs`,
/// `ButtonVariant::selected`). Where 0.7.2's builder stands in for an
/// unstated checked pair with the pressed one, this takes no other state's
/// value: which state looks like which is the theme's to state (0.8.0 spec §10,
/// rule 0a). Its border colour is `button.body(CHECKED).stroke.color` where
/// a rule states it for `CHECKED`, at [`button`]'s width, else unset; where
/// that stroke's stated width is another, `button.body(CHECKED).stroke.width`
/// is not mapped (0.8.0 spec §10, rule 4), and the checked fill and label go with
/// it. Upstream replays the refinement over its selected style.
///
/// Colour, not geometry, carried because no `ThemeColor` field reaches it:
/// upstream fills a selected Default button with its `button_active` token
/// and letters it in `button_foreground` (`src/button/button.rs`,
/// `ButtonVariant::selected`), and replays the caller's refinement over that
/// state, so the refinement's colours win. Apply it after [`button`], to a
/// selected Button only.
pub fn button_checked(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::button_checked(r)
}

/// The look of a gpui-component `Toggle` that is on (`checked(true)`),
/// enabled or `disabled`: the theme's checked push button's.
///
/// Enabled it is [`button_checked`]'s refinement. Disabled it is
/// `button.body(DISABLED|CHECKED).fill`, `button.label(DISABLED|CHECKED).color`
/// and that body's line colour: each as the theme states it where it is
/// another than enabled and at rest, else once at `button.disabled_opacity`,
/// a label on an opaque fill faded with it as one over
/// `colors.window.background`. Where the theme states no checked fill, label
/// or line, it is unset and gpui-component's own stands.
///
/// gpui-component fills a toggle that is on with its `accent` token, its
/// menus' highlight, and lays the caller's refinement over its on and its
/// disabled look (`src/button/toggle.rs`, `RenderOnce for Toggle`), so these
/// colours win. Apply it after [`toggle`], to a checked Toggle only. The line
/// colour shows on an outlined Toggle, at gpui-component's own width; a
/// `Ghost` one draws no line. A Toggle that is off hovers in `accent`
/// whatever the caller gives it.
pub fn toggle_checked(r: &ResolvedTheme, disabled: bool) -> Mapped<StyleRefinement> {
    toggles::toggle_checked(r, disabled)
}

/// The look of the `Toggle` that is on in a segmented, outlined
/// `ToggleGroup`: the theme's selected segment's,
/// `segmented_control.segment(SELECTED).fill`,
/// `segmented_control.label(SELECTED).color` and that segment's line. `at`
/// is where the toggle stands ([`segment_position`](super::segment_position))
/// and `DISABLED` where it is disabled, which is dimmed as
/// [`toggle_checked`]'s; of its state nothing else is read.
///
/// The line is set, at its width, where the theme states the segment one and
/// the track none, as `widgets::SegmentedControl` draws it; elsewhere the
/// group's own edges stay. gpui-component gives each toggle but the first no
/// leading edge, so such a toggle reaches over the trailing edge of the one
/// before it, right to left on the right.
///
/// Apply it after [`toggle`], to a checked Toggle only. It carries no
/// corners, shadow or Windows' indicator line: `widgets::SegmentedControl`
/// draws the theme's whole segmented control.
pub fn toggle_segment_checked(r: &ResolvedTheme, at: StyleQuery) -> Mapped<StyleRefinement> {
    toggles::toggle_segment_checked(r, at)
}

/// The rest state of a toolbar `Button` built on
/// [`variants::toolbar_button`](super::variants::toolbar_button): where a
/// rule states the toolbar's hovered outline,
/// `toolbar.button(HOVER).stroke.color`, a transparent fill and a
/// transparent border of `button.body(NONE).stroke.width`, each stated side
/// of `button.body(NONE)`'s padding less that width, floored at 0; then the
/// toolbar button's capsule at rest, `toolbar.button(NONE)`'s fill and
/// corners, each where stated (0.8.0 spec §10, rule 0), the fill over the
/// outline's transparent one; the frame at least the width and height
/// `toolbar.button(NONE).min_size` states, the Button's own where it states
/// none (gnome-black-box.md GN-51: under adwaita an image button 34 x 34);
/// and `toolbar.button(NONE).margin` round the
/// frame, each stated side, so the button's box is its frame and that
/// margin, as Qt counts a tool button's margin in its size (kde-more.md
/// K149: under kde-breeze 1 a side). A side the theme leaves unstated is not
/// set, so a margin the caller gave the Button stands there. gpui lays the
/// margin outside the Button's own box, so a press there does not reach it
/// (README Limits). Upstream replays the refinement over the
/// selected and disabled styles, and its hover and press styles lie over it
/// (gpui-component 0.10.0 `button/button.rs`, `RenderOnce for Button`).
/// Apply it after the tool box, before [`toolbar_button_checked`] and
/// [`toolbar_button_disabled`].
///
/// Where the theme states the outline, the variant's colour is the edge
/// colour, which upstream draws as the border in every state and mixes
/// toward transparent into the fill at rest (gpui-component 0.10.0
/// `src/button/button.rs:1044`), with no border width for a custom variant
/// (`:727-732`): this hides both at rest and gives the edge its width. gpui
/// lays the border out, so the padding is reduced by it and the button keeps
/// its size. It assumes the caller pads the button with `button.body(NONE)`'s
/// padding, as [`button`] and the showcase's tool buttons do: on a button
/// padded otherwise it replaces the padding of each stated side with that
/// side less the width. A side the theme leaves unstated is not set, and the
/// border makes the button that much wider there.
pub fn toolbar_button_rest(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::toolbar_button_rest(r)
}

/// The fill of an `Input` root (gpui-component 1.2.0 `src/input/input.rs`,
/// `Input::render`), for a field built with `disabled`:
/// `input.field(NONE).fill`, or disabled `input.field(DISABLED).fill` where
/// a rule states it for `DISABLED`, else the fill at rest, the line in
/// `input.field(DISABLED).stroke.color` and the text in
/// `input.text(DISABLED).color`, the field faded by
/// `input.disabled_opacity`. Apply it after [`input`]. An enabled
/// `InputGroup`'s frame takes it too, which upstream fills in a dark theme
/// alone (`src/input/group.rs`, `GroupAppearance::new`); a disabled one lays
/// upstream's own over the caller's.
///
/// Colour, not geometry, and carried for the reason the builders that carry a
/// text colour carry it (module doc): no `ThemeColor` field maps to it.
/// Upstream fills an enabled field with `Theme::input_background`, which is
/// the window's `background` in a light theme and `input` mixed with
/// transparent in a dark one (`theme/mod.rs`), and a disabled one with the
/// same at half opacity; the `input` token is the field's border, so neither
/// fill can be the platform's. The fill is painted before
/// the caller's refinement, so the refinement's wins -- in either state,
/// which is why the caller passes the state the field is built with: a field
/// refined with the enabled fill would lose its disabled look. Disabled, the
/// field is also faded by `input.disabled_opacity`: a platform dims by its
/// disabled colours or by that opacity, and its data makes the other an
/// identity (docs/platform-facts.md §2.1.6), so a platform that states no
/// disabled fill gets the enabled fill, faded.
///
/// The disabled line is carried because upstream halves the `input` token's
/// alpha itself, before the refinement: under a platform that dims by the
/// opacity its line would be faded twice. Where the theme states no line gpui
/// can draw it is the `input` token's own colour, whole.
///
/// The disabled text colour replaces [`input`]'s `input.text(NONE).color` on
/// the root, whose colour gpui-base paints the field's text in; it feeds
/// gpui-base's dim rather than replacing it, since the editor halves the
/// alpha of a disabled field's text whatever its colour (gpui-base
/// `input/base/element.rs:4559-4560`), and `input.disabled_opacity` fades it
/// with the rest of the field, as one with it where that fades an opaque
/// fill: gpui fades each colour by itself, so the text is then the opaque one
/// that shows, over `colors.window.background`, at the inverse of the opacity.
pub fn input_fill(r: &ResolvedTheme, disabled: bool) -> Mapped<StyleRefinement> {
    builders::input_fill(r, disabled)
}

/// The fill of a `Select` or `Combobox` trigger (gpui-component 1.2.0
/// `src/select.rs` and `src/combobox.rs`, before each refines its trigger),
/// for a trigger built with `disabled`: `combo_box.field(NONE).fill`, or
/// disabled `combo_box.field(DISABLED).fill` where a rule states it for
/// `DISABLED` (the enabled fill where none does) and the text in
/// `combo_box.label(DISABLED).color`, faded by `combo_box.disabled_opacity`,
/// with an opaque fill as one ([`input_fill`]).
/// Apply it after [`select`] or [`combobox`]; `widgets::DropDown` draws its own.
///
/// Colour, carried for the reason [`input_fill`] is: upstream fills a
/// trigger, enabled or not, with `Theme::input_background`, and no
/// `ThemeColor` field maps to the platform's combo box fill. Disabled, the
/// fade replaces upstream's `opacity(0.5)` on the trigger, set before the
/// refinement: a platform dims by its disabled colours or by that opacity,
/// and its data makes the other an identity (docs/platform-facts.md §2.1.6).
/// Upstream fades nothing but by that opacity, so the trigger's line, in the
/// `input` token, is faded once without a colour of its own here.
///
/// The disabled text colour reaches the selected text of both, whose title
/// elements set none. It does not reach the placeholder or the caret, which
/// are `muted_foreground` on elements of their own.
pub fn combo_box_fill(r: &ResolvedTheme, disabled: bool) -> Mapped<StyleRefinement> {
    builders::combo_box_fill(r, disabled)
}

/// The rest state of a flat `Button` built on
/// [`crate::variants::ghost_button`](super::variants::ghost_button), a 0.8.0
/// builder with no 0.7.2 one, whose ghost has no outline: where a rule
/// states the flat button's hovered outline,
/// `button.body(HOVER; variant=Flat).stroke.color`, a transparent fill and a
/// transparent border of that hovered stroke's width, each stated side of
/// `button.body(NONE)`'s padding less that width, floored at 0; nothing
/// where none does. As [`toolbar_button_rest`] for the
/// toolbar's outline: upstream draws the variant's colour as the border in
/// every state and mixes it into the fill at rest, with no border width for
/// a custom variant, so this hides both at rest and lays the border out, the
/// Button keeping the size [`button`], which it is refined after, gives it.
pub fn ghost_button_rest(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::ghost_button_rest(r)
}

/// [`ghost_button_rest`] for a flat `Button` that keeps the padding the
/// toolkit gives it, a 0.8.0 builder with no 0.7.2 one: where a rule states
/// `button.body(HOVER; variant=Flat).stroke.color`, a transparent fill and a
/// transparent border of that hovered stroke's width, and no padding side;
/// nothing where none does. For a Button the theme states no padding of,
/// which [`button`] does not refine (a small Button, a button an input group
/// sizes): upstream's own padding stays (0.8.0 spec §10, rule 0), and the border
/// lies around it.
pub fn ghost_button_rest_own_padding(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::ghost_button_rest_own_padding(r)
}

/// A flat `Button` that is on (`selected(true)`), a 0.8.0 builder with no
/// 0.7.2 one, after its box: where a rule states the checked flat body's
/// stroke, `button.body(CHECKED; variant=Flat).stroke`, a border of that
/// width in that colour, each stated side of `button.body(NONE)`'s padding
/// less the width, floored at 0, and no fill; nothing where none does.
/// Upstream lays out a border width only for the Default and outline
/// variants and replays the refinement over its selected style
/// (gpui-component 0.10.0 `button/button.rs:727-732`, `:836-842`), so this
/// gives the selected ghost its edge and keeps its size. A selected Button
/// takes no hover or press style, so the edge stays under the pointer and
/// pressed (the crate's README, *Limits*).
pub fn ghost_button_checked(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::ghost_button_checked(r)
}

/// The disabled state of a toolbar `Button` built on
/// [`crate::variants::toolbar_button`](super::variants::toolbar_button), a
/// 0.8.0 builder with no 0.7.2 one, applied after [`toolbar_button_rest`]:
/// `toolbar.button(DISABLED)`'s fill and corners, each where a rule states
/// it for the state; nothing where none does, and the rest refinement, which
/// upstream replays over the disabled style, stands. The text colour
/// `toolbar.button_label(DISABLED).color` where a rule states it for the
/// state, which an untinted `Icon` takes too; else the disabled style's own.
/// A disabled Button only.
pub fn toolbar_button_disabled(r: &ResolvedTheme) -> Mapped<StyleRefinement> {
    builders::toolbar_button_disabled(r)
}

/// The colour of a toolbar Button's icon in `state`, a 0.8.0 builder with no
/// 0.7.2 one: `toolbar.button_icon(NONE).color` at rest where stated,
/// `toolbar.button_icon(state).color` in another state where a rule states
/// it for the state; `None` where neither, and the icon keeps the Button's
/// text colour. Give it to the `Icon` (`Styled::text_color`) of a Button
/// built in `state`: an `Icon` takes one colour, so it stays under the
/// pointer and pressed (the crate's README, *Limits*).
pub fn toolbar_button_icon_color(r: &ResolvedTheme, state: WidgetState) -> Option<Hsla> {
    builders::toolbar_button_icon_color(r, state)
}

/// [`toolbar_button_icon_color`] of a flat `Button` built on
/// [`crate::variants::ghost_button`](super::variants::ghost_button), a 0.8.0
/// builder with no 0.7.2 one: `button.icon(NONE; variant=Flat).color` at
/// rest where stated, `button.icon(state; variant=Flat).color` in another
/// state where a rule states it for the state; `None` where neither, and the
/// icon keeps the Button's text colour. Give it to the `Icon`
/// (`Styled::text_color`) of a Button built in `state`, `CHECKED` for one
/// that is on (`selected(true)`): an `Icon` takes one colour, so it stays
/// under the pointer and pressed (the crate's README, *Limits*).
pub fn ghost_button_icon_color(r: &ResolvedTheme, state: WidgetState) -> Option<Hsla> {
    builders::ghost_button_icon_color(r, state)
}

#[cfg(test)]
mod tests {
    use native_theme::{Preset, Theme, ThemeContext};

    use super::*;

    /// A checked toolbar button on each macOS preset is filled with the
    /// checked fill the preset states, `toolbar.button(CHECKED).fill`, the
    /// toolbar-bezel button's as an on toggle: macos-monterey #dfdfdf /
    /// #414141, macos-tahoe the accent, #007aff (os-probe run 45634379188,
    /// toolbar states sheet, `*.normal.toolbar_toggle_on` `fill`),
    /// macos-golden-gate the same (MAC-57.20), not with gpui-component's own
    /// selected ghost's.
    #[test]
    fn a_checked_macos_toolbar_button_takes_the_stated_checked_fill() {
        use gpui::Styled as _;
        use native_theme::{Color, WidgetState};
        for (preset, light, dark) in [
            (Preset::MacosMonterey, 0xdfdfdf_u32, 0x414141_u32),
            (Preset::MacosTahoe, 0x007aff, 0x007aff),
            (Preset::MacosGoldenGate, 0x007aff, 0x007aff),
        ] {
            for (ctx, rgb) in [(ThemeContext::light(), light), (ThemeContext::dark(), dark)] {
                let r = Theme::preset(preset).resolve(&ctx);
                let [_, red, green, blue] = rgb.to_be_bytes();
                let want = super::super::hsla(Color::from_srgb8(red, green, blue, u8::MAX));
                assert_eq!(
                    super::super::state_fill_of(
                        &r.toolbar.button(WidgetState::CHECKED),
                        "toolbar.button(CHECKED).fill"
                    ),
                    Ok(Some(want)),
                    "{preset:?} {:?}",
                    ctx.scheme
                );
                assert_eq!(
                    toolbar_button_checked(&r).map(|c| c.background),
                    Ok(StyleRefinement::default().bg(want).background),
                    "{preset:?} {:?}",
                    ctx.scheme
                );
            }
        }
    }

    /// A checked toolbar button on each macOS preset is lettered in the
    /// toolbar's checked label the preset states,
    /// `toolbar.button_label(CHECKED).color`, the toolbar-bezel button's as an
    /// on toggle: macos-monterey #424242 / #ececec, macos-tahoe #ffffff
    /// (os-probe run 45634379188, toolbar states sheet,
    /// `*.normal.toolbar_toggle_on` `label`), macos-golden-gate the same
    /// (MAC-57.20), not in the push button's pressed label (0.8.0 spec §10,
    /// rule 0a).
    #[test]
    fn a_checked_macos_toolbar_button_takes_the_stated_checked_label() {
        use native_theme::Color;
        for (preset, light, dark) in [
            (Preset::MacosMonterey, 0x424242_u32, 0xececec_u32),
            (Preset::MacosTahoe, 0xffffff, 0xffffff),
            (Preset::MacosGoldenGate, 0xffffff, 0xffffff),
        ] {
            for (ctx, rgb) in [(ThemeContext::light(), light), (ThemeContext::dark(), dark)] {
                let r = Theme::preset(preset).resolve(&ctx);
                let [_, red, green, blue] = rgb.to_be_bytes();
                let want = super::super::hsla(Color::from_srgb8(red, green, blue, u8::MAX));
                assert_eq!(
                    toolbar_button_checked(&r).map(|c| c.text.color),
                    Ok(Some(want)),
                    "{preset:?} {:?}",
                    ctx.scheme
                );
            }
        }
    }

    /// kde-breeze's checked flat button is edged in the pen its preset states
    /// for it, `button.body(CHECKED; variant=Flat).stroke` (Breeze's plain
    /// button pen, not the hovered Highlight one), at that stroke's width,
    /// with no fill over the selected style's.
    #[test]
    fn a_checked_flat_button_takes_the_stated_checked_outline() {
        use gpui::{AbsoluteLength, px};
        use native_theme::ButtonQuery;
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let flat = |state| r.button.body(ButtonQuery::flat().state(state));
            let checked = flat(WidgetState::CHECKED);
            let pen = super::super::state_stroke_color_of(&checked);
            let width = super::super::stroke_width_of(&checked);
            assert!(
                pen.is_some()
                    && width.is_some_and(|w| w > 0.0)
                    && pen != super::super::state_stroke_color_of(&flat(WidgetState::HOVER)),
                "kde-breeze {:?} states no checked flat outline apart from the hovered one, \
                 so this proves nothing",
                ctx.scheme
            );
            let style = ghost_button_checked(&r);
            let w = width.map(|w| Some(AbsoluteLength::Pixels(px(w))));
            assert_eq!(
                style.as_ref().map(|s| (
                    s.border_color,
                    s.border_widths.top,
                    s.border_widths.left,
                    s.background.is_none()
                )),
                Ok((pen, w.flatten(), w.flatten(), true)),
                "kde-breeze {:?}",
                ctx.scheme
            );
        }
    }

    /// kde-breeze states the flat button's hovered outline: a flat Button
    /// that keeps its own padding is refined at rest as one padded by
    /// `button.body(NONE)` is, a transparent fill and a transparent border of
    /// the hovered stroke's width, but with no padding side.
    #[test]
    fn a_flat_button_keeping_its_padding_takes_the_rest_edge_alone() {
        use gpui::{AbsoluteLength, px};
        use native_theme::ButtonQuery;
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let hovered = r.button.body(ButtonQuery::flat().state(WidgetState::HOVER));
            let width = super::super::stroke_width_of(&hovered).filter(|w| *w > 0.0);
            let padded = ghost_button_rest(&r);
            assert!(
                super::super::state_stroke_color_of(&hovered).is_some()
                    && width.is_some()
                    && padded.as_ref().is_ok_and(|s| s.padding.left.is_some()),
                "kde-breeze {:?} states no flat hover outline or no push button padding, so \
                 this proves nothing",
                ctx.scheme
            );
            let Ok(mut expected) = padded else { return };
            expected.padding = StyleRefinement::default().padding;
            let own = ghost_button_rest_own_padding(&r);
            assert_eq!(own.as_ref(), Ok(&expected), "kde-breeze {:?}", ctx.scheme);
            let w = width.map(|w| AbsoluteLength::Pixels(px(w)));
            assert_eq!(
                own.map(|s| (s.border_widths.left, s.border_color, s.padding.left)),
                Ok((w, Some(Hsla::transparent_black()), None)),
                "kde-breeze {:?}",
                ctx.scheme
            );
        }
    }

    /// A disabled toolbar button is lettered in
    /// `toolbar.button_label(DISABLED).color` where a rule states it for
    /// `DISABLED`, which kde-breeze, material-3 and windows-11 do, in both
    /// schemes; on every preset that states none the refinement sets no text
    /// colour, and gpui-component's disabled one stands.
    #[test]
    fn a_disabled_toolbar_button_takes_the_disabled_label() {
        use native_theme::TextStated;
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let r = Theme::preset(preset).resolve(&ctx);
                let label = r.toolbar.button_label(WidgetState::DISABLED);
                let stated = label.from_state.contains(TextStated::COLOR);
                if matches!(
                    preset,
                    Preset::KdeBreeze | Preset::Material3 | Preset::Windows11
                ) {
                    assert!(stated, "{preset:?} {:?} states no label", ctx.scheme);
                }
                let want = stated.then(|| super::super::hsla(label.color));
                assert_eq!(
                    toolbar_button_disabled(&r).map(|s| s.text.color),
                    Ok(want),
                    "{preset:?} {:?}",
                    ctx.scheme
                );
            }
        }
    }

    /// The macOS toolbar button's capsule at rest and disabled:
    /// macos-tahoe's rest fill #ffffff / #252525 and pill corners, its
    /// disabled fill the same capsule, macos-golden-gate's #f9f9f9 / #404040
    /// (MAC-57.17) the same; macos-monterey no fill at rest and
    /// disabled, stated so and drawn transparent, and 5 px corners (os-probe
    /// run 45634379188, toolbar states sheet, as the presets state them).
    #[test]
    fn a_macos_toolbar_button_takes_its_rest_and_disabled_capsule() {
        use gpui::{Styled as _, px};
        use native_theme::Color;
        let rgb = |rgb: u32| {
            let [_, red, green, blue] = rgb.to_be_bytes();
            super::super::hsla(Color::from_srgb8(red, green, blue, u8::MAX))
        };
        let tahoe_radius = StyleRefinement::default()
            .rounded(px(super::super::PILL_RADIUS))
            .corner_radii;
        let monterey_radius = StyleRefinement::default().rounded(px(5.0)).corner_radii;
        for (ctx, tahoe, golden_gate) in [
            (ThemeContext::light(), 0xffffff_u32, 0xf9f9f9_u32),
            (ThemeContext::dark(), 0x252525, 0x404040),
        ] {
            for (preset, capsule) in [
                (Preset::MacosTahoe, tahoe),
                (Preset::MacosGoldenGate, golden_gate),
            ] {
                let r = Theme::preset(preset).resolve(&ctx);
                let rest = toolbar_button_rest(&r);
                let want = StyleRefinement::default().bg(rgb(capsule)).background;
                assert_eq!(
                    rest.as_ref().map(|s| (&s.background, &s.corner_radii)),
                    Ok((&want, &tahoe_radius)),
                    "{preset:?} {:?}",
                    ctx.scheme
                );
                assert_eq!(
                    toolbar_button_disabled(&r).map(|s| s.background),
                    Ok(want),
                    "{preset:?} {:?}",
                    ctx.scheme
                );
            }
            let monterey = Theme::preset(Preset::MacosMonterey).resolve(&ctx);
            let rest = toolbar_button_rest(&monterey);
            let none = StyleRefinement::default()
                .bg(super::super::hsla(Color::TRANSPARENT))
                .background;
            assert_eq!(
                rest.as_ref().map(|s| (&s.background, &s.corner_radii)),
                Ok((&none, &monterey_radius)),
                "macos-monterey {:?}",
                ctx.scheme
            );
            assert_eq!(
                toolbar_button_disabled(&monterey).map(|s| s.background),
                Ok(none),
                "macos-monterey {:?}",
                ctx.scheme
            );
        }
    }

    /// A toolbar button's icon is tinted in the colour the macOS presets
    /// state at rest, the image-only button's glyph (os-probe run
    /// 45634379188, `controls-toolbar_states_sheet.toml`,
    /// `aqua.normal.toolbar_image` `ink`): macos-monterey #676767 / #aeaeae,
    /// macos-tahoe #4d4d4d / #e9e9e9; checked and disabled in the colour a
    /// rule states for the state (os-probe run 45663039135,
    /// `*.normal.toolbar_image_on`, `*.normal.toolbar_image_disabled`
    /// `icon`): macos-monterey #4b4b4b / #e3e3e3 checked, #afafaf / #565656
    /// disabled, macos-tahoe #ffffff checked, #bfbfbf / #666666 disabled;
    /// macos-golden-gate #000000 / #ffffff at rest, #ffffff checked, #adadad /
    /// #747474 disabled (MAC-57.19, MAC-57.20);
    /// on kde-breeze, which states no icon colour, it is not tinted, and
    /// keeps the Button's text colour.
    #[test]
    fn a_toolbar_buttons_icon_takes_the_stated_icon_colour() {
        use native_theme::Color;
        let rgb = |rgb: u32| {
            let [_, red, green, blue] = rgb.to_be_bytes();
            super::super::hsla(Color::from_srgb8(red, green, blue, u8::MAX))
        };
        for (preset, light, dark) in [
            (
                Preset::MacosMonterey,
                [0x676767_u32, 0x4b4b4b, 0xafafaf],
                [0xaeaeae_u32, 0xe3e3e3, 0x565656],
            ),
            (
                Preset::MacosTahoe,
                [0x4d4d4d, 0xffffff, 0xbfbfbf],
                [0xe9e9e9, 0xffffff, 0x666666],
            ),
            (
                Preset::MacosGoldenGate,
                [0x000000, 0xffffff, 0xadadad],
                [0xffffff, 0xffffff, 0x747474],
            ),
        ] {
            for (ctx, [rest, checked, disabled]) in
                [(ThemeContext::light(), light), (ThemeContext::dark(), dark)]
            {
                let r = Theme::preset(preset).resolve(&ctx);
                for (state, want) in [
                    (WidgetState::NONE, rest),
                    (WidgetState::CHECKED, checked),
                    (WidgetState::DISABLED, disabled),
                ] {
                    assert_eq!(
                        toolbar_button_icon_color(&r, state),
                        Some(rgb(want)),
                        "{preset:?} {:?} {state:?}",
                        ctx.scheme
                    );
                }
            }
        }
        let kde = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(toolbar_button_icon_color(&kde, WidgetState::NONE), None);
    }

    /// A flat button's icon is tinted in `button.icon(NONE; variant=Flat).color`
    /// at rest and in `button.icon(CHECKED; variant=Flat).color` while on,
    /// each where stated: kde-breeze states neither, and patched to state
    /// both, apart, each state takes its own. Patched at rest alone, the
    /// checked icon is not tinted in the rest colour: no rule states it for
    /// `CHECKED`, and it keeps the selected Button's text colour.
    #[test]
    fn a_flat_buttons_icon_takes_the_stated_icon_colour() {
        use native_theme::{ButtonRule, ButtonVariant, Color, IconPatch, ThemePatch};
        let kde = Theme::preset(Preset::KdeBreeze);
        let stock = kde.clone().resolve(&ThemeContext::light());
        for state in [WidgetState::NONE, WidgetState::CHECKED] {
            assert_eq!(ghost_button_icon_color(&stock, state), None, "{state:?}");
        }
        let (off, on) = (
            Color::new(0.0, 1.0, 0.0, 1.0),
            Color::new(1.0, 0.0, 1.0, 1.0),
        );
        let rule = |state: WidgetState, colour: Color| {
            ButtonRule::new()
                .variant(ButtonVariant::Flat)
                .states(state)
                .icon(IconPatch::new().color(colour))
        };
        let rest = ThemePatch::new().button(rule(WidgetState::NONE, off));
        let both = rest.clone().button(rule(WidgetState::CHECKED, on));
        let r = kde.clone().with_patch(both).resolve(&ThemeContext::light());
        assert_eq!(
            ghost_button_icon_color(&r, WidgetState::NONE),
            Some(super::super::hsla(off))
        );
        assert_eq!(
            ghost_button_icon_color(&r, WidgetState::CHECKED),
            Some(super::super::hsla(on))
        );
        let r = kde.with_patch(rest).resolve(&ThemeContext::light());
        assert_eq!(
            ghost_button_icon_color(&r, WidgetState::NONE),
            Some(super::super::hsla(off))
        );
        assert_eq!(ghost_button_icon_color(&r, WidgetState::CHECKED), None);
    }

    /// A checked push button on windows-11 is bordered in the checked
    /// outline the preset states, `button.body(CHECKED).stroke`,
    /// ToggleButtonBorderBrushChecked's three sides,
    /// ControlStrokeColorOnAccentDefault #14FFFFFF in both schemes, not in
    /// the rest outline the refinement of [`button`] leaves; a disabled one
    /// sets no border colour, since no rule states the disabled stroke
    /// outside high contrast, and under it the grey text
    /// (`ButtonBorderBrushDisabled`, SystemColorGrayTextColor).
    #[test]
    fn a_checked_or_disabled_windows_button_takes_the_stated_outline() -> Mapped<()> {
        use native_theme::{Color, Contrast, OsColors, Scheme, SystemOverrides, WidgetState};
        let on_accent = super::super::hsla(Color::from_srgb8(0xff, 0xff, 0xff, 0x14));
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::Windows11).resolve(&ctx);
            assert_ne!(
                super::super::stroke_color_of(&r.button.body(WidgetState::NONE)),
                Some(on_accent),
                "{:?}: the rest outline is the checked one, so this proves nothing",
                ctx.scheme
            );
            assert_eq!(
                button_checked(&r)?.border_color,
                Some(on_accent),
                "{:?}",
                ctx.scheme
            );
            assert_eq!(button_disabled(&r)?.border_color, None, "{:?}", ctx.scheme);
        }
        let gray = Color::from_srgb8(0, 0, 5, 0xff);
        let mut colors = OsColors::default();
        colors.disabled_text = Some(gray);
        let mut system = SystemOverrides::default();
        system.color_schemes = vec![((Scheme::Light, Contrast::High), colors)];
        let high = Theme::preset(Preset::Windows11)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light().with_contrast(Contrast::High));
        assert_eq!(
            button_disabled(&high)?.border_color,
            Some(super::super::hsla(gray))
        );
        Ok(())
    }

    /// A checked stroke whose stated width is not the rest stroke's, which
    /// gpui-component keeps for a selected Button, is reported not mapped at
    /// its home (0.8.0 spec §10, rule 4), not drawn at the rest width, and the
    /// checked fill and label the theme states go with it: windows-11
    /// patched with a checked stroke 3 px wide over its 1 px rest one.
    #[test]
    fn a_checked_stroke_of_another_width_is_not_mapped() -> Mapped<()> {
        use super::super::Unmapped;
        use native_theme::{ButtonRule, Color, PartPatch, Stroke, ThemePatch, WidgetState};
        const PATCHED_WIDTH: f32 = 3.0;
        let ctx = ThemeContext::light();
        let stock = Theme::preset(Preset::Windows11);
        let plain = stock.clone().resolve(&ctx);
        assert_ne!(
            super::super::stroke_width_of(&plain.button.body(WidgetState::NONE)),
            Some(PATCHED_WIDTH),
            "the rest stroke is the patched width, so this proves nothing"
        );
        button_checked(&plain)?;
        let patch = ThemePatch::new().button(ButtonRule::new().states(WidgetState::CHECKED).body(
            PartPatch::new().stroke(Stroke::uniform(
                PATCHED_WIDTH,
                Color::new(1.0, 0.0, 0.0, 1.0),
            )),
        ));
        let r = stock.with_patch(patch).resolve(&ctx);
        assert!(
            super::super::state_fill_of(
                &r.button.body(WidgetState::CHECKED),
                "button.body(CHECKED).fill"
            )?
            .is_some()
                && super::super::state_text_color_of(&r.button.label(WidgetState::CHECKED))
                    .is_some(),
            "windows-11 states no checked fill or label, so this proves nothing"
        );
        assert_eq!(
            button_checked(&r),
            Err(Unmapped("button.body(CHECKED).stroke.width"))
        );
        Ok(())
    }

    /// A checked button takes its own fill and label, not the pressed pair
    /// the preset states beside it (0.8.0 spec §10, rule 0a): macos-monterey
    /// in the dark scheme the colour under the default button's gradient,
    /// #1674da, lettered in white of alpha d8 (macos-rows.md MAC-50.9). Where
    /// no rule states them for `CHECKED`, the readers it asks give neither,
    /// so gpui-component's own selected look stands.
    #[test]
    fn a_checked_button_takes_its_own_pair_not_the_pressed_one() {
        use gpui::Styled as _;
        use native_theme::{Color, PartStated, TextStated, WidgetState};
        let r = Theme::preset(Preset::MacosMonterey).resolve(&ThemeContext::dark());
        let (mut body, mut label) = (
            r.button.body(WidgetState::CHECKED),
            r.button.label(WidgetState::CHECKED),
        );
        let fill = super::super::hsla(Color::from_srgb8(0x16, 0x74, 0xda, u8::MAX));
        let text = super::super::hsla(Color::from_srgb8(u8::MAX, u8::MAX, u8::MAX, 0xd8));
        let pressed = super::super::state_fill_of(
            &r.button.body(WidgetState::PRESSED),
            "button.body(PRESSED).fill",
        );
        assert!(
            matches!(pressed, Ok(Some(pressed)) if pressed != fill),
            "the preset states a pressed fill of its own: {pressed:?}"
        );
        assert_eq!(
            button_checked(&r),
            Ok(StyleRefinement::default().bg(fill).text_color(text))
        );
        body.from_state = body.from_state.difference(PartStated::FILL);
        label.from_state = label.from_state.difference(TextStated::COLOR);
        assert_eq!(
            super::super::state_fill_of(&body, "button.body(CHECKED).fill"),
            Ok(None)
        );
        assert_eq!(super::super::state_text_color_of(&label), None);
    }

    /// A checked toolbar button whose checked fill no rule states (ios-13
    /// states none) is filled as gpui-component's own selected ghost, with
    /// `tokens.secondary_active` as `apply` installs it, not with a pressed
    /// fill of the theme's: the flat button's pressed fill is patched to one
    /// of its own, which `apply` gives `secondary_active`, so it differs from
    /// the push button's and the toolbar's pressed fills.
    #[gpui::test]
    fn an_unstated_checked_toolbar_fill_is_the_selected_ghosts(cx: &mut gpui::TestAppContext) {
        use gpui::{Hsla, Styled as _};
        use gpui_component::ActiveTheme as _;
        use native_theme::{
            ButtonRule, ButtonVariant, Color, Paint, PartPatch, ThemePatch, WidgetState,
        };
        cx.update(|cx| {
            gpui_component::init(cx);
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let mut r = Theme::preset(Preset::Ios13).resolve(&ctx);
                r.apply_patch(
                    &ThemePatch::new().button(
                        ButtonRule::new()
                            .variant(ButtonVariant::Flat)
                            .states(WidgetState::PRESSED)
                            .body(PartPatch::new().fill(Paint::Solid(Color::rgb(1.0, 0.0, 0.0)))),
                    ),
                );
                let t = &r.toolbar;
                assert_eq!(
                    super::super::state_fill_of(
                        &t.button(WidgetState::CHECKED),
                        "toolbar.button(CHECKED).fill"
                    ),
                    Ok(None),
                    "ios-13 {:?} states a checked toolbar fill",
                    ctx.scheme
                );
                assert_eq!(super::super::apply(&r, cx), Ok(()));
                let own = Hsla::from(cx.theme().tokens.secondary_active);
                let pressed = [
                    super::super::state_fill_of(
                        &t.button(WidgetState::PRESSED),
                        "toolbar.button(PRESSED).fill",
                    ),
                    super::super::state_fill_of(
                        &r.button.body(WidgetState::PRESSED),
                        "button.body(PRESSED).fill",
                    ),
                ];
                assert!(
                    !pressed.contains(&Ok(Some(own))),
                    "ios-13 {:?}: a pressed fill is the selected ghost's, so this proves \
                     nothing",
                    ctx.scheme
                );
                assert_eq!(
                    toolbar_button_checked(&r).map(|c| c.background),
                    Ok(StyleRefinement::default().bg(own).background),
                    "ios-13 {:?}",
                    ctx.scheme
                );
            }
        });
    }

    /// The builders this file declares: each column-zero `pub fn` and each
    /// entry `name -> Type;` of its `builders!` invocation, the entries' doc
    /// comments aside.
    fn declared_builders() -> Vec<&'static str> {
        let source = include_str!("geometry.rs");
        let mut names: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
            .filter_map(|rest| rest.split(['(', '<']).next())
            .collect();
        let invoked = source
            .split_once("\nbuilders! {\n")
            .and_then(|(_, rest)| rest.split_once("\n}\n"))
            .map_or("", |(entries, _)| entries);
        names.extend(
            invoked
                .lines()
                .map(str::trim)
                .filter(|line| !line.starts_with("//"))
                .filter_map(|line| line.split_once(" -> "))
                .map(|(name, _)| name),
        );
        names
    }

    /// The fewest builders this file declares: the 63 entries of its
    /// `builders!` invocation and its 17 explicit functions, so a scan that
    /// reads none of either cannot pass.
    const LEAST_BUILDERS: usize = 80;

    /// 5481: where `rich_text.code` states no fill (adwaita), inline code is
    /// filled in the `Theme::muted` the connector installs, a code block's
    /// fill, in both schemes.
    #[test]
    fn inline_code_is_the_code_blocks_fill() -> Mapped<()> {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::Adwaita).resolve(&ctx);
            assert!(
                !r.rich_text
                    .code
                    .stated
                    .contains(native_theme::PartStated::FILL),
                "precondition"
            );
            let installed = super::super::to_theme(&r)?;
            assert_eq!(
                inline_code(&r)?.background,
                Some(gpui::Fill::from(installed.muted)),
                "{:?}",
                ctx.scheme
            );
        }
        Ok(())
    }

    /// kde-more.md K192, K746: under kde-breeze inline code has no fill
    /// and no line, no padding at its sides, and its text is
    /// `rich_text.code_label`'s, the system's fixed font in the view's text
    /// colour, in both schemes.
    #[test]
    fn inline_code_follows_rich_text_code_where_stated() -> Mapped<()> {
        use gpui::px;
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let style = inline_code(&r)?;
            let label = &r.rich_text.code_label;
            assert_eq!(
                style.background,
                Some(gpui::Fill::from(crate::hsla(
                    native_theme::Color::TRANSPARENT
                ))),
                "no fill, {:?}",
                ctx.scheme
            );
            assert_eq!(style.border_widths.left, Some(px(0.).into()), "no line");
            assert_eq!(style.padding.left, Some(px(0.).into()), "no side padding");
            assert_eq!(style.padding.right, Some(px(0.).into()), "no side padding");
            assert_eq!(style.text.color, crate::text_color_of(label), "its colour");
            assert_eq!(
                style.text.font_family,
                Some(crate::font_family(&label.family)),
                "its family"
            );
            assert_eq!(
                style.text.font_size,
                Some(px(label.size_px).into()),
                "its size"
            );
        }
        Ok(())
    }

    /// kde-more.md K745, K743, K744: under kde-breeze a block quote has no
    /// line, which takes away upstream's bar, no fill, and its text in the
    /// view's text colour; a list's markers are in the view's text colour,
    /// the bullet's fill and the number's colour both. adwaita states
    /// neither: both styles are empty, upstream's own.
    #[test]
    fn quotes_and_list_markers_follow_rich_text_where_stated() -> Mapped<()> {
        use gpui::px;
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let quote = blockquote(&r)?;
            assert_eq!(quote.border_widths.left, Some(px(0.).into()), "no bar");
            assert_eq!(
                quote.background,
                Some(gpui::Fill::from(crate::hsla(
                    native_theme::Color::TRANSPARENT
                ))),
                "no fill"
            );
            let text = crate::text_color_of(&r.rich_text.quote_label);
            assert!(text.is_some(), "precondition");
            assert_eq!(quote.text.color, text, "the quote's text");
            let number = crate::text_color_of(&r.rich_text.number);
            assert!(number.is_some(), "precondition");
            assert_eq!(list_marker(&r)?.text.color, number, "{:?}", ctx.scheme);

            let r = Theme::preset(Preset::Adwaita).resolve(&ctx);
            assert_eq!(
                blockquote(&r)?,
                StyleRefinement::default(),
                "adwaita's quote"
            );
            assert_eq!(
                list_marker(&r)?,
                StyleRefinement::default(),
                "adwaita's markers"
            );
        }
        Ok(())
    }

    /// 5481, kde-more.md K743, K745, K797, K798: under kde-breeze a list
    /// marker's column is `rich_text.list_indent` wide at least with
    /// `rich_text.bullet_gap` after the marker, a quote has
    /// `rich_text.quote`'s margin at either side with its width `auto`, and
    /// the paragraph gap is `rich_text.block_spacing`; with no block spacing
    /// stated the list keeps upstream's column and the gap is `None`.
    #[test]
    fn lists_quotes_and_blocks_take_the_stated_metrics() -> Mapped<()> {
        use gpui::px;
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let mut r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let rich = r.rich_text.clone();
            let (Some(indent), Some(gap), Some(spacing)) =
                (rich.list_indent, rich.bullet_gap, rich.block_spacing)
            else {
                panic!("kde-breeze states the list's indent and gap and the block spacing");
            };
            let marker = list_marker(&r)?;
            assert_eq!(marker.min_size.width, Some(px(indent).into()), "the indent");
            assert_eq!(marker.padding.right, Some(px(gap).into()), "the gap");
            assert_eq!(paragraph_gap(&r)?, Some(px(spacing)), "the block spacing");

            let quote = blockquote(&r)?;
            let margin = &rich.quote.margin;
            assert!(margin.left > 0.0 && margin.right > 0.0, "precondition");
            assert_eq!(
                quote.margin.left,
                Some(px(margin.left).into()),
                "its left margin"
            );
            assert_eq!(
                quote.margin.right,
                Some(px(margin.right).into()),
                "its right margin"
            );
            assert_eq!(quote.size.width, Some(gpui::Length::Auto), "its width");

            r.rich_text.block_spacing = None;
            let marker = list_marker(&r)?;
            assert_eq!(
                marker.min_size.width, None,
                "no block spacing: upstream's column"
            );
            assert_eq!(
                marker.padding.right, None,
                "no block spacing: upstream's gap"
            );
            assert_eq!(paragraph_gap(&r)?, None, "no block spacing: upstream's gap");
        }
        Ok(())
    }

    /// Every public builder returns what its internal mapping
    /// (`crate::builders`) returns, in both schemes and, where it takes one,
    /// in every state it is called in; and the names of the builders this
    /// file declares are the names compared here.
    #[test]
    fn every_builder_returns_the_internal_mappings_value() {
        let mut names = Vec::new();
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let r = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let mut inactive_ctx = ctx.clone();
            inactive_ctx.window_active = false;
            let inactive = Theme::preset(Preset::KdeBreeze).resolve(&inactive_ctx);
            let (compared, differ) = compare_with_builders(&r);
            assert!(differ.is_empty(), "{differ:?}");
            assert_eq!(
                title_bar_inactive(&r, &inactive),
                builders::title_bar_inactive(&r, &inactive)
            );
            let window = gpui::px(1280.0);
            assert_eq!(sidebar(&r, window), builders::sidebar(&r, window));
            assert_eq!(title_bar_unmapped(&r), builders::title_bar_unmapped(&r));
            assert_eq!(
                title_bar_inactive_unmapped(&inactive),
                builders::title_bar_inactive_unmapped(&inactive)
            );
            assert_eq!(button_checked(&r), builders::button_checked(&r));
            assert_eq!(toolbar_button_rest(&r), builders::toolbar_button_rest(&r));
            assert_eq!(ghost_button_rest(&r), builders::ghost_button_rest(&r));
            assert_eq!(
                ghost_button_rest_own_padding(&r),
                builders::ghost_button_rest_own_padding(&r)
            );
            assert_eq!(ghost_button_checked(&r), builders::ghost_button_checked(&r));
            assert_eq!(
                toolbar_button_disabled(&r),
                builders::toolbar_button_disabled(&r)
            );
            for disabled in [false, true] {
                assert_eq!(input_fill(&r, disabled), builders::input_fill(&r, disabled));
                assert_eq!(
                    combo_box_fill(&r, disabled),
                    builders::combo_box_fill(&r, disabled)
                );
                assert_eq!(
                    toggle_checked(&r, disabled),
                    toggles::toggle_checked(&r, disabled)
                );
            }
            for state in [WidgetState::NONE, WidgetState::DISABLED] {
                let at = StyleQuery::new(state);
                assert_eq!(
                    toggle_segment_checked(&r, at),
                    toggles::toggle_segment_checked(&r, at)
                );
            }
            for kind in [
                StatusKind::Information,
                StatusKind::Success,
                StatusKind::Warning,
                StatusKind::Error,
            ] {
                assert_eq!(status_tag(&r, kind), builders::status_tag(&r, kind));
            }
            for state in [
                WidgetState::NONE,
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::CHECKED,
                WidgetState::DISABLED,
            ] {
                assert_eq!(
                    toolbar_button_icon_color(&r, state),
                    builders::toolbar_button_icon_color(&r, state)
                );
                assert_eq!(
                    ghost_button_icon_color(&r, state),
                    builders::ghost_button_icon_color(&r, state)
                );
            }
            names = compared;
        }
        names.extend([
            "sidebar",
            "status_tag",
            "title_bar_inactive",
            "title_bar_unmapped",
            "title_bar_inactive_unmapped",
            "button_checked",
            "toggle_checked",
            "toggle_segment_checked",
            "toolbar_button_rest",
            "input_fill",
            "combo_box_fill",
            "ghost_button_rest",
            "ghost_button_rest_own_padding",
            "ghost_button_checked",
            "toolbar_button_disabled",
            "toolbar_button_icon_color",
            "ghost_button_icon_color",
        ]);
        let declared = declared_builders();
        let missing: Vec<&&str> = declared
            .iter()
            .filter(|name| !names.contains(name))
            .collect();
        let extra: Vec<&&str> = names
            .iter()
            .filter(|name| !declared.contains(name))
            .collect();
        assert!(
            declared.len() >= LEAST_BUILDERS && missing.is_empty() && extra.is_empty(),
            "{} builders declared, at least {LEAST_BUILDERS} expected; declared but not \
             compared: {missing:?}; compared but not declared: {extra:?}",
            declared.len()
        );
    }
}
