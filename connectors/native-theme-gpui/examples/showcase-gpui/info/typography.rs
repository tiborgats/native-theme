//! What the Typography page's widgets and text samples report about
//! themselves (showcase-app spec §3.4). Its Labels are `info::text`'s.

use gpui_component::theme::Theme;

use super::{
    WidgetInfo,
    chrome::{GhostContent, ghost_colours},
    claim, px_text, stated_claim,
};
use crate::demo::{DecorationKind, HeadingLevel, TextSize, WeightKind};
use crate::support::{DIFF_DECORATED_LINE, DIFF_SPAN_LINE, DIFF_SPAN_RANGE};

/// One level of the showcase's own heading ladder: plain text in a div, no
/// widget, at a rem size and a weight the showcase sets.
pub fn heading_level(t: &Theme, level: HeadingLevel) -> WidgetInfo {
    let rem = t.font_size.as_f32();
    WidgetInfo::new("Text")
        .variant(level.name())
        // A div paints no colour of its own: the text takes the one the
        // showcase sets on its window.
        .color(claim(
            "text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
        .config("font", format!("font_family: {}", t.font_family))
        .config(
            "size",
            format!(
                "{}px: {} rem at a font_size of {}px",
                px_text(level.rems() * rem),
                level.rems(),
                px_text(rem)
            ),
        )
        .not_themeable("size", "a rem ladder of this showcase's own -- 1.875 / 1.5 / 1.25 / 1.125 / 1 / 0.875 -- so it follows the platform: gpui-component's WindowState root plugin sets the rem to Theme::font_size (gpui-component/root.rs, WindowState::prepare set_rem_size), which this connector fills from font.size times the text-scaling factor (native-theme-gpui/lib.rs, to_theme). What is unused is text_scale: the model states four named roles, each with its own size, weight and line height, and this demo states six of its own")
        .instance(
            "weight",
            format!(
                "FontWeight::{}, a gpui constant the showcase sets",
                level.weight().1
            ),
        )
}

/// One sample of the Font Weights list: plain text in a div at `weight`.
pub fn weight(t: &Theme, weight: WeightKind) -> WidgetInfo {
    WidgetInfo::new("Text")
        .variant(weight.name())
        .color(claim(
            "text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
        .config("font", format!("font_family: {}", t.font_family))
        .instance(
            "weight",
            format!(
                "FontWeight::{}, a gpui constant the showcase sets",
                weight.weight().1
            ),
        )
}

/// One sample of the Text Decorations list: plain text in a div, styled
/// `decoration`.
pub fn decoration(t: &Theme, decoration: DecorationKind) -> WidgetInfo {
    let info = WidgetInfo::new("Text")
        .variant(decoration.name())
        .color(claim(
            "text, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
        .config("font", format!("font_family: {}", t.font_family));
    // A line given no colour is drawn in its text run's colour
    // (gpui/text_system/line.rs:659, :679), which is inherited here.
    match decoration {
        DecorationKind::Bold => info.instance("style", "FontWeight::BOLD, a gpui constant the showcase sets"),
        DecorationKind::Underline => info
            .color(claim(
                "underline, the text's colour",
                "foreground",
                t.foreground,
                "showcase",
            ))
            .instance("style", "underline, 1px thick and given no colour, so gpui draws it in the text's colour (gpui/text_system/line.rs, paint_line)"),
        DecorationKind::Strikethrough => info
            .color(claim(
                "strikethrough, the text's colour",
                "foreground",
                t.foreground,
                "showcase",
            ))
            .instance("style", "line_through, 1px thick and given no colour, so gpui draws it in the text's colour (gpui/text_system/line.rs, paint_line)"),
        DecorationKind::Italic => info.instance("style", "FontStyle::Italic, set by the showcase (gpui/styled.rs, italic)"),
    }
}

/// The muted sample: plain text in a div the showcase paints
/// muted_foreground.
pub fn muted_text(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("Text")
        .variant("muted")
        .color(claim(
            "text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .config("font", format!("font_family: {}", t.font_family))
        .instance("style", "muted_foreground, set by the showcase on a plain div: no Label is involved, so neither label.rs's foreground nor its secondary highlight is")
}

/// The monospace sample: plain text in a div given `native`'s
/// `typography.monospace` where a 0.8.0 theme is installed and states a
/// font gpui can letter it in (`demo::mono_sample`), the mono family and
/// nothing else otherwise.
pub fn mono_text(t: &Theme, native: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("Text").variant("monospace").color(claim(
        "text, inherited",
        "foreground",
        t.foreground,
        "showcase",
    ));
    let mono = native.map(|r| {
        let style = &r.typography.monospace;
        (
            r,
            native_theme_gpui::label_font_unmapped(style, "typography.monospace"),
        )
    });
    let own = |info: WidgetInfo, why: String| {
        info.config(
                "mono font",
                format!("mono_font_family: {}", t.mono_font_family),
            )
            .config(
                "size",
                format!(
                    "{}px: font_size, the window's rem. The sample sets the mono family and no size, so mono_font_size ({}px) does not reach it: {why}",
                    px_text(t.font_size.as_f32()),
                    px_text(t.mono_font_size.as_f32())
                ),
            )
    };
    match mono {
        Some((r, None)) => info
            .config(
                "mono font",
                format!(
                    "typography.monospace: {}",
                    super::drawn_font(
                        &r.typography.monospace,
                        &line_box_text(&r.typography, &r.typography.monospace)
                    )
                ),
            )
            .config(
                "size",
                format!(
                    "{}px: typography.monospace.size_px, which the theme's text scale has already scaled, the size the sample sets, which is Theme::mono_font_size (native-theme-gpui native-theme-gpui/mapping.rs, theme_scalars)",
                    px_text(t.mono_font_size.as_f32())
                ),
            ),
        Some((_, Some(unstated))) => own(
            info,
            format!(
                "the theme states no value gpui can take at {}, so gpui's own (0.8.0 spec §10, rule 0)",
                unstated.home()
            ),
        ),
        None => own(info, "no native theme is installed".to_string()),
    }
}

/// The line box of a text style of the installed 0.8.0 theme as the
/// showcase letters plain text in it (`demo::text_in`,
/// `demo::line_box`), the `line` of its info's font line
/// (`super::drawn_font`).
pub fn line_box_text(
    typography: &native_theme::Typography,
    style: &native_theme::TextStyle,
) -> String {
    let line = if style.stated.contains(native_theme::TextStated::LINE_HEIGHT) {
        "its line_height"
    } else {
        "its size by typography.line_height_multiplier, as it states no line_height (0.8.0 spec §4)"
    };
    format!(
        "a line box of {}px, {line}",
        px_text(crate::demo::line_box(typography, style))
    )
}

/// A `Link`, wherever the showcase shows one; the caller adds what it reads
/// and where it goes. `underline` is whether
/// `link.label(NONE).decoration` underlines the resting Link, as
/// `native_theme_gpui::geometry::link` refined it, `None` where no 0.8.0 theme is
/// installed or the builder took none of it (its geometry line names the
/// home the theme leaves without a value gpui can take).
pub fn link(t: &Theme, underline: Option<bool>) -> WidgetInfo {
    let info = link_colours(t, underline);
    let info = match underline {
        Some(true) => info.config("underline", "at rest, as upstream draws it: link.label(NONE).decoration is an underline, so geometry::link leaves the underline gpui-component sets on the base style before the caller's refinement (gpui-component/link.rs, RenderOnce for Link)"),
        Some(false) => info.config("underline", "none at rest: link.label(NONE).decoration is none, so geometry::link removes the resting underline; hover and press still underline. The refinement sets the underline's thickness to 0, which paints none, over the text_decoration_1 upstream sets on the base style first, and upstream's hover and active styles set it again over the refinement (gpui-component/link.rs, RenderOnce for Link)"),
        None => info.not_themeable("underline", "always on, gpui-component's own: it sets it on the base style before the caller's refinement (gpui-component/link.rs, RenderOnce for Link), and no geometry::link refines it -- no 0.8.0 theme is installed, or the geometry line names the home it leaves without a value gpui can take --, which removes it at rest where link.label(NONE).decoration is none"),
    };
    link_states(info, "link.label(HOVER).color", "link.label(PRESSED).color")
        .not_themeable("disabled", "gpui-component's own look, which the page's disabled Link shows: Link::disabled fades the whole Link to 50% and gives it the not-allowed cursor, with no hover or press style and no click (gpui-component/link.rs, RenderOnce for Link); geometry::link reads no link.label(DISABLED) for it")
}

/// The connector's theme-drawn `widgets::Link` under a 0.8.0 theme, `look`
/// its look.
#[cfg(feature = "widgets")]
pub fn native_link(
    r: &native_theme::ResolvedTheme,
    look: &native_theme_gpui::widgets::LinkLook,
) -> WidgetInfo {
    use native_theme::WidgetState;
    use native_theme_gpui::text_color_of;

    use super::percent_text;
    let underline = |text: &native_theme_gpui::widgets::LinkText| {
        if text.underline > gpui::px(0.) {
            format!(
                "{}px, in the text's colour unless the decoration states one",
                px_text(text.underline.as_f32())
            )
        } else {
            "none: the decoration is none".to_owned()
        }
    };
    // The whole link faded where the disabled label's colour is the resting
    // one's (widgets/link.rs, Link).
    let at_rest = text_color_of(&r.link.label(WidgetState::NONE));
    let as_rest = at_rest == text_color_of(&r.link.label(WidgetState::DISABLED));
    let fade = as_rest.then_some(r.colors.disabled_opacity);
    WidgetInfo::new("Link")
        .config("drawn by", "native_theme_gpui::widgets::Link on gpui-base's Link, which brings the focus, the role and the activation and draws nothing; a Tab stop that Enter and a click activate, ringed by the theme's focus ring (link.container(FOCUSED).focus where stated, else focus_ring) while a focus that followed a key lasts (native-theme-gpui/widgets/link.rs, Link)")
        .colors(stated_claim(
            "text",
            "link.label(NONE).color",
            text_color_of(&r.link.label(WidgetState::NONE)),
            "native-theme-gpui/widgets/link.rs:88",
        ))
        .colors(stated_claim(
            "hover text",
            "link.label(HOVER).color",
            text_color_of(&r.link.label(WidgetState::HOVER)),
            "native-theme-gpui/widgets/link.rs:93",
        ))
        .colors(stated_claim(
            "pressed text",
            "link.label(PRESSED).color",
            text_color_of(&r.link.label(WidgetState::PRESSED)),
            "native-theme-gpui/widgets/link.rs:98",
        ))
        .colors(stated_claim(
            "disabled text",
            "link.label(DISABLED).color",
            text_color_of(&r.link.label(WidgetState::DISABLED))
                .map(|colour| fade.map_or(colour, |fade| colour.opacity(fade))),
            "native-theme-gpui/widgets/link.rs:103",
        ))
        .config(
            "disabled",
            match fade {
                Some(fade) => format!("the whole link, its underline and what it holds at colors.disabled_opacity, {}: link.label(DISABLED).color is the resting one (native-theme-gpui/widgets/link.rs, Link)", percent_text(fade)),
                None => "no fade: link.label(DISABLED).color is another than the resting one (native-theme-gpui/widgets/link.rs, Link)".to_owned(),
            },
        )
        .config("underline at rest", underline(&look.rest))
        .config("underline hovered", underline(&look.hovered))
        .config("underline pressed", underline(&look.pressed))
        .config("underline disabled", underline(&look.disabled))
}

/// A Link's colours, every one from the one `link` token; the resting
/// underline where `underline` is not `Some(false)`.
fn link_colours(t: &Theme, underline: Option<bool>) -> WidgetInfo {
    // link.rs:80-96: the text and its underline, then a hover and an active
    // style over them, all from the one token. The resting underline and the
    // hovered and pressed text are literal opacities of it, so those
    // swatches are the opacities.
    let info =
        WidgetInfo::new("Link").color(claim("text", "link", t.link, "gpui-component/link.rs:82"));
    // geometry::link removes the resting underline where the theme says so.
    let info = if underline == Some(false) {
        info
    } else {
        info.color(claim(
            "resting underline, at 50%",
            "link",
            t.link.opacity(0.5),
            "gpui-component/link.rs:84",
        ))
    };
    info.color(claim(
        "hover text, at 80%",
        "link",
        t.link.opacity(0.8),
        "gpui-component/link.rs:88",
    ))
    .color(claim(
        "hover underline",
        "link",
        t.link,
        "gpui-component/link.rs:90",
    ))
    .color(claim(
        "pressed text, at 60%",
        "link",
        t.link.opacity(0.6),
        "gpui-component/link.rs:93",
    ))
    .color(claim(
        "pressed underline",
        "link",
        t.link,
        "gpui-component/link.rs:95",
    ))
}

/// What a Link does not take of the hovered and pressed link colours the
/// connector writes, from `hover` and `pressed`, their homes.
fn link_states(info: WidgetInfo, hover: &str, pressed: &str) -> WidgetInfo {
    info.not_themeable("hover text", format!("link at 0.8, computed from the one token (gpui-component/link.rs, Link). Upstream has a link_hover token, the connector writes it from {hover}, and a Button::link() reads it (button/button.rs, ButtonVariant), as a TextView's links do under the pointer (gpui-component/text/mod.rs, base_text_view_style) -- this widget is the one that does not. Tier U"))
        .not_themeable("pressed text", format!("link at 0.6, the same story: link_active is written by the connector from {pressed} and read by the Button variant, not here (gpui-component/link.rs, Link)"))
}

/// A `Kbd` for `keys`, which `Kbd::format` draws as `drawn` on this
/// platform.
pub fn kbd(t: &Theme, keys: &str, drawn: &str) -> WidgetInfo {
    kbd_look(WidgetInfo::new("Kbd"), t).instance(
        "keys",
        format!("{keys}, drawn as \"{drawn}\" on this platform (kbd.rs, Kbd::format)"),
    )
}

/// A `Kbd` that shows `text` (`Kbd::label`): a hint, not a keystroke.
pub fn kbd_label(t: &Theme, text: &str) -> WidgetInfo {
    kbd_look(WidgetInfo::new("Kbd").variant("label"), t).instance(
        "text",
        format!("{text}, drawn as it is, with no keystroke formatting, as a hint that is not one keystroke (gpui-component/kbd.rs, Kbd::label)"),
    )
}

/// What every `Kbd` paints, a keystroke's or a label's, and what cannot be
/// given to it.
fn kbd_look(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    let rem = t.font_size.as_f32();
    info.color(claim(
        "bg",
        "muted",
        t.muted,
        "gpui-component/kbd.rs:266",
    ))
    .color(claim(
        "text",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/kbd.rs:265",
    ))
    .config(
        "border-radius",
        format!("radius / 2: {}px", px_text(t.radius.as_f32() / 2.0)),
    )
    .config(
        "size",
        format!(
            "{}px: text_xs, {} rem at a font_size of {}px",
            px_text(TextSize::Xs.rems() * rem),
            TextSize::Xs.rems(),
            px_text(rem)
        ),
    )
    .not_themeable("edge", "none: only an outline Kbd draws one, in border, and these are not outlined (kbd.rs, Kbd)")
    .not_themeable("padding", "py_0p5 and px_1 (kbd.rs, Kbd) -- rems, so already proportional to the platform font")
    .not_themeable("font", "not monospace, and not set at all: kbd.rs states a text size and a colour and no family (kbd.rs, Kbd), so a Kbd inherits the window's -- the platform UI font gpui-component's WindowState root plugin applies (gpui-component/root.rs, WindowState::style). The panel claimed a family nothing produces")
}

/// The Rust code `Editor`.
pub fn editor(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("Editor")
        .color(claim(
            "edge",
            "input",
            t.input,
            "gpui-component/input/input.rs:876",
        ))
        // Painted at a literal 85% of the style block's border, and the
        // guide of the block holding the cursor at a literal 60% of its
        // muted_foreground (gpui-base/input/base/element.rs:5532-5539).
        .color(claim(
            "indent guides, border at 85%",
            "border",
            t.border.opacity(0.85),
            "gpui-base/input/base/element.rs:5535",
        ))
        .color(claim(
            "active indent guide, muted_foreground at 60%",
            "muted_foreground",
            t.muted_foreground.opacity(0.6),
            "gpui-base/input/base/element.rs:5538",
        ))
        .not_themeable("indent guides", "paths the editor paints at each indent level of an indented line, the guide of the block holding the cursor apart from the rest, in the style block's border and muted_foreground, which the connector fills (gpui-base/input/base/element.rs, paint; gpui-component/input/input.rs, set_editor_style)")
        // Unhighlighted text is painted in the colour the element inherits
        // (gpui-base/input/base/element.rs, prepaint), not the style block's
        // foreground: the foreground Input sets on its root before
        // refine_style (gpui-component/input/input.rs:991).
        .color(claim(
            "unhighlighted text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:991",
        ))
        .color(claim(
            "caret",
            "caret",
            t.caret,
            "gpui-component/input/input.rs:717",
        ))
        .color(claim(
            "selection",
            "selection",
            t.selection,
            "gpui-component/input/input.rs:716",
        ))
        // An Input holds a GutterStyle, the default one unless
        // Editor::gutter_style gives another
        // (gpui-component/input/gutter_style.rs, GutterStyle), which
        // Input::render_editor installs as the editor's line-number renderer
        // (gpui-component/input/input.rs, render_editor): it shapes the
        // current line's number in foreground and the others in
        // muted_foreground.
        .color(claim(
            "line numbers",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/input/gutter_style.rs:81",
        ))
        .color(claim(
            "current line number",
            "foreground",
            t.foreground,
            "gpui-component/input/gutter_style.rs:78",
        ))
        .color(claim(
            "inlay hint",
            "muted_foreground",
            t.muted_foreground,
            "gpui-base/input/base/element.rs:3853-3856",
        ))
        // The root's fill (input/input.rs:864-865, Theme::editor_background)
        // and the gutter's, painted over the text that scrolls under it
        // (gpui-base/input/base/element.rs:5673-5675, the root's fill where
        // it is unset): the connector's highlight theme gives the root the
        // platform's field fill, and the gutter, where that fill is
        // translucent, the fill over the window (native-theme-gpui config.rs,
        // highlight_style).
        .color(claim(
            "fill",
            "editor_background",
            t.highlight_theme
                .style
                .editor_background
                .unwrap_or_else(|| t.input_background()),
            "gpui-component/input/input.rs:865",
        ))
        .color(claim(
            "gutter",
            "editor_gutter_background",
            t.highlight_theme
                .style
                .editor_gutter_background
                .or(t.highlight_theme.style.editor_background)
                .unwrap_or_else(|| t.input_background()),
            "gpui-component/input/input.rs:727",
        ))
        .config(
            "mono font",
            format!("mono_font_family: {}", t.mono_font_family),
        )
        .config(
            "mono size",
            format!("mono_font_size: {}px (gpui renders)", px_text(t.mono_font_size.as_f32())),
        )
        .not_themeable("current line", "#171717 in dark and #F5F5F5 in light, whatever the platform: the connector keeps upstream's default highlight themes but for the editor's fill and its gutter's, and the model states no current-line colour (native-theme-gpui config.rs, highlight_style_of)")
        .not_themeable("syntax colors", "highlight_theme: default_light / default_dark per color mode; the grammar comes from the tree-sitter-rust dev feature")
        .not_themeable("style block", "the editor takes one InputEditorStyle built in a single place (gpui-component/input/input.rs, set_editor_style), with the selection, the caret, the border that paints the indent guides and the placeholder's muted_foreground; the edge is the bordered Input's own input token (input/editor.rs, Editor::render). The line numbers are not the block's: an Input holds a GutterStyle, the default one unless Editor::gutter_style gives another (gpui-component/input/gutter_style.rs, GutterStyle), which Input::render_editor installs as the editor's line-number renderer (gpui-component/input/input.rs, render_editor) and which shapes the current line's number in foreground and the others in muted_foreground, so the block's foreground reaches no line number")
        .not_themeable("text colour", "Input's own: unhighlighted text takes the colour it inherits (gpui-base/input/base/element.rs, prepaint), the foreground Input sets on its root before the caller's style (gpui-component/input/input.rs:991, text_color), not the style block's. A syntax-highlighted run takes its colour from highlight_theme instead")
        .not_themeable("inlay hint", "at half opacity in a disabled editor, a literal; in the editor's own font, with no fill, edge or radius; in the colour its InlayHintProvider names for it, where it names one, which the showcase's does not (gpui-base/input/base/element.rs, inlay_hint_color)")
        .instance("inlay hints", "the showcase's fixed list of two, : Theme after let theme and r: before &resolved (demo::SampleInlayHints)")
        .not_themeable("line numbers / search", "on by default (gpui-base/input/base/state.rs, EditorMode)")
        .not_themeable("own icons", super::own_icons("ChevronDown and ChevronRight on the fold buttons in its gutter (input/input.rs, fold_icon_renderer)"))
        .instance("folding", "besides the fold buttons, EditorState folds from code (fold_all, unfold_all, fold_at_level, set_folded) and can show the active line only while focused (gpui-base/input/base/state.rs, active_line_only_when_focused); since 0.12.0 a fold hides its node's last row unless that row closes the bracket the first row opens (gpui-component/highlighter/input_adapter.rs, extract_fold_ranges_in_rows)")
}

/// The search panel `widgets::CodeEditor` opens over the editor.
#[cfg(feature = "widgets")]
pub fn drawn_search(info: WidgetInfo) -> WidgetInfo {
    info.instance("search", "Ctrl+F (Cmd+F on macOS) opens the connector's search panel over the text, Ctrl+H (Cmd+Shift+F) with its replacing row, before gpui-component's own panel would open (native-theme-gpui/widgets/code_editor.rs, CodeEditor)")
        .config("search panel", "gpui-component's own panel's ground, no theme having a part for it: popover filled, a 1px line in border under it, 0.5rem of padding above and below and 0.75rem at the sides, rounded by half the theme's radius (native-theme-gpui/widgets/code_editor.rs, CodeEditor)")
        .config("search panel drawn by","native_theme_gpui::widgets::CodeEditor: widgets::TextField for the two fields, widgets::Button in the Flat variant for the options, checked while on, the arrows and the close button, and in the Normal variant for Replace and Replace All, on gpui-base's SearchSession (native-theme-gpui/widgets/code_editor.rs, CodeEditor)")
        .config("between the search panel's parts", "layout.widget_gap (native-theme-gpui/widgets/code_editor.rs, drawn)")
        .config("regular expression", "a toggle and its key, Alt+R (Cmd+Option+R on macOS); while the expression is invalid the field's line is drawn in danger, as wide as input.field's own, and Invalid stands in place of the count (native-theme-gpui/widgets/code_editor.rs, drawn; native-theme-gpui/widgets/text_field.rs, TextField::invalid)")
        .not_themeable("search panel's icons", "gpui-component's CaseSensitive, WholeWord, Regex, Replace,ChevronLeft, ChevronRight and Close from the installed icon set, in each button's text colour (native-theme-gpui/widgets/code_editor.rs, drawn)")
}

/// The search panel gpui-component opens over the editor.
pub fn own_search(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.instance("search","Ctrl+F (Cmd+F on macOS) opens the search panel over the text, the editor being searchable (gpui-base/input/base/state.rs, Search key bindings and EditorState::new; gpui-component/input/search.rs, SearchPanel)")
        .color(claim(
            "whole-word toggle's icon at rest, foreground at 90%",
            "foreground",
            t.foreground.opacity(0.9),
            "gpui-component/button/button.rs:1190",
        ))
        .color(claim(
            "whole-word toggle's icon hovered",
            "foreground",
            t.foreground,
            "gpui-component/button/button.rs:1336",
        ))
        .color(claim(
            "whole-word toggle's icon pressed, foreground at 70%",
            "foreground",
            t.foreground.opacity(0.7),
            "gpui-component/button/button.rs:1413",
        ))
        .color(claim(
            "whole-word toggle's icon while on, foreground at 70%",
            "foreground",
            t.foreground.opacity(0.7),
            "gpui-component/button/button.rs:1455",
        ))
        .not_themeable("whole-word toggle", "in the search panel, a text-variant Button, extra small and compact, named Whole Word by its tooltip, showing WholeWord from the installed icon set, with no fill in any state: the text variant's fill is transparent at rest, hovered, pressed and while on (gpui-component/input/search.rs, SearchPanel; button/button.rs, ButtonVariant::bg_color, hovered, active and selected)")
        .not_themeable("regular-expression toggle", "beside the whole-word toggle and drawn as it, showing Regex, its key, Alt+R (Cmd+Option+R on macOS), in its tooltip; while the expression is invalid the field's line is drawn in danger and Invalid stands in place of the count (gpui-component/input/search.rs, SearchPanel)")
        .not_themeable("search panel's icons", super::own_icons("the icons of the search panel it opens (input/search.rs, SearchPanel)"))
}

/// What the connector's builders give the Markdown `TextView`: whether its
/// inline code is refined by `geometry::inline_code`, its list markers
/// coloured by `geometry::list_marker`, and its quotes' text coloured by
/// `geometry::blockquote`.
#[derive(Clone, Copy, Default)]
pub struct MarkdownRefined {
    pub inline_code: bool,
    pub marker: bool,
    pub quote_text: bool,
}

/// The Markdown `TextView`, refined as `refined` says on the installed
/// 0.8.0 theme `r`.
pub fn markdown(
    t: &Theme,
    r: Option<&native_theme::ResolvedTheme>,
    refined: MarkdownRefined,
) -> WidgetInfo {
    use native_theme_gpui::{fill_of, text_color_of};
    let mut info = markdown_upstream(t, r.filter(|_| refined.inline_code));
    if let Some(r) = r.filter(|_| refined.marker) {
        info = info.colors(stated_claim(
            "list marker",
            "rich_text.bullet.fill",
            fill_of(&r.rich_text.bullet, "rich_text.bullet.fill"),
            "native-theme-gpui/mapping/builders.rs:1221",
        ));
    }
    if let Some(r) = r.filter(|_| refined.quote_text) {
        info = info.colors(stated_claim(
            "quote text",
            "rich_text.quote_label.color",
            text_color_of(&r.rich_text.quote_label),
            "native-theme-gpui/mapping/builders.rs:1214",
        ));
    }
    info.not_themeable("list markers", "the glyph \"•\" or the number, not rich_text.bullet's disc; a continuation paragraph and a nested list indented 1.4 body sizes and the items a quarter body size apart (gpui-base/text/node.rs, render_list_item_row), not rich_text.list_indent and block_spacing: gpui-base refines only the marker's column, where geometry::list_marker lays list_indent and bullet_gap on an item's first line, and a MarkdownExtensions entry of one's own cannot replace an item (native-theme-gpui widgets/tests/toolkit_trials.rs)")
        .not_themeable("nested quotes", "where the theme states a quote's right margin, a quote inside a quote takes it again, where Qt keeps one (gpui-base/text/node.rs, BlockNode::Blockquote: the one refinement is every level's)")
}

/// [`markdown`]'s claims of upstream's own and of inline code, `code` the
/// theme where `geometry::inline_code` refines it.
fn markdown_upstream(t: &Theme, code: Option<&native_theme::ResolvedTheme>) -> WidgetInfo {
    use native_theme_gpui::fill_of;
    let info = WidgetInfo::new("TextView")
        .variant("markdown")
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/text/mod.rs:51",
        ))
        .color(claim(
            "link",
            "link",
            t.link,
            "gpui-component/text/mod.rs:53",
        ))
        // Laid out in link_hover while the pointer is over the link, where
        // it differs from link (gpui-base/text/inline.rs, hovered_link_highlights).
        .color(claim(
            "link, hovered",
            "link_hover",
            t.link_hover,
            "gpui-component/text/mod.rs:54",
        ))
        .color(claim(
            "code block bg",
            "muted",
            t.muted,
            "gpui-component/text/mod.rs:56",
        ));
    let info = match code {
        Some(r)
            if matches!(
                fill_of(&r.rich_text.code, "rich_text.code.fill"),
                Ok(Some(_))
            ) =>
        {
            info.colors(stated_claim(
                "inline code bg",
                "rich_text.code.fill",
                fill_of(&r.rich_text.code, "rich_text.code.fill"),
                "native-theme-gpui/mapping/builders.rs:1138",
            ))
        }
        Some(_) => info.color(claim(
            "inline code bg",
            "muted",
            t.muted,
            "native-theme-gpui/mapping/builders.rs:1140",
        )),
        None => info.color(claim(
            "inline code bg",
            "accent",
            t.accent,
            "gpui-component/text/mod.rs:63",
        )),
    };
    info.color(claim(
            "table border",
            "border",
            t.border,
            "gpui-component/text/mod.rs:57",
        ))
        .color(claim(
            "table head",
            "table_head",
            t.table_head,
            "gpui-component/text/mod.rs:46",
        ))
        .color(claim(
            "table head text",
            "table_head_foreground",
            t.table_head_foreground,
            "gpui-component/text/mod.rs:48",
        ))
        .color(claim(
            "hovered table row",
            "table_hover",
            t.table_hover,
            "gpui-component/text/mod.rs:61",
        ))
        .color(claim(
            "task box edge",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/text/mod.rs:52",
        ))
        .color(claim(
            "checked task box, fill and edge",
            "link",
            t.link,
            "gpui-component/text/mod.rs:53",
        ))
        .color(claim(
            "done task's text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/text/mod.rs:52",
        ))
        .config("border-radius", format!("radius: {}px", px_text(t.radius.as_f32())))
        .config(
            "mono font",
            format!("mono_font_family: {}", t.mono_font_family),
        )
        .not_themeable("style source", "a TextView reads no theme field itself: gpui-component builds a TextViewStyle from the theme once and the view takes it (text/mod.rs)")
        .not_themeable("inline code", if code.is_some() {
            "rich_text.code's fill, line, corners and padding and rich_text.code_label's text where the theme states them, the code block's muted fill where it states no fill, through TextView::inline_code_style (text/compat.rs; native-theme-gpui geometry::inline_code)"
        } else {
            "accent again -- the menu highlight, shared with menu rows, Toggle and a hovered ghost button; under a 0.8.0 theme the connector refines it through TextView::inline_code_style (text/compat.rs)"
        })
        .not_themeable("heading sizes", "1.8, 4/3, 17/15, 1, 14/15 and 13/15 times the font size the view inherits, which follows the platform's: gpui-base scales a heading from literals (gpui-base/text/node.rs, heading_metrics, lines 3725-3734; body_font_size), and base_text_view_style installs no heading refinement over them (text/mod.rs, base_text_view_style; gpui-base/text/style.rs, with_heading). Every level is semibold, a literal too, and the sixth takes muted_foreground (gpui-base/text/node.rs, BlockNode::Heading, lines 4845-4848)")
        .not_themeable("link underline", "always drawn, a 1px hairline in the link colour at 0.4 alpha (gpui-base/text/node.rs, link_underline, lines 3699-3705), so a link.label(NONE).decoration of no line cannot be honoured")
        .not_themeable("selection text", "the glyphs' own colour: the selection, in the selection token, paints under the glyphs (gpui-base/text/inline.rs, selection_paint, lines 1739 and 1759), so the selection's text colour cannot be honoured")
        .not_themeable("task check mark", "white in a light theme and black in a dark one, an SVG gpui-base embeds and draws as an image, so neither a theme colour nor an icon set or resolver reaches it (gpui-base/text/node.rs:41-42, CHECK_SVG_LIGHT and CHECK_SVG_DARK; :4151-4155)")
        .not_themeable("task box", "a 0.9375 rem square, rounded 4px, with a 1.5px edge and a 0.75 rem mark (gpui-base/text/node.rs:4167-4171, :4185): literals; the edge is the list's text colour where a list style sets one, and gpui-component's sets none (gpui-base/text/node.rs:4172-4178; gpui-component/text/mod.rs, base_text_view_style)")
        .not_themeable("sub- and superscript", "0.75 of the text's size, raised 0.5 em or lowered 0.25 em: literals (gpui-base/text/node.rs, mark_highlight)")
        .instance("footnote", "the reference is its footnote's number, raised as a superscript and lettered in the link's colours; the notes are listed at the end of the text, each with a ↩ back to its reference (gpui-base/text/format/markdown.rs, footnote_list)")
        .instance("task boxes", "not clickable: the showcase sets no on_task_toggle, so they are drawn as upstream draws them by default (gpui-component/text/compat.rs, TextView::on_task_toggle)")
        .instance("table hover", "a body row under the pointer is filled table_hover; the header keeps table_head (gpui-base/text/node.rs:4740-4744)")
}

/// The `Diff` over the showcase's one-file patch, its hovered line and line
/// number highlighted, in the connector's `widgets::diff_sized` where
/// `sized`.
pub fn diff(t: &Theme, sized: bool) -> WidgetInfo {
    let rem = t.font_size.as_f32();
    let mono = t.mono_font_size.as_f32();
    let (rem, at) = if sized {
        (
            16.0,
            ", which widgets::diff_sized lays the Diff out at (native-theme-gpui/widgets/diff.rs, DIFF_REM)",
        )
    } else {
        (rem, "")
    };
    let info = WidgetInfo::new("Diff")
        .variant("unified")
        .color(claim(
            "bg",
            "background",
            t.background,
            "gpui-component/diff/mod.rs:1011",
        ))
        // The file name, the hunk's code where no syntax colour lands, and
        // the header's text inherit the frame's colour.
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/diff/mod.rs:1012",
        ))
        .color(claim(
            "edge",
            "border",
            t.border,
            "gpui-component/diff/mod.rs:1015",
        ))
        .color(claim(
            "file header rule",
            "border",
            t.border,
            "gpui-component/diff/mod.rs:1573",
        ))
        .color(claim(
            "file header counts",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/diff/mod.rs:1572",
        ))
        .colors(ghost_colours(t, GhostContent::Icon))
        .color(claim(
            "hunk separator, at 35%",
            "muted",
            t.muted.opacity(0.35),
            "gpui-component/diff/mod.rs:1274",
        ))
        .color(claim(
            "hunk separator text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/diff/mod.rs:1276",
        ))
        .color(claim(
            "line numbers",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/diff/mod.rs:1789",
        ))
        .color(claim(
            "hovered line number",
            "foreground",
            t.foreground,
            "gpui-component/diff/mod.rs:1790",
        ))
        // A changed line's colour is read once, as `status`, and then
        // painted as its sign, its fill at 12% (diff/mod.rs:2313) and its
        // changed words at 30% (:1976).
        .color(claim(
            "removed sign",
            "danger",
            t.danger,
            "gpui-component/diff/mod.rs:2105",
        ))
        .color(claim(
            "removed line, at 12%",
            "danger",
            t.danger.opacity(0.12),
            "gpui-component/diff/mod.rs:2105",
        ))
        .color(claim(
            "removed words, at 30%",
            "danger",
            t.danger.opacity(0.3),
            "gpui-component/diff/mod.rs:2105",
        ))
        .color(claim(
            "added sign",
            "success",
            t.success,
            "gpui-component/diff/mod.rs:2107",
        ))
        .color(claim(
            "added line, at 12%",
            "success",
            t.success.opacity(0.12),
            "gpui-component/diff/mod.rs:2107",
        ))
        .color(claim(
            "added words, at 30%",
            "success",
            t.success.opacity(0.3),
            "gpui-component/diff/mod.rs:2107",
        ))
        .color(claim(
            "hovered line and line number",
            "list_hover",
            t.list_hover,
            "gpui-component/diff/mod.rs:2321",
        ))
        .color(claim(
            "selected lines",
            "selection",
            t.selection,
            "gpui-component/diff/mod.rs:2319",
        ))
        .color(claim(
            "selected text",
            "selection",
            t.selection,
            "gpui-component/diff/selection.rs:401",
        ))
        .color(claim(
            "decorated line, warning at 20%",
            "warning",
            t.warning.opacity(0.2),
            "gpui-component/diff/mod.rs:2214",
        ))
        .color(claim(
            "span highlight, warning at 50%",
            "warning",
            t.warning.opacity(0.5),
            "gpui-component/diff/mod.rs:2005",
        ))
        // The pinned copy of the file header is filled with the Diff's own
        // background where the caller set one, and this one sets none.
        .color(claim(
            "pinned header",
            "background",
            t.background,
            "gpui-component/diff/mod.rs:776",
        ))
        .config(
            "mono font",
            format!("mono_font_family: {}", t.mono_font_family),
        )
        .config(
            "code size",
            format!(
                "{}px: rem × mono_font_size / 16 (gpui-component/diff/mod.rs, render_diff), its rows 1.6 times that, at a mono_font_size of {}px and a rem of {}px{at}",
                px_text(rem * mono / 16.0),
                px_text(mono),
                px_text(rem)
            ),
        )
        .not_themeable("alphas", "the 12% of a changed line's fill, in code_line (gpui-component 1.2.0 diff/mod.rs:2313, status), the 30% of its changed words, in line_highlights (gpui-component 1.2.0 diff/mod.rs:1976, status), the 35% of the hunk separator, in render_hunk_separator (gpui-component 1.2.0 diff/mod.rs:1274, muted), the 20% of a decorated line's default background, in code_line (gpui-component 1.2.0 diff/mod.rs:2214, warning), and the 50% of a highlighted span's default fill, in line_highlights (gpui-component 1.2.0 diff/mod.rs:2005, warning), are upstream literals over the theme's colours")
        .not_themeable("syntax colors", "highlight_theme: default_light / default_dark per color mode (diff/mod.rs, line_highlights)")
        .not_themeable("collapse button", "the icon, hover and pressed swatches are the file header's ghost collapse Button, which the widget builds, in the list and on the pinned copy alike, and no refinement reaches (gpui-component/diff/mod.rs, file_header_bar)")
        .not_themeable("own icons", super::own_icons("ChevronDown and ChevronRight on the file header's collapse button (gpui-component/diff/mod.rs, file_header_bar)"))
        .instance("hover", "DiffHoverHighlight::Both, set by the showcase: upstream highlights nothing by default (diff/mod.rs, DiffHoverHighlight)")
        .instance("decoration", format!("the showcase decorates the modified side's line {DIFF_DECORATED_LINE}, a line both sides keep, with a DiffDecoration of upstream's default background; it is painted under the text, over a changed line's 12% fill where a line has one, which this unchanged line has not, and a selected line shows the selection instead (gpui-component/diff/decoration.rs, DiffDecoration; gpui-component/diff/mod.rs, code_line)"))
        .instance("span highlight", format!("the showcase highlights bytes {}..{} of the modified side's line {DIFF_SPAN_LINE}, the function's name, install, with a DiffSpanHighlight of upstream's default fill; it is painted above the syntax colours, the changed words' emphasis and a DiffDecoration, and below a text selection (gpui-component/diff/decoration.rs, DiffSpanHighlight)", DIFF_SPAN_RANGE.start, DIFF_SPAN_RANGE.end))
        .instance("pinned header", "as soon as a file's header row is scrolled at all, a copy of its header bar, with the header's rule, counts and collapse button, is pinned at the top of the list, filled with the Diff's background, until the next file's header pushes it out (gpui-component/diff/mod.rs, pinned_file); Diff::sticky_header(false) turns it off (gpui-component/diff/mod.rs, render_pinned_header)")
        .instance("add-annotation button", "none: add_annotation_button shows it only when on_add_annotation is set (gpui-component 1.2.0 diff/mod.rs:2030, on_add_annotation), and this one is not. It would paint primary, primary_foreground and radius (gpui-component 1.2.0 diff/mod.rs:2060-2062, primary_foreground)")
        .instance("conflict sides", "none: only a file read by DiffFile::parse_conflicts is conflicted (gpui-component 0.12.0 diff/conflict.rs:294, Conflicted), and this patch is read by DiffFile::parse. Its current side would be tinted success and its incoming side info, by conflict_tint (gpui-component 1.2.0 diff/mod.rs:1440-1441, ConflictPart)");
    if sized {
        info
    } else {
        info.not_themeable("code size", "it is mono_font_size only where the rem is 16px: a smaller platform font makes the code smaller than the platform's monospace size. No builder of gpui-component reaches it; this build lacks the connector's widgets feature, whose widgets::diff_sized does")
    }
}
