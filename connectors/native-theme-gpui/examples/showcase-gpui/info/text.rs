//! What the pages' own text reports about itself (showcase-app spec §5.3): section
//! headings, captions and small labels, each a `Label` -- and the Labels the
//! Typography page shows, which are the same widget asked for more.

use gpui_component::theme::Theme;
use native_theme::{ResolvedTheme as NtTheme, TextStated};

use super::{WidgetInfo, claim, px_text};
use crate::demo::{HeadingRole, LabelKind, TextSize};

/// A `Label` of `variant`, with what every Label sets whatever it is asked
/// for: the line height Label::render gives its text.
pub(super) fn label_of(variant: impl Into<String>) -> WidgetInfo {
    WidgetInfo::new("Label").variant(variant).not_themeable(
        "line height",
        "rems(1.25), a literal, so it follows the platform's font (gpui-component/label.rs, Label::render)",
    )
}

/// The home a heading's property is missing at where its role states none:
/// the body's, which a headline leaves each unstated property to (0.8.0 spec §4,
/// `Typography::over_body`).
const BODY: &str = "typography.body";

/// A section heading, built by `demo::heading` in `role`, the installed
/// 0.8.0 theme's section-heading role (`demo::heading_role`), `None` where
/// no 0.8.0 theme is installed: each property the role states, and the
/// showcase's own for each it leaves unstated.
pub fn heading(t: &Theme, role: Option<HeadingRole>) -> WidgetInfo {
    let info = label_of("heading").color(claim(
        "text",
        "foreground",
        t.foreground,
        "gpui-component/label.rs:265",
    ));
    let own = "semibold at text_base -- one rem, so it follows the platform's font, a step above the text_sm of the captions and labels -- in the foreground the Label paints itself (gpui-component/label.rs, Label::render)";
    match role {
        Some(HeadingRole {
            size: None,
            line_height: None,
            weight: None,
            ..
        }) => info.instance(
            "style",
            format!(
                "{own}: the theme states no value gpui can take at {BODY}.size_px or {BODY}.weight, which a headline that states none takes (0.8.0 spec §4, Typography::over_body), so the showcase's own heading style (0.8.0 spec §10, rule 0)"
            ),
        ),
        Some(role) => {
            let slot = if role.home == "typography.headline" {
                "typography.headline, the platform's section heading (platform-facts §2.19), laid over typography.body, each property it leaves unstated the body's (0.8.0 spec §4, Typography::over_body)"
            } else {
                "typography.body: the theme states no typography.headline, and a role without a style of its own falls back to the body (0.8.0 spec §4, Typography)"
            };
            let size = match role.size {
                Some(size) => format!(
                    "its size_px, {}px, which the theme's text scale has already scaled",
                    px_text(size.as_f32())
                ),
                None => format!(
                    "the showcase's own text_base, one rem, as the theme states no value gpui can take at {BODY}.size_px (0.8.0 spec §10, rule 0)"
                ),
            };
            let line = match role.line_height {
                Some(line_height) => format!(
                    "its line box, {}px -- its line_height where stated, else its size by typography.line_height_multiplier (0.8.0 spec §4) --",
                    px_text(line_height.as_f32())
                ),
                None => format!(
                    "the Label's own line box, as {BODY} states neither a line_height nor a size_px,"
                ),
            };
            let weight = match role.weight {
                Some(weight) => format!("its weight, {}", weight.0),
                None => format!(
                    "the showcase's own semibold, as the theme states no value gpui can take at {BODY}.weight (0.8.0 spec §10, rule 0)"
                ),
            };
            let info = info.config(
                "style",
                format!(
                    "{slot}: {size}, {line} and {weight}, in the foreground the Label paints itself (gpui-component/label.rs, Label::render)"
                ),
            );
            match role.weight {
                Some(_) => info.not_themeable(
                    "weight of a variable face",
                    "on Linux official GPUI's renderer picks a face by style and weight and sets no variation axis (gpui_renderer_wgpu/cosmic_text_system.rs:992-1037), so a weight a variable face covers only through its wght axis draws at the face's default: adwaita's 700 over Adwaita Sans draws regular; GPUI Fast 0.1.23 draws a variable face at the weight asked for, on Linux and Windows, and the connector sets no variation axis on either engine",
                ),
                None => info,
            }
        }
        None => info.instance(
            "style",
            format!(
                "{own}: no native theme is installed, so the showcase's own heading style"
            ),
        ),
    }
}

/// A caption, built by `demo::caption`.
pub fn caption(t: &Theme) -> WidgetInfo {
    label_of("caption")
        .color(claim(
            "text",
            "muted_foreground",
            t.muted_foreground,
            "showcase",
        ))
        .instance(
            "style",
            "text_sm -- a rem, so it follows the platform's font -- in muted_foreground: the showcase's own caption style, which the Label applies over the foreground it paints (gpui-component/label.rs, Label::render)",
        )
}

/// A small label beside a widget, built by `demo::label`.
pub fn label(t: &Theme) -> WidgetInfo {
    label_of("small")
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/label.rs:265",
        ))
        .instance(
            "style",
            "text_sm -- a rem, so it follows the platform's font -- in the foreground the Label paints itself (gpui-component/label.rs, Label::render)",
        )
}

/// What a Label the showcase leaves at its default size says about its
/// font: the family and the size it inherits from the window, and the
/// weight and slant the connector's root plugin sets on the window's root
/// under the installed 0.8.0 theme `r` (4130).
fn inherited_font(info: WidgetInfo, t: &Theme, r: Option<&NtTheme>) -> WidgetInfo {
    let info = info
        .config("font", format!("font_family: {}", t.font_family))
        .not_themeable("highlights", "blue, on the ranges Label::highlights marks, which this demo does not set (gpui-component/label.rs, Label::highlights)");
    let Some(r) = r else {
        return info.not_themeable("font weight", "ambient: label.rs states no weight, no family and no size, gpui-component's Theme has no font-weight field, and gpui-component's WindowState root plugin sets the rem size, the family and the foreground but no weight (gpui-component/root.rs, WindowState::prepare and WindowState::style); with no native theme installed the connector's root plugin sets none either, so a Label that sets none, like these, renders at gpui's default weight");
    };
    let body = &r.typography.body;
    let weight = if body.stated.contains(TextStated::WEIGHT) {
        format!("typography.body.weight, {}", body.weight)
    } else {
        "unstated at typography.body.weight, so gpui's default".to_owned()
    };
    let slant = match native_theme_gpui::root_text(r) {
        Ok(_) if body.stated.contains(TextStated::STYLE) => {
            format!("typography.body.style, {:?}", body.style)
        }
        Ok(_) => "unstated at typography.body.style, so gpui's default".to_owned(),
        Err(unmapped) => return info.config("font weight", format!("ambient: gpui's default weight and slant: the connector's root plugin sets neither on a gpui-base Root where the body's slant is one gpui cannot take ({unmapped}; native-theme-gpui/mapping.rs, root_text), label.rs states no weight and gpui-component's own root plugin sets none, so a Label that sets none, like these, renders at gpui's default weight")),
    };
    info.config("font weight", format!("ambient: the connector's root plugin sets the body's weight, {weight}, and its slant, {slant}, on the surface of every gpui-base Root at each render (native-theme-gpui/lib.rs, FocusBand::style; native-theme-gpui/mapping.rs, root_text), since label.rs states no weight and gpui-component's own root plugin sets none, so a Label that sets none, like these, renders at the platform's body weight"))
}

/// A Label of the Typography page's Label gallery, of `kind`, reading
/// `text`, under the installed 0.8.0 theme `r`.
pub fn gallery_label(t: &Theme, r: Option<&NtTheme>, kind: LabelKind, text: &str) -> WidgetInfo {
    let info = label_of(kind.name()).color(claim(
        "text",
        "foreground",
        t.foreground,
        "gpui-component/label.rs:265",
    ));
    let info = match kind {
        LabelKind::Plain => info.instance("text", text.to_string()),
        LabelKind::Secondary(secondary) => info
            .color(claim(
                "secondary",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/label.rs:206",
            ))
            .instance("text", text.to_string())
            .instance(
                "secondary",
                format!("\"{secondary}\", after a space, the two drawn as one text with the second part highlighted in muted_foreground (gpui-component/label.rs, Label::full_text)"),
            ),
        // Label::render repeats the mask once per character of the whole
        // text (label.rs:225-229), and measure_highlights gives up on a
        // masked Label before it colours anything (:179-181).
        LabelKind::Masked => info.instance(
            "masked",
            format!(
                "every character of \"{text}\" is drawn as a •, {} of them, so the text itself never reaches the screen. A masked Label paints no secondary colour and no highlight either (gpui-component/label.rs, Label::measure_highlights)",
                text.chars().count()
            ),
        ),
        // Label::render draws a selectable Label's text as gpui-base's
        // SelectableText, which paints the selection behind it in the
        // tokens' selection colour (selectable_text.rs:332-334), the one
        // gpui-component's Theme writes there (theme/mod.rs:568).
        LabelKind::Selectable => info
            .color(claim(
                "selected text's ground",
                "selection",
                t.selection,
                "gpui-base/selectable_text.rs:334",
            ))
            .instance("text", text.to_string())
            .instance(
                "selectable",
                "a drag across it selects its text, which joins the window's text selection, across selectable TextViews too, and copies with the platform's copy key (gpui-component/label.rs, Label::selectable; gpui-base/selectable_text.rs, SelectableText)",
            ),
    };
    inherited_font(info, t, r).config(
        "size",
        format!(
            "{}px: font_size, the window's rem, which a Label with no size of its own inherits",
            px_text(t.font_size.as_f32())
        ),
    )
}

/// A Label of the Typography page's Font Sizes gallery, at `size`, under
/// the installed 0.8.0 theme `r`.
pub fn sized_label(t: &Theme, r: Option<&NtTheme>, size: TextSize) -> WidgetInfo {
    let info = label_of(size.name()).color(claim(
        "text",
        "foreground",
        t.foreground,
        "gpui-component/label.rs:265",
    ));
    let info = match size {
        TextSize::Xs => info.instance("size", "text_xs: rems(0.75) (gpui/styled.rs, text_xs)"),
        TextSize::Sm => info.instance("size", "text_sm: rems(0.875) (gpui/styled.rs, text_sm)"),
        TextSize::Base => info.instance(
            "size",
            "text_base: rems(1.) (gpui/styled.rs, text_base) -- the same as gpui's default text size (gpui/style.rs, TextStyle)",
        ),
        TextSize::Lg => info.instance("size", "text_lg: rems(1.125) (gpui/styled.rs, text_lg)"),
        TextSize::Xl => info.instance("size", "text_xl: rems(1.25) (gpui/styled.rs, text_xl)"),
    };
    let rem = t.font_size.as_f32();
    inherited_font(info, t, r)
        .config(
            "size",
            format!(
                "{}px: {} rem at a font_size of {}px",
                px_text(size.rems() * rem),
                size.rems(),
                px_text(rem)
            ),
        )
        .not_themeable("rem", "Theme::font_size, which gpui-component's WindowState root plugin makes the window's rem (gpui-component/root.rs, WindowState::prepare set_rem_size) and the connector fills from the platform's font.size times the text-scaling factor (native-theme-gpui/lib.rs, to_theme). So all five sizes follow the platform's font and none is a size of its own: the model's text_scale roles, each with its own size, reach none of them")
}
