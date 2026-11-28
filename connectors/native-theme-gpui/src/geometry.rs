//! Per-widget geometry for gpui-component widgets.
//!
//! Every builder is a pure function of a [`Native`] view and returns a
//! [`StyleRefinement`] the application applies with
//! `gpui_component::StyledExt::refine_style`; the four layout accessors,
//! [`widget_gap`], [`container_margin`], [`window_margin`] and
//! [`section_gap`], take a `LayoutTheme` instead and return a length:
//!
//! ```no_run
//! use gpui_kit::component::{StyledExt, button::Button};
//! use native_theme_gpui::{ActiveNativeTheme, geometry};
//! # fn f(cx: &gpui_kit::App) {
//! let button = Button::new("save").label("Save");
//! let button = match cx.native() { Some(n) => button.refine_style(&geometry::button(n)), None => button };
//! # }
//! ```
//!
//! Each widget applies the caller's refinement after its own geometry at the
//! cited upstream line, so the values here win. Text sizes carry the
//! accessibility text-scaling factor; widths, paddings, radii and icon sizes
//! do not, as in the platform toolkits. Every builder that sets a text size also sets the
//! platform's `defaults.line_height` and the font's family, weight and style.
//! Every value is a `ResolvedTheme` field or the one
//! derivation, a font size times the text-scaling factor
//! (`scaled_text_size`), with two conversions the
//! receiving widget forces: [`tooltip_content`] turns the platform's outer
//! tooltip width into the inner box its text wraps in, and
//! [`scrollbar_gutter`] turns the scrollbar groove width the base layer
//! installs into the strip a non-overlay bar needs beside the content.
//!
//! **Padding is per side, and only what is stated.** A builder that pads sets
//! a side (`pt`, `pr`, `pb`, `pl`) only where the theme states it
//! (`ResolvedPadding`); an unstated side leaves the widget's own padding in
//! place.
//!
//! **Control heights.** [`button`], [`input`], [`select`], [`combobox`],
//! [`menu_item`] and [`list_item`] share one rule. Each applies the
//! platform's `defaults.line_height` as the control's line height, so text
//! lays out with the platform's metrics, and takes its stated height (`h`)
//! at a text-scaling factor of 1 or less, in place of upstream's own (for a
//! Select or Combobox trigger, `h_8` for `Size::Medium`, `sizing.rs:256-257`,
//! `:281-284`). Above 1 each takes the stated height as a minimum and an
//! automatic height, so layout grows the control around its drawn text and
//! padding. `tests/seams.rs` lays each control out under every native preset,
//! at its platform's DPI, and checks that the text lies inside it at factors
//! 1, 1.1 and 2. Where the theme states no height (`menu.row_height` and
//! `list.row_height` are optional, and KDE states neither), the builder sets
//! the line height alone and the row keeps the toolkit's own height. The rule
//! is for single-line controls. A `DataTable` row and header follow it through
//! [`data_table_size`] and [`list_header_height`], which compute the growth
//! themselves, a `Size` being a fixed height.
//!
//! Geometry, with one exception that is not geometry: twelve builders also
//! carry the platform's text colour. A builder carries it only where the
//! carried colour actually reaches the text and upstream's state colours
//! (disabled, muted) still win — either because upstream labels the very
//! element the refinement lands on with a token of its own one refinement
//! earlier and applies its state colours after the refinement or on a child,
//! or because upstream sets no colour on that element at all, so there is
//! nothing to displace. Five of the twelve displace a visibly different colour
//! today — [`status_bar`] and [`dialog_description`] displace
//! `muted_foreground`, [`tooltip`] displaces `popover_foreground`, and
//! [`input`] and [`text_area`] the window's `foreground`, which the field's
//! text inherits and the macOS presets' `input.font.color` differs from —
//! four displace `foreground`: [`list_item`], [`radio`], [`select`] and
//! [`accordion_title`], and [`title_bar`], [`dialog_title`] and [`toolbar`]
//! displace nothing (`title_bar.rs:332-349` paints the fill and the border,
//! then refines; `dialog/title.rs:39-46` and `toolbar.rs:243-257` set no
//! colour). Those seven change no pixel over the bundled presets but one --
//! ios-13's [`select`], whose `combo_box.font.color` is the accent -- because
//! a widget that states no `font.color` inherits the window's
//! (`docs/inheritance-rules.toml`) and `foreground` is fed from the same
//! field; they carry it so a source that does state one is honoured rather
//! than silently overridden — the KDE reader states
//! `window.title_bar_font.color` from `[WM] activeForeground`, which a colour
//! scheme may contrast with the window's own text.
//!
//! [`checkbox`] and [`combobox`] are the two upstream paints from `foreground`
//! that still take no colour, because the second half of the rule fails for
//! them: a `Checkbox::label` is re-coloured by its own wrapper and both apply
//! their disabled colour before the refinement, so a carried colour would
//! either never arrive or displace the disabled one (`checkbox.rs:342-347` and
//! `:263-267`, `input/input.rs:120-124` through `combobox.rs:1016`).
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
//! stated one without it. The other builders rest on the source citations in
//! their doc comments.
//!
//! Upstream citations in this module are verified against gpui-component 0.9.1,
//! gpui-base 0.9.1 and gpui-pre 0.3.12, but where one names its version.

use gpui::{BoxShadow, FontWeight, Hsla, Pixels, StyleRefinement, Styled, px, relative};
use gpui_component::Size;
use gpui_component::dialog::DialogEntrance;
use native_theme::theme::{DialogEntranceStyle, LayoutTheme, ResolvedFontSpec, ResolvedPadding};

use crate::Native;
use crate::colors::rgba_to_hsla;

/// `font.size × s` (spec §9.4).
fn scaled_text_size(font: &ResolvedFontSpec, n: Native<'_>) -> f32 {
    crate::scaled_text_size(font.size, n.accessibility)
}

/// A CSS weight (100–900) as GPUI's `FontWeight`.
pub(crate) fn css_weight(weight: u16) -> FontWeight {
    FontWeight(f32::from(weight))
}

/// A font as the builders set it, read from a 0.7.2 resolved theme by
/// [`font_of`] and from the 0.8.0 model by the connector's `next` module:
/// the family as the theme states it, the size already scaled by the
/// text-scaling factor, the CSS weight, the slant and the colour.
pub(crate) struct Font<'a> {
    pub(crate) family: &'a std::sync::Arc<str>,
    pub(crate) size: f32,
    pub(crate) weight: u16,
    pub(crate) style: gpui::FontStyle,
    pub(crate) color: Hsla,
}

/// The [`Font`] of a 0.7.2 font spec, its size scaled by `n`'s factor.
fn font_of<'a>(font: &'a ResolvedFontSpec, n: Native<'_>) -> Font<'a> {
    Font {
        family: &font.family,
        size: scaled_text_size(font, n),
        weight: font.weight,
        style: crate::font_style(font.style),
        color: rgba_to_hsla(font.color),
    }
}

/// A 0.7.2 padding's four sides, top, right, bottom, left.
fn sides_of(p: &ResolvedPadding) -> [Option<f32>; 4] {
    [p.top, p.right, p.bottom, p.left]
}

/// Family, text size, weight and style from a font spec, at the platform's
/// `defaults.line_height`.
///
/// The family goes through [`crate::font_family`], the path the installed
/// theme's own `font_family` takes, so a widget whose font is the window's
/// gets the very family the window cascades; a family of its own (the KDE
/// reader states one for `menu.font`, `toolbar.font` and
/// `window.title_bar_font`) arrives in its place.
///
/// The line height goes wherever a text size does: gpui's own default is the
/// golden ratio (gpui-pre `src/style.rs:494`), which upstream leaves in place
/// on most text it sets (`src/tooltip.rs:114-137`, `src/status_bar.rs:86-96`)
/// and replaces with `relative(1.25)` on a dialog title before the caller's
/// refinement (`src/dialog/title.rs:44` → `:45`), so wrapped text would
/// otherwise be spaced by a metric of gpui's or upstream's own.
fn with_text(r: StyleRefinement, font: &ResolvedFontSpec, n: Native<'_>) -> StyleRefinement {
    text(r, &font_of(font, n), n.resolved.defaults.line_height)
}

/// [`with_text`] of a [`Font`] at the line height `line_height`.
pub(crate) fn text(r: StyleRefinement, font: &Font<'_>, line_height: f32) -> StyleRefinement {
    let mut r = line_height_of(r.text_size(px(font.size)), line_height)
        .font_family(crate::font_family(font.family))
        .font_weight(css_weight(font.weight));
    r.text_style().font_style = Some(font.style);
    r
}

/// The platform's `defaults.line_height` alone: [`with_text`]'s, for the
/// builders that set a control's line height and no text size, [`button`],
/// [`input_height`] and [`editor`].
fn with_line_height(r: StyleRefinement, n: Native<'_>) -> StyleRefinement {
    line_height_of(r, n.resolved.defaults.line_height)
}

/// [`with_line_height`] of the line height `line_height`.
pub(crate) fn line_height_of(r: StyleRefinement, line_height: f32) -> StyleRefinement {
    r.line_height(relative(line_height))
}

/// Family, text size, weight, style and colour from a font spec.
///
/// For the widgets upstream labels with a token of its own *before* applying
/// the caller's refinement, on the very element the refinement lands on, and
/// whose state colours (disabled, muted) still win because upstream sets them
/// after it or on a child: there the refinement is the only carrier the
/// platform's own text colour has, because no `ThemeColor` field maps to it
/// and upstream's token would otherwise stand. Every other widget takes
/// [`with_text`], so a builder never hands an element a colour upstream did
/// not leave a place for, and never displaces a disabled colour.
fn with_coloured_text(
    r: StyleRefinement,
    font: &ResolvedFontSpec,
    n: Native<'_>,
) -> StyleRefinement {
    coloured_text(r, &font_of(font, n), n.resolved.defaults.line_height)
}

/// [`with_coloured_text`] of a [`Font`] at the line height `line_height`.
pub(crate) fn coloured_text(
    r: StyleRefinement,
    font: &Font<'_>,
    line_height: f32,
) -> StyleRefinement {
    text(r, font, line_height).text_color(font.color)
}

/// Each side the theme states of the four sides top, right, bottom, left,
/// and no other: an unstated side leaves the receiving widget's own padding
/// in place.
pub(crate) fn padding(
    r: StyleRefinement,
    [top, right, bottom, left]: [Option<f32>; 4],
) -> StyleRefinement {
    let r = match top {
        Some(v) => r.pt(px(v)),
        None => r,
    };
    let r = match right {
        Some(v) => r.pr(px(v)),
        None => r,
    };
    let r = match bottom {
        Some(v) => r.pb(px(v)),
        None => r,
    };
    match left {
        Some(v) => r.pl(px(v)),
        None => r,
    }
}

/// The control-height rule (module doc, rationale §5 point 3).
///
/// The platform's `defaults.line_height` is the control's line height, which
/// [`with_text`] sets, or [`with_line_height`] where no text size is: each
/// receiving widget takes the refinement after its own line height
/// (`button/button.rs:763` → `:764`, `input/input.rs:788` → `:808`) or sets
/// none (`list/list_item.rs:198-209`, `select.rs:569-580`,
/// `combobox.rs:999-1016`), so the platform's wins. `stated` is the control's
/// height at a text-scaling factor of 1 or less; above 1 it is its minimum
/// and the height is automatic, so layout grows the control around its drawn
/// text and padding. Without a stated height the control keeps the toolkit's
/// own height. `text_scale` is the text-scaling factor.
pub(crate) fn height_rule(
    r: StyleRefinement,
    stated: Option<f32>,
    text_scale: f32,
) -> StyleRefinement {
    let Some(stated) = stated else {
        return r;
    };
    if text_scale <= 1.0 {
        r.h(px(stated))
    } else {
        r.min_h(px(stated)).h_auto()
    }
}

/// `Button` (gpui-component `src/button/button.rs:694-731` → refined at `:764`).
/// The label's text size is set on an inner element (`:774-782`): upstream work.
///
/// Height by the control-height rule (module doc), through `h`.
#[must_use]
pub fn button(n: Native<'_>) -> StyleRefinement {
    let b = &n.resolved.button;
    button_from(&ButtonFrame {
        line_height: n.resolved.defaults.line_height,
        text_scale: n.accessibility.text_scale_factor(),
        min_width: b.min_width,
        min_height: Some(b.min_height),
        padding: sides_of(&b.border.padding),
        radius: b.border.corner_radius,
        border_width: b.border.line_width,
        border_color: rgba_to_hsla(b.border.color),
        weight: b.font.weight,
    })
}

/// The theme's values [`button`] is made of, read from either model.
pub(crate) struct ButtonFrame {
    pub(crate) line_height: f32,
    pub(crate) text_scale: f32,
    pub(crate) min_width: f32,
    /// The stated height, `None` where the theme states none.
    pub(crate) min_height: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: f32,
    pub(crate) border_width: f32,
    pub(crate) border_color: Hsla,
    pub(crate) weight: u16,
}

/// [`button`] of `b`.
pub(crate) fn button_from(b: &ButtonFrame) -> StyleRefinement {
    let r = height_rule(
        line_height_of(StyleRefinement::default(), b.line_height),
        b.min_height,
        b.text_scale,
    );
    padding(r.min_w(px(b.min_width)), b.padding)
        .rounded(px(b.radius))
        .border(px(b.border_width))
        .border_color(b.border_color)
        // The weight, and deliberately not the size. This refinement lands on
        // the button's outer element (`button/button.rs:764`), and GPUI
        // cascades text style to descendants: the label is a child that sets
        // its own size from the `Size` enum (`button_text_size`, which maps
        // to `text_xs`/`text_sm`/`text_base`) and so would overrule a size
        // from here -- but it sets no weight, and nothing else on that path
        // does either, so the platform's weight arrives. A size set here would
        // be shadowed on the label and still apply to anything else inside,
        // which is worse than not setting it; that remainder is
        // `content_style`, `pub(crate)` upstream (Tier U). Since 0.7.1 the
        // size it would shadow is `text_sm` at Medium (`sizing.rs:337-343`);
        // [`button_label`] gives a child label the platform's size.
        .font_weight(css_weight(b.weight))
}

/// The text of a `Button`'s label, passed as the button's child: `button.font`'s
/// family, size, weight and style, and the platform's line height.
///
/// gpui-component sets the label's size from the `Size` enum on the content
/// element (`button_text_size`, `src/sizing.rs:337-343`, applied at
/// `src/button/button.rs:782`) after the button's own refinement (`:764`), so
/// a size given to [`button`] would be shadowed; that size is `text_sm` at
/// `Size::Medium`, 0.875 of the platform font. The content
/// element's children are the one public route under it (`:805`): a label
/// passed as a child, built like upstream's own label element (`:796-804`)
/// and refined with this. The name upstream derives from `.label()`
/// (`:768-771`) is then given explicitly:
///
/// ```no_run
/// use gpui_kit::{ParentElement, Styled, component::{StyledExt, button::Button}, div};
/// use native_theme_gpui::geometry;
/// # fn f(n: native_theme_gpui::Native<'_>) {
/// Button::new("save")
///     .refine_style(&geometry::button(n))
///     .child(
///         div().min_w_0().whitespace_nowrap().text_ellipsis()
///             .refine_style(&geometry::button_label(n))
///             .child("Save"),
///     )
///     .accessibility_label("Save");
/// # }
/// ```
///
/// It carries the line height [`button`] gives the button, so it is complete
/// on a Button that does not take [`button`] (a `ButtonGroup`'s child). No
/// colour: the label takes the button's state colours (idle, hovered,
/// pressed, disabled, selected) from the root, as `.label()`'s does. Labels of
/// Buttons that gpui-component's own widgets build are out of reach.
#[must_use]
pub fn button_label(n: Native<'_>) -> StyleRefinement {
    with_text(StyleRefinement::default(), &n.resolved.button.font, n)
}

/// `Toggle` (`src/button/toggle.rs:182-187` → `:227`): [`button_label`]'s
/// text — `button.font`'s family, size, weight and style and the platform's
/// line height.
///
/// gpui-component sets `text_sm` on a `Size::Medium` Toggle's root before
/// the caller's refinement (0.875 of the platform font), so this
/// size wins. Only the text: a `Toggle` is `Ghost` by default (`:15-16`), a
/// flat button, and the model states no flat-button frame, so upstream's own
/// stands. The platform's segmented control is the segmented `TabBar`, not a
/// `ToggleGroup`.
#[must_use]
pub fn toggle(n: Native<'_>) -> StyleRefinement {
    button_label(n)
}

/// `Input` root (`src/input/input.rs:793-803` → `:808`).
///
/// Height by the control-height rule (module doc), through `h`. The rule is
/// for a single-line field: a multi-line `Input` sets its own height before
/// this refinement (`input/input.rs:795-798`), which the rule's `h` would
/// replace, so a caller that wants a multi-line height sets it after this
/// builder, fully qualified as `Styled::h(input, height)`. Method syntax
/// reaches `Input::h` instead (`input/input.rs:313-317`, "Multi-line only"),
/// which shadows `Styled::h` and only records the height that upstream
/// applies at `:797`, before the caller's refinement at `:808`, so the
/// rule's `h` would still replace it. The padding is a single-line field's too:
/// upstream pads only a single-line root (`input/input.rs:789-791`), so a
/// caller that refines a multi-line `Input` or a `Textarea` uses
/// [`text_area`] instead, or clears this refinement's padding as well.
///
/// The stated padding sides reach the root: upstream pads a single-line
/// field (`input_px`/`input_py`, `input/input.rs:790`) before the refinement
/// at `:808`, so the refinement wins, and the field's text element has no
/// padding of its own to double it. One exception: an `Input` with a suffix
/// takes its right padding from upstream *after* the refinement
/// (`input/input.rs:825`, `this.pr(self.size.input_px())`), so there the
/// platform's right side does not arrive.
///
/// When refining an `InputGroup` or `NumberInput` frame, clear the padding
/// sides: the inner Input already pads (`input/group.rs:272-293` and
/// `input/number_input.rs:173-180` each render an `Input`, which pads itself
/// at `input/input.rs:789-791`).
///
/// The text is `input.font.color`. The root sets no text colour of its own
/// (`input/input.rs:715-808`; `input_style`'s foreground is dropped at
/// `:715`), and gpui-base paints the field's text in the colour the root
/// inherits (gpui-base `input/base/element.rs:3182-3185`), so without the
/// refinement it is the window's `foreground`. gpui-base halves that
/// colour's alpha in a disabled field (`:3184-3185`): [`input_fill`] for a
/// disabled field gives it `input.disabled_text_color` to halve.
#[must_use]
pub fn input(n: Native<'_>) -> StyleRefinement {
    let i = &n.resolved.input;
    input_from(
        &FieldFrame {
            min_height: Some(i.min_height),
            padding: sides_of(&i.border.padding),
            radius: i.border.corner_radius,
            border_width: i.border.line_width,
        },
        &font_of(&i.font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// The theme's values a field's frame is made of, read from either model:
/// its stated height ([`input`], [`select`], [`combobox`]; none for
/// [`text_area`]), the padding sides it states, its corner radius and its
/// border width.
pub(crate) struct FieldFrame {
    pub(crate) min_height: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: f32,
    pub(crate) border_width: f32,
}

/// `r` with the frame `f`, its height by the control-height rule at the
/// text-scaling factor `text_scale`.
fn field_frame(r: StyleRefinement, f: &FieldFrame, text_scale: f32) -> StyleRefinement {
    padding(height_rule(r, f.min_height, text_scale), f.padding)
        .rounded(px(f.radius))
        .border(px(f.border_width))
}

/// [`input`] of the frame `f` and the font `font`.
pub(crate) fn input_from(
    f: &FieldFrame,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    coloured_text(
        field_frame(StyleRefinement::default(), f, text_scale),
        font,
        line_height,
    )
}

/// A multi-line `Input` or a `Textarea` root (`src/input/input.rs:793-803`
/// → `:808`).
///
/// [`input`]'s refinement for the multi-line field: `text_area.border`'s
/// padding, corner radius and line width in place of the input's (the
/// frame's inherit the input's, docs/platform-facts.md §2.29), the input's
/// font at `defaults.line_height`, its colour included as in [`input`], and no
/// height -- the rows the field's
/// state holds size it (gpui-base `input/base/state.rs`,
/// `InputBaseState::auto_grow`).
///
/// **Padding.** Upstream pads a multi-line field's editor, inside the root,
/// by its `Size`'s `input_px` and `input_py`, from render, where no caller
/// reaches it (`input/input.rs:597-611`), and pads no multi-line root
/// (`:789-791`). A `Textarea` renders its `Input` at its own `Size`
/// (`input/textarea.rs:172-177, 205`), `Size::Medium` unless the caller sizes
/// it (`:74`), whose editor padding is 10 across and 8 down
/// (`sizing.rs:147-166`); this refinement assumes that default, so a
/// textarea sized otherwise keeps its own size's editor padding under the
/// root's. This refinement pads the
/// root by the rest of each stated side, so a side at least the editor's
/// sits the stated distance inside the border; a stated side below it --
/// KDE's 5, GNOME's 0 -- stays the editor's, the one part of the platform's
/// padding no seam reaches; an unstated side is upstream's own.
#[must_use]
pub fn text_area(n: Native<'_>) -> StyleRefinement {
    let a = &n.resolved.text_area;
    text_area_from(
        &FieldFrame {
            min_height: None,
            padding: sides_of(&a.border.padding),
            radius: a.border.corner_radius,
            border_width: a.border.line_width,
        },
        &font_of(&n.resolved.input.font, n),
        n.resolved.defaults.line_height,
    )
}

/// [`text_area`] of the frame `f`, whose padding is the stated one, and the
/// font `font`; `f`'s height is not read.
pub(crate) fn text_area_from(f: &FieldFrame, font: &Font<'_>, line_height: f32) -> StyleRefinement {
    let [top, right, bottom, left] = f.padding;
    let (across, down) = (
        f32::from(Size::Medium.input_px()),
        f32::from(Size::Medium.input_py()),
    );
    let rest = |stated: Option<f32>, editor: f32| stated.map(|v| (v - editor).max(0.0));
    let root = [
        rest(top, down),
        rest(right, across),
        rest(bottom, down),
        rest(left, across),
    ];
    coloured_text(
        padding(StyleRefinement::default(), root)
            .rounded(px(f.radius))
            .border(px(f.border_width)),
        font,
        line_height,
    )
}

/// The code `Editor`'s line height: the platform's `defaults.line_height`,
/// over the `relative(1.5)` upstream sets on the editor's `Input` first
/// (`src/input/editor.rs:157`); the `Editor` refines the caller's style last
/// (`:174`), so this one wins.
///
/// The font is upstream's choice and already the platform's: the editor is
/// lettered in `Theme::mono_font_family` at `mono_font_size` (`:155-156`),
/// which [`to_theme`](crate::to_theme) fills from `defaults.mono_font`,
/// scaled. Its fill and its gutter's are the highlight theme's, which
/// `to_theme` gives `input.background_color`, and the gutter, where that
/// fill is translucent, the fill over `window.background_color`.
#[must_use]
pub fn editor(n: Native<'_>) -> StyleRefinement {
    with_line_height(StyleRefinement::default(), n)
}

/// A menu row the application draws with its own elements
/// (`src/menu/menu_item.rs:117-119` → `:125`).
///
/// No gpui-component widget takes this style: upstream's `MenuItemElement` is
/// crate-private in a private module (`src/menu/menu_item.rs:10-11`,
/// `src/menu/mod.rs:6`) and `PopupMenu` builds its own rows, so the receiver
/// the v0.5.8 documentation named does not exist.
///
/// Height by the control-height rule (module doc), through `h`, where
/// `menu.row_height` is stated, else at least `menu.min_row_height`.
#[must_use]
pub fn menu_item(n: Native<'_>) -> StyleRefinement {
    let m = &n.resolved.menu;
    menu_item_from(
        &MenuRow {
            row_height: m.row_height,
            min_row_height: m.min_row_height,
            padding: sides_of(&m.border.padding),
            icon_text_gap: m.icon_text_gap,
        },
        &font_of(&m.font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// The theme's values [`menu_item`] is made of, read from either model.
pub(crate) struct MenuRow {
    pub(crate) row_height: Option<f32>,
    pub(crate) min_row_height: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) icon_text_gap: f32,
}

/// [`menu_item`] of the row `m` and the font `font`.
pub(crate) fn menu_item_from(
    m: &MenuRow,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    let r = row_height_rule(m.row_height, m.min_row_height, text_scale);
    text(
        padding(r, m.padding).gap_x(px(m.icon_text_gap)),
        font,
        line_height,
    )
}

/// `ListItem` (`src/list/list_item.rs:201-203` → `:209`).
///
/// The colour is carried because upstream labels the row with `foreground`
/// (`:205`) one line before it applies this refinement. Today
/// `list.item_font.color` is the window's text colour in every bundled preset,
/// so this changes no pixel; it is what honours a preset that states a row
/// colour of its own.
///
/// Height by the control-height rule (module doc), through `h`, where
/// `list.row_height` is stated.
#[must_use]
pub fn list_item(n: Native<'_>) -> StyleRefinement {
    let l = &n.resolved.list;
    list_item_from(
        l.row_height,
        sides_of(&l.border.padding),
        &font_of(&l.item_font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// [`list_item`] of the stated row height `row_height`, the padding's sides
/// `sides` (top, right, bottom, left), the row's font `font`, the line height
/// `line_height` and the text-scaling factor `text_scale`.
pub(crate) fn list_item_from(
    row_height: Option<f32>,
    sides: [Option<f32>; 4],
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    let r = height_rule(StyleRefinement::default(), row_height, text_scale);
    coloured_text(padding(r, sides), font, line_height)
}

/// Application-built `Tooltip` (`src/tooltip.rs:125-130` → `:131`).
///
/// No width: `tooltip.max_width` is the bubble's outer width, which the
/// application gives the bubble or the text. For a tooltip without a key
/// binding either is the same bubble: the box the text sits in has no
/// minimum width and clips (gpui-component 0.10.0 `src/tooltip.rs:134-144`),
/// so `Tooltip::new(text)` given `max_w(tooltip.max_width)` wraps its text
/// inside the bubble, and the conversion [`tooltip_content`] makes is not
/// needed (`tests/seams.rs`).
/// With a key binding beside the text the two differ: [`tooltip_content`]
/// holds the text to the inner width and the bubble grows past
/// `tooltip.max_width` by the key and the gap before it, while a `max_w` on
/// the bubble keeps it within `tooltip.max_width` and wraps the text beside
/// the key. A tooltip with a key binding therefore keeps to the platform's
/// width only as `Tooltip::new(text)` given `max_w(tooltip.max_width)`.
///
/// The colours are carried because upstream paints a tooltip as a popover:
/// its text `popover_foreground` (`:120`) and its fill `tokens.popover`
/// (`:119`, `:121`), which this connector fills from `popover.font.color` and
/// `popover.background_color`, and its border `border` (`:123`), from
/// `defaults.border.color` -- all before this refinement. 18 of the 34
/// bundled preset/mode combinations state a different text colour for a
/// tooltip than for a popover, and more a different fill: kde-breeze's
/// tooltip is `#f7f7f7` on an `#eff0f1` popover, adwaita's dark on a light
/// one.
///
/// The edge is `tooltip.border.line_width` wide, over upstream's `border_1`
/// (`:122`). The drop shadow is upstream's `shadow_md` (`:124`) where
/// `tooltip.border.shadow_enabled` holds -- its two layers
/// (`TOOLTIP_SHADOW`), the model stating no shadow geometry -- in
/// `defaults.shadow_color`, and none where it does not.
#[must_use]
pub fn tooltip(n: Native<'_>) -> StyleRefinement {
    let t = &n.resolved.tooltip;
    let frame = tooltip_frame(&TooltipFrame {
        padding: sides_of(&t.border.padding),
        radius: t.border.corner_radius,
        background: rgba_to_hsla(t.background_color),
        border_width: t.border.line_width,
        border_color: rgba_to_hsla(t.border.color),
    });
    with_tooltip_shadow(
        with_coloured_text(frame, &t.font, n),
        t.border
            .shadow_enabled
            .then(|| rgba_to_hsla(n.resolved.defaults.shadow_color)),
    )
}

/// The theme's values [`tooltip`]'s bubble is made of, read from either
/// model.
pub(crate) struct TooltipFrame {
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: f32,
    pub(crate) background: Hsla,
    pub(crate) border_width: f32,
    pub(crate) border_color: Hsla,
}

/// [`tooltip`]'s bubble of `t`, before its text and shadow.
pub(crate) fn tooltip_frame(t: &TooltipFrame) -> StyleRefinement {
    padding(StyleRefinement::default(), t.padding)
        .rounded(px(t.radius))
        .bg(t.background)
        .border(px(t.border_width))
        .border_color(t.border_color)
}

/// `r` with [`tooltip`]'s shadow in the colour `ink`, where the theme gives
/// the tooltip a shadow, and with no shadow where `ink` is `None`.
pub(crate) fn with_tooltip_shadow(mut r: StyleRefinement, ink: Option<Hsla>) -> StyleRefinement {
    let shadow = match ink {
        Some(ink) => TOOLTIP_SHADOW
            .iter()
            .map(|&(y, blur, spread)| {
                BoxShadow::new(px(0.), px(y), ink)
                    .blur_radius(px(blur))
                    .spread_radius(px(spread))
            })
            .collect(),
        None => Vec::new(),
    };
    r.box_shadow = Some(shadow);
    r
}

/// The layers of gpui's `shadow_md`, which upstream gives a tooltip
/// (`src/tooltip.rs:124`), as (y offset, blur radius, spread radius) in
/// pixels (gpui-pre-macros 0.3.12 `src/styles.rs:445-448`).
const TOOLTIP_SHADOW: [(f32, f32, f32); 2] = [(4., 6., -1.), (2., 4., -2.)];

/// The element an application passes to `Tooltip::element`
/// (`src/tooltip.rs:133-136`): `tooltip.max_width` less the bubble's own
/// horizontal paddings and its edge, `tooltip.border.line_width` on each
/// side ([`tooltip`]), which is the inner box the text wraps in.
///
/// Given to the content, the width is what the text wraps at, and the bubble
/// grows to exactly `tooltip.max_width` around it. For a tooltip without a
/// key binding it is not needed: gpui-component 0.10.0 gives the box the
/// content sits in a zero minimum width and clips it (gpui-component 0.10.0
/// `src/tooltip.rs:134-144`), so the same width on the bubble wraps the text
/// too, into the same bubble (`tests/seams.rs`). Up to 0.9.1 that box was
/// a bare `div()`, a flex item with an automatic minimum size, and gpui
/// measures text under `AvailableSpace::MinContent` without wrapping it -- a
/// wrap width is taken only from a *definite* available width (gpui-pre
/// `src/elements/text.rs:656-663`) -- so the bubble stopped at the platform's
/// width and the text carried on past it. With a key binding the width here
/// counts the text alone: the key and the gap before it are laid beside it,
/// and the bubble grows past `tooltip.max_width` by them. [`tooltip`] on
/// `Tooltip::new(text)` given `max_w(tooltip.max_width)` keeps to the width,
/// the text wrapping beside the key (`tests/seams.rs`).
///
/// A side the platform does not state is upstream's own `px_2`
/// (`src/tooltip.rs:128`), which is 0.5 rem (gpui-pre-macros
/// `src/styles.rs:949-950`), converted at the font size this connector
/// installs as the rem: `defaults.font.size` scaled by
/// [`crate::scaled_text_size`] (`theme.font_size` in [`crate::to_theme`],
/// which gpui-component's `WindowState` root plugin sets as the window's rem
/// size, `src/root.rs:725`).
///
/// Never negative: a platform that states a width narrower than its own
/// paddings leaves nothing for the text rather than a width gpui would reject.
///
/// Verified against a real `Tooltip` in `tests/seams.rs`.
#[must_use]
pub fn tooltip_content(n: Native<'_>) -> StyleRefinement {
    let t = &n.resolved.tooltip;
    tooltip_content_from(
        t.max_width,
        [t.border.padding.left, t.border.padding.right],
        t.border.line_width,
        crate::scaled_text_size(n.resolved.defaults.font.size, n.accessibility),
    )
}

/// [`tooltip_content`] of a tooltip `max_width` wide with the given left and
/// right paddings and an edge `border_width` wide, under the rem `rem`, the
/// scaled `defaults.font.size`.
pub(crate) fn tooltip_content_from(
    max_width: f32,
    [left, right]: [Option<f32>; 2],
    border_width: f32,
    rem: f32,
) -> StyleRefinement {
    let upstream_side = TOOLTIP_UPSTREAM_PX_REM * rem;
    let left = left.unwrap_or(upstream_side);
    let right = right.unwrap_or(upstream_side);
    let inner = max_width - left - right - 2.0 * border_width;
    StyleRefinement::default().max_w(px(inner.max(0.0)))
}

/// Upstream's horizontal tooltip padding, `px_2` (`src/tooltip.rs:128`), in
/// rem: gpui's spacing suffix `2` is `rems(0.5)` (gpui-pre-macros
/// `src/styles.rs:949-950`).
const TOOLTIP_UPSTREAM_PX_REM: f32 = 0.5;

/// `Popover` (`src/popover.rs:308` → `:360`). An unstated side keeps
/// upstream's `p_3` (`:308`).
///
/// The edge is `popover.border.color` at `popover.border.line_width`, the
/// popover's as the theme states it. Upstream draws no border on a popover:
/// its edge is a 1px ring of `foreground` at low alpha in the shadow
/// (`styled.rs:36-38`, `:186-194`), outside the surface (`:63-67`), and it
/// stays, so the border lies inside it. With `Popover::arrow(true)` the
/// border opens at the arrow's base: upstream paints the background over
/// 1 px on either side of the surface edge there (`popover.rs:384-387`,
/// `arrow_join_bounds` `:473-487`), and strokes the arrow's two slopes in
/// the ring's colour, not `popover.border.color` (`:388-395`).
#[must_use]
pub fn popover(n: Native<'_>) -> StyleRefinement {
    let p = &n.resolved.popover;
    popover_from(
        sides_of(&p.border.padding),
        p.border.corner_radius,
        p.border.line_width,
        rgba_to_hsla(p.border.color),
    )
}

/// [`popover`] of the padding sides, radius and border it is made of.
pub(crate) fn popover_from(
    sides: [Option<f32>; 4],
    radius: f32,
    border_width: f32,
    border_color: Hsla,
) -> StyleRefinement {
    padding(StyleRefinement::default(), sides)
        .rounded(px(radius))
        .border(px(border_width))
        .border_color(border_color)
}

/// `StatusBar` (`src/status_bar.rs:88-90` → `:96`).
///
/// The colour is carried because upstream labels the bar with
/// `muted_foreground` (`:95`), one line before it applies this refinement, and
/// every preset states a status-bar colour of its own that `ThemeColor` has no
/// field for. An unstated side keeps upstream's `px_2 py_1` (`:89-90`).
#[must_use]
pub fn status_bar(n: Native<'_>) -> StyleRefinement {
    let s = &n.resolved.status_bar;
    status_bar_from(
        sides_of(&s.border.padding),
        &font_of(&s.font, n),
        n.resolved.defaults.line_height,
    )
}

/// [`status_bar`] of the padding sides and the font it is made of.
pub(crate) fn status_bar_from(
    sides: [Option<f32>; 4],
    font: &Font<'_>,
    line_height: f32,
) -> StyleRefinement {
    coloured_text(
        padding(StyleRefinement::default(), sides),
        font,
        line_height,
    )
}

/// `Dialog` (`src/dialog/dialog.rs:692-702, 779-783` → `:787`); width through
/// [`dialog_max_width`] and `Dialog::max_w`. The radius is the dialog's own
/// (`dialog.border.corner_radius`), which upstream would otherwise take from
/// `radius_lg` (`:782`); the two differ on Adwaita. The fill and the edge are
/// the dialog's own too, `dialog.background_color` and `dialog.border.color`,
/// over the window's `background` and `border` tokens upstream paints the
/// dialog with before the refinement (`:779`, `:781`).
///
/// `max_h` does not reach upstream's `Dialog`: it clamps the dialog to what
/// is left of the viewport *after* applying this style -- in
/// 0.9.1 the view's height less twice the `lg` spacing token and the layer's
/// offset (`:667-689`), set by `max_h` at `:792`, after the refinement at
/// `:787`.
/// `min_h` and the paddings still arrive, because `min_h_24()` runs before the
/// refinement. Kept here for an application-drawn dialog and for the day
/// upstream takes a `max_h` prop
/// (`docs/archive/todo_v0.5.9_gpui-kit-0.6.4-spec.md`).
///
/// `min_w` arrives too: upstream sets the dialog's width after the
/// refinement (`w` at `:790`), a property apart, so the dialog keeps
/// upstream's width and is at least `dialog.min_width` wide. It holds in a
/// window narrower than `dialog.min_width` plus twice the `lg` spacing too:
/// upstream's shrink-to-fit width (`:662-687`) stops at `dialog.min_width`,
/// and gpui-base's positioner keeps the dialog's left edge inside the
/// window (gpui-base `src/positioner.rs:314-316`).
///
/// Upstream reads the four padding sides back out of this style
/// (`dialog/dialog.rs:694-706`), starting from 16px on each side, so
/// an unstated side keeps that 16px. It also reuses them as gaps: the gap
/// between the dialog's sections is `max(top, 8px)` (`:786`), and a
/// `DialogContent`'s gap is the bottom padding (`:817`). A platform that
/// states 32 top and 24 bottom, as GNOME does (docs/platform-facts.md §2.22),
/// therefore also spaces the sections by 32 and the content by 24.
#[must_use]
pub fn dialog(n: Native<'_>) -> StyleRefinement {
    let d = &n.resolved.dialog;
    dialog_from(&DialogFrame {
        padding: sides_of(&d.border.padding),
        min_width: Some(d.min_width),
        min_height: Some(d.min_height),
        max_height: Some(d.max_height),
        radius: d.border.corner_radius,
        background: rgba_to_hsla(d.background_color),
        border_color: rgba_to_hsla(d.border.color),
        border_width: None,
    })
}

/// The theme's values [`dialog`] is made of, read from either model; a size
/// the theme leaves unstated is `None`, and the dialog keeps upstream's.
pub(crate) struct DialogFrame {
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) min_width: Option<f32>,
    pub(crate) min_height: Option<f32>,
    pub(crate) max_height: Option<f32>,
    pub(crate) radius: f32,
    pub(crate) background: Hsla,
    pub(crate) border_color: Hsla,
    /// The edge's width where the theme states it (0 where it draws no
    /// line); `None` keeps upstream's.
    pub(crate) border_width: Option<f32>,
}

/// [`dialog`] of the frame `d`.
pub(crate) fn dialog_from(d: &DialogFrame) -> StyleRefinement {
    let mut r = padding(StyleRefinement::default(), d.padding)
        .rounded(px(d.radius))
        .bg(d.background)
        .border_color(d.border_color);
    if let Some(w) = d.border_width {
        r = r.border(px(w));
    }
    if let Some(w) = d.min_width {
        r = r.min_w(px(w));
    }
    if let Some(h) = d.min_height {
        r = r.min_h(px(h));
    }
    if let Some(h) = d.max_height {
        r = r.max_h(px(h));
    }
    r
}

/// For `Dialog::entrance` and `AlertDialog::entrance`
/// (`src/dialog/dialog.rs:549`, `src/dialog/alert_dialog.rs:284`): the
/// entrance closest to `dialog.entrance` that gpui-component draws, or `None`
/// where the theme states none, so the dialog keeps upstream's default,
/// `DialogEntrance::SlideDown`.
///
/// Both styles are approximations, and both become `DialogEntrance::Fade`, a
/// fade in place as the dialog opens and out as it closes, over the motion tokens'
/// `duration_normal` both ways (`src/dialog/dialog.rs:558-568`, `:570-580`):
///
/// - `ScaleFade` (Windows, GNOME, Material) loses its scale: gpui-component
///   has no scaling entrance (`src/dialog/entrance.rs:14-27`).
/// - `FadeRise` (KDE) loses its rise: gpui-component has no rising entrance,
///   and its `FadeSlide` settles from just above the final position, the
///   opposite direction.
///
/// Reduced motion skips every entrance and every exit upstream (`:558-562`).
#[must_use]
pub fn dialog_entrance(n: Native<'_>) -> Option<DialogEntrance> {
    n.resolved.dialog.entrance.map(|style| match style {
        DialogEntranceStyle::ScaleFade | DialogEntranceStyle::FadeRise => DialogEntrance::Fade,
    })
}

/// `InputGroupButton` (`src/input/group.rs:602-605` → `:608`): the platform's
/// button radius, and nothing else.
///
/// gpui-component scales a control's radius with its size — an in-group
/// button is `XSmall` and gets `radius / 2`, `Button` does the same for its
/// small and large roundings (`src/button/button.rs:661-663`) — where
/// native-theme records one radius per widget, whatever its size. [`button`]
/// already restores it for a `Button`; this does the same for the button
/// nested in a field, whose height, width and padding the group sets so that
/// it fits, and which [`button`]'s own height would push out of the field.
#[must_use]
pub fn input_group_button(n: Native<'_>) -> StyleRefinement {
    input_group_button_from(n.resolved.button.border.corner_radius)
}

/// [`input_group_button`] of the button radius `radius`.
pub(crate) fn input_group_button_from(radius: f32) -> StyleRefinement {
    StyleRefinement::default().rounded(px(radius))
}

/// `DialogFooter` (`src/dialog/footer.rs:52` → `:56`).
#[must_use]
pub fn dialog_footer(n: Native<'_>) -> StyleRefinement {
    dialog_footer_from(n.resolved.dialog.button_gap)
}

/// [`dialog_footer`] of the gap between the buttons `gap`.
pub(crate) fn dialog_footer_from(gap: f32) -> StyleRefinement {
    StyleRefinement::default().gap(px(gap))
}

/// `DialogTitle` (`src/dialog/title.rs:42-43` → `:45`): the platform's line
/// height in place of upstream's `relative(1.25)` (`:44`).
///
/// The colour is carried because upstream sets none on the title
/// (`:39-46`), so it takes the dialog's text colour and the platform's
/// `dialog.title_font.color` displaces nothing. Today every preset's title
/// colour is the window's text colour, so this changes no pixel; it is what
/// honours a source that states a title colour of its own.
#[must_use]
pub fn dialog_title(n: Native<'_>) -> StyleRefinement {
    with_coloured_text(StyleRefinement::default(), &n.resolved.dialog.title_font, n)
}

/// `DialogDescription` (`src/dialog/description.rs:49` → `:51`).
///
/// The colour is carried because upstream labels the description with
/// `muted_foreground` (`:50`), and every preset states a dialog body colour
/// that is not the window's muted colour.
#[must_use]
pub fn dialog_description(n: Native<'_>) -> StyleRefinement {
    with_coloured_text(StyleRefinement::default(), &n.resolved.dialog.body_font, n)
}

/// The frame and the fill of a list view: `list.border`'s line width, colour
/// and radius, a clip to that radius, and `list.background_color`.
///
/// Neither `List` (`src/list/list.rs`, `RenderOnce for List<D>`) nor `Tree`
/// (`src/tree.rs`, `RenderOnce for Tree`) paints a border or a fill of its
/// own: each refines a plain `div()` and leaves both to the application, where
/// `DataTable` draws one from `Theme::radius` and `Theme::border` when it is
/// `bordered` (`src/table/data_table.rs:248-252`). Apply this to a `List` or a
/// `Tree` — both are `Styled` and the refinement lands on that outer `div` —
/// or to the box an application draws around one, and the three agree. There
/// is no tree theme in the model: a tree is a list view, and reads
/// `resolved.list`.
///
/// The fill is this builder's because nothing upstream paints one: a
/// `ListItem` fills only a hovered and a selected row
/// (`src/list/list_item.rs:225-233`, `:257-264`), and `ThemeColor::list`,
/// which the connector fills with the same colour, has no reader outside the
/// theme schema's fallbacks (`src/theme/schema.rs:985-986`, `:1020`).
///
/// The clip keeps the rows inside the frame; how it meets the rounded corners
/// depends on the core. GPUI Fast clips the children of a rounded box that
/// clips both axes to its curved padding edge (gpui-fast 0.1.15
/// `src/fast/rounded_clip.rs:68-104`), so a row's square fill is cut at the
/// curve. gpui-pre clips them to the frame's rectangle (gpui-pre 0.3.12
/// `src/window.rs:2453-2461`, `ContentMask`: "only rectangular content masks
/// are supported"), so a square fill at a corner shows past the curve there.
/// The application rounds a fill that meets the frame by its inner radius,
/// `corner_radius` less `line_width`: [`list_item`] sets no radius.
#[must_use]
pub fn list(n: Native<'_>) -> StyleRefinement {
    let l = &n.resolved.list;
    let b = &l.border;
    list_from(
        b.line_width,
        rgba_to_hsla(b.color),
        b.corner_radius,
        rgba_to_hsla(l.background_color),
    )
}

/// [`list`] of an edge `border_width` wide in `border_color`, corners of
/// `radius` and the fill `background`.
pub(crate) fn list_from(
    border_width: f32,
    border_color: Hsla,
    radius: f32,
    background: Hsla,
) -> StyleRefinement {
    StyleRefinement::default()
        .border(px(border_width))
        .border_color(border_color)
        .rounded(px(radius))
        .bg(background)
        .overflow_hidden()
}

/// Declarative `Table` (`src/table/table.rs:111` → `:114`); the rows are inner
/// elements, out of the caller's reach, which only upstream can change.
#[must_use]
pub fn table(n: Native<'_>) -> StyleRefinement {
    with_text(StyleRefinement::default(), &n.resolved.list.item_font, n)
}

/// `Progress` (`src/progress/progress.rs:128-129` → `:130`); the fill copies
/// the caller's radii (`:92-94, 137, 147`), so height and radius are exact.
#[must_use]
pub fn progress(n: Native<'_>) -> StyleRefinement {
    let p = &n.resolved.progress_bar;
    progress_from(p.track_height, p.border.corner_radius, p.min_width)
}

/// [`progress`] of the track's height, corner radius and minimum width.
pub(crate) fn progress_from(height: f32, radius: f32, min_width: f32) -> StyleRefinement {
    StyleRefinement::default()
        .h(px(height))
        .rounded(px(radius))
        .min_w(px(min_width))
}

/// For `GroupBox::content_style` (`src/group_box.rs:107`), applied to the
/// content surface (`:172-177`), which 0.9.1 nests in a column that also
/// holds the optional footer (`:167-168`).
///
/// The fill is `card.background_color` on every variant: the refinement
/// comes last (`:177`), over the Fill variant's `group_box` token (`:145`),
/// and on a Normal or Outline box, which paints none of its own (`:144`,
/// `:146`).
#[must_use]
pub fn group_box_content(n: Native<'_>) -> StyleRefinement {
    let c = &n.resolved.card;
    group_box_content_from(&CardFrame {
        padding: sides_of(&c.border.padding),
        radius: Some(c.border.corner_radius),
        border_width: Some(c.border.line_width),
        border_color: Some(rgba_to_hsla(c.border.color)),
        background: rgba_to_hsla(c.background_color),
    })
}

/// The theme's values [`group_box_content`] is made of, read from either model.
pub(crate) struct CardFrame {
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) radius: Option<f32>,
    pub(crate) border_width: Option<f32>,
    pub(crate) border_color: Option<Hsla>,
    pub(crate) background: Hsla,
}

/// [`group_box_content`] of the card `c`; unstated, its border and radius are gpui-component's.
pub(crate) fn group_box_content_from(c: &CardFrame) -> StyleRefinement {
    let r = padding(StyleRefinement::default(), c.padding);
    let r = c.radius.into_iter().fold(r, |r, v| r.rounded(px(v)));
    match (c.border_width, c.border_color) {
        (Some(width), Some(color)) => r.border(px(width)).border_color(color).bg(c.background),
        _ => r.bg(c.background),
    }
}

/// For `AccordionItem::title_style` (`src/accordion.rs:220`, applied `:301-307`).
///
/// The title's colour is carried because upstream sets `foreground` on an
/// open item's title row one line before the refinement (`:306` → `:307`)
/// and none on a closed one's, and draws no disabled colour of its own:
/// `expander.font.color` displaces `foreground` there and nothing here. Today
/// every preset's expander text is the window's text colour, so this changes
/// no pixel; it is what honours a source that states a colour of its own.
#[must_use]
pub fn accordion_title(n: Native<'_>) -> StyleRefinement {
    let e = &n.resolved.expander;
    accordion_title_from(e.header_height, rgba_to_hsla(e.font.color))
}

/// [`accordion_title`] of the header's height and text colour.
pub(crate) fn accordion_title_from(height: f32, text: Hsla) -> StyleRefinement {
    StyleRefinement::default().h(px(height)).text_color(text)
}

/// The edge of an `Accordion` and of each of its `AccordionItem`s:
/// `expander.border.color`, which each takes through `Styled`.
///
/// A bordered `Accordion` (upstream's default, `src/accordion.rs:37`) draws
/// one rounded card around its items, and each item but the last a line
/// under it, both in the `border` token and before the caller's refinement
/// (`:108-113` → `:114` on the Accordion, `:380-382` → `:384` on the item),
/// so the platform's colour wins on both. Only the colour: where no edge is
/// drawn -- an unbordered Accordion, the last item -- it colours nothing.
/// Today every preset's expander edge is the window's border colour, so this
/// changes no pixel; it is what honours a source that states one of its own.
#[must_use]
pub fn accordion(n: Native<'_>) -> StyleRefinement {
    accordion_from(rgba_to_hsla(n.resolved.expander.border.color), None)
}

/// [`accordion`] of the expander's border colour, and of its edge's width
/// where the theme draws no line, 0 (`None` keeps upstream's).
pub(crate) fn accordion_from(border: Hsla, width: Option<f32>) -> StyleRefinement {
    let style = StyleRefinement::default().border_color(border);
    match width {
        Some(width) => style.border(px(width)),
        None => style,
    }
}

/// For `AccordionItem::hover` (`src/accordion.rs:230-233`): the title row's
/// fill under the pointer, `expander.hover_background`, which the item lays
/// over the row there (`:322-324`), or nothing where the theme states none,
/// so the row stays as it is at rest. gpui-component draws no hover of its
/// own (`:227-229`), and none on a disabled item (`:322`). Pass it as
/// `item.hover(|_| geometry::accordion_hover(n))`.
#[must_use]
pub fn accordion_hover(n: Native<'_>) -> StyleRefinement {
    accordion_hover_from(n.resolved.expander.hover_background.map(rgba_to_hsla))
}

/// [`accordion_hover`] of the hovered header's fill, `None` where the theme
/// states none.
pub(crate) fn accordion_hover_from(fill: Option<Hsla>) -> StyleRefinement {
    match fill {
        Some(fill) => StyleRefinement::default().bg(fill),
        None => StyleRefinement::default(),
    }
}

/// The metrics `Checkbox` and `Radio` share; platform-facts §2.5 defines radio
/// metrics as the checkbox's with a circular indicator, so reading the
/// checkbox's fields for a radio is what the platform states rather than one
/// widget's value standing in for another's. Only the text colour separates
/// the two.
fn checkbox_metrics(n: Native<'_>) -> StyleRefinement {
    label_gap(n.resolved.checkbox.label_gap)
}

/// [`checkbox_metrics`] of the gap `gap` between the indicator and the label.
pub(crate) fn label_gap(gap: f32) -> StyleRefinement {
    StyleRefinement::default().gap(px(gap))
}

/// `Checkbox` (`src/checkbox.rs:281-293` → `:294`); the indicator is an inner
/// element, out of the caller's reach: upstream work (ROADMAP.md, *Upstream
/// receivers for the gpui connector*). The text size replaces upstream's
/// `input_text_size` (`:286-289`: XSmall `text_xs`, Small and Medium
/// `text_sm`, Large `text_base`).
///
/// No colour, although upstream does label the row with `foreground` (`:285`)
/// before this refinement: a `Checkbox::label` is wrapped in a div that sets
/// `foreground` itself (`:342-347`), so a carried colour would never reach it,
/// and the disabled hook applies `muted_foreground` and only *then* the
/// refinement (`:263-267`), so a carried colour would displace the disabled
/// colour of custom children. [`radio`], whose label child sets no colour of
/// its own, carries it.
///
/// The platform's line height lands on the row, over upstream's
/// `relative(1.)` (`:284`); the label column sets its own `relative(1.25)`
/// (`:337`), which stands, and on which upstream centres the indicator
/// (`:301-302`).
#[must_use]
pub fn checkbox(n: Native<'_>) -> StyleRefinement {
    with_text(checkbox_metrics(n), &n.resolved.checkbox.font, n)
}

/// `Radio` (`src/radio.rs:218-230` → `:231`): [`checkbox`]'s metrics, and the
/// colour [`checkbox`] cannot take. The text size replaces upstream's
/// `input_text_size` (`:227-230`), the same ladder as [`checkbox`]'s.
///
/// The colour is carried for the same reason as [`list_item`]: upstream labels
/// the row with `foreground` (`:220`) before applying this refinement, and its
/// disabled muting is on the label child (`:261-262`), which wins over
/// whatever the row carries. The line height, as for [`checkbox`], lands on
/// the row (over `:222`), and the label column keeps its own `relative(1.25)`
/// (`:255`).
#[must_use]
pub fn radio(n: Native<'_>) -> StyleRefinement {
    with_coloured_text(checkbox_metrics(n), &n.resolved.checkbox.font, n)
}

/// The metrics `Select` and `Combobox` share; only the text colour separates
/// the two.
///
/// Height by the control-height rule (module doc): the stated height at a
/// text-scaling factor of 1 or less replaces upstream's own `h_8` for
/// `Size::Medium` (`input_size`, `sizing.rs:256-257`, `:281-284`), which the
/// trigger sets before the refinement (`select.rs:578` → `:580`,
/// `combobox.rs:1014` → `:1016`).
///
/// The stated padding sides reach the trigger: upstream pads it
/// (`input_size`, `select.rs:578`, `combobox.rs:1014`) before the refinement
/// (`select.rs:580`, `combobox.rs:1016`), so the refinement wins, and no inner
/// element pads again. The right side is the exception where the theme
/// states `combo_box.arrow_area_width`: the platform then measures its right
/// side to a separate arrow column (WinUI's 38px column, Breeze's 20px one;
/// docs/platform-facts.md §2.24), and gpui's trigger has none — its caret
/// sits inside the padded row (`select.rs:626-627` in the row at
/// `:591-633`, `combobox.rs:673-674` in the row at `:1027-1046`). A right
/// side measured to a column the trigger does not have is not applied, and
/// upstream's own right padding (`input_px`, `select.rs:578`,
/// `combobox.rs:1014`) stands. Without an arrow column the stated right side
/// is measured to the text, and is applied like the others.
///
/// The edge is `combo_box.border.line_width` wide, over upstream's `border_1`
/// (`select.rs:569`, `combobox.rs:1005`): a platform whose trigger has no line
/// at rest (adwaita's 0, `docs/platform-facts.md` §2.24) draws none.
fn combo_box_metrics(n: Native<'_>) -> ComboFrame {
    let c = &n.resolved.combo_box;
    ComboFrame {
        field: FieldFrame {
            min_height: Some(c.min_height),
            padding: sides_of(&c.border.padding),
            radius: c.border.corner_radius,
            border_width: c.border.line_width,
        },
        arrow_area: c.arrow_area_width.is_some(),
        min_width: c.min_width,
    }
}

/// The theme's values a combo box trigger's frame is made of, read from
/// either model: the field's frame, whether the theme states an arrow
/// column, and the minimum width.
pub(crate) struct ComboFrame {
    pub(crate) field: FieldFrame,
    pub(crate) arrow_area: bool,
    pub(crate) min_width: f32,
}

/// [`combo_box_metrics`]' refinement of the frame `c`.
fn combo_frame(c: &ComboFrame, text_scale: f32) -> StyleRefinement {
    let [top, right, bottom, left] = c.field.padding;
    let right = if c.arrow_area { None } else { right };
    let f = FieldFrame {
        padding: [top, right, bottom, left],
        ..c.field
    };
    field_frame(StyleRefinement::default(), &f, text_scale).min_w(px(c.min_width))
}

/// [`select`] of the frame `c` and the font `font`.
pub(crate) fn select_from(
    c: &ComboFrame,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    coloured_text(combo_frame(c, text_scale), font, line_height)
}

/// [`combobox`] of the frame `c` and the font `font`.
pub(crate) fn combobox_from(
    c: &ComboFrame,
    font: &Font<'_>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    text(combo_frame(c, text_scale), font, line_height)
}

/// `Select` (`src/select.rs:569-579` → `:580`); the arrow is an inner element,
/// out of the caller's reach: upstream work (ROADMAP.md, *Upstream receivers
/// for the gpui connector*).
/// Height by the control-height rule (module doc), through `h`, in place of
/// upstream's `h_8` at a text-scaling factor of 1 or less.
///
/// The stated padding sides reach the trigger: upstream pads it
/// (`input_size`, `select.rs:578`) before the refinement (`:580`), so the
/// refinement wins, and no inner element pads again. Where the theme states
/// `combo_box.arrow_area_width`, the right side is not applied and
/// upstream's own stands: the platform measures it to an arrow column, and
/// the caret sits inside the padded trigger (`select.rs:626-627`, in the row
/// at `:591-633`), which has none (see the shared metrics, and
/// docs/platform-facts.md §2.24).
///
/// The colour is carried for the same reason as [`list_item`]: upstream labels
/// the trigger with `foreground` through `input_style`
/// (`src/input/input.rs:126`, applied at `select.rs:573`) before applying this
/// refinement. It is safe here although the same helper's disabled branch
/// returns `muted_foreground` before the refinement too
/// (`src/input/input.rs:120-124`), because `Select` re-mutes its title *child*
/// when disabled (`select.rs:511-513`) and a child wins over the trigger.
#[must_use]
pub fn select(n: Native<'_>) -> StyleRefinement {
    select_from(
        &combo_box_metrics(n),
        &font_of(&n.resolved.combo_box.font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// `Combobox` (`src/combobox.rs:999-1015` → `:1016`): [`select`]'s metrics, and
/// the colour [`select`] can take but this cannot.
///
/// The metrics are the height and the padding sides, and the right side
/// follows the same rule: beside a stated `combo_box.arrow_area_width` it is
/// upstream's own, because the caret sits inside the padded trigger
/// (`combobox.rs:673-674`, in the row at `:1027-1046`).
///
/// Upstream labels the trigger with the same `input_style` `foreground`
/// (`:1009`), but its disabled branch (`src/input/input.rs:120-124`) delivers
/// `muted_foreground` through that same call, before the refinement at `:1016`,
/// and the selected-title child (`:603-609`) sets no colour to re-mute with —
/// so a carried colour would beat the disabled colour instead of yielding to
/// it. A disabled trigger takes the platform's disabled text colour from
/// [`combo_box_fill`] instead.
#[must_use]
pub fn combobox(n: Native<'_>) -> StyleRefinement {
    combobox_from(
        &combo_box_metrics(n),
        &font_of(&n.resolved.combo_box.font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// `TitleBar` (`src/title_bar.rs:339` → `:349`); the height has no theme field.
///
/// Upstream sets no text colour on the bar (`:332-349` paints the fill and the
/// border, then refines), so the route is open and the carried colour displaces
/// nothing. It is worth carrying: the KDE reader states
/// `window.title_bar_font.color` from `[WM] activeForeground`, which a colour
/// scheme is free to contrast with the window's own text.
#[must_use]
pub fn title_bar(n: Native<'_>) -> StyleRefinement {
    with_coloured_text(
        StyleRefinement::default(),
        &n.resolved.window.title_bar_font,
        n,
    )
}

/// A `TitleBar` of a window that is not the active one: the fill
/// `window.inactive_title_bar_background` and the text
/// `window.inactive_title_bar_text_color`. Apply it after [`title_bar`] while
/// gpui's `Window::is_window_active` is false (gpui-pre `src/window.rs:3204`);
/// gpui redraws the window when that changes (`:2181-2195`).
///
/// Colour, carried because neither `TitleBar` nor `ThemeColor` knows of a
/// window's activation: upstream paints every bar the same, a gradient from
/// `title_bar` mixed with `background` down to `title_bar`
/// (`src/title_bar.rs:22-37`, painted at `:345-348` and refined at `:349`).
/// The refinement's fill is that gradient drawn from the inactive fill in
/// place of `title_bar` -- `background` is `window.background_color`, as the
/// connector installs it -- so an inactive bar has the active one's shape,
/// and a theme whose inactive pair is the active one draws the same bar in
/// both states; its text colour replaces [`title_bar`]'s. A separate
/// builder, not a parameter of [`title_bar`], as [`button_disabled`] and
/// [`button_checked`] are for a Button's states: [`title_bar`]'s signature
/// stays, and an active bar takes nothing more.
#[must_use]
pub fn title_bar_inactive(n: Native<'_>) -> StyleRefinement {
    let w = &n.resolved.window;
    title_bar_inactive_from(
        rgba_to_hsla(w.inactive_title_bar_background),
        rgba_to_hsla(w.background_color),
        rgba_to_hsla(w.inactive_title_bar_text_color),
    )
}

/// [`title_bar_inactive`] of the inactive bar's fill `bar` and text colour
/// `text`, over the window's fill `background`.
pub(crate) fn title_bar_inactive_from(bar: Hsla, background: Hsla, text: Hsla) -> StyleRefinement {
    StyleRefinement::default()
        .bg(title_bar_gradient(bar, background))
        .text_color(text)
}

/// The weight of the bar's own colour in the colour its gradient starts
/// from, the window background's being the rest: upstream's
/// `default_title_bar_background` (`src/title_bar.rs:25-30`), which is
/// private.
const TITLE_BAR_GRADIENT_OWN: f32 = 0.55;

/// Upstream's title-bar fill (`src/title_bar.rs:22-37`) from `bar` and
/// `background`: a top-to-bottom gradient from `bar` mixed with
/// `background` in gamma-encoded RGB, [`TITLE_BAR_GRADIENT_OWN`] to the
/// rest, down to `bar` itself.
fn title_bar_gradient(bar: gpui::Hsla, background: gpui::Hsla) -> gpui::Background {
    let (b, w) = (bar.to_rgb(), background.to_rgb());
    let own = TITLE_BAR_GRADIENT_OWN;
    let rest = 1. - own;
    let start = gpui::Hsla::from(gpui::Rgba {
        r: b.r * own + w.r * rest,
        g: b.g * own + w.g * rest,
        b: b.b * own + w.b * rest,
        a: b.a * own + w.a * rest,
    });
    gpui::linear_gradient(
        180.,
        gpui::linear_color_stop(start, 0.),
        gpui::linear_color_stop(bar, 1.),
    )
}

/// A toolbar row (docs/platform-facts.md §2.13), the application's own or
/// gpui-component's `Toolbar`: its height the content's, at least
/// `toolbar.bar_height` where the platform states one -- KDE's and GNOME's
/// toolbars size to their content and state none (platform-facts.md:1390),
/// and a fixed height would be an invention there, so the refinement sets
/// the height to `auto`, and replaces the `min_h_8` gpui-component's
/// `Toolbar` sets at its Small size (toolbar.rs:253-255) with
/// `toolbar.bar_height` where the theme states one and with `auto`, the
/// content's height, where it states none; an application that wants a
/// fixed height or a floor sets one after the refinement --,
/// `toolbar.item_gap` between items where the theme states one, the
/// `toolbar.border` padding sides the platform states,
/// `toolbar.background_color`, and `toolbar.font`. An unstated side or gap
/// is left to the application.
///
/// The edge is the bar's bottom rule, `toolbar.border.color` at
/// `toolbar.border.line_width`, inside the bar, between it and the content
/// under it, as the theme states it: a width of 0 draws none. Neither
/// gpui-component's `Toolbar` nor gpui-base's draws an edge of its own
/// (`toolbar.rs:243-257`). Bottom only, not a frame, for parity:
/// docs/platform-facts.md §2.13 has no border row, and the other two
/// connectors draw the toolbar's border as one line under the bar -- egui's
/// toolbar role strokes it as the top panel's separator
/// (native-theme-egui `src/style/roles.rs:128-141`), and the iced connector's
/// `styles::toolbar_rule` is a `toolbar.border.line_width` rule under the
/// bar (native-theme-iced `src/styles.rs`, `toolbar_rule`).
///
/// The text colour displaces nothing: neither gpui-component's `Toolbar`
/// nor gpui-base's sets a colour on the row (`toolbar.rs:243-257`). Today
/// every preset's toolbar text is the window's text colour, so this changes
/// no pixel; it is what honours a source that states one of its own.
#[must_use]
pub fn toolbar(n: Native<'_>) -> StyleRefinement {
    let t = &n.resolved.toolbar;
    toolbar_from(
        &ToolbarFrame {
            bar_height: t.bar_height,
            item_gap: t.item_gap,
            padding: sides_of(&t.border.padding),
            background: rgba_to_hsla(t.background_color),
            border_width: t.border.line_width,
            border_color: rgba_to_hsla(t.border.color),
        },
        &font_of(&t.font, n),
        n.resolved.defaults.line_height,
    )
}

/// The theme's values [`toolbar`] is made of, read from either model.
pub(crate) struct ToolbarFrame {
    pub(crate) bar_height: Option<f32>,
    pub(crate) item_gap: Option<f32>,
    pub(crate) padding: [Option<f32>; 4],
    pub(crate) background: Hsla,
    pub(crate) border_width: f32,
    pub(crate) border_color: Hsla,
}

/// [`toolbar`] of the bar `t` and the font `font`.
pub(crate) fn toolbar_from(t: &ToolbarFrame, font: &Font<'_>, line_height: f32) -> StyleRefinement {
    let r = coloured_text(StyleRefinement::default(), font, line_height).h_auto();
    let r = match t.bar_height {
        Some(h) => r.min_h(px(h)),
        None => r.min_h_auto(),
    };
    let r = match t.item_gap {
        Some(g) => r.gap(px(g)),
        None => r,
    };
    padding(r, t.padding)
        .bg(t.background)
        .border_b(px(t.border_width))
        .border_color(t.border_color)
}

// --- Size helpers (spec §9.3) -------------------------------------------------

/// `Spinner::with_size` (`src/spinner.rs:53-65` → `Icon`, `src/icon.rs:226`;
/// 0.6.4 merged the two sizing arms 0.6.0 had at `:166` and `:195`).
#[must_use]
pub fn spinner_size(n: Native<'_>) -> Size {
    spinner_size_from(n.resolved.spinner.diameter)
}

/// [`spinner_size`] of the spinner's diameter.
pub(crate) fn spinner_size_from(diameter: f32) -> Size {
    Size::Size(px(diameter))
}

/// `DataTable::with_size`: `list.row_height` as `Size::Size`, or upstream's own
/// Medium row height where the theme states none. Above a text-scaling factor
/// of 1 the row is at least the scaled `list.item_font`'s line box at
/// `defaults.line_height`, rounded up, upstream's own top and bottom cell
/// padding (`Size::table_cell_padding`, `src/sizing.rs:89-94`) and the row's
/// 1 px bottom border (`border_b_1`, `src/table/state.rs:2375`): the
/// control-height rule (module doc), computed here because upstream gives
/// every row this height (`src/table/state.rs:2344`, `:2373`), its border
/// inside it, and clips each cell to it (`:1567-1573`).
///
/// Under `Size::Size` gpui-component sets the row height verbatim
/// (`src/sizing.rs:57-64`) and the cells no text size (`:323-333`), so they
/// inherit — refine the table's container with [`table`] and they take
/// `list.item_font`. The Medium cell padding stands (`:89-94`). At
/// `Size::Medium` the cells are `text_sm`: 0.875 of the platform
/// font.
#[must_use]
pub fn data_table_size(n: Native<'_>) -> Size {
    let l = &n.resolved.list;
    data_table_size_from(
        l.row_height,
        scaled_text_size(&l.item_font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// [`data_table_size`] of the stated row height `row_height`, the scaled
/// size `font_size` of `list.item_font`, the line height `line_height` and
/// the text-scaling factor `text_scale`.
pub(crate) fn data_table_size_from(
    row_height: Option<f32>,
    font_size: f32,
    line_height: f32,
    text_scale: f32,
) -> Size {
    let stated = row_height.map_or_else(|| Size::Medium.table_row_height(), px);
    Size::Size(row_height_fit(stated, font_size, line_height, text_scale))
}

/// For `DataTable::header_row_height` (`src/table/data_table.rs:151`):
/// `list.header_height`, grown above a text-scaling factor of 1 as
/// [`data_table_size`] grows a row, or `None` where the theme states none, so
/// the header keeps the body rows' height, which upstream gives an unset
/// header (`src/table/state.rs:840-844`) and [`data_table_size`] sets.
///
/// It grows with `list.item_font`, the font the header's text is drawn in: a
/// `Size::Size` header cell sets no text size (`src/table/state.rs:1940`
/// through `render_cell`, `src/sizing.rs:323-333`), so it inherits the
/// container's, which [`table`] sets; `list.header_font` reaches only the
/// header's text colour (`ThemeColor::table_head_foreground`).
#[must_use]
pub fn list_header_height(n: Native<'_>) -> Option<Pixels> {
    let l = &n.resolved.list;
    list_header_height_from(
        l.header_height,
        scaled_text_size(&l.item_font, n),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// [`list_header_height`] of the stated header height `header_height`, with
/// [`data_table_size_from`]'s other inputs.
pub(crate) fn list_header_height_from(
    header_height: Option<f32>,
    font_size: f32,
    line_height: f32,
    text_scale: f32,
) -> Option<Pixels> {
    header_height.map(|h| row_height_fit(px(h), font_size, line_height, text_scale))
}

/// The bottom border upstream draws under a `DataTable` row and under its
/// header row, inside the row's height: `border_b_1()` (`src/table/state.rs:2375`,
/// the header's `:2187-2188`), 1 px (gpui-pre-macros 0.3.12 `src/styles.rs:1336-1340`).
const TABLE_ROW_BORDER: f32 = 1.0;

/// A `DataTable` row's height by the control-height rule (module doc): at a
/// text-scaling factor of 1 or less `stated`, verbatim; above 1 at least the
/// line box of the scaled font size `font_size` at the line height
/// `line_height` (`defaults.line_height`), rounded up, upstream's own top and
/// bottom cell padding for `Size::Size` and the row's bottom border
/// ([`TABLE_ROW_BORDER`]). A `Size` is a number, so the growth the
/// single-line controls get from an automatic height is computed here.
fn row_height_fit(stated: Pixels, font_size: f32, line_height: f32, text_scale: f32) -> Pixels {
    if text_scale <= 1.0 {
        return stated;
    }
    let padding = Size::Size(stated).table_cell_padding();
    let line = (font_size * line_height).ceil();
    let fit = line + f32::from(padding.top) + f32::from(padding.bottom) + TABLE_ROW_BORDER;
    px(f32::from(stated).max(fit))
}

/// `Icon::with_size` for toolbar icons: `toolbar.icon_size`, which inherits
/// `defaults.icon_sizes.toolbar` where a platform states no toolbar-specific size.
#[must_use]
pub fn icon_size_toolbar(n: Native<'_>) -> Size {
    icon_size(n.resolved.toolbar.icon_size)
}

/// `Icon::with_size` for small icons (`defaults.icon_sizes.small`).
#[must_use]
pub fn icon_size_small(n: Native<'_>) -> Size {
    icon_size(n.resolved.defaults.icon_sizes.small)
}

/// `Icon::with_size` for large icons (`defaults.icon_sizes.large`).
#[must_use]
pub fn icon_size_large(n: Native<'_>) -> Size {
    icon_size(n.resolved.defaults.icon_sizes.large)
}

/// `Icon::with_size` for dialog icons (`defaults.icon_sizes.dialog`).
#[must_use]
pub fn icon_size_dialog(n: Native<'_>) -> Size {
    icon_size(n.resolved.defaults.icon_sizes.dialog)
}

/// `Icon::with_size` for panel icons (`defaults.icon_sizes.panel`).
#[must_use]
pub fn icon_size_panel(n: Native<'_>) -> Size {
    icon_size(n.resolved.defaults.icon_sizes.panel)
}

/// The `Size` of an icon `size` pixels square.
pub(crate) fn icon_size(size: f32) -> Size {
    Size::Size(px(size))
}

// --- Scroll containers --------------------------------------------------------

/// The strip a vertical scrollbar needs beside the content it scrolls: the
/// platform's groove width as right padding where its scrollbars are not
/// overlays, and nothing where they are.
///
/// gpui-component overlays its scrollbar on the scroll area whatever the
/// platform does — `Scrollable` "renders the original element as the scroll
/// area and overlays scrollbars" (`src/scroll/scrollable.rs`) — and gpui-base
/// draws the vertical track flush with that area's right edge, at the track
/// width this connector installed for it (gpui-base
/// `src/scrollbar.rs:1427-1451`). Where `scrollbar.overlay_mode` is false —
/// every bundled preset but adwaita, ios-13, macos-monterey and macos-tahoe:
/// kde-breeze, windows-11, material-3 and the community themes — [`crate::apply`]
/// also asks for an always-visible bar, so a content element that fills the
/// scroll area runs underneath it. Where the theme states no track as well (a
/// transparent `scrollbar.track_color`: kde-breeze, windows-11), that content
/// shows through the bar, a row's hover fill and text or cells that reach the
/// edge among it; the gutter keeps it clear of the bar. The width
/// is read back from [`crate::base_layer::scrollbar_geometry`], the one that
/// was written onto gpui-base, so the two cannot drift apart.
///
/// Apply it to the element the container scrolls, not around the container:
/// `overflow_y_scrollbar` keeps the caller's own element as the scroll content
/// (`src/scroll/scrollable.rs`, `Scrollable::render`), so padding on it is
/// padding inside the scrolled box and the bar lands beside it.
#[must_use]
pub fn scrollbar_gutter(n: Native<'_>) -> StyleRefinement {
    scrollbar_gutter_from(
        n.resolved.scrollbar.overlay_mode,
        crate::base_layer::scrollbar_geometry(n.resolved).track_width,
    )
}

/// [`scrollbar_gutter`] of scrollbars that are overlays where `overlay`, in
/// a track `track_width` wide.
pub(crate) fn scrollbar_gutter_from(overlay: bool, track_width: Pixels) -> StyleRefinement {
    if overlay {
        return StyleRefinement::default();
    }
    StyleRefinement::default().pr(track_width)
}

// --- Builder helpers (spec §9.3) ----------------------------------------------

/// For `Dialog::max_w` (`src/dialog/dialog.rs:519`).
#[must_use]
pub fn dialog_max_width(n: Native<'_>) -> Pixels {
    px(n.resolved.dialog.max_width)
}

/// An `Input`'s height rule alone: the line height and height [`input`]
/// sets, and nothing else of its refinement.
///
/// A single-line `Input` takes it through `StyledExt::refine_style`, the
/// caller's style, which `Input` refines its root with last
/// (`src/input/input.rs:808`). Above a text-scaling factor of 1 the rule's
/// height is automatic, so the field then grows around its own drawn text
/// and padding -- upstream's, unless the caller also gives it the
/// platform's.
#[must_use]
pub fn input_height(n: Native<'_>) -> StyleRefinement {
    input_height_from(
        Some(n.resolved.input.min_height),
        n.resolved.defaults.line_height,
        n.accessibility.text_scale_factor(),
    )
}

/// [`input_height`] of the stated height `min_height`.
pub(crate) fn input_height_from(
    min_height: Option<f32>,
    line_height: f32,
    text_scale: f32,
) -> StyleRefinement {
    height_rule(
        line_height_of(StyleRefinement::default(), line_height),
        min_height,
        text_scale,
    )
}

/// The fill of an `Input` root (`src/input/input.rs:715-726`, painted at
/// `:800`, refined at `:808`), for a field built with `disabled`: the
/// platform's `input.background_color`, or disabled its
/// `input.disabled_background` and its text in `input.disabled_text_color`.
/// Apply it after [`input`].
///
/// Colour, not geometry, and carried for the reason the builders that carry a
/// text colour carry it (module doc): no `ThemeColor` field maps to it. Upstream fills an enabled
/// field with `Theme::input_background`, which is the window's `background`
/// in a light theme and `input` mixed with transparent in a dark one
/// (`theme/mod.rs:493-499`), and a disabled one with `input` mixed with
/// transparent at half opacity (`input/input.rs:119-122`, `:722-726`); the
/// `input` token is the field's border (`contract.rs`'s `input` row), so
/// neither fill can be the platform's. The fill is painted before the
/// caller's refinement, so the refinement's wins -- in either state, which is
/// why the caller passes the state the field is built with: a field refined
/// with the enabled fill would lose its disabled look. Disabled, the field is
/// also faded by `input.disabled_opacity`: a platform dims by its disabled
/// colours or by that opacity, and its data makes the other an identity
/// (docs/platform-facts.md §2.1.6), so a platform that states no disabled
/// fill (`input.disabled_background` is `None`) gets the enabled fill, faded.
///
/// The disabled text colour replaces [`input`]'s `input.font.color` on the
/// root, whose colour gpui-base paints the field's text in; it feeds
/// gpui-base's dim rather than replacing it, since the editor halves the
/// alpha of a disabled field's text whatever its colour (gpui-base
/// `input/base/element.rs:3184-3185`), and the field's
/// `input.disabled_opacity` fades it with the rest of the field.
#[must_use]
pub fn input_fill(n: Native<'_>, disabled: bool) -> StyleRefinement {
    let i = &n.resolved.input;
    field_fill(
        &FieldFill {
            rest: rgba_to_hsla(i.background_color),
            disabled_fill: i.disabled_background.map(rgba_to_hsla),
            disabled_text: rgba_to_hsla(i.disabled_text_color),
            disabled_opacity: i.disabled_opacity,
        },
        disabled,
    )
}

/// The theme's values a field's fill is made of ([`input_fill`],
/// [`combo_box_fill`]), read from either model: the fill at rest, the
/// disabled fill where the theme states one, the disabled text colour and
/// opacity.
pub(crate) struct FieldFill {
    pub(crate) rest: Hsla,
    pub(crate) disabled_fill: Option<Hsla>,
    pub(crate) disabled_text: Hsla,
    pub(crate) disabled_opacity: f32,
}

/// [`input_fill`] and [`combo_box_fill`] of the fill `f`.
pub(crate) fn field_fill(f: &FieldFill, disabled: bool) -> StyleRefinement {
    if disabled {
        StyleRefinement::default()
            .bg(f.disabled_fill.unwrap_or(f.rest))
            .text_color(f.disabled_text)
            .opacity(unit(f.disabled_opacity))
    } else {
        StyleRefinement::default().bg(f.rest)
    }
}

/// The fill of a `Select` or `Combobox` trigger (`src/select.rs:572`,
/// `src/combobox.rs:1008`, refined at `select.rs:580` and `combobox.rs:1016`),
/// for a trigger built with `disabled`: `combo_box.background_color`, or
/// disabled `combo_box.disabled_background` (the enabled fill where the theme
/// states none) and the text in `combo_box.disabled_text_color`, faded by
/// `combo_box.disabled_opacity`. Apply it after [`select`] or [`combobox`].
///
/// Colour, carried for the reason [`input_fill`] is: upstream fills an
/// enabled trigger with `Theme::input_background` and a disabled one with the
/// `input` token mixed toward transparent (`input_style`,
/// `src/input/input.rs:118-128`), and no `ThemeColor` field maps to the
/// platform's combo box fill. Disabled, the fade replaces upstream's
/// `opacity(0.5)` on the trigger (`select.rs:574`, `combobox.rs:1010`), both
/// set before the refinement: a platform dims by its disabled colours or by
/// that opacity, and its data makes the other an identity
/// (docs/platform-facts.md §2.1.6).
///
/// The disabled text colour reaches a `Combobox`'s selected text: its
/// trigger takes `muted_foreground` from `input_style` before the refinement
/// (`input/input.rs:120-124` → `combobox.rs:1009` → `:1016`), and the title
/// elements set none (`combobox.rs:588-609`). It does not reach a `Select`'s
/// title, which re-mutes itself when disabled (`select.rs:511-512`), nor the
/// placeholder or the caret of either, which are `muted_foreground` on
/// elements of their own (`select.rs:479`, `:624-627`; `combobox.rs:575`,
/// `:670-674`).
#[must_use]
pub fn combo_box_fill(n: Native<'_>, disabled: bool) -> StyleRefinement {
    let c = &n.resolved.combo_box;
    field_fill(
        &FieldFill {
            rest: rgba_to_hsla(c.background_color),
            disabled_fill: c.disabled_background.map(rgba_to_hsla),
            disabled_text: rgba_to_hsla(c.disabled_text_color),
            disabled_opacity: c.disabled_opacity,
        },
        disabled,
    )
}

/// An opacity for gpui: clamped to 0–1, and 1 (no fade) where it is not a
/// finite number.
fn unit(opacity: f32) -> f32 {
    if opacity.is_finite() {
        opacity.clamp(0., 1.)
    } else {
        1.
    }
}

/// The fill and label colour of a disabled `Button`: the platform's
/// `button.disabled_background`, or `button.background_color` where it states
/// none, and `button.disabled_text_color`, the whole button faded by
/// `button.disabled_opacity` (docs/platform-facts.md §2.1.6: the data makes
/// the mechanism the platform does not use an identity). Apply it after
/// [`button`], to a Button built disabled, only.
///
/// Colour, not geometry, carried because no `ThemeColor` field reaches it:
/// upstream paints a disabled Default button with `input_background()` at
/// half opacity and its label with `muted_foreground` at half opacity
/// (`src/button/button.rs:1358-1404`, the label at `:1369`), literals of its
/// own. Its disabled
/// style replays the caller's refinement over its own (`:830-836`), so the
/// refinement's colours win there -- and at rest too (`:764`), which is why
/// an enabled Button must not take it.
#[must_use]
pub fn button_disabled(n: Native<'_>) -> StyleRefinement {
    let b = &n.resolved.button;
    button_disabled_from(
        b.disabled_background.map(rgba_to_hsla),
        rgba_to_hsla(b.background_color),
        rgba_to_hsla(b.disabled_text_color),
        b.disabled_opacity,
    )
}

/// [`button_disabled`] of the disabled fill `fill` (`None` where the theme
/// states none), the resting fill `rest`, the label colour `text` and the
/// opacity `opacity`.
pub(crate) fn button_disabled_from(
    fill: Option<Hsla>,
    rest: Hsla,
    text: Hsla,
    opacity: f32,
) -> StyleRefinement {
    StyleRefinement::default()
        .bg(fill.unwrap_or(rest))
        .text_color(text)
        .opacity(unit(opacity))
}

/// The fill and label colour of a toggle `Button` that is on
/// (`Button::selected(true)`): `button.checked_background` and
/// `button.checked_text_color`, or, where the theme states none, the pressed
/// pair, `button.active_background` and `button.active_text_color`
/// (docs/platform-facts.md §2.3: Breeze, WinUI, libadwaita and Material state
/// a checked pair, AppKit none). Where neither fill is stated the refinement
/// sets none, and upstream's selected fill stands.
///
/// Colour, not geometry, carried because no `ThemeColor` field reaches it:
/// upstream fills a selected Default button with its `button_active` token
/// and letters it in `button_foreground` (`src/button/button.rs`,
/// `ButtonVariant::selected`), and replays the caller's refinement over that
/// state, so the refinement's colours win. Apply it after [`button`], to a
/// selected Button only.
#[must_use]
pub fn button_checked(n: Native<'_>) -> StyleRefinement {
    let b = &n.resolved.button;
    button_checked_from(
        b.checked_text_color.map(rgba_to_hsla),
        Some(rgba_to_hsla(b.active_text_color)),
        b.checked_background.map(rgba_to_hsla),
        b.active_background.map(rgba_to_hsla),
    )
}

/// [`button_checked`] of the checked label colour and fill, each `None`
/// where the theme states none, and the pressed ones, which stand in for
/// them there; where neither label is given the refinement sets no text
/// colour, and upstream's selected label stands. The 0.8.0 builder gives no
/// pressed pair (spec §10, rule 0a).
pub(crate) fn button_checked_from(
    checked_text: Option<Hsla>,
    pressed_text: Option<Hsla>,
    checked_fill: Option<Hsla>,
    pressed_fill: Option<Hsla>,
) -> StyleRefinement {
    let r = match checked_text.or(pressed_text) {
        Some(color) => StyleRefinement::default().text_color(color),
        None => StyleRefinement::default(),
    };
    match checked_fill.or(pressed_fill) {
        Some(fill) => r.bg(fill),
        None => r,
    }
}

/// The rest state of a toolbar `Button` built on
/// [`variants::toolbar_button`](crate::next::variants::toolbar_button): where the
/// theme states `toolbar.button_hover_border_color`, a transparent fill, a
/// transparent border `button.border.line_width` wide, as [`button`] sets the
/// width, and each side of `button.border.padding` the theme states less that
/// width, floored at 0; nothing where it states no outline (the variant's
/// colour then stays transparent, as `ghost_button`'s).
///
/// Where the theme states the outline, the variant's colour is the edge
/// colour, which upstream draws as the border in every state and mixes
/// toward transparent into the fill at rest (gpui-component 0.10.0
/// `src/button/button.rs:1044`), with no border width for a custom variant
/// (`:727-732`): this hides both at rest and gives the edge its width. gpui
/// lays the border out, so the padding is reduced by it and the button keeps
/// its size. It assumes the caller pads the button with
/// `button.border.padding`, as [`button`] and the showcase's tool buttons do:
/// on a button padded otherwise it replaces the padding of each stated side
/// with that side less the width. A side the theme leaves unstated is not
/// set, and the border makes the button that much wider there. Upstream
/// replays the refinement over the selected and disabled states too
/// (`:836-850`). Apply it before [`toolbar_button_checked`].
#[must_use]
pub fn toolbar_button_rest(n: Native<'_>) -> StyleRefinement {
    let b = &n.resolved.button;
    toolbar_button_rest_from(
        n.resolved.toolbar.button_hover_border_color.is_some(),
        b.border.line_width,
        sides_of(&b.border.padding),
    )
}

/// [`toolbar_button_rest`] where the theme states the hover outline
/// (`outlined`), of the button's border width `w` and padding sides.
pub(crate) fn toolbar_button_rest_from(
    outlined: bool,
    w: f32,
    [top, right, bottom, left]: [Option<f32>; 4],
) -> StyleRefinement {
    if !outlined {
        return StyleRefinement::default();
    }
    let less = |side: Option<f32>| side.map(|v| (v - w).max(0.0));
    let inside = [less(top), less(right), less(bottom), less(left)];
    padding(StyleRefinement::default(), inside)
        .bg(Hsla::transparent_black())
        .border(px(w))
        .border_color(Hsla::transparent_black())
}

/// The fill, text colour and pen of a toolbar Button that is on
/// (`Button::selected(true)`), over [`variants::toolbar_button`](crate::next::variants::toolbar_button):
/// `toolbar.button_checked_background`, lettered `button.checked_text_color`
/// (`button.active_text_color` where that is `None`); with no checked fill the
/// pressed one, `toolbar.button_active_background`, else `button.active_background`,
/// as [`button_checked`] falls back, the text the custom variant's one foreground;
/// with none of the three no fill (the variant's selected one, or none after
/// [`toolbar_button_rest`], whose transparent fill upstream replays). The pen is
/// `toolbar.button_checked_border_color` where stated, at [`toolbar_button_rest`]'s
/// width. A selected Button takes no hover or press style (gpui-component 0.10.0
/// `src/button/button.rs:733`, `:758`), so the pen stays under the pointer and
/// pressed. Apply it after [`toolbar_button_rest`], to a selected toolbar Button
/// only: upstream replays the refinement at rest too.
#[must_use]
pub fn toolbar_button_checked(n: Native<'_>) -> StyleRefinement {
    let t = &n.resolved.toolbar;
    let b = &n.resolved.button;
    toolbar_button_checked_from(&ToolbarChecked {
        button_checked_background: t.button_checked_background.map(rgba_to_hsla),
        button_active_background: t.button_active_background.map(rgba_to_hsla),
        button_checked_border_color: t.button_checked_border_color.map(rgba_to_hsla),
        checked_text_color: b.checked_text_color.map(rgba_to_hsla),
        active_text_color: Some(rgba_to_hsla(b.active_text_color)),
        active_background: b.active_background.map(rgba_to_hsla),
    })
}

/// The theme's values [`toolbar_button_checked`] is made of, read from either
/// model, each named after its 0.7.2 field and `None` where the theme states
/// none: the toolbar's (`toolbar.button_*`) and the push button's
/// (`button.checked_text_color`, `button.active_text_color`,
/// `button.active_background`). The 0.8.0 builder takes no fill or label of
/// another state (spec §10, rule 0a): it gives no `button_active_background`
/// and no `active_text_color`, and as `active_background` gpui-component's own
/// selected ghost's fill.
pub(crate) struct ToolbarChecked {
    pub(crate) button_checked_background: Option<Hsla>,
    pub(crate) button_active_background: Option<Hsla>,
    pub(crate) button_checked_border_color: Option<Hsla>,
    pub(crate) checked_text_color: Option<Hsla>,
    pub(crate) active_text_color: Option<Hsla>,
    pub(crate) active_background: Option<Hsla>,
}

/// [`toolbar_button_checked`] of the values `t`: with a checked fill, the text
/// colour `checked_text_color`, else `active_text_color`, else none set, so
/// the variant's own foreground letters it.
pub(crate) fn toolbar_button_checked_from(t: &ToolbarChecked) -> StyleRefinement {
    let text = t
        .button_checked_background
        .and(t.checked_text_color.or(t.active_text_color));
    let r = match text {
        Some(color) => StyleRefinement::default().text_color(color),
        None => StyleRefinement::default(),
    };
    match t
        .button_checked_background
        .or(t.button_active_background)
        .or(t.active_background)
    {
        Some(fill) => checked_pen(r.bg(fill), t),
        None => checked_pen(r, t),
    }
}

/// The rest look of a dialog's default Button where the theme gives it one
/// of its own (`button.default_button_background`, KDE): that fill, and a
/// border in `button.default_button_border_color`, else `button.border.color`
/// (docs/platform-facts.md §2.3). `None` where the theme states no fill: the
/// default button is then the primary one, `.primary()`. Apply it after
/// [`button`], which sets the border's width, over
/// [`variants::default_button`](crate::next::variants::default_button): upstream applies the refinement at rest,
/// under the variant's hover and press styles. An enabled Button only: a
/// disabled one takes [`button_disabled`] instead, since upstream replays a
/// refinement in the disabled state too and [`button_disabled`] sets no
/// border colour, so this frame would stand there.
#[must_use]
pub fn default_button_rest(n: Native<'_>) -> Option<StyleRefinement> {
    let b = &n.resolved.button;
    default_button_rest_from(
        b.default_button_background.map(rgba_to_hsla),
        b.default_button_border_color.map(rgba_to_hsla),
        rgba_to_hsla(b.border.color),
    )
}

/// [`default_button_rest`] of the default button's fill and frame, each
/// `None` where the theme states none, and the ordinary button's frame
/// `border`, which stands in for the default one there.
pub(crate) fn default_button_rest_from(
    fill: Option<Hsla>,
    frame: Option<Hsla>,
    border: Hsla,
) -> Option<StyleRefinement> {
    let fill = fill?;
    Some(
        StyleRefinement::default()
            .bg(fill)
            .border_color(frame.unwrap_or(border)),
    )
}

/// A row's height for [`menu_item`]: `stated`, a fixed height, by the
/// control-height rule ([`height_rule`]); where it is `None`, at least
/// `least`, a least height the content grows past (`min_h` is the border
/// box); nothing where both are `None`. A stated `menu.row_height` wins over
/// `menu.min_row_height` (docs/platform-facts.md §2.6).
fn row_height_rule(stated: Option<f32>, least: Option<f32>, text_scale: f32) -> StyleRefinement {
    match (stated, least) {
        (None, Some(least)) => StyleRefinement::default().min_h(px(least)),
        _ => height_rule(StyleRefinement::default(), stated, text_scale),
    }
}

/// `r` with a checked toolbar Button's pen ([`toolbar_button_checked`]): its
/// border colour `toolbar.button_checked_border_color` where the theme states
/// it, drawn at the width [`toolbar_button_rest`] gives the border; `r` as it
/// is where the theme states none.
fn checked_pen(r: StyleRefinement, t: &ToolbarChecked) -> StyleRefinement {
    match t.button_checked_border_color {
        Some(pen) => r.border_color(pen),
        None => r,
    }
}

/// The text colour of a selected `ListItem` (`ListItem::selected(true)`):
/// `list.selection_text_color`. Apply it after [`list_item`], to a selected
/// row only.
///
/// Colour, not geometry, carried because no `ThemeColor` field reaches it:
/// upstream marks a selected row by its fill alone, `list_active` (or
/// `accent`), painted after the refinement (`src/list/list_item.rs:257-264`),
/// which the `list_active` row gives `list.selection_background`, and leaves
/// its text the `foreground` it set before the refinement (`:205` → `:209`)
/// -- or [`list_item`]'s `list.item_font.color` -- which a platform that
/// letters its selected rows in a colour of their own (Breeze's white on its
/// accent) does not. A row that is not selectable is muted after the
/// refinement (`:235-237`), so its colour still wins.
///
/// The fill is `list_active` only while gpui-component's
/// `Theme::list.active_highlight` is true (gpui-component 0.9.1
/// `list_item.rs:258-259`), its default (gpui-base 0.9.1 `list_settings.rs:15`),
/// which this connector leaves alone. An application that turns it off gets
/// `accent`, the menu hover fill (`menu.hover_background`), lettered
/// `accent_foreground` (`menu.hover_text_color`), both set by upstream after the
/// refinement (0.9.1 `:260-262`), so this builder's colour does not reach that
/// row. Apply it only while `active_highlight` is on.
#[must_use]
pub fn list_item_selected(n: Native<'_>) -> StyleRefinement {
    list_item_selected_from(rgba_to_hsla(n.resolved.list.selection_text_color))
}

/// [`list_item_selected`] of the selected row's text colour `text`.
pub(crate) fn list_item_selected_from(text: Hsla) -> StyleRefinement {
    StyleRefinement::default().text_color(text)
}

/// `Link` (`src/link.rs:70-90`): `link.underline_enabled`, and the link's
/// font: its family, size, weight and style.
///
/// Upstream underlines a link at rest (`text_decoration_1`, `link.rs:77-78`)
/// before the caller's refinement (`:90`). Where the platform draws its links
/// without an underline (`link.underline_enabled` false), the refinement sets
/// the underline's thickness to zero, so none is painted; where it underlines
/// them, upstream's underline stands. The underline's colour, and the one
/// upstream adds on hover and press (`:79-88`), are upstream's: the model
/// states neither. The text colour is `ThemeColor::link`, the
/// `link.font.color` row. The fill is `link.background_color`: upstream paints
/// none (`link.rs:73-90`), so it displaces nothing, and every preset states a
/// transparent one, as inline links have none (`docs/inheritance-rules.toml:405`).
#[must_use]
pub fn link(n: Native<'_>) -> StyleRefinement {
    let l = &n.resolved.link;
    link_from(
        &font_of(&l.font, n),
        n.resolved.defaults.line_height,
        rgba_to_hsla(l.background_color),
        l.underline_enabled,
    )
}

/// [`link`] of the font `font`, the fill `background`, and whether the link
/// is underlined at rest.
pub(crate) fn link_from(
    font: &Font<'_>,
    line_height: f32,
    background: Hsla,
    underlined: bool,
) -> StyleRefinement {
    let r = text(StyleRefinement::default(), font, line_height).bg(background);
    if underlined { r } else { r.text_decoration_0() }
}

// --- Layout accessors (spec §9.5) ---------------------------------------------
// The input is `Theme::layout` on the preset path and `SystemTheme.layout` on
// the system path. There is no receiver to map these into: gpui-component's
// `Theme::spacing_tokens()` returns `SpacingTokens::default()` with no field
// behind it (gpui-component `theme/mod.rs:596-598`), so its readers get that
// default whatever a theme says: a `Dialog`'s viewport margin (gpui-component
// `dialog/dialog.rs:667`), a `GridLayout`'s gap (gpui-component
// `grid_layout.rs:65`) and, through `Theme::semantic_tokens`, a
// `Questionnaire`'s metrics (gpui-component
// `questionnaire/components.rs:87-88`, `:1219`).
// `None` means the platform specifies nothing (platform-facts §2.20).

/// Space between adjacent widgets.
#[must_use]
pub fn widget_gap(layout: &LayoutTheme) -> Option<Pixels> {
    layout_metric(layout.widget_gap)
}

/// Padding inside containers.
#[must_use]
pub fn container_margin(layout: &LayoutTheme) -> Option<Pixels> {
    layout_metric(layout.container_margin)
}

/// Padding inside the main window.
#[must_use]
pub fn window_margin(layout: &LayoutTheme) -> Option<Pixels> {
    layout_metric(layout.window_margin)
}

/// Space between major content sections.
#[must_use]
pub fn section_gap(layout: &LayoutTheme) -> Option<Pixels> {
    layout_metric(layout.section_gap)
}

/// One of the four layout metrics above, `None` where the theme states none.
pub(crate) fn layout_metric(v: Option<f32>) -> Option<Pixels> {
    v.map(px)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::next::{self, Mapped};
    use gpui::{AbsoluteLength, DefiniteLength, Length};
    use native_theme::next::{
        ButtonRule, Preset, ResolvedTheme as NextResolved, TextPatch, TextStyle,
        Theme as NextTheme, ThemeContext, ThemePatch, WidgetState, WindowState,
    };

    fn len(v: f32) -> Option<Length> {
        Some(px(v).into())
    }
    fn def(v: f32) -> Option<DefiniteLength> {
        Some(px(v).into())
    }
    fn abs(v: f32) -> Option<AbsoluteLength> {
        Some(px(v).into())
    }
    /// A stated side as the refinement carries it; an unstated one is unset.
    fn side(v: Option<f32>) -> Option<DefiniteLength> {
        v.map(|v| px(v).into())
    }
    /// The text scales the builders are compared at: 1, one above and one
    /// below it, for the control-height rule's two arms.
    const FACTORS: &[f32] = &[1.0, 1.5, 0.8];

    /// Every bundled preset in both schemes at every factor of [`FACTORS`],
    /// resolved by the 0.8.0 model at that text scale, with its label and
    /// the scale.
    fn next_cases() -> Vec<(String, NextResolved, f32)> {
        let mut cases = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                for &s in FACTORS {
                    let r = NextTheme::preset(preset).resolve(&ctx.clone().with_text_scale(s));
                    let at = format!("{preset:?}/{:?} at {s}", ctx.scheme);
                    assert_eq!(r.context.text_scale, s, "{at}: the resolved text scale");
                    cases.push((at, r, s));
                }
            }
        }
        cases
    }

    /// Every bundled preset in both schemes at a text scale of 1, with its
    /// label.
    fn next_unscaled() -> Vec<(String, NextResolved)> {
        let mut cases = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let at = format!("{preset:?}/{:?}", ctx.scheme);
                cases.push((at, NextTheme::preset(preset).resolve(&ctx)));
            }
        }
        cases
    }

    /// Asserts the refinement carries exactly the stated sides of `p`, top,
    /// right, bottom, left, each `Some` where stated, and returns how many
    /// sides were stated: comparing `None` with `None` checks nothing, so a
    /// caller has to see that some side was compared as `Some`.
    #[must_use]
    fn assert_sides(out: &StyleRefinement, p: [Option<f32>; 4], what: &str) -> usize {
        let [top, right, bottom, left] = p;
        assert_eq!(out.padding.top, side(top), "{what}: top");
        assert_eq!(out.padding.right, side(right), "{what}: right");
        assert_eq!(out.padding.bottom, side(bottom), "{what}: bottom");
        assert_eq!(out.padding.left, side(left), "{what}: left");
        p.iter().filter(|v| v.is_some()).count()
    }

    /// The control-height rule: the platform's line height,
    /// `typography.line_height_multiplier`; the stated height at s <= 1,
    /// above 1 a stated minimum and an automatic height.
    fn assert_next_height_rule(
        out: &StyleRefinement,
        r: &NextResolved,
        stated: Option<f32>,
        s: f32,
        what: &str,
    ) {
        assert_eq!(
            out.text.line_height,
            Some(relative(r.typography.line_height_multiplier)),
            "{what}: the platform's line height"
        );
        let Some(stated) = stated else {
            assert_eq!(out.size.height, None, "{what}: no stated height");
            assert_eq!(out.min_size.height, None, "{what}: no stated minimum");
            return;
        };
        if s <= 1.0 {
            assert_eq!(out.size.height, len(stated), "{what}: height");
            assert_eq!(out.min_size.height, None, "{what}: no minimum");
        } else {
            assert_eq!(
                out.min_size.height,
                len(stated),
                "{what}: min height above 1"
            );
            assert_eq!(
                out.size.height,
                Some(Length::Auto),
                "{what}: automatic height above 1"
            );
        }
    }

    /// The stated values a test's assertions compared, per builder and kind,
    /// over its cases: padding sides through [`assert_sides`], optional
    /// heights through [`assert_next_height_rule`].
    #[derive(Default)]
    struct NextStated(std::collections::BTreeMap<(String, &'static str), usize>);
    impl NextStated {
        fn padding(&mut self, out: &StyleRefinement, p: [Option<f32>; 4], what: &str) {
            *self.0.entry((what.to_owned(), "padding side")).or_default() +=
                assert_sides(out, p, what);
        }
        fn height(
            &mut self,
            out: &StyleRefinement,
            r: &NextResolved,
            stated: Option<f32>,
            s: f32,
            what: &str,
        ) {
            assert_next_height_rule(out, r, stated, s, what);
            *self.0.entry((what.to_owned(), "height")).or_default() +=
                usize::from(stated.is_some());
        }
        /// Fails for a builder whose cases stated none of a kind: its
        /// assertions of that kind compared `None` with `None` and tested
        /// nothing.
        fn assert_each_compared(&self) {
            for ((what, kind), n) in &self.0 {
                assert!(
                    *n > 0,
                    "{what}: no case states a {kind}, so the builder's {kind} \
                     was compared with nothing; add a case that states one"
                );
            }
        }
    }

    /// A family, text size, weight, style and the platform's line height,
    /// which every builder that sets a text size carries, of a 0.8.0 text
    /// style, whose size the theme's text scale has already scaled.
    fn assert_next_text(out: &StyleRefinement, r: &NextResolved, text: &TextStyle, what: &str) {
        assert_eq!(
            out.text.font_family,
            Some(crate::font_family(&text.family)),
            "{what}: family"
        );
        assert_eq!(out.text.font_size, abs(text.size_px), "{what}: size");
        assert_eq!(
            out.text.line_height,
            Some(relative(r.typography.line_height_multiplier)),
            "{what}: line height"
        );
        assert_eq!(
            out.text.font_weight,
            Some(FontWeight(f32::from(text.weight))),
            "{what}: weight"
        );
        assert_eq!(
            out.text.font_style,
            crate::next::font_style(text.style),
            "{what}: style"
        );
    }

    #[test]
    fn button_refinement_matches_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let body = r.button.body(WidgetState::NONE);
            let label = r.button.label(WidgetState::NONE);
            let out = next::geometry::button(&r)?;
            stated.height(&out, &r, body.min_size[1], s, "button");
            assert_eq!(
                out.min_size.width,
                len(next::stated(
                    body.min_size[0],
                    "button.body(NONE).min_size[0]"
                )?),
                "{at}"
            );
            stated.padding(&out, next::padding_of(&body), "button");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&body, "button.body(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.border_widths.top,
                abs(next::stroke_width(&body, "button.body(NONE).stroke.width")?),
                "{at}"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(&body, "button.body(NONE).stroke.color")?),
                "{at}"
            );
            assert_eq!(
                out.text.font_size, None,
                "{at}: button label size is inner (Tier U), not set here"
            );
            // The weight is not inner: nothing on the label's path sets one,
            // so this one cascades. The showcase's ten Button panels called it
            // "hardcoded" for as long as the connector declined to carry it.
            assert_eq!(
                out.text.font_weight,
                Some(FontWeight(f32::from(label.weight))),
                "{at}: the platform states a button font weight and nothing upstream \
                 overrides it, so the builder carries it"
            );
        }
        stated.assert_each_compared();
        Ok(())
    }

    #[test]
    fn button_label_carries_the_button_font() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            let out = next::geometry::button_label(&r)?;
            assert_next_text(&out, &r, &r.button.label(WidgetState::NONE), &at);
            assert_eq!(
                out.text.color, None,
                "{at}: the label takes the button's state colours"
            );
        }
        Ok(())
    }

    #[test]
    fn button_label_follows_the_button_font_not_the_body_font() -> Mapped<()> {
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let size = r.typography.body.size_px + 3.0;
        r.apply_patch(
            &ThemePatch::new().button(ButtonRule::new().label(TextPatch::new().size_px(size))),
        );
        assert_eq!(
            r.button.label(WidgetState::NONE).size_px,
            size,
            "the patch did not take"
        );
        let out = next::geometry::button_label(&r)?;
        assert_eq!(out.text.font_size, abs(size));
        Ok(())
    }

    #[test]
    fn toggle_is_the_button_labels_text() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            let out = next::geometry::toggle(&r)?;
            assert_eq!(out, next::geometry::button_label(&r)?, "{at}");
            assert_eq!(out.size.height, None, "{at}");
            assert_eq!(out.padding, Default::default(), "{at}");
            assert_eq!(out.corner_radii, Default::default(), "{at}");
            assert_eq!(out.border_widths, Default::default(), "{at}");
        }
        Ok(())
    }

    /// The row the theme states, or upstream's Medium one, grown by
    /// [`row_height_fit`], whose formula `tests/seams.rs` checks against the
    /// drawn row (`a_data_table_row_holds_its_text_at_every_scale`).
    #[test]
    fn data_table_size_falls_back_to_upstream_medium() -> Mapped<()> {
        let mut stated = 0;
        let mut unstated = 0;
        let mut grown = 0;
        for (at, r, s) in next_cases() {
            let l = &r.list;
            let base = match l.row(WidgetState::NONE).min_size[1] {
                Some(h) => {
                    stated += 1;
                    px(h)
                }
                None => {
                    unstated += 1;
                    Size::Medium.table_row_height()
                }
            };
            let expected = row_height_fit(
                base,
                l.item_label(WidgetState::NONE).size_px,
                r.typography.line_height_multiplier,
                s,
            );
            if expected != base {
                grown += 1;
            }
            assert!(
                matches!(next::geometry::data_table_size(&r)?, Size::Size(h) if h == expected),
                "{at}"
            );
        }
        assert!(
            stated > 0 && unstated > 0 && grown > 0,
            "both branches, and a row grown with its text, must be exercised"
        );
        Ok(())
    }

    /// The stated header height, `list.header(NONE).min_size[1]`, at a text
    /// scale of 1, grown with the font the header draws in above it, and
    /// nothing where the theme states none, so the DataTable keeps its
    /// header at the row height: adwaita states 30, kde-breeze none.
    #[test]
    fn list_header_height_is_the_stated_height_or_none() -> Mapped<()> {
        let adwaita = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let header = |r: &NextResolved| r.list.header(WidgetState::NONE).min_size[1];
        assert_eq!(header(&adwaita), Some(30.0), "precondition");
        assert_eq!(
            next::geometry::list_header_height(&adwaita)?,
            Some(px(30.0))
        );
        let breeze = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(header(&breeze), None, "precondition");
        assert_eq!(next::geometry::list_header_height(&breeze)?, None);
        let (mut grown, mut stated, mut unstated) = (false, 0usize, 0usize);
        for (at, r, s) in next_cases() {
            let height = header(&r);
            let expected = height.map(|h| {
                row_height_fit(
                    px(h),
                    r.list.item_label(WidgetState::NONE).size_px,
                    r.typography.line_height_multiplier,
                    s,
                )
            });
            grown |= expected != height.map(px);
            stated += usize::from(height.is_some());
            unstated += usize::from(height.is_none());
            assert_eq!(next::geometry::list_header_height(&r)?, expected, "{at}");
        }
        assert!(grown, "no case grows a header with its text");
        assert!(stated > 0 && unstated > 0, "both arms must be exercised");
        Ok(())
    }

    /// The header text is drawn in the table container's font, which
    /// [`table`] gives `list.item_label(NONE)`; `list.header_label(NONE)`
    /// reaches only the header's colour. A header font smaller than the item
    /// font must not leave the stated header too short for it.
    #[test]
    fn a_header_grows_with_the_font_it_draws_in() -> Mapped<()> {
        use native_theme::next::ListRule;
        let factor = 2.0;
        let mut r = NextTheme::preset(Preset::Adwaita)
            .resolve(&ThemeContext::light().with_text_scale(factor));
        let stated = next::stated(
            r.list.header(WidgetState::NONE).min_size[1],
            "list.header(NONE).min_size[1]",
        )?;
        r.apply_patch(
            &ThemePatch::new().list(
                ListRule::new()
                    .item_label(TextPatch::new().size_px(stated))
                    .header_label(TextPatch::new().size_px(1.0)),
            ),
        );
        let expected = row_height_fit(
            px(stated),
            r.list.item_label(WidgetState::NONE).size_px,
            r.typography.line_height_multiplier,
            factor,
        );
        assert_ne!(
            expected,
            px(stated),
            "precondition: the item font needs growth"
        );
        assert_eq!(next::geometry::list_header_height(&r)?, Some(expected));
        Ok(())
    }

    #[test]
    fn dialog_entrance_maps_each_style_to_a_fade() -> Mapped<()> {
        use gpui_component::dialog::DialogEntrance;
        use native_theme::next::DialogEntranceStyle;
        let mut r = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        for (style, expected) in [
            (
                Some(DialogEntranceStyle::ScaleFade),
                Some(DialogEntrance::Fade),
            ),
            (
                Some(DialogEntranceStyle::FadeRise),
                Some(DialogEntrance::Fade),
            ),
            (Some(DialogEntranceStyle::Fade), Some(DialogEntrance::Fade)),
            (Some(DialogEntranceStyle::None), Some(DialogEntrance::None)),
            (None, None),
        ] {
            r.dialog.entrance = style;
            assert_eq!(next::geometry::dialog_entrance(&r)?, expected, "{style:?}");
        }
        Ok(())
    }

    #[test]
    fn input_refinement_matches_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let field = r.input.field(WidgetState::NONE);
            let out = next::geometry::input(&r)?;
            stated.height(&out, &r, field.min_size[1], s, "input");
            stated.padding(&out, next::padding_of(&field), "input");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&field, "input.field(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.border_widths.top,
                abs(next::stroke_width(
                    &field,
                    "input.field(NONE).stroke.width"
                )?),
                "{at}"
            );
            assert_next_text(&out, &r, &r.input.text(WidgetState::NONE), &at);
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// `input` and `text_area` letter the field in
    /// `input.text(NONE).color`: the Input root sets no text colour
    /// (`input/input.rs:715-808`) and gpui-base paints the field's text in
    /// the window's (gpui-base `input/base/element.rs:3182-3185`), which is
    /// `foreground`, fed from `colors.window.foreground`. Some preset states
    /// another.
    #[test]
    fn a_field_draws_its_text_in_the_platforms_input_colour() -> Mapped<()> {
        let mut differs = Vec::new();
        for (at, r) in next_unscaled() {
            let ink = Some(next::text_color(
                &r.input.text(WidgetState::NONE),
                "input.text(NONE).color",
            )?);
            assert_eq!(
                next::geometry::input(&r)?.text.color,
                ink,
                "{at}: input text"
            );
            assert_eq!(
                next::geometry::text_area(&r)?.text.color,
                ink,
                "{at}: text area text"
            );
            if ink != r.colors.window.foreground.map(next::hsla) {
                differs.push(at);
            }
        }
        assert!(
            !differs.is_empty(),
            "no preset states an input text colour other than the window's \
             any more, so this test proves nothing"
        );
        Ok(())
    }

    /// `input_fill` is `input.field(NONE).fill`, or for a disabled field
    /// `input.field(DISABLED).fill` where a rule states it (the enabled fill
    /// where none does) and `input.text(DISABLED).color`, faded by
    /// `input.disabled_opacity`; it carries nothing else.
    #[test]
    fn input_fill_is_the_platforms_in_either_state() -> Mapped<()> {
        let mut stated_disabled = 0usize;
        for (at, r) in next_unscaled() {
            let i = &r.input;
            let rest = next::fill(&i.field(WidgetState::NONE), "input.field(NONE).fill")?;
            let enabled = next::geometry::input_fill(&r, false)?;
            assert_eq!(enabled.background, Some(rest.into()), "{at}: enabled fill");
            assert_eq!(enabled.opacity, None, "{at}: enabled, no fade");
            assert_eq!(enabled.text.color, None, "{at}: enabled, input's text");
            let disabled = next::geometry::input_fill(&r, true)?;
            let disabled_fill = next::state_fill_of(
                &i.field(WidgetState::DISABLED),
                "input.field(DISABLED).fill",
            )?;
            assert_eq!(
                disabled.background,
                Some(disabled_fill.unwrap_or(rest).into()),
                "{at}: disabled fill"
            );
            assert_eq!(
                disabled.opacity,
                Some(next::stated(i.disabled_opacity, "input.disabled_opacity")?),
                "{at}: disabled fade"
            );
            assert_eq!(
                disabled.text.color,
                Some(next::text_color(
                    &i.text(WidgetState::DISABLED),
                    "input.text(DISABLED).color"
                )?),
                "{at}: disabled text"
            );
            stated_disabled += usize::from(disabled_fill.is_some());
            let bare = StyleRefinement {
                background: None,
                opacity: None,
                text: Default::default(),
                ..disabled
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the fill, the text colour and the fade"
            );
        }
        assert!(stated_disabled > 0, "no preset states a disabled fill");
        Ok(())
    }

    /// `accordion_hover` is `expander.header(HOVER).fill` where a rule states
    /// it, and nothing where none does: an unset soft hover is the row at
    /// rest.
    #[test]
    fn accordion_hover_is_the_stated_hover_or_nothing() -> Mapped<()> {
        let (mut stated, mut unstated) = (0usize, 0usize);
        for (at, r) in next_unscaled() {
            let out = next::geometry::accordion_hover(&r)?;
            match next::state_fill_of(
                &r.expander.header(WidgetState::HOVER),
                "expander.header(HOVER).fill",
            )? {
                Some(fill) => {
                    stated += 1;
                    assert_eq!(out, StyleRefinement::default().bg(fill), "{at}");
                }
                None => {
                    unstated += 1;
                    assert_eq!(out, StyleRefinement::default(), "{at}");
                }
            }
        }
        assert!(stated > 0, "no preset states the expander's hover");
        // No bundled preset leaves the hovered expander's fill unstated
        // (0.7.2's did): the None side is the hover that `state_fill_of`
        // gives a part without the state's rule, here.
        if unstated == 0 {
            assert_eq!(accordion_hover_from(None), StyleRefinement::default());
        }
        Ok(())
    }

    /// What upstream's `TitleBar` paints for `title_bar` and `background`
    /// (`title_bar.rs:22-37`, at `:345-348`), written out again from the
    /// tokens it reads.
    fn upstream_bar(title_bar: gpui::Hsla, background: gpui::Hsla) -> gpui::Background {
        let (t, b) = (title_bar.to_rgb(), background.to_rgb());
        let mixed = gpui::Hsla::from(gpui::Rgba {
            r: t.r * 0.55 + b.r * 0.45,
            g: t.g * 0.55 + b.g * 0.45,
            b: t.b * 0.55 + b.b * 0.45,
            a: t.a * 0.55 + b.a * 0.45,
        });
        gpui::linear_gradient(
            180.,
            gpui::linear_color_stop(mixed, 0.),
            gpui::linear_color_stop(title_bar, 1.),
        )
    }

    /// Every bundled preset in both schemes at a text scale of 1, with its
    /// label, and the same theme resolved for an inactive window
    /// (`ThemeContext::window_active` false).
    fn next_with_inactive() -> Vec<(String, NextResolved, NextResolved)> {
        let mut cases = Vec::new();
        for &preset in Preset::ALL {
            for ctx in [ThemeContext::light(), ThemeContext::dark()] {
                let at = format!("{preset:?}/{:?}", ctx.scheme);
                let mut inactive = ctx.clone();
                inactive.window_active = false;
                cases.push((
                    at,
                    NextTheme::preset(preset).resolve(&ctx),
                    NextTheme::preset(preset).resolve(&inactive),
                ));
            }
        }
        cases
    }

    /// Where the inactive pair is the active one -- the theme resolved for
    /// an active window given as the inactive one -- the inactive form draws
    /// what upstream draws for the active bar -- its gradient from the
    /// installed `title_bar` and `background` tokens -- under the active
    /// text colour, so the bar does not change on a focus change.
    #[test]
    fn an_inactive_bar_with_the_active_pair_is_the_active_bar() -> Mapped<()> {
        use gpui::Refineable as _;
        for (at, r) in next_unscaled() {
            let tc = next::theme_color(&r)?;
            let active =
                next::geometry::title_bar(&r)?.bg(upstream_bar(tc.title_bar, tc.background));
            let mut inactive = next::geometry::title_bar(&r)?;
            inactive.refine(&next::geometry::title_bar_inactive(&r, &r)?);
            assert_eq!(inactive, active, "{at}");
        }
        Ok(())
    }

    /// `title_bar_inactive` is the inactive window's title-bar pair,
    /// `window.title_bar(normal).fill` and `window.title(normal).color` of the
    /// theme resolved for an inactive window, the fill as upstream's gradient
    /// over the window's `window.frame(normal).fill`, and nothing else; the
    /// pair differs from the active one in some preset, or the builder would
    /// change nothing.
    #[test]
    fn title_bar_inactive_is_the_platforms_inactive_pair() -> Mapped<()> {
        let normal = WindowState::default();
        let bar = |t: &NextResolved| {
            next::fill(&t.window.title_bar(normal), "window.title_bar(normal).fill")
        };
        let title = |t: &NextResolved| {
            next::text_color(&t.window.title(normal), "window.title(normal).color")
        };
        let mut differs = 0usize;
        for (at, r, inactive) in next_with_inactive() {
            let window = next::fill(&r.window.frame(normal), "window.frame(normal).fill")?;
            assert_eq!(
                next::geometry::title_bar_inactive(&r, &inactive)?,
                StyleRefinement::default()
                    .bg(upstream_bar(bar(&inactive)?, window))
                    .text_color(title(&inactive)?),
                "{at}"
            );
            differs += usize::from(bar(&inactive)? != bar(&r)? || title(&inactive)? != title(&r)?);
        }
        assert!(
            differs > 0,
            "no preset's inactive title bar differs from its active one"
        );
        Ok(())
    }

    /// `combo_box_fill` is `combo_box.field(NONE).fill`, or for a disabled
    /// trigger `combo_box.field(DISABLED).fill` where a rule states it (the
    /// enabled fill where none does) and `combo_box.label(DISABLED).color`,
    /// faded by `combo_box.disabled_opacity`; it carries nothing else.
    #[test]
    fn combo_box_fill_is_the_platforms_in_either_state() -> Mapped<()> {
        let mut stated_disabled = 0usize;
        for (at, r) in next_unscaled() {
            let c = &r.combo_box;
            let rest = next::fill(&c.field(WidgetState::NONE), "combo_box.field(NONE).fill")?;
            assert_eq!(
                next::geometry::combo_box_fill(&r, false)?,
                StyleRefinement::default().bg(rest),
                "{at}: enabled, the fill alone"
            );
            let disabled = next::geometry::combo_box_fill(&r, true)?;
            let disabled_fill = next::state_fill_of(
                &c.field(WidgetState::DISABLED),
                "combo_box.field(DISABLED).fill",
            )?;
            assert_eq!(
                disabled.background,
                Some(disabled_fill.unwrap_or(rest).into()),
                "{at}: disabled fill"
            );
            assert_eq!(
                disabled.text.color,
                Some(next::text_color(
                    &c.label(WidgetState::DISABLED),
                    "combo_box.label(DISABLED).color"
                )?),
                "{at}: disabled text"
            );
            assert_eq!(
                disabled.opacity,
                Some(next::stated(
                    c.disabled_opacity,
                    "combo_box.disabled_opacity"
                )?),
                "{at}: disabled fade"
            );
            stated_disabled += usize::from(disabled_fill.is_some());
            let bare = StyleRefinement {
                background: None,
                opacity: None,
                text: Default::default(),
                ..disabled
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the fill, the text colour and the fade"
            );
        }
        assert!(
            stated_disabled > 0,
            "no preset states a disabled combo box fill"
        );
        Ok(())
    }

    /// `button_disabled` is `button.body(DISABLED).fill` where a rule states
    /// it (the fill at rest where none does), lettered in
    /// `button.label(DISABLED).color` and faded by `button.disabled_opacity`,
    /// with the border colour `button.body(DISABLED).stroke.color` where a
    /// rule states it, and carries nothing else.
    #[test]
    fn button_disabled_is_the_platforms_disabled_pair() -> Mapped<()> {
        let mut stated_fill = 0usize;
        for (at, r) in next_unscaled() {
            let b = &r.button;
            let body = b.body(WidgetState::DISABLED);
            let out = next::geometry::button_disabled(&r)?;
            let rest = next::fill(&b.body(WidgetState::NONE), "button.body(NONE).fill")?;
            let ruled = next::state_fill_of(&body, "button.body(DISABLED).fill")?;
            assert_eq!(
                out.background,
                Some(ruled.unwrap_or(rest).into()),
                "{at}: disabled fill"
            );
            assert_eq!(
                out.text.color,
                Some(next::text_color(
                    &b.label(WidgetState::DISABLED),
                    "button.label(DISABLED).color"
                )?),
                "{at}: disabled label"
            );
            assert_eq!(
                out.opacity,
                Some(next::stated(b.disabled_opacity, "button.disabled_opacity")?),
                "{at}: disabled fade"
            );
            assert_eq!(
                out.border_color,
                next::state_stroke_color(&body, "button.body(DISABLED).stroke.color")?,
                "{at}: disabled edge"
            );
            stated_fill += usize::from(ruled.is_some());
            let bare = StyleRefinement {
                background: None,
                text: Default::default(),
                opacity: None,
                border_color: None,
                ..out
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the pair, the edge and the fade"
            );
        }
        assert!(stated_fill > 0, "no preset states a disabled button fill");
        Ok(())
    }

    /// `button_checked` is `button.body(CHECKED).fill` and
    /// `button.label(CHECKED).color`, each where a rule states it for
    /// `CHECKED`, else unset: not the pressed pair the 0.7.2 builder stood in
    /// with (spec §10, rule 0a); with the border colour
    /// `button.body(CHECKED).stroke.color` where a rule states it, and
    /// nothing else.
    #[test]
    fn button_checked_is_the_platforms_checked_pair() -> Mapped<()> {
        let mut stated = 0usize;
        for (at, r) in next_unscaled() {
            let b = &r.button;
            let body = b.body(WidgetState::CHECKED);
            let out = next::geometry::button_checked(&r)?;
            let fill = next::state_fill_of(&body, "button.body(CHECKED).fill")?;
            assert_eq!(out.background, fill.map(Into::into), "{at}: checked fill");
            assert_eq!(
                out.text.color,
                next::state_text_color(
                    &b.label(WidgetState::CHECKED),
                    "button.label(CHECKED).color"
                )?,
                "{at}: checked label"
            );
            assert_eq!(
                out.border_color,
                next::state_stroke_color(&body, "button.body(CHECKED).stroke.color")?,
                "{at}: checked edge"
            );
            stated += usize::from(fill.is_some());
            let bare = StyleRefinement {
                background: None,
                text: Default::default(),
                border_color: None,
                ..out
            };
            assert_eq!(
                bare,
                StyleRefinement::default(),
                "{at}: only the pair and the edge"
            );
        }
        assert!(stated > 0, "no preset states a checked button fill");
        Ok(())
    }

    /// `toolbar_button_rest` keeps a tool button's padding box: under
    /// kde-breeze light, which states the toolbar's hover outline,
    /// `toolbar.button(HOVER).stroke.color`, each side is the stated 6 of
    /// `button.body(NONE)`'s padding less its stroke width, the border that
    /// wide and transparent, the fill transparent; under macos-tahoe, which
    /// states no outline, it sets no padding and no border, only the toolbar
    /// button's capsule (`a_macos_toolbar_button_takes_its_rest_and_disabled_capsule`).
    #[test]
    fn toolbar_button_rest_keeps_the_padding_box() -> Mapped<()> {
        let hover_outline = |r: &NextResolved| {
            next::state_stroke_color(
                &r.toolbar.button(WidgetState::HOVER),
                "toolbar.button(HOVER).stroke.color",
            )
        };
        let r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let body = r.button.body(WidgetState::NONE);
        assert!(hover_outline(&r)?.is_some());
        assert_eq!(
            next::padding_of(&body),
            [Some(6.0); 4],
            "kde-breeze's stated button padding"
        );
        assert_eq!(
            next::fill_of(
                &r.toolbar.button(WidgetState::NONE),
                "toolbar.button(NONE).fill"
            )?,
            None,
            "kde-breeze states no toolbar button fill at rest"
        );
        let w = next::stroke_width(&body, "button.body(NONE).stroke.width")?;
        assert!(w > 0.0, "a border width of 0 would prove nothing");
        let out = next::geometry::toolbar_button_rest(&r)?;
        let inside = def(6.0 - w);
        assert_eq!(out.padding.top, inside, "top");
        assert_eq!(out.padding.right, inside, "right");
        assert_eq!(out.padding.bottom, inside, "bottom");
        assert_eq!(out.padding.left, inside, "left");
        assert_eq!(out.border_widths.top, abs(w));
        assert_eq!(out.border_widths.right, abs(w));
        assert_eq!(out.border_widths.bottom, abs(w));
        assert_eq!(out.border_widths.left, abs(w));
        assert_eq!(out.border_color, Some(Hsla::transparent_black()));
        assert_eq!(out.background, Some(Hsla::transparent_black().into()));

        let r = NextTheme::preset(Preset::MacosTahoe).resolve(&ThemeContext::light());
        assert!(hover_outline(&r)?.is_none());
        let out = next::geometry::toolbar_button_rest(&r)?;
        assert_eq!(out.padding, StyleRefinement::default().padding);
        assert_eq!(out.border_widths, StyleRefinement::default().border_widths);
        assert_eq!(out.border_color, None);
        Ok(())
    }

    /// `toolbar_button_checked` fills a checked toolbar button with
    /// `toolbar.button(CHECKED).fill` where a rule states it and letters it
    /// in `toolbar.button_label(CHECKED).color`, else
    /// `button.label(CHECKED).color`, where a rule states either; with no
    /// checked fill stated it fills with gpui-component's own selected
    /// ghost's, the flat button's pressed fill `secondary_active`, and sets
    /// no text colour: not the pressed fills and label the 0.7.2 builder
    /// stood in with (spec §10, rule 0a). windows-11, both schemes, and
    /// kde-breeze light state the checked fill and label.
    #[test]
    fn toolbar_button_checked_letters_in_the_checked_text() -> Mapped<()> {
        let (mut own_label, mut button_label, mut unlettered, mut own_fill) = (0, 0, 0, 0);
        for (at, r) in next_unscaled() {
            let fill = next::state_fill_of(
                &r.toolbar.button(WidgetState::CHECKED),
                "toolbar.button(CHECKED).fill",
            )?;
            let toolbar_text = next::state_text_color(
                &r.toolbar.button_label(WidgetState::CHECKED),
                "toolbar.button_label(CHECKED).color",
            )?;
            let text = match toolbar_text {
                Some(color) => Some(color),
                None => next::state_text_color(
                    &r.button.label(WidgetState::CHECKED),
                    "button.label(CHECKED).color",
                )?,
            };
            let (_, selected_ghost) = next::flat_button_states(&r)?;
            let out = next::geometry::toolbar_button_checked(&r)?;
            assert_eq!(
                out.background,
                Some(fill.unwrap_or(selected_ghost).into()),
                "{at}: fill"
            );
            assert_eq!(out.text.color, fill.and(text), "{at}: text");
            match (fill, toolbar_text, text) {
                (None, _, _) => own_fill += 1,
                (Some(_), Some(_), _) => own_label += 1,
                (Some(_), None, Some(_)) => button_label += 1,
                (Some(_), None, None) => unlettered += 1,
            }
        }
        for (preset, ctx) in [
            (Preset::Windows11, ThemeContext::light()),
            (Preset::Windows11, ThemeContext::dark()),
            (Preset::KdeBreeze, ThemeContext::light()),
        ] {
            let r = NextTheme::preset(preset).resolve(&ctx);
            let out = next::geometry::toolbar_button_checked(&r)?;
            assert!(
                out.text.color.is_some(),
                "{preset:?}/{:?}: states the checked fill and label",
                ctx.scheme
            );
        }
        assert!(own_fill > 0, "no preset leaves the checked fill unstated");
        assert!(
            own_label + button_label > 0,
            "no preset states a checked fill and label"
        );
        // Each arm of the label's fallback, where no bundled preset reaches it.
        let pick = |checked_text_color, background: Option<Hsla>| {
            toolbar_button_checked_from(&ToolbarChecked {
                button_checked_background: background,
                button_active_background: None,
                button_checked_border_color: None,
                checked_text_color,
                active_text_color: None,
                active_background: Some(Hsla::blue()),
            })
        };
        if unlettered == 0 {
            assert_eq!(
                pick(None, Some(Hsla::red())),
                StyleRefinement::default().bg(Hsla::red())
            );
        }
        if button_label == 0 || own_label == 0 {
            assert_eq!(
                pick(Some(Hsla::green()), Some(Hsla::red())),
                StyleRefinement::default()
                    .text_color(Hsla::green())
                    .bg(Hsla::red())
            );
        }
        Ok(())
    }

    /// A checked toolbar Button takes `toolbar.button(CHECKED).stroke.color`
    /// as its border colour where a rule states it (kde-breeze light), and no
    /// border colour where none does.
    #[test]
    fn toolbar_button_checked_takes_the_checked_pen() -> Mapped<()> {
        let pen_of = |r: &NextResolved| {
            next::state_stroke_color(
                &r.toolbar.button(WidgetState::CHECKED),
                "toolbar.button(CHECKED).stroke.color",
            )
        };
        let breeze = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert!(
            pen_of(&breeze)?.is_some(),
            "kde-breeze states the checked pen"
        );
        let (mut penned, mut bare) = (0usize, 0usize);
        for (at, r) in next_unscaled() {
            let pen = pen_of(&r)?;
            assert_eq!(
                next::geometry::toolbar_button_checked(&r)?.border_color,
                pen,
                "{at}: the checked pen"
            );
            penned += usize::from(pen.is_some());
            bare += usize::from(pen.is_none());
        }
        assert!(
            penned > 0 && bare > 0,
            "both arms must be exercised: {penned} with a pen, {bare} without"
        );
        Ok(())
    }

    /// Every bundled preset that states the toolbar's hover outline gives a
    /// checked toolbar button a fill: `toolbar_button_rest`'s transparent
    /// fill is replayed over the selected state, so `toolbar_button_checked`
    /// must have a fill to set, the stated one or gpui-component's selected
    /// ghost's.
    #[test]
    fn every_preset_with_a_toolbar_outline_states_its_checked_fill() -> Mapped<()> {
        let mut outlined = 0usize;
        for (at, r) in next_unscaled() {
            if next::state_stroke_color(
                &r.toolbar.button(WidgetState::HOVER),
                "toolbar.button(HOVER).stroke.color",
            )?
            .is_none()
            {
                continue;
            }
            outlined += 1;
            assert!(
                next::geometry::toolbar_button_checked(&r)?
                    .background
                    .is_some(),
                "{at}: a checked toolbar button would show no fill in gpui \
                 (toolbar_button_rest's transparent fill is replayed over the selected state)"
            );
        }
        assert!(
            outlined > 0,
            "no preset states the outline, so this proves nothing"
        );
        Ok(())
    }

    /// `default_button_rest` is the stated fill and frame: the default body's
    /// fill, `button.body(DEFAULT).fill` where a rule states it, framed in
    /// `button.body(DEFAULT).stroke.color` where a rule states it, else in
    /// `button.body(NONE).stroke.color`; `None` where no rule states the
    /// fill. kde-breeze light states the fill and the frame, adwaita light no
    /// fill.
    #[test]
    fn default_button_rest_is_the_stated_fill_and_frame() -> Mapped<()> {
        let (mut framed, mut unframed, mut none) = (0usize, 0usize, 0usize);
        for (at, r) in next_unscaled() {
            let b = &r.button;
            let default = b.body(WidgetState::DEFAULT);
            let fill = next::state_fill_of(&default, "button.body(DEFAULT).fill")?;
            let frame = next::state_stroke_color(&default, "button.body(DEFAULT).stroke.color")?;
            let border =
                next::stroke_color(&b.body(WidgetState::NONE), "button.body(NONE).stroke.color")?;
            let out = next::geometry::default_button_rest(&r)?;
            match fill {
                Some(fill) => {
                    assert_eq!(
                        out,
                        Some(
                            StyleRefinement::default()
                                .bg(fill)
                                .border_color(frame.unwrap_or(border))
                        ),
                        "{at}"
                    );
                    framed += usize::from(frame.is_some());
                    unframed += usize::from(frame.is_none());
                }
                None => {
                    none += 1;
                    assert_eq!(out, None, "{at}: no default fill");
                }
            }
        }
        let fill_of = |preset, ctx: &ThemeContext| {
            let r = NextTheme::preset(preset).resolve(ctx);
            next::state_fill_of(
                &r.button.body(WidgetState::DEFAULT),
                "button.body(DEFAULT).fill",
            )
        };
        assert!(
            fill_of(Preset::KdeBreeze, &ThemeContext::light())?.is_some(),
            "kde-breeze light states the fill"
        );
        assert_eq!(
            fill_of(Preset::Adwaita, &ThemeContext::light())?,
            None,
            "adwaita light"
        );
        assert!(framed > 0 && none > 0, "a framed and an unfilled preset");
        // The frame's fallback, where no bundled preset reaches it.
        if unframed == 0 {
            assert_eq!(
                default_button_rest_from(Some(Hsla::red()), None, Hsla::blue()),
                Some(
                    StyleRefinement::default()
                        .bg(Hsla::red())
                        .border_color(Hsla::blue())
                )
            );
        }
        Ok(())
    }

    /// `list_item_selected` letters a selected row in
    /// `list.item_label(SELECTED).color` and carries nothing else: upstream
    /// changes only a selected row's fill (`list/list_item.rs:257-264`), so
    /// its text stays the `foreground` set before the refinement (`:205` →
    /// `:209`), or [`list_item`]'s `list.item_label(NONE).color`, which the
    /// platforms' selected text differs from.
    #[test]
    fn a_selected_list_row_is_lettered_in_the_platforms_selection_colour() -> Mapped<()> {
        let mut differs = 0usize;
        for (at, r) in next_unscaled() {
            let selected = next::text_color(
                &r.list.item_label(WidgetState::SELECTED),
                "list.item_label(SELECTED).color",
            )?;
            let out = next::geometry::list_item_selected(&r)?;
            assert_eq!(out.text.color, Some(selected), "{at}: selected row text");
            let bare = StyleRefinement {
                text: Default::default(),
                ..out
            };
            assert_eq!(bare, StyleRefinement::default(), "{at}: only the text");
            differs += usize::from(
                selected
                    != next::text_color(
                        &r.list.item_label(WidgetState::NONE),
                        "list.item_label(NONE).color",
                    )?,
            );
        }
        assert!(
            differs > 0,
            "no preset's selected row text differs from its row text any more, \
             so this test proves nothing"
        );
        Ok(())
    }

    /// `link` carries the link's font, `link.label(NONE)`, its fill
    /// `link.container(NONE).fill`, and removes upstream's resting underline
    /// exactly where the label's stated decoration is none.
    #[test]
    fn a_link_is_underlined_exactly_where_the_platform_underlines_it() -> Mapped<()> {
        use native_theme::next::DecorationKind;
        let mut seen = [false, false];
        for (at, r) in next_unscaled() {
            let label = r.link.label(WidgetState::NONE);
            let out = next::geometry::link(&r)?;
            assert_next_text(&out, &r, &label, &at);
            assert_eq!(
                out.background,
                Some(
                    next::fill(
                        &r.link.container(WidgetState::NONE),
                        "link.container(NONE).fill"
                    )?
                    .into()
                ),
                "{at}: fill"
            );
            let underlined = label.decoration.kind == DecorationKind::Underline;
            let thickness = out.text.underline.as_ref().map(|u| u.thickness);
            if underlined {
                assert_eq!(thickness, None, "{at}: upstream's underline stands");
            } else {
                assert_eq!(thickness, Some(px(0.)), "{at}: no underline");
            }
            seen[usize::from(underlined)] = true;
        }
        assert_eq!(seen, [true, true], "both kinds of platform are compared");
        Ok(())
    }

    /// `input_height` is the height rule [`input`] applies, and nothing else
    /// of its refinement.
    #[test]
    fn input_height_is_the_height_rule_alone() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let out = next::geometry::input_height(&r)?;
            let field = r.input.field(WidgetState::NONE);
            stated.height(&out, &r, field.min_size[1], s, "input_height");
            let full = next::geometry::input(&r)?;
            assert_eq!(out.size.height, full.size.height, "{at}");
            assert_eq!(out.min_size.height, full.min_size.height, "{at}");
            assert_eq!(out.text.line_height, full.text.line_height, "{at}");
            assert_eq!(out.padding, StyleRefinement::default().padding, "{at}");
            assert_eq!(out.text.font_size, None, "{at}");
            assert_eq!(
                out.border_widths,
                StyleRefinement::default().border_widths,
                "{at}"
            );
            assert_eq!(
                out.corner_radii,
                StyleRefinement::default().corner_radii,
                "{at}"
            );
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// `menu_item`'s height where the theme states a least row height,
    /// `menu.item(NONE).min_size[1]`, and no exact one,
    /// `menu.item(NONE).max_size[1]`: kde-breeze's 29 as a least height and no
    /// fixed one; with an exact 30 stated too, the fixed 30 and no least
    /// height (a stated row height wins); adwaita's exact 32, no least height.
    #[test]
    fn menu_item_takes_the_least_row_height() -> Mapped<()> {
        use native_theme::next::{MenuRule, PartPatch};
        let item = |r: &NextResolved| {
            let item = r.menu.item(WidgetState::NONE);
            (item.max_size[1], item.min_size[1])
        };
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        assert_eq!(
            item(&r),
            (None, Some(29.)),
            "kde-breeze states a least menu row height of 29 and no fixed one"
        );
        let out = next::geometry::menu_item(&r)?;
        assert_eq!(out.min_size.height, len(29.), "kde-breeze: least height");
        assert_eq!(out.size.height, None, "kde-breeze: no fixed height");
        r.apply_patch(
            &ThemePatch::new().menu(
                MenuRule::new().item(
                    PartPatch::new()
                        .min_size([None, Some(30.)])
                        .max_size([None, Some(30.)]),
                ),
            ),
        );
        assert_eq!(item(&r), (Some(30.), Some(30.)), "the patch did not take");
        let out = next::geometry::menu_item(&r)?;
        assert_eq!(
            out.size.height,
            len(30.),
            "row height 30 stated too: height"
        );
        assert_eq!(
            out.min_size.height, None,
            "row height 30 stated too: no least height"
        );
        let r = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        assert_eq!(item(&r).0, Some(32.), "adwaita states an exact 32");
        let out = next::geometry::menu_item(&r)?;
        assert_eq!(out.size.height, len(32.), "adwaita: its stated row height");
        assert_eq!(out.min_size.height, None, "adwaita: no least height");
        Ok(())
    }

    /// The row's inset as [`next::geometry::list_item`] reads it, the
    /// highlight's stated margin plus the row's stated padding per side.
    fn list_row_inset(r: &NextResolved) -> [Option<f32>; 4] {
        crate::next::builders::row_inset(
            &r.list.row(WidgetState::NONE),
            &r.list.highlight(WidgetState::NONE),
        )
    }

    #[test]
    fn menu_and_list_items_match_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let m = &r.menu;
            let item = m.item(WidgetState::NONE);
            let out = next::geometry::menu_item(&r)?;
            match (item.max_size[1], item.min_size[1]) {
                (None, Some(least)) => {
                    assert_eq!(
                        out.min_size.height,
                        len(least),
                        "{at}: menu_item: least height"
                    );
                    assert_eq!(out.size.height, None, "{at}: menu_item: no fixed height");
                }
                (exact, _) => stated.height(&out, &r, exact, s, "menu_item"),
            }
            stated.padding(&out, next::padding_of(&item), "menu_item");
            assert_eq!(out.gap.width, def(m.icon_text_gap), "{at}");
            assert_eq!(out.gap.height, None, "{at}: gap_x sets the column gap only");
            assert_next_text(&out, &r, &m.item_label(WidgetState::NONE), &at);

            let l = &r.list;
            let out = next::geometry::list_item(&r)?;
            stated.height(
                &out,
                &r,
                l.row(WidgetState::NONE).min_size[1],
                s,
                "list_item",
            );
            stated.padding(&out, list_row_inset(&r), "list_item");
            assert_next_text(&out, &r, &l.item_label(WidgetState::NONE), &at);
        }
        stated.assert_each_compared();
        Ok(())
    }

    #[test]
    fn tooltip_popover_status_bar_match_theme_values() -> Mapped<()> {
        use native_theme::next::PartStated;
        let mut stated = NextStated::default();
        let mut shadowed = [false, false];
        for (at, r, _) in next_cases() {
            let t = &r.tooltip;
            let panel = &t.panel;
            let out = next::geometry::tooltip(&r)?;
            // The width is the content element's, not the bubble's: a bubble
            // that states it clamps itself and not its text.
            assert_eq!(out.max_size.width, None, "{at}");
            let upstream = TOOLTIP_UPSTREAM_PX_REM * r.typography.body.size_px;
            let [_, right, _, left] = next::padding_of(panel);
            let w = next::stroke_width(panel, "tooltip.panel.stroke.width")?;
            assert_eq!(
                next::geometry::tooltip_content(&r)?.max_size.width,
                len(
                    (next::stated(panel.max_size[0], "tooltip.panel.max_size[0]")?
                        - left.unwrap_or(upstream)
                        - right.unwrap_or(upstream)
                        - 2.0 * w)
                        .max(0.0)
                ),
                "{at}"
            );
            stated.padding(&out, next::padding_of(panel), "tooltip");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(panel, "tooltip.panel.corners")?.max(0.0)),
                "{at}"
            );
            assert_next_text(&out, &r, &t.text, &at);
            assert_eq!(
                out.background,
                Some(next::fill(panel, "tooltip.panel.fill")?.into()),
                "{at}: the tooltip's own fill, not the popover's"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(panel, "tooltip.panel.stroke.color")?),
                "{at}"
            );
            assert_eq!(out.border_widths.top, abs(w), "{at}");
            let shadow = out.box_shadow.clone().unwrap_or_default();
            let upstreams = !panel.stated.contains(PartStated::SHADOWS);
            shadowed[usize::from(upstreams)] = true;
            assert_eq!(
                shadow.len(),
                if upstreams { TOOLTIP_SHADOW.len() } else { 0 },
                "{at}: the panel's shadows unstated, upstream's; stated as none, none"
            );
            assert!(
                shadow
                    .iter()
                    .all(|l| l.color == next::hsla(r.colors.shadow)),
                "{at}: the tooltip's shadow is not colors.shadow"
            );

            let p = &r.popover.panel;
            let out = next::geometry::popover(&r)?;
            stated.padding(&out, next::padding_of(p), "popover");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(p, "popover.panel.corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.border_widths.top,
                abs(next::stroke_width(p, "popover.panel.stroke.width")?),
                "{at}"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(p, "popover.panel.stroke.color")?),
                "{at}"
            );

            let sb = &r.status_bar;
            let out = next::geometry::status_bar(&r)?;
            stated.padding(&out, next::padding_of(&sb.bar), "status_bar");
            assert_next_text(&out, &r, &sb.label, &at);
        }
        stated.assert_each_compared();
        // Each arm of the shadow, where no bundled preset reaches it.
        if !shadowed[0] {
            assert_eq!(
                with_tooltip_shadow(StyleRefinement::default(), None).box_shadow,
                Some(Vec::new())
            );
        }
        assert!(
            shadowed[1],
            "no preset leaves the tooltip's shadows to upstream"
        );
        Ok(())
    }

    /// The gutter is the width the base layer installed, and only where the
    /// platform's scrollbars are not overlays, over every preset in both
    /// schemes; both sides have to occur, or the builder's condition is never
    /// exercised.
    #[test]
    fn the_scrollbar_gutter_is_the_installed_groove_where_bars_are_not_overlays() -> Mapped<()> {
        let (mut overlaid, mut embedded) = (0usize, 0usize);
        for (at, r) in next_unscaled() {
            let out = next::geometry::scrollbar_gutter(&r)?;
            if r.scrollbar.overlay_mode {
                overlaid += 1;
                assert_eq!(out.padding.right, None, "{at}: an overlay bar took width");
            } else {
                embedded += 1;
                assert_eq!(
                    out.padding.right,
                    Some(next::base_layer::scrollbar_geometry(&r)?.track_width.into()),
                    "{at}: the gutter is not the track width the base layer installed"
                );
            }
            // Nothing else: the gutter is one edge, not a layout.
            assert_eq!(out.padding.left, None, "{at}");
            assert_eq!(out.padding.top, None, "{at}");
            assert_eq!(out.padding.bottom, None, "{at}");
        }
        assert!(
            overlaid > 0 && embedded > 0,
            "every preset is on the same side of overlay_mode ({overlaid} overlaid, \
             {embedded} embedded), so one arm of the builder is never reached"
        );
        Ok(())
    }

    /// A builder carries the platform's text colour only where the colour
    /// reaches the text *and* upstream's state colours still win afterwards:
    /// upstream either sets a token of its own on the very element the
    /// refinement lands on and re-applies its state colours after it, or sets
    /// no colour on that element at all. Ten are checked here, over every
    /// preset in both schemes; [`input`] and [`text_area`] in
    /// `a_field_draws_its_text_in_the_platforms_input_colour`.
    ///
    /// The `assert_ne!` and the counts below are the reason the first three
    /// exist: each of those native colours differs from the token upstream
    /// would otherwise paint, so leaving the colour out left the widget
    /// labelled with a colour the platform did not state.
    ///
    /// The other seven -- `list_item`, `radio`, `select`, `title_bar`,
    /// `dialog_title`, `accordion_title`, `toolbar` -- get no such check: the
    /// colour is carried because nothing stands in its way -- upstream labels
    /// the first three with `foreground` one refinement earlier and mutes the
    /// disabled state on a child afterwards, an open accordion title with
    /// `foreground` and no disabled colour at all, and it labels the title
    /// bar, a dialog's title and a toolbar with nothing at all
    /// (`title_bar.rs:332-349`, `dialog/title.rs:39-46`,
    /// `toolbar.rs:243-257`) -- so where a theme states a colour of its own
    /// for one of them, the element is painted with it instead of silently
    /// keeping the window's.
    ///
    /// `checkbox` and `combobox` do not carry it although upstream paints them
    /// from `foreground` too: the route is blocked at the other end, which
    /// `checkbox_and_combobox_carry_no_colour_because_upstream_leaves_no_route`
    /// spells out.
    #[test]
    fn text_colour_is_the_platforms_wherever_upstream_would_override_it() -> Mapped<()> {
        let mut tooltip_differs = 0usize;
        let mut dialog_body_differs = 0usize;
        let normal = WindowState::default();
        for (at, r) in next_unscaled() {
            let ink = |text: &TextStyle, home| next::text_color(text, home).map(Some);
            let status = ink(&r.status_bar.label, "status_bar.label.color")?;
            assert_eq!(
                next::geometry::status_bar(&r)?.text.color,
                status,
                "{at}: status bar text"
            );
            let tip = ink(&r.tooltip.text, "tooltip.text.color")?;
            assert_eq!(
                next::geometry::tooltip(&r)?.text.color,
                tip,
                "{at}: tooltip text"
            );
            let body = ink(&r.dialog.body, "dialog.body.color")?;
            assert_eq!(
                next::geometry::dialog_description(&r)?.text.color,
                body,
                "{at}: dialog description text"
            );

            // The same mechanism, upstream's `foreground` one refinement
            // earlier and its disabled colour on a child afterwards:
            // `list/list_item.rs:205` -> `:209`, `radio.rs:220` -> `:231`
            // (child muted at `:261-262`) and `select.rs:573` -> `:580`
            // (through `input_style`, `input/input.rs:126`; the title child
            // re-mutes at `select.rs:511-513`).
            assert_eq!(
                next::geometry::list_item(&r)?.text.color,
                ink(
                    &r.list.item_label(WidgetState::NONE),
                    "list.item_label(NONE).color"
                )?,
                "{at}: list item text"
            );
            assert_eq!(
                next::geometry::radio(&r)?.text.color,
                ink(
                    &r.checkbox.label(WidgetState::NONE),
                    "checkbox.label(NONE).color"
                )?,
                "{at}: radio label text (platform-facts §2.5: the checkbox's)"
            );
            assert_eq!(
                next::geometry::select(&r)?.text.color,
                ink(
                    &r.combo_box.label(WidgetState::NONE),
                    "combo_box.label(NONE).color"
                )?,
                "{at}: select text"
            );
            // Upstream sets no colour on the bar at all
            // (`title_bar.rs:332-349`), so the route is open and nothing
            // is displaced.
            assert_eq!(
                next::geometry::title_bar(&r)?.text.color,
                ink(&r.window.title(normal), "window.title(normal).color")?,
                "{at}: title bar text"
            );
            assert_eq!(
                next::geometry::dialog_title(&r)?.text.color,
                ink(&r.dialog.title, "dialog.title.color")?,
                "{at}: dialog title text"
            );
            assert_eq!(
                next::geometry::accordion_title(&r)?.text.color,
                ink(
                    &r.expander.header_label(WidgetState::NONE),
                    "expander.header_label(NONE).color"
                )?,
                "{at}: accordion title text"
            );
            assert_eq!(
                next::geometry::toolbar(&r)?.text.color,
                ink(
                    &r.toolbar.button_label(WidgetState::NONE),
                    "toolbar.button_label(NONE).color"
                )?,
                "{at}: toolbar text"
            );

            // The two the route is blocked for; the guard below says why.
            assert_eq!(
                next::geometry::checkbox(&r)?.text.color,
                None,
                "{at}: checkbox label text must stay upstream's"
            );
            assert_eq!(
                next::geometry::combobox(&r)?.text.color,
                None,
                "{at}: combobox text must stay upstream's"
            );

            // What upstream paints without the refinement: muted_foreground
            // on the status bar (`status_bar.rs:95`) and on a dialog's
            // description (`dialog/description.rs:50`), popover_foreground
            // on a tooltip (`tooltip.rs:120`), which the connector fills from
            // `colors.window.foreground_muted` and `popover.text.color`.
            let muted = r.colors.window.foreground_muted.map(next::hsla);
            assert_ne!(
                status, muted,
                "{at}: status bar colour no longer differs from upstream's \
                 muted_foreground, so this builder's colour proves nothing"
            );
            dialog_body_differs += usize::from(body != muted);
            tooltip_differs += usize::from(tip != ink(&r.popover.text, "popover.text.color")?);
        }
        assert!(
            tooltip_differs > 0,
            "no preset states a tooltip colour of its own any more, so the \
             tooltip builder's colour proves nothing"
        );
        assert!(
            dialog_body_differs > 0,
            "no preset's dialog body colour differs from upstream's \
             muted_foreground any more, so the dialog builder's colour proves \
             nothing"
        );
        Ok(())
    }

    /// The combinations whose preset states a combo box text colour of its own,
    /// which gpui-component 0.9.1 gives no route for (Tier U): an iOS select's
    /// text is systemBlue (WebKit html.css@31adf9d1:1099).
    const STATED_COMBO_TEXT: [&str; 2] = ["Ios13/Light", "Ios13/Dark"];

    /// `geometry::checkbox` and `geometry::combobox` carry no colour although
    /// upstream paints both from `foreground`: the route is blocked past the
    /// element the refinement lands on. A `Checkbox::label` sits in a wrapper
    /// that sets `foreground` itself (`checkbox.rs:342-347`), so a carried
    /// colour never reaches it; and both widgets apply their disabled colour
    /// *before* the refinement (`checkbox.rs:263-267`, and
    /// `input_style(disabled, ..)` at `input/input.rs:120-124` feeding
    /// `combobox.rs:1009` -> `:1016`, whose selected-title branch `:603-609` sets
    /// no colour to re-mute with), so a carried colour would displace it.
    ///
    /// The run therefore also guards the preconditions: every preset states
    /// for both widgets exactly the colour upstream already paints there
    /// (`colors.window.foreground` -> `foreground`), so the two builders lose
    /// nothing today, except the combinations in [`STATED_COMBO_TEXT`].
    #[test]
    fn checkbox_and_combobox_carry_no_colour_because_upstream_leaves_no_route() -> Mapped<()> {
        for (at, r) in next_unscaled() {
            let window = r.colors.window.foreground.map(next::hsla);
            let checkbox_ink = next::text_color(
                &r.checkbox.label(WidgetState::NONE),
                "checkbox.label(NONE).color",
            )?;
            let combo_ink = next::text_color(
                &r.combo_box.label(WidgetState::NONE),
                "combo_box.label(NONE).color",
            )?;
            assert_eq!(
                next::geometry::checkbox(&r)?.text.color,
                None,
                "{at}: geometry::checkbox set a text colour; upstream's \
                 label wrapper paints `foreground` itself \
                 (checkbox.rs:342-347) so it cannot arrive, and the \
                 disabled hook (checkbox.rs:263-267) would take it instead \
                 of `muted_foreground`"
            );
            assert_eq!(
                next::geometry::combobox(&r)?.text.color,
                None,
                "{at}: geometry::combobox set a text colour; upstream \
                 applies the disabled `muted_foreground` before this \
                 refinement (input/input.rs:120-124 -> combobox.rs:1009 -> \
                 :1016), so it would displace the disabled colour"
            );
            assert_eq!(
                Some(checkbox_ink),
                window,
                "{at}: this preset states a checkbox label text colour \
                 that gpui-component 0.9.1 gives no route for \
                 (checkbox.rs:342-347) -- record it as a Tier U candidate; \
                 do NOT carry it in the builder, it would displace the \
                 disabled colour (checkbox.rs:263-267)"
            );
            if STATED_COMBO_TEXT.contains(&at.as_str()) {
                assert_ne!(
                    Some(combo_ink),
                    window,
                    "{at}: declared in STATED_COMBO_TEXT but no longer \
                     states a combo box text colour of its own -- remove \
                     it from the list"
                );
            } else {
                assert_eq!(
                    Some(combo_ink),
                    window,
                    "{at}: this preset states a combo box text colour that \
                     gpui-component 0.9.1 gives no route for \
                     (combobox.rs:1009 -> :1016) -- record it as a Tier U \
                     candidate; do NOT carry it in the builder, it would \
                     displace the disabled colour (input/input.rs:120-124)"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn dialog_family_matches_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        let normal = WindowState::default();
        for (at, r, _) in next_cases() {
            let d = &r.dialog;
            let panel = &d.panel;
            let out = next::geometry::dialog(&r)?;
            stated.padding(&out, next::padding_of(panel), "dialog");
            assert_eq!(out.min_size.width, panel.min_size[0].and_then(len), "{at}");
            assert_eq!(out.min_size.height, panel.min_size[1].and_then(len), "{at}");
            assert_eq!(out.max_size.height, panel.max_size[1].and_then(len), "{at}");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(panel, "dialog.panel.corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.background,
                Some(next::fill(panel, "dialog.panel.fill")?.into()),
                "{at}"
            );
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(panel, "dialog.panel.stroke.color")?),
                "{at}"
            );
            let title = next::geometry::dialog_title(&r)?;
            assert_eq!(
                title.text.color,
                Some(next::text_color(&d.title, "dialog.title.color")?),
                "{at}"
            );
            let footer = next::geometry::dialog_footer(&r)?;
            assert_eq!(footer.gap.width, def(d.button_gap), "{at}");
            assert_eq!(footer.gap.height, def(d.button_gap), "{at}");
            assert_next_text(&title, &r, &d.title, &at);
            assert_next_text(&next::geometry::dialog_description(&r)?, &r, &d.body, &at);
            assert_eq!(
                next::geometry::dialog_max_width(&r)?,
                panel.max_size[0].map(px),
                "{at}"
            );
            assert_next_text(
                &next::geometry::table(&r)?,
                &r,
                &r.list.item_label(WidgetState::NONE),
                &at,
            );
            assert_next_text(
                &next::geometry::title_bar(&r)?,
                &r,
                &r.window.title(normal),
                &at,
            );
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// `list` fills the list view with `list.container(NONE).fill` in every
    /// preset and scheme: nothing upstream paints a list's fill.
    #[test]
    fn list_paints_the_list_background() -> Mapped<()> {
        for (at, r) in next_unscaled() {
            assert_eq!(
                next::geometry::list(&r)?.background,
                Some(
                    next::fill(
                        &r.list.container(WidgetState::NONE),
                        "list.container(NONE).fill"
                    )?
                    .into()
                ),
                "{at}"
            );
        }
        Ok(())
    }

    /// `editor` is the platform's line height and nothing else, in every
    /// preset and scheme: the Editor's font is the theme's mono font already.
    #[test]
    fn editor_carries_the_platforms_line_height_alone() -> Mapped<()> {
        for (at, r) in next_unscaled() {
            let out = next::geometry::editor(&r)?;
            assert_eq!(
                out.text.line_height,
                Some(relative(r.typography.line_height_multiplier)),
                "{at}"
            );
            let mut rest = out.clone();
            rest.text.line_height = None;
            assert_eq!(
                rest,
                StyleRefinement::default(),
                "{at}: more than the line height"
            );
        }
        Ok(())
    }

    /// The dialog's radius is its own, `dialog.panel.corners`, not the
    /// layout's large radius, `layout.corner_radius_lg`: adwaita is where the
    /// two differ, so it is the discriminating input.
    #[test]
    fn dialog_radius_is_the_dialogs_own() -> Mapped<()> {
        let r = NextTheme::preset(Preset::Adwaita).resolve(&ThemeContext::light());
        let own = next::radius(&r.dialog.panel, "dialog.panel.corners")?;
        assert_ne!(
            own, r.layout.corner_radius_lg,
            "adwaita no longer discriminates; pick another preset"
        );
        assert_eq!(next::geometry::dialog(&r)?.corner_radii.top_left, abs(own));
        Ok(())
    }

    /// A button nested in an input group keeps the platform's button radius;
    /// it sets nothing else, because the group sizes it to fit the field.
    #[test]
    fn input_group_button_carries_only_the_button_radius() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            let out = next::geometry::input_group_button(&r)?;
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(
                    &r.button.body(WidgetState::NONE),
                    "button.body(NONE).corners"
                )?
                .max(0.0)),
                "{at}"
            );
            assert_eq!(out.size.height, None, "{at}");
            assert_eq!(out.min_size.width, None, "{at}");
            assert_eq!(out.padding.left, None, "{at}");
        }
        Ok(())
    }

    #[test]
    fn progress_group_box_accordion_match_theme_values() -> Mapped<()> {
        use native_theme::next::{PartStated, Stroke};
        let mut stated = NextStated::default();
        let (mut stroked_card, mut rounded_card) = (0usize, 0usize);
        for (at, r, _) in next_cases() {
            let track = r.progress_bar.track(WidgetState::NONE);
            let out = next::geometry::progress(&r)?;
            assert_eq!(
                out.size.height,
                len(next::stated(
                    track.min_size[1],
                    "progress_bar.track(NONE).min_size[1]"
                )?),
                "{at}"
            );
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&track, "progress_bar.track(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_eq!(
                out.min_size.width,
                len(next::stated(
                    track.min_size[0],
                    "progress_bar.track(NONE).min_size[0]"
                )?),
                "{at}"
            );

            let c = r.card.container(WidgetState::NONE);
            let out = next::geometry::group_box_content(&r)?;
            stated.padding(&out, next::padding_of(&c), "group_box_content");
            if c.stated.contains(PartStated::CORNERS) {
                rounded_card += 1;
                assert_eq!(
                    out.corner_radii.top_left,
                    abs(next::radius(&c, "card.container(NONE).corners")?.max(0.0)),
                    "{at}"
                );
            } else {
                assert_eq!(
                    out.corner_radii,
                    Default::default(),
                    "{at}: upstream's radius"
                );
            }
            if c.stated.contains(PartStated::STROKE) {
                stroked_card += 1;
                assert_eq!(
                    out.border_widths.top,
                    abs(next::stroke_width(&c, "card.container(NONE).stroke.width")?),
                    "{at}"
                );
                assert_eq!(
                    out.border_color,
                    Some(next::stroke_color(&c, "card.container(NONE).stroke.color")?),
                    "{at}"
                );
            } else {
                assert_eq!(
                    out.border_widths,
                    Default::default(),
                    "{at}: upstream's border"
                );
                assert_eq!(out.border_color, None, "{at}: upstream's border");
            }
            assert_eq!(
                out.background,
                Some(next::fill(&c, "card.container(NONE).fill")?.into()),
                "{at}"
            );

            let e = &r.expander;
            let title = next::geometry::accordion_title(&r)?;
            assert_eq!(
                title.size.height,
                len(next::stated(
                    e.header(WidgetState::NONE).min_size[1],
                    "expander.header(NONE).min_size[1]"
                )?),
                "{at}"
            );
            assert_eq!(
                title.text.color,
                Some(next::text_color(
                    &e.header_label(WidgetState::NONE),
                    "expander.header_label(NONE).color"
                )?),
                "{at}"
            );
            let container = e.container(WidgetState::NONE);
            let edge = StyleRefinement::default().border_color(next::stroke_color(
                &container,
                "expander.container(NONE).stroke.color",
            )?);
            let none = container.stated.contains(PartStated::STROKE)
                && matches!(container.stroke.prevailing(), Stroke::None);
            assert_eq!(
                next::geometry::accordion(&r)?,
                if none { edge.border(px(0.)) } else { edge },
                "{at}"
            );
        }
        stated.assert_each_compared();
        assert!(
            stroked_card > 0 && rounded_card > 0,
            "no preset states the card's stroke or corners"
        );
        Ok(())
    }

    #[test]
    fn checkbox_radio_select_match_theme_values() -> Mapped<()> {
        let mut stated = NextStated::default();
        for (at, r, s) in next_cases() {
            let c = &r.checkbox;
            let label = c.label(WidgetState::NONE);
            let out = next::geometry::checkbox(&r)?;
            assert_eq!(out.gap.width, def(c.label_gap), "{at}");
            assert_next_text(&out, &r, &label, &at);
            // platform-facts §2.5: radio metrics are the checkbox's.
            let radio = next::geometry::radio(&r)?;
            assert_eq!(radio.gap.width, def(c.label_gap), "{at}");
            assert_next_text(&radio, &r, &label, &at);

            let cb = &r.combo_box;
            let field = cb.field(WidgetState::NONE);
            // Beside a stated arrow column the right side is upstream's (D2,
            // `select_and_combobox_leave_the_right_side_beside_an_arrow_column`).
            let [top, right, bottom, left] = next::padding_of(&field);
            let p = match cb.arrow_area_width {
                Some(_) => [top, None, bottom, left],
                None => [top, right, bottom, left],
            };
            let min_width = len(next::stated(
                field.min_size[0],
                "combo_box.field(NONE).min_size[0]",
            )?);
            let edge = abs(next::stroke_width(
                &field,
                "combo_box.field(NONE).stroke.width",
            )?);
            let out = next::geometry::select(&r)?;
            stated.height(&out, &r, field.min_size[1], s, "select");
            stated.padding(&out, p, "select");
            assert_eq!(out.min_size.width, min_width, "{at}");
            assert_eq!(
                out.corner_radii.top_left,
                abs(next::radius(&field, "combo_box.field(NONE).corners")?.max(0.0)),
                "{at}"
            );
            assert_next_text(&out, &r, &cb.label(WidgetState::NONE), &at);
            // The trigger's edge is `combo_box.field(NONE).stroke.width`, over
            // upstream's `border_1` (`select.rs:569`, `combobox.rs:1005`).
            assert_eq!(out.border_widths.top, edge, "{at}");
            let combobox = next::geometry::combobox(&r)?;
            assert_eq!(combobox.border_widths.top, edge, "{at}");
            assert_eq!(combobox.min_size.width, min_width, "{at}");
            stated.height(&combobox, &r, field.min_size[1], s, "combobox");
            stated.padding(&combobox, p, "combobox");
        }
        stated.assert_each_compared();
        Ok(())
    }

    /// D2: where `combo_box.arrow_area_width` is stated, the right side is
    /// measured to an arrow column gpui's triggers do not have, so neither
    /// builder sets it and upstream's own right padding stands; the other
    /// sides are the stated ones. Without the column, the right side is
    /// stated to the text and set.
    #[test]
    fn select_and_combobox_leave_the_right_side_beside_an_arrow_column() -> Mapped<()> {
        for preset in [Preset::KdeBreeze, Preset::Windows11] {
            let mut r = NextTheme::preset(preset).resolve(&ThemeContext::light());
            assert!(
                r.combo_box.arrow_area_width.is_some(),
                "{preset:?} no longer states an arrow column; pick another preset"
            );
            let p = next::padding_of(&r.combo_box.field(WidgetState::NONE));
            let [top, right, bottom, left] = p;
            assert!(
                right.is_some(),
                "{preset:?} no longer states a right side; pick another preset"
            );
            for (what, out) in [
                ("select", next::geometry::select(&r)?),
                ("combobox", next::geometry::combobox(&r)?),
            ] {
                assert_eq!(out.padding.right, None, "{preset:?} {what}: right");
                assert_eq!(out.padding.top, side(top), "{preset:?} {what}: top");
                assert_eq!(
                    out.padding.bottom,
                    side(bottom),
                    "{preset:?} {what}: bottom"
                );
                assert_eq!(out.padding.left, side(left), "{preset:?} {what}: left");
            }
            r.combo_box.arrow_area_width = None;
            for (what, out) in [
                ("select", next::geometry::select(&r)?),
                ("combobox", next::geometry::combobox(&r)?),
            ] {
                let what = format!("{preset:?} {what} without the column");
                assert!(assert_sides(&out, p, &what) > 0, "{what}: no side stated");
            }
        }
        Ok(())
    }

    #[test]
    fn size_helpers_use_theme_values() -> Mapped<()> {
        for (at, r, _) in next_cases() {
            assert_eq!(
                next::geometry::spinner_size(&r)?,
                Size::Size(px(r.spinner.diameter)),
                "{at}"
            );
            let is = &r.icons.sizes;
            let icon = |v: Option<f32>, home| next::stated(v, home).map(|v| Size::Size(px(v)));
            assert_eq!(
                next::geometry::icon_size_toolbar(&r)?,
                Size::Size(px(r.toolbar.button_icon(WidgetState::NONE).size)),
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_small(&r)?,
                icon(is.small, "icons.sizes.small")?,
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_large(&r)?,
                icon(is.large, "icons.sizes.large")?,
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_dialog(&r)?,
                icon(is.dialog, "icons.sizes.dialog")?,
                "{at}"
            );
            assert_eq!(
                next::geometry::icon_size_panel(&r)?,
                icon(is.panel, "icons.sizes.panel")?,
                "{at}"
            );
        }
        Ok(())
    }

    /// Over every preset in both schemes: the row is the model's toolbar bar,
    /// `toolbar.bar(NONE)`, lettered in `toolbar.button_label(NONE)`, with the
    /// bar's height, `min_size[1]`, as a floor rather than a fixed height, and
    /// only where it is stated (KDE's toolbar sizes to its content,
    /// platform-facts §2.13), the minimum reset to `auto` where it is not,
    /// and its bottom edge the bar's stroke, on no other side.
    #[test]
    fn toolbar_carries_the_models_toolbar() -> Mapped<()> {
        let mut stated = 0usize;
        for (at, r) in next_unscaled() {
            let t = &r.toolbar;
            let bar = t.bar(WidgetState::NONE);
            let label = t.button_label(WidgetState::NONE);
            let out = next::geometry::toolbar(&r)?;
            assert_eq!(
                out.min_size.height,
                Some(bar.min_size[1].map_or(gpui::Length::Auto, |h| px(h).into())),
                "{at}: bar height"
            );
            assert_eq!(
                out.size.height,
                Some(gpui::Length::Auto),
                "{at}: the toolbar's height is its content's, the bar height a floor"
            );
            assert_eq!(out.gap.width, t.item_gap.and_then(def), "{at}: item gap");
            stated += assert_sides(&out, next::padding_of(&bar), &at);
            assert_eq!(
                out.background,
                Some(next::fill(&bar, "toolbar.bar(NONE).fill")?.into()),
                "{at}: background"
            );
            assert_next_text(&out, &r, &label, &at);
            assert_eq!(
                out.text.color,
                Some(next::text_color(
                    &label,
                    "toolbar.button_label(NONE).color"
                )?),
                "{at}: text colour"
            );
            let edge = StyleRefinement::default().border_b(px(next::stroke_width(
                &bar,
                "toolbar.bar(NONE).stroke.width",
            )?));
            assert_eq!(out.border_widths, edge.border_widths, "{at}: bottom edge");
            assert_eq!(
                out.border_color,
                Some(next::stroke_color(&bar, "toolbar.bar(NONE).stroke.color")?),
                "{at}: edge colour"
            );
        }
        assert!(
            stated > 0,
            "no preset states a toolbar padding side, so the builder's padding \
             was compared with nothing"
        );
        Ok(())
    }

    /// `icon_size_toolbar` is the toolbar button's icon size,
    /// `toolbar.button_icon(NONE).size`, over the bundled presets; the second
    /// half states a toolbar-specific one apart from `icons.sizes.toolbar` and
    /// checks the helper follows the toolbar, not the default.
    #[test]
    fn icon_size_toolbar_reads_the_toolbar() -> Mapped<()> {
        use native_theme::next::{IconPatch, ToolbarRule};
        for (at, mut r) in next_unscaled() {
            let size = |r: &NextResolved| r.toolbar.button_icon(WidgetState::NONE).size;
            assert_eq!(
                next::geometry::icon_size_toolbar(&r)?,
                Size::Size(px(size(&r))),
                "{at}"
            );
            let own = next::stated(r.icons.sizes.toolbar, "icons.sizes.toolbar")? + 8.0;
            r.apply_patch(
                &ThemePatch::new()
                    .toolbar(ToolbarRule::new().button_icon(IconPatch::new().size(own))),
            );
            assert_eq!(size(&r), own, "{at}: the patch did not take");
            assert_eq!(
                next::geometry::icon_size_toolbar(&r)?,
                Size::Size(px(own)),
                "{at}: a toolbar icon size of its own"
            );
        }
        Ok(())
    }

    #[test]
    fn layout_accessors_pass_through_option() -> Mapped<()> {
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let l = r.layout.clone();
        assert_eq!(next::geometry::widget_gap(&r)?, l.widget_gap.map(px));
        assert_eq!(
            next::geometry::container_margin(&r)?,
            l.container_margin.map(px)
        );
        assert_eq!(next::geometry::window_margin(&r)?, l.window_margin.map(px));
        assert_eq!(next::geometry::section_gap(&r)?, l.section_gap.map(px));
        assert!(
            next::geometry::widget_gap(&r)?.is_some(),
            "static presets define all four keys (§1.3)"
        );
        r.layout.widget_gap = None;
        assert_eq!(next::geometry::widget_gap(&r)?, None);
        Ok(())
    }

    /// Every builder that pads sets the sides the theme states and leaves the
    /// others unset, so the receiving widget keeps its own padding there: a
    /// part with a stated zero, a stated side and two unstated ones reads as
    /// such ([`next::padding_of`]), [`padding`], through which every builder
    /// sets them, sets those two alone, and the panels a theme holds as one
    /// part each -- the tooltip's, the popover's, the status bar's and the
    /// dialog's -- are built so; a part a theme holds as rules cannot be
    /// stated on some sides alone, so the builders of one (`button`, `input`,
    /// `menu_item`, `list_item`, `group_box_content`, `select`, `combobox`,
    /// `toolbar`) are checked at the `_from` half each hands
    /// [`next::padding_of`]'s sides to.
    #[test]
    fn each_padding_builder_leaves_unstated_sides_unset() -> Mapped<()> {
        use native_theme::next::{PartStated, PartStyle};
        let partly = |part: &mut PartStyle| {
            part.stated = part.stated.difference(
                PartStated::PADDING_TOP
                    | PartStated::PADDING_RIGHT
                    | PartStated::PADDING_BOTTOM
                    | PartStated::PADDING_LEFT,
            ) | PartStated::PADDING_TOP
                | PartStated::PADDING_LEFT;
            part.padding.top = 0.0;
            part.padding.left = 7.0;
        };
        let assert_partly = |out: &StyleRefinement, what: &str| {
            assert_eq!(out.padding.top, def(0.0), "{what}: a stated zero is set");
            assert_eq!(out.padding.left, def(7.0), "{what}: a stated side is set");
            assert_eq!(out.padding.right, None, "{what}: an unstated side is set");
            assert_eq!(out.padding.bottom, None, "{what}: an unstated side is set");
        };
        let mut part = PartStyle::default();
        partly(&mut part);
        assert_eq!(next::padding_of(&part), [Some(0.0), None, None, Some(7.0)]);
        assert_partly(
            &padding(StyleRefinement::default(), next::padding_of(&part)),
            "padding",
        );
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::dark());
        partly(&mut r.tooltip.panel);
        partly(&mut r.popover.panel);
        partly(&mut r.status_bar.bar);
        partly(&mut r.dialog.panel);
        assert_partly(&next::geometry::tooltip(&r)?, "tooltip");
        assert_partly(&next::geometry::popover(&r)?, "popover");
        assert_partly(&next::geometry::status_bar(&r)?, "status_bar");
        assert_partly(&next::geometry::dialog(&r)?, "dialog");
        let sides = next::padding_of(&part);
        let label = r.button.label(WidgetState::NONE);
        let font = crate::next::uncoloured_font(&label, "button.label(NONE)")?;
        let lh = r.typography.line_height_multiplier;
        let ink = Hsla::black();
        let field = FieldFrame {
            min_height: None,
            padding: sides,
            radius: 1.0,
            border_width: 1.0,
        };
        let combo = ComboFrame {
            field: FieldFrame { ..field },
            arrow_area: false,
            min_width: 1.0,
        };
        for (what, out) in [
            (
                "button",
                button_from(&ButtonFrame {
                    line_height: lh,
                    text_scale: 1.0,
                    min_width: 1.0,
                    min_height: None,
                    padding: sides,
                    radius: 1.0,
                    border_width: 1.0,
                    border_color: ink,
                    weight: label.weight,
                }),
            ),
            ("input", input_from(&field, &font, lh, 1.0)),
            (
                "menu_item",
                menu_item_from(
                    &MenuRow {
                        row_height: None,
                        min_row_height: None,
                        padding: sides,
                        icon_text_gap: 1.0,
                    },
                    &font,
                    lh,
                    1.0,
                ),
            ),
            ("list_item", list_item_from(None, sides, &font, lh, 1.0)),
            (
                "group_box_content",
                group_box_content_from(&CardFrame {
                    padding: sides,
                    radius: None,
                    border_width: None,
                    border_color: None,
                    background: ink,
                }),
            ),
            ("select", select_from(&combo, &font, lh, 1.0)),
            ("combobox", combobox_from(&combo, &font, lh, 1.0)),
            (
                "toolbar",
                toolbar_from(
                    &ToolbarFrame {
                        bar_height: None,
                        item_gap: None,
                        padding: sides,
                        background: ink,
                        border_width: 1.0,
                        border_color: ink,
                    },
                    &font,
                    lh,
                ),
            ),
        ] {
            assert_partly(&out, what);
        }
        Ok(())
    }

    /// The multi-line field's root pads by the rest of each stated side past
    /// the editor padding upstream gives a Textarea (`Size::Medium`: 10
    /// across, 8 down), nothing below it, and leaves an unstated side unset.
    #[test]
    fn the_text_area_pads_the_root_by_the_rest_of_each_side() -> Mapped<()> {
        let r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let field = r.text_area.field(WidgetState::NONE);
        let text = r.input.text(WidgetState::NONE);
        let out = text_area_from(
            &FieldFrame {
                min_height: None,
                padding: [Some(5.0), None, Some(9.0), Some(12.0)],
                radius: next::radius(&field, "text_area.field(NONE).corners")?,
                border_width: next::stroke_width(&field, "text_area.field(NONE).stroke.width")?,
            },
            &crate::next::uncoloured_font(&text, "input.text(NONE)")?,
            r.typography.line_height_multiplier,
        );
        assert_eq!(out.padding.top, def(0.0), "5 down, below the editor's 8");
        assert_eq!(out.padding.bottom, def(1.0), "9 down: 9 − 8");
        assert_eq!(out.padding.left, def(2.0), "12 across: 12 − 10");
        assert_eq!(out.padding.right, None, "an unstated side is upstream's");
        Ok(())
    }

    /// Without a stated bar height, `toolbar.bar(NONE).min_size[1]`, the
    /// minimum is reset to `auto`, so the bar is its content's height,
    /// whatever upstream's `Toolbar` sets.
    #[test]
    fn toolbar_resets_the_min_height_without_a_bar_height() -> Mapped<()> {
        use native_theme::next::{PartPatch, ToolbarRule};
        let Some((at, mut r)) = next_unscaled()
            .into_iter()
            .find(|(_, r)| r.toolbar.bar(WidgetState::NONE).min_size[1].is_none())
        else {
            return Err(next::Unmapped("a preset with no toolbar bar height"));
        };
        r.toolbar.item_gap = None;
        let out = next::geometry::toolbar(&r)?;
        assert_eq!(out.min_size.height, Some(gpui::Length::Auto), "{at}");
        assert_eq!(out.size.height, Some(gpui::Length::Auto), "{at}");
        assert_eq!(
            out.gap.width, None,
            "{at}: an unstated gap is the row's own"
        );
        r.apply_patch(
            &ThemePatch::new()
                .toolbar(ToolbarRule::new().bar(PartPatch::new().min_size([None, Some(40.0)]))),
        );
        assert_eq!(
            next::geometry::toolbar(&r)?.min_size.height,
            len(40.0),
            "{at}"
        );
        Ok(())
    }

    /// A menu item and a list row whose theme states no row height leave
    /// the height unset, at the platform's line height; a stated one is set.
    #[test]
    fn menu_and_list_items_leave_height_unset_without_a_row_height() -> Mapped<()> {
        use native_theme::next::{ListRule, MenuRule, PartPatch};
        let menu_unstated = |r: &NextResolved| {
            let item = r.menu.item(WidgetState::NONE);
            item.max_size[1].is_none() && item.min_size[1].is_none()
        };
        let list_unstated = |r: &NextResolved| r.list.row(WidgetState::NONE).min_size[1].is_none();
        let (mut menus, mut lists) = (0usize, 0usize);
        for (at, mut r) in next_unscaled() {
            let checks = [
                (menu_unstated(&r), next::geometry::menu_item(&r)?),
                (list_unstated(&r), next::geometry::list_item(&r)?),
            ];
            for (_, out) in checks.iter().filter(|(unstated, _)| *unstated) {
                assert_eq!(out.size.height, None, "{at}");
                assert_eq!(out.min_size.height, None, "{at}");
                assert_eq!(
                    out.text.line_height,
                    Some(relative(r.typography.line_height_multiplier)),
                    "{at}"
                );
            }
            menus += usize::from(menu_unstated(&r));
            lists += usize::from(list_unstated(&r));
            r.apply_patch(
                &ThemePatch::new()
                    .menu(
                        MenuRule::new().item(
                            PartPatch::new()
                                .min_size([None, Some(22.0)])
                                .max_size([None, Some(22.0)]),
                        ),
                    )
                    .list(ListRule::new().row(PartPatch::new().min_size([None, Some(24.0)]))),
            );
            assert_eq!(
                next::geometry::menu_item(&r)?.size.height,
                len(22.0),
                "{at}"
            );
            assert_eq!(
                next::geometry::list_item(&r)?.size.height,
                len(24.0),
                "{at}"
            );
        }
        assert!(
            menus > 0 && lists > 0,
            "no preset leaves a menu row ({menus}) or a list row ({lists}) unsized"
        );
        Ok(())
    }

    /// An unstated tooltip side is upstream's `px_2`, 0.5 rem at the rem this
    /// connector installs (`typography.body.size_px`, which the text scale
    /// has scaled); a stated side is the platform's.
    #[test]
    fn tooltip_content_uses_upstreams_rem_padding_for_an_unstated_side() -> Mapped<()> {
        use native_theme::next::PartStated;
        for s in [1.0, 2.0] {
            let mut r = NextTheme::preset(Preset::KdeBreeze)
                .resolve(&ThemeContext::dark().with_text_scale(s));
            assert_eq!(r.context.text_scale, s, "the resolved text scale");
            let panel = &mut r.tooltip.panel;
            panel.stated = panel.stated.difference(
                PartStated::PADDING_TOP | PartStated::PADDING_RIGHT | PartStated::PADDING_BOTTOM,
            ) | PartStated::PADDING_LEFT;
            panel.padding.left = 3.0;
            let max = next::stated(panel.max_size[0], "tooltip.panel.max_size[0]")?;
            let w = next::stroke_width(panel, "tooltip.panel.stroke.width")?;
            let rem = r.typography.body.size_px;
            assert_eq!(
                next::geometry::tooltip_content(&r)?.max_size.width,
                len(max - 3.0 - 0.5 * rem - 2.0 * w),
                "at s = {s}"
            );
        }
        Ok(())
    }

    /// At s <= 1 the stated height is exact; above 1 it is a floor and the
    /// height is laid out. The boundary is exactly 1. windows-11 states a
    /// button height (kde-breeze leaves it to the toolkit).
    #[test]
    fn the_height_rule_switches_above_a_text_scale_of_one() -> Mapped<()> {
        for (s, laid_out) in [(0.5, false), (1.0, false), (1.01, true), (2.0, true)] {
            let r = NextTheme::preset(Preset::Windows11)
                .resolve(&ThemeContext::light().with_text_scale(s));
            assert_eq!(r.context.text_scale, s, "the resolved text scale");
            assert!(
                r.button.body(WidgetState::NONE).min_size[1].is_some(),
                "windows-11 no longer states a button height; pick another preset"
            );
            let out = next::geometry::button(&r)?;
            assert_eq!(
                out.size.height == Some(Length::Auto),
                laid_out,
                "at s = {s}: {:?}",
                out.size.height
            );
        }
        Ok(())
    }

    /// A family and a style stated for the menu item's label, the toolbar
    /// button's label and the window title, whose only receivers are
    /// [`menu_item`], [`toolbar`] and [`title_bar`]: each carries both, the
    /// family through the path the installed theme's own takes. The window
    /// title takes no rule, so its family is the theme's own font family
    /// patched (`ThemePatch::font_family`), and its style the one stated.
    #[test]
    fn the_builders_carry_a_stated_family_and_style() -> Mapped<()> {
        use native_theme::next::{FontStyle, MenuRule, ToolbarRule};
        let family: std::sync::Arc<str> = std::sync::Arc::from("Noto Serif");
        let mut r = NextTheme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
        let italic = TextPatch::new()
            .family(family.clone())
            .style(FontStyle::Italic);
        r.apply_patch(
            &ThemePatch::new()
                .font_family(family.clone())
                .menu(MenuRule::new().item_label(italic.clone()))
                .toolbar(ToolbarRule::new().button_label(italic)),
        );
        let title = r.window.title(WindowState::default());
        assert_eq!(
            title.family, family,
            "the family patch did not reach the title"
        );
        for (what, out, style) in [
            (
                "menu_item",
                next::geometry::menu_item(&r)?,
                FontStyle::Italic,
            ),
            ("toolbar", next::geometry::toolbar(&r)?, FontStyle::Italic),
            ("title_bar", next::geometry::title_bar(&r)?, title.style),
        ] {
            assert_eq!(
                out.text.font_family,
                Some(crate::font_family(&family)),
                "{what}: family"
            );
            assert_eq!(
                out.text.font_style,
                crate::next::font_style(style),
                "{what}: style"
            );
        }
        Ok(())
    }
}
