//! What the Inputs page's widgets report about themselves (showcase-app spec §3.4).

#[cfg(feature = "widgets")]
use gpui::{Hsla, Pixels};
use gpui_component::theme::Theme;
#[cfg(feature = "widgets")]
use native_theme::{
    ComboBoxInteraction, FocusTrigger, IconStated, InputInteraction, PartStated, Stroke,
    TextStated, TextStyle,
};
use native_theme::{ResolvedTheme as NtTheme, WidgetState};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{
    CheckboxLook, SliderLook, SwitchLabelFont, SwitchLabelHome, SwitchLook, ThumbOutline,
};
#[cfg(feature = "widgets")]
use native_theme_gpui::widgets::{RingHomes, ring_stroke_color_of};
use native_theme_gpui::{fill_of, radius_of, state_fill_of, text_color_of};

#[cfg(feature = "widgets")]
use super::{
    LINE_AT_THE_MULTIPLIER, drawn_font, icon_color_of, percent_text, state_icon_color_of, stated,
};
use super::{
    WidgetInfo,
    chrome::{GhostContent, disabled_input_background, ghost_colours, input_background},
    claim, edge_claim, px_text, state_stroke_color_of, stated_claim, stroke_color_of,
    stroke_width_of,
};
use crate::demo::{InputField, WaveformKind};
#[cfg(feature = "widgets")]
use crate::support::drawn_state_fill;

/// What `widgets::TextField` draws a single-line field with under `r`,
/// `disabled` or not (`demo::text_field`, `demo::number_input`): its frame,
/// `input.field` at rest, hovered, focused or disabled, its letters and its
/// ring. The field's own fill, line and focus line are not drawn.
#[cfg(feature = "widgets")]
pub fn framed_field(info: WidgetInfo, r: &NtTheme, disabled: bool) -> WidgetInfo {
    let width = stroke_width_of(&r.input.field(WidgetState::NONE));
    let info = if disabled {
        // Each part stated for DISABLED as at rest is faded by
        // input.disabled_opacity where that is stated, the frame by its own
        // opacity too (widgets/dim.rs, Dim).
        let fade = r.input.disabled_opacity;
        let drawn = move |colour: Hsla, as_rest: bool| match fade {
            Some(fade) if as_rest => colour.opacity(fade),
            _ => colour,
        };
        let [off, rest] =
            [WidgetState::DISABLED, WidgetState::NONE].map(|state| r.input.field(state));
        let own = off.opacity;
        let framed = move |colour: Hsla, as_rest: bool| {
            drawn(colour.opacity(own), as_rest && own == rest.opacity)
        };
        let text = text_color_of(&r.input.text(WidgetState::NONE));
        let placeholder = text_color_of(&r.input.placeholder(WidgetState::NONE));
        let info = info
            .colors(stated_claim(
                "fill",
                "input.field(DISABLED).fill",
                fill_of(
                    &r.input.field(WidgetState::DISABLED),
                    "input.field(DISABLED).fill",
                )
                .map(|fill| fill.map(|colour| framed(colour, off.fill == rest.fill))),
                "showcase",
            ))
            .colors(edge_claim(
                "edge",
                "input.field(DISABLED).stroke.color",
                stroke_color_of(&r.input.field(WidgetState::DISABLED))
                    .map(|colour| framed(colour, off.stroke == rest.stroke)),
                stroke_width_of(&r.input.field(WidgetState::DISABLED)),
                "showcase",
            ))
            .colors(stated_claim(
                "text",
                "input.text(DISABLED).color",
                text_color_of(&r.input.text(WidgetState::DISABLED))
                    .map(|colour| drawn(colour, text == Some(colour))),
                "showcase",
            ))
            .colors(stated_claim(
                "placeholder",
                "input.placeholder(DISABLED).color",
                text_color_of(&r.input.placeholder(WidgetState::DISABLED))
                    .map(|colour| drawn(colour, placeholder == Some(colour))),
                "showcase",
            ));
        let fade = match fade {
            Some(fade) => format!("input.disabled_opacity, {}", percent_text(fade)),
            None => "nothing more: the theme states no input.disabled_opacity".to_string(),
        };
        info.config("disabled", format!("input.field(DISABLED)'s look at its own opacity, each part the theme states for DISABLED as at rest faded once by {fade}, one it states another look for drawn as stated (native-theme-gpui/widgets/dim.rs, Dim): the text on an opaque fill so faded, and the selected text on the selection's, is faded with it as one; the editor halves the alpha of a disabled field's text and placeholder (gpui-base/input/base/element.rs, TextElement::prepaint), and gpui-component a prefix's and a suffix's by half in their own boxes (gpui-component/input/input.rs, RenderOnce for Input), so the field hands them at twice their alpha and that is drawn (native-theme-gpui/widgets/text_field.rs, doubled)"))
    } else {
        info.colors(stated_claim(
            "fill",
            "input.field(NONE).fill",
            fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill"),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "input.field(NONE).stroke.color",
            stroke_color_of(&r.input.field(WidgetState::NONE)),
            width,
            "showcase",
        ))
        .colors(edge_claim(
            "hovered edge",
            "input.field(HOVER).stroke.color",
            state_stroke_color_of(&r.input.field(WidgetState::HOVER)),
            width,
            "showcase",
        ))
        .colors(edge_claim(
            "focused edge",
            "input.field(FOCUSED).stroke.color",
            state_stroke_color_of(&r.input.field(WidgetState::FOCUSED)),
            width,
            "showcase",
        ))
        .colors(stated_claim(
            "text",
            "input.text(NONE).color",
            text_color_of(&r.input.text(WidgetState::NONE)),
            "showcase",
        ))
        .colors(stated_claim(
            "placeholder",
            "input.placeholder(NONE).color",
            text_color_of(&r.input.placeholder(WidgetState::NONE)),
            "showcase",
        ))
    };
    let info = info
        .color(claim(
            "selected text",
            "colors.text_selection.foreground",
            stated(r.colors.text_selection.foreground),
            "showcase",
        ))
        .color(claim(
            "caret",
            "colors.caret",
            stated(r.colors.caret),
            "showcase",
        ));
    let info = no_edge(
        framed(info, "input.field"),
        &r.input.field(WidgetState::NONE),
        "input.field",
    );
    if disabled {
        info
    } else {
        focus_ring(
            info,
            r,
            RingControl::Field,
            "field",
            &r.input.field(WidgetState::FOCUSED),
            "field",
            RingHomes::INPUT,
        )
    }
}

/// What `widgets::TextField::area` draws a text area with under `r`
/// (`demo::textarea`, `demo::rows_textarea`): [`framed_field`]'s, of the
/// text area's own parts, `text_area.field`, `text_area.text` and
/// `text_area.placeholder`.
#[cfg(feature = "widgets")]
pub fn framed_area(info: WidgetInfo, r: &NtTheme) -> WidgetInfo {
    let width = stroke_width_of(&r.text_area.field(WidgetState::NONE));
    let info = info
        .colors(stated_claim(
            "fill",
            "text_area.field(NONE).fill",
            fill_of(
                &r.text_area.field(WidgetState::NONE),
                "text_area.field(NONE).fill",
            ),
            "showcase",
        ))
        .colors(edge_claim(
            "edge",
            "text_area.field(NONE).stroke.color",
            stroke_color_of(&r.text_area.field(WidgetState::NONE)),
            width,
            "showcase",
        ))
        .colors(edge_claim(
            "hovered edge",
            "text_area.field(HOVER).stroke.color",
            state_stroke_color_of(&r.text_area.field(WidgetState::HOVER)),
            width,
            "showcase",
        ))
        .colors(edge_claim(
            "focused edge",
            "text_area.field(FOCUSED).stroke.color",
            state_stroke_color_of(&r.text_area.field(WidgetState::FOCUSED)),
            width,
            "showcase",
        ))
        .colors(stated_claim(
            "text",
            "text_area.text(NONE).color",
            text_color_of(&r.text_area.text(WidgetState::NONE)),
            "showcase",
        ))
        .color(claim(
            "selected text",
            "colors.text_selection.foreground",
            stated(r.colors.text_selection.foreground),
            "showcase",
        ))
        .color(claim(
            "caret",
            "colors.caret",
            stated(r.colors.caret),
            "showcase",
        ));
    let info = no_edge(
        framed(info, "text_area.field"),
        &r.text_area.field(WidgetState::NONE),
        "text_area.field",
    );
    let gap = r
        .text_area
        .text(WidgetState::NONE)
        .line_gap
        .filter(|gap| gap.is_finite() && *gap != 0.0);
    let info = match gap {
        Some(gap) => info.not_themeable(
            "gap between lines",
            format!("text_area.text(NONE).line_gap, {}px between the wrapped lines of one paragraph, is not drawn: gpui-base lays every line of its editor one line height below the one before, wrapped or not, and has no setting for the space between them (gpui-base/input/base/element.rs, TextElement::request_layout)", px_text(gap)),
        ),
        None => info,
    };
    focus_ring(
        info,
        r,
        RingControl::Field,
        "field",
        &r.text_area.field(WidgetState::FOCUSED),
        "field",
        RingHomes::TEXT_AREA,
    )
}

/// The "edge" line of a framed field whose part at rest, `rest`, of `home`,
/// draws no line, its stroke stated as none or 0 wide; `info` itself where
/// it draws one.
#[cfg(feature = "widgets")]
fn no_edge(info: WidgetInfo, rest: &native_theme::PartStyle, home: &str) -> WidgetInfo {
    match stroke_width_of(rest) {
        Some(width) if width <= 0.0 => {
            if matches!(rest.stroke.prevailing(), Stroke::None) {
                info.config("edge", format!("none: {home}(NONE).stroke is none"))
            } else {
                info.config("edge", format!("none: {home}(NONE).stroke.width is 0"))
            }
        }
        _ => info,
    }
}

/// The lines every field `widgets::TextField` frames shares, its part
/// `home`.
#[cfg(feature = "widgets")]
fn framed(info: WidgetInfo, home: &str) -> WidgetInfo {
    info.config("drawn by", "native_theme_gpui::widgets::TextField, a layer round gpui-component's field: the field is drawn without its own fill, line or focus line (bordered(false), focus_bordered(false)), and the layer's frame and ring go round it (native-theme-gpui/widgets/text_field.rs)")
        .config("frame", format!("{home} at rest, focused or disabled, each with its hovered and pressed look, as the theme states it: fill, line and shadows (native-theme-gpui/widgets/frame.rs, PartFrame::answering)"))
        .config("letters", "the editor's style set once more after the field's render: the placeholder in the part's placeholder colour, the caret in colors.caret, a misspelled word's wave in colors.spelling_error where stated; the selected text one decoration over the selection in colors.text_selection.foreground (native-theme-gpui/widgets/text_field.rs, Letters)")
        .config("caret and keys", "what a key and a press do to the caret's blink, as input.caret_typing and text_area.caret_typing state it; under Unaffected and RestartsAtKey, and where caret.width, caret.fade_ms or two unequal blink times are stated, the field draws the caret in gpui-base's place (native-theme-gpui/widgets/caret.rs, Clock)")
}

/// What a field takes of the installed 0.8.0 theme, for its info.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FieldTaken {
    /// Its geometry builder applies: `geometry::input` on a refined field,
    /// `geometry::input_height` on a height-only one, `geometry::text_area`
    /// on a text area.
    pub builder: bool,
    /// It takes the theme's fill: `geometry::input_fill`'s on a refined
    /// field, its frame's where it is framed.
    pub fill: bool,
    /// `widgets::TextField` draws it, its frame, letters and ring the
    /// theme's ([`framed_field`], [`framed_area`]; `demo::framed`).
    pub framed: bool,
}

/// A single-line `Input` taking the refinement `field` names, with what it
/// takes of the installed 0.8.0 theme, `taken`: a `Refined` field
/// `geometry::input`, framed by `widgets::TextField` where that applies
/// ([`framed_field`] then says what it draws), else `geometry::input_fill`;
/// a `HeightOnly` one `geometry::input_height`. Its geometry lines are
/// recorded where `demo::text_field` applies the builders.
pub fn input(t: &Theme, field: InputField, taken: FieldTaken) -> WidgetInfo {
    let info = WidgetInfo::new("Input");
    let info = match field {
        InputField::Refined if taken.framed => return info,
        InputField::Refined => info,
        InputField::HeightOnly => info.variant("control height only"),
    };
    // geometry::input_fill gives a refined field the platform's fill, in
    // place of upstream's (input/input.rs:981, then :992); its geometry line
    // names the fields.
    let styled = taken.builder;
    let filled = taken.fill;
    let info = info.color(claim(
        "border",
        "input",
        t.input,
        "gpui-component/input/input.rs:876",
    ));
    let info = if filled {
        info
    } else {
        info.color(input_background(t))
    };
    // Input picks its own fill
    // (gpui-component/input/input.rs:864-868) and sets foreground on its root
    // before refine_style (gpui-component/input/input.rs:991), so the text
    // is the colour of the root: the one geometry::input refines it with, or
    // else Input's own foreground.
    let info = if field == InputField::Refined && styled {
        info.instance("text", "input.text(NONE).color, which geometry::input refines the root with, over the foreground Input sets on its root before the caller's style (gpui-component/input/input.rs:991, text_color); the editor paints the field's text in the root's (gpui-base/input/base/element.rs, prepaint)")
    } else {
        info.color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:991",
        ))
    };
    let info = info.color(claim(
        "placeholder",
        "muted_foreground",
        t.muted_foreground,
        "gpui-component/input/input.rs:713",
    ));
    // geometry::input carries border.corner_radius, which the refinement
    // applies after upstream's own (input/input.rs:982, then :992).
    let info = if field == InputField::HeightOnly || !styled {
        info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    } else {
        info
    };
    let info = info.config("focus_ring", format!("{}", t.focus_ring));
    let info = if filled {
        info
    } else {
        info.not_themeable("fill", "input_background(): the window background in light mode, and input mixed toward transparent in dark -- one accessor, two sources (theme/mod.rs); geometry::input_fill gives a refined field the platform's")
    };
    let info = if field == InputField::Refined && styled {
        info
    } else {
        info.not_themeable("text colour","Input's own: it sets foreground on its root before the caller's style, so the text is foreground whatever its host hands down (gpui-component/input/input.rs:991, text_color); geometry::input gives a refined field input.text(NONE).color, which the caller's style lays over it")
    };
    let info = info
        .not_themeable("focus ring", "the connector uses the platform's focus_ring_width and focus_ring_keyboard_only only as a switch: upstream drops the ring where Theme::focus_ring is off, which the connector leaves off where the width is 0 or the theme says keyboard only, there but for a focus that followed a key press in a window under Root (styled.rs, FocusableExt::focus_ring_style), and draws it 3px wide with the ring colour's alpha set to 0.5 where it is on (styled.rs, FOCUS_RING_WIDTH), so the platform's width itself is Tier U. The ring is `ring` with that alpha, shown on the InputGroup's info; the OtpInput and Select show `ring` only as their focused border");
    let info = if filled {
        info
    } else {
        info.not_themeable("disabled fill", "the fill at rest, input_background(), at half alpha, and the border at half alpha too (input/input.rs, Input::render; gpui-component/styled.rs, DISABLED_OPACITY) -- a literal, and not muted")
    };
    let info = if filled {
        info
    } else {
        info.not_themeable("disabled text colour", "Input's own foreground at half alpha: the editor dims its own text when disabled, in its paint preparation (gpui-base/input/base/element.rs, prepaint); geometry::input_fill gives a refined disabled field input.text(DISABLED).color to dim")
    };
    let info = info
        .not_themeable("placeholder colour", "Tier U: input.placeholder(NONE).color is modelled from each platform's own placeholder colour -- inheritance-rules.toml lists falling back to muted_color as wrong -- but Input hands its editor the shared muted_foreground on every render and takes no colour of its own (input/input.rs, Input::render)");
    match field {
        InputField::Refined if styled => info,
        InputField::Refined => info.instance(
            "padding",
            "upstream's own input_px and input_py for Size::Medium (input/input.rs, Input::render): geometry::input does not refine it (its geometry line says why), so the theme gives it no padding",
        ),
        InputField::HeightOnly if styled => info
            .instance(
                "height",
                "the height rule of the field above without the rest of its refinement: what geometry::input_height is for. At a text scale of 1 or less both are input.field(NONE).min_size[1] tall, or as tall as the line, the vertical padding and the stroke the theme states where they come to more; above 1 each grows around its own text and padding, and this one's are upstream's text_sm and input_py for Size::Medium (input/input.rs, Input::render), not the platform's, so it no longer lines up with the field above",
            )
            .instance(
                "padding",
                "upstream's own input_px and input_py for Size::Medium (input/input.rs, Input::render): geometry::input_height carries no padding",
            ),
        InputField::HeightOnly => info.instance(
            "height",
            "upstream's own for Size::Medium: no 0.8.0 theme is installed, so geometry::input_height has no height to give it",
        ),
    }
}

/// A `Textarea`, with what it takes of the installed 0.8.0 theme, `taken`:
/// `geometry::text_area`, and the frame `widgets::TextField::area` draws
/// round it where that applies ([`framed_area`] then says what it draws).
/// Its geometry line is recorded where `demo::framed_textarea` applies the
/// builder.
pub fn textarea(t: &Theme, taken: FieldTaken) -> WidgetInfo {
    let info = WidgetInfo::new("Textarea");
    // geometry::text_area letters the field in input.text(NONE).color, over
    // the foreground Input sets on its root before refine_style (a Textarea
    // renders as an Input, input/textarea.rs:221;
    // gpui-component/input/input.rs:991): its geometry line names it. A
    // framed field has no fill or edge colour of its own.
    let info = if taken.framed {
        info
    } else {
        let info = info
            .color(input_background(t))
            .color(claim(
                "border",
                "input",
                t.input,
                "gpui-component/input/input.rs:876",
            ))
            .color(claim(
                "focused border",
                "ring",
                t.ring,
                "gpui-component/input/input.rs:963",
            ));
        if taken.builder {
            info
        } else {
            info.color(claim(
                "text",
                "foreground",
                t.foreground,
                "gpui-component/input/input.rs:991",
            ))
        }
    };
    let builder = area_builder(taken);
    let padding = match (taken.builder, taken.framed) {
        (true, true) => {
            "the sides text_area.field(NONE) states, the multi-line field's own padding (docs/platform-facts.md §2.29): upstream pads a Textarea's editor in render by its Size's input padding (input/input.rs, Input::render; sizing.rs, input_px and input_py), Size::XSmall's 4 across and 0 down here, as widgets::TextField::area sizes it (input/textarea.rs, Textarea::with_size), and geometry::text_area_xsmall pads the root by the rest of each stated side; a left or right stated below the editor's 4 is widgets::TextField::area's, which lays the editor nearer its frame, and an unstated side is upstream's default, Size::Medium's 10 across or 8 down"
        }
        (true, false) => {
            "the sides text_area.field(NONE) states, the multi-line field's own padding (docs/platform-facts.md §2.29): upstream pads a Textarea's editor in render by its Size's input padding (input/input.rs, Input::render; sizing.rs, input_px and input_py), Size::Medium's 10 across and 8 down here, upstream's default (input/textarea.rs, Textarea::new), and geometry::text_area pads the root by the rest of each stated side; a stated side below the editor's stays the editor's, and an unstated side is upstream's"
        }
        (false, _) => {
            "upstream's own, Size::Medium's 10 across and 8 down on the editor (input/input.rs, Input::render; sizing.rs, input_px and input_py)"
        }
    };
    info.instance("row height", format!("text_area.text(NONE)'s stated line where the theme states one, else typography.line_height_multiplier times the text size: {builder} carries it, which Input applies after its own 1.25rem (input/input.rs, Input::render: line_height then refine_style), and each row is the window's line height (gpui-base/input/base/element.rs, TextElement::request_layout)"))
        .instance("height", format!("the showcase's own 90px, set after {builder}, which sets none"))
        .instance("padding", padding)
        .instance("refinement", format!("{builder}: input.text(NONE)'s font, and text_area.field(NONE)'s padding, corner radius and stroke width (a Textarea renders as an Input, input/textarea.rs, Textarea::into_input)"))
}

/// The builder a text area the showcase draws takes, as `taken` says:
/// `widgets::TextField::area` sizes its Textarea `Size::XSmall`, which
/// `geometry::text_area_xsmall` counts from; an unframed one keeps
/// upstream's default size, `geometry::text_area`'s.
fn area_builder(taken: FieldTaken) -> &'static str {
    if taken.framed {
        "geometry::text_area_xsmall"
    } else {
        "geometry::text_area"
    }
}

/// A `Textarea` as tall as the rows its state shows: [`textarea`]'s, with
/// the height its rows give it.
pub fn rows_textarea(t: &Theme, taken: FieldTaken) -> WidgetInfo {
    let mut info = textarea(t, taken);
    let builder = area_builder(taken);
    info.instance.retain(|note| note.what != "height");
    info.instance("height", format!("the rows its state was built to show, three, each the row height above, the three rounded up to a whole device pixel: {builder} sets no height, so the state's rows size it (gpui-base/input/base/state.rs, InputBaseState::auto_grow; gpui-base/input/base/element.rs, ceil_to_device_pixel)"))
}

/// The three `InputGroup`s, which report as one. Their geometry lines are
/// recorded where `demo::input_groups` applies the builders. `native` is
/// the installed 0.8.0 theme, whose flat hovered outline edges the Copy
/// button (`super::buttons::ghost_outline`).
pub fn input_groups(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("InputGroup")
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/input/group.rs:336",
        ))
        .color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/input/group.rs:334",
        ));
    let info = if t.focus_ring {
        info.color(claim(
            "focus ring, ring at 50%",
            "ring",
            t.ring.opacity(0.5),
            "gpui-component/input/group.rs:334",
        ))
    } else {
        info.config("focus ring", NO_BAND)
    };
    let info = match native {
        Some(r) => info.colors(stated_claim(
            "fill of the single-line groups",
            "input.field(NONE).fill",
            fill_of(&r.input.field(WidgetState::NONE), "input.field(NONE).fill"),
            "showcase",
        )),
        None => info,
    };
    let info = match super::buttons::ghost_outline(native) {
        Some((colour, width)) => info.config(
            "addon button outline",
            format!(
                "button.body(HOVER; variant=Flat).stroke.color {}, {}px wide, on the Copy button under the pointer and while pressed: native_theme_gpui::variants::ghost_button's colour, which upstream paints as the border (button/button.rs, ButtonVariant::border_color, Custom arm), at native_theme_gpui::geometry::ghost_button_rest_own_padding's width, around the padding the group gives the button (input/group.rs, InputGroupButton::render_in_group); none at rest, where that refinement makes the border transparent",
                super::as_rgba(colour),
                px_text(width)
            ),
        ),
        None => info,
    };
    info.color(claim(
            "addon text",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/input/group.rs:425",
        ))
        .color(claim(
            "addon button hover",
            "secondary_hover",
            t.secondary_hover,
            "native-theme-gpui/toolkit/variants.rs:64",
        ))
        .not_themeable("addon padding", "inner (Tier U)")
        .not_themeable("addon button", "native_theme_gpui::variants::ghost_button (support::ghost_variant): flat idle, hover = secondary_hover (the platform's button.body(HOVER; variant=Flat).fill), edged in the flat button's hovered outline where a rule states it; native_theme_gpui::toolkit::variants::ghost_button where no 0.8.0 theme is installed or it states that outline in a form gpui cannot take. The theme states no padding for it, so it keeps the group's. Upstream's own in-group ghost would hover with muted (input/group.rs, InputGroupButton::render_in_group)")
        .instance("groups", "a Search icon of the chosen icon theme before the field, a Copy button after it, and a note under a textarea. geometry::input refines the two single-line groups; the textarea group keeps upstream's frame but for its fill")
        .instance("padding", "none from geometry::input: the showcase leaves out its padding sides, because the refinement lands on the group's frame and the Input inside it keeps its own padding (input/group.rs, render_control) -- padding the frame too would inset the field twice")
        .instance("copy", "puts the second group's text on the clipboard and says so in a notification")
}

/// A `NumberInput`. Its geometry line is recorded where `demo::number_input`
/// applies the builder. `unstated` is the home an installed 0.8.0 theme
/// leaves without a value gpui can take, which the field the showcase draws
/// in its place needs (`demo::number_input`); `None` where no 0.8.0 theme
/// is installed. `bounded`: the field's state has a minimum it opens at.
pub fn number_input(t: &Theme, unstated: Option<&str>, bounded: bool) -> WidgetInfo {
    let info = match unstated {
        Some(home) => WidgetInfo::new("NumberInput").config("drawn", format!("by gpui-component: the theme states no value gpui can take at {home}, which the field the showcase draws needs")),
        None => WidgetInfo::new("NumberInput"),
    };
    info
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/input/number_input.rs:154",
        ))
        .color(input_background(t))
        // The digits are the inner Input's, which sets foreground on its root
        // before refine_style (gpui-component/input/input.rs:991).
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:991",
        ))
        .instance("padding", "none from geometry::input: the showcase leaves out its padding sides, because the refinement lands on the frame round the buttons (input/number_input.rs, NumberInput::render) and the Input inside it keeps upstream's own padding")
        .not_themeable("step buttons", "hardcoded +/- icons; the Size enum sets their min width (input/number_input.rs, NumberInput::render: min_w_6 / min_w_8), not the field's height")
        .not_themeable("own icons", super::own_icons("Minus and Plus on its step buttons (input/number_input.rs, NumberInput)"))
        .instance("bounds", if bounded { AT_ITS_MINIMUM } else { UNBOUNDED })
}

/// What a number field does at a bound, and that this sample states none.
const UNBOUNDED: &str = "none: a field given a min or a max disables its step button at that bound (gpui-base/number_input.rs, is_at_bound), and this sample states none";

/// A number field whose state's minimum, 0, is the value it opens at.
const AT_ITS_MINIMUM: &str = "a minimum of 0, the value it opens at: gpui-base disables the decrement while the value is at it (gpui-base/number_input.rs, is_at_bound), and the button's own disabled style letters it";

/// What a `NumberFieldState` of the showcase does at the ends of its range:
/// the Inputs page's opens at its least number, 0; the Basic page's reaches
/// those of an `i32`.
#[cfg(feature = "widgets")]
const SPIN_AT_ITS_MINIMUM: &str = "0 to 2147483647, opening at 0: the down arrow is drawn disabled while the number stands at the range's end, judged by the number, not by the text (native-theme-gpui/widgets/number_field.rs, NumberFieldState::at_ends; widgets/text_field.rs, spin_arrow)";
#[cfg(feature = "widgets")]
const SPIN_WIDE: &str = "-2147483648 to 2147483647, an i32's, as the iced showcase's: an arrow is drawn disabled only where the number stands at that end (native-theme-gpui/widgets/number_field.rs, NumberFieldState::at_ends)";

/// The number field `widgets::TextField::number_field` draws under `r`
/// over a `NumberFieldState`, KDE's spin box (`demo::number_input`):
/// [`framed_field`]'s frame, letters and ring, and its own step arrows
/// lettered with `marks.arrow` in `input.step_arrow`'s colours. Its
/// geometry line is recorded where `demo::number_input` draws it.
/// `bounded`: the field opens at its range's least number.
#[cfg(feature = "widgets")]
pub fn framed_number(r: &NtTheme, bounded: bool) -> WidgetInfo {
    let info = framed_field(WidgetInfo::new("NumberInput"), r, false)
        .colors(stated_claim(
            "step arrows",
            "input.step_arrow(NONE).color",
            icon_color_of(&r.input.step_arrow(WidgetState::NONE)),
            "showcase",
        ))
        .colors(stated_claim(
            "step arrow hovered",
            "input.step_arrow(HOVER).color",
            state_icon_color_of(&r.input.step_arrow(WidgetState::HOVER)),
            "showcase",
        ))
        .colors(stated_claim(
            "step arrow at a bound",
            "input.step_arrow(DISABLED).color",
            state_icon_color_of(&r.input.step_arrow(WidgetState::DISABLED)),
            "showcase",
        ));
    let row = matches!(
        r.input.step_buttons,
        Some(native_theme::StepButtons::Row { .. })
    );
    let mark = match (&r.marks.arrow, step_arrow_size(r)) {
        _ if row => "a plus and a minus, gpui-component's Plus and Minus through the application's icon resolver, in input.step_arrow's size where stated (native-theme-gpui/widgets/text_field.rs, Steps::letter), on input.step_button's box: input.step_buttons is Row".to_string(),
        (Some(_), Some((size, stroke))) => format!(
            "marks.arrow, {}px square, stroked {}px, input.step_arrow's size and stroke where stated, else combo_box.chevron's (native-theme-gpui/widgets/text_field.rs, Steps::of)",
            px_text(size),
            px_text(stroke)
        ),
        _ => "gpui-component's ChevronUp and ChevronDown through the application's icon resolver: the theme states no marks.arrow, or no size or stroke for it at input.step_arrow or combo_box.chevron (native-theme-gpui/widgets/text_field.rs, Steps::letter)".to_string(),
    };
    let place = match r.input.step_buttons {
        Some(native_theme::StepButtons::Row {
            inset,
            button_width,
            button_height,
        }) => format!(
            "input.step_buttons, a Row: each button {}px wide, {}px tall, the two {}px in from the trailing edge, the decrement before the increment (native-theme-gpui/widgets/text_field/step_box.rs, beside)",
            px_text(button_width),
            px_text(button_height),
            px_text(inset)
        ),
        Some(native_theme::StepButtons::Column {
            inset,
            width,
            height,
        }) => format!(
            "input.step_buttons, a Column: {}px wide, {}px tall, {}px in from the trailing edge, the increment above the decrement",
            px_text(width),
            px_text(height),
            px_text(inset)
        ),
        _ => "each arrow w_8 and half the field's height, the increment above the decrement at the trailing end (native-theme-gpui/widgets/text_field.rs, Steps::letter), the theme stating no input.step_buttons".to_string(),
    };
    let repeat = match (
        r.timings.spin_repeat_delay_ms,
        r.timings.spin_repeat_interval_ms,
    ) {
        (Some(delay), Some(interval)) => format!(
            "a step at the press, again after timings.spin_repeat_delay_ms, {delay} ms, then every timings.spin_repeat_interval_ms, {interval} ms, while held; the repeat stops where the pointer leaves the arrow, and the other arrow steps the other way (native-theme-gpui/widgets/number_field.rs, NumberFieldState::repeat_from)"
        ),
        _ => "a step at the press, none held: the theme leaves timings.spin_repeat_delay_ms or spin_repeat_interval_ms unstated (native-theme-gpui/widgets/number_field.rs, NumberFieldState::repeat_from)".to_string(),
    };
    let wheel = if r.input.wheel_steps == Some(true) {
        "a notch steps once, a part of one steps by none and selects the number, the parts adding up: input.wheel_steps is true (native-theme-gpui/widgets/text_field.rs, wheel_steps)"
    } else {
        "goes on to what is round the field: the theme does not state input.wheel_steps true (native-theme-gpui/widgets/text_field.rs, TextField::number_field)"
    };
    info.config("step arrows", mark)
        .config("step buttons", place)
        .config("step arrow colours", "input.step_arrow at the arrow's state: at rest, under the pointer, pressed, and DISABLED where the number stands at that end of its range or the field is disabled, whose input.disabled_opacity then lies over an opacity stated there (native-theme-gpui/widgets/text_field.rs, spin_arrow); where it states none, gpui-component's step button: button.label's colour, dimmed by button.disabled_opacity at a bound, on the field's line at 40% under the pointer and at 60% pressed (native-theme-gpui/widgets/text_field.rs, StepGround)")
        .config("value", "geometry::input's refinement on the value, the field's padding, height and font (native-theme-gpui/widgets/text_field.rs, TextField::number_field)")
        .config("typing", match r.input.interaction {
            Some(InputInteraction::WinUiTextBox) => "NumberBox's: any text stands until Enter, the loss of the focus or a step reads it; then an empty one is no number, and another that is none gives way to the number (windows.md E64; native-theme-gpui/widgets/number_field.rs, NumberFieldState::take_text)",
            Some(InputInteraction::GtkEntry) => "GtkSpinButton's: any text stands until Enter, the loss of the focus or a step reads it, a step going on from it; then the number it begins with counts, else 0, brought into the range (gnome-rows.md GN-89.29, GN-89.30; native-theme-gpui/widgets/number_field.rs, NumberFieldState::take_text)",
            Some(InputInteraction::QLineEdit) => "judged as Qt's QSpinBox judges it: refused text keeps the text and the caret, unfinished text gives way to the number on Enter, the loss of the focus and a step (native-theme-gpui/widgets/number_field.rs, NumberFieldState::typed)",
            _ => "the theme states no number field's typing: refused text keeps the text and the caret, unfinished text gives way to the number on Enter, the loss of the focus and a step (native-theme-gpui/widgets/number_field.rs, NumberFieldState::typed)",
        })
        .config("keys", match r.input.interaction {
            Some(InputInteraction::QLineEdit) => "Up and Down a step, Page Up and Page Down ten, Control with Up, Down, an arrow or the wheel ten; each step and a focus by Tab select the number (native-theme-gpui/widgets/number_field.rs, NumberFieldState::key)",
            Some(InputInteraction::GtkEntry) => "GtkSpinButton's: Up and Down a step, Page Up and Page Down ten, none with Ctrl, Alt, Shift or Super, but Ctrl with Page Up and Page Down the largest and the smallest value; the wheel a step a notch with Ctrl or Shift too; each step puts the caret before the number, a focus by Tab selects it; held, an arrow or the key takes ever more steps, to ten; the middle button on an arrow ten, the secondary the range's end (gnome-rows.md GN-83.21, GN-84.11, GN-84.12, GN-89.27 to GN-89.29; native-theme-gpui/widgets/number_field.rs, NumberFieldState::key)",
            Some(InputInteraction::WinUiTextBox) => "NumberBox's: Up and Down a step, Page Up and Page Down the field's large step, 10 unless the application sets it, Control changing neither; the wheel a step a turn, only with the focus; each step puts the caret at the end; any text may be typed, Enter reads it and Escape brings the number back, both at their release (windows.md E62 to E66; native-theme-gpui/widgets/number_field.rs, NumberFieldState::key)",
            _ => "gpui-base's, the theme stating no number field's keys: Up and Down a step, Page Up and Page Down ten, none with Control; each step and a focus by Tab select the number (native-theme-gpui/widgets/number_field.rs, NumberFieldState::step_asked)",
        })
        .config("held arrow", repeat)
        .config("wheel", wheel)
        .instance("bounds", if bounded { SPIN_AT_ITS_MINIMUM } else { SPIN_WIDE })
}

/// The size and stroke `widgets::TextField::number` draws `marks.arrow` at:
/// `input.step_arrow(NONE)`'s where stated, else `combo_box.chevron(NONE)`'s.
#[cfg(feature = "widgets")]
fn step_arrow_size(r: &NtTheme) -> Option<(f32, f32)> {
    let size = |icon: &native_theme::IconStyle| {
        icon.stated.contains(IconStated::SIZE).then_some(icon.size)
    };
    let stroke = |icon: &native_theme::IconStyle| {
        icon.stated
            .contains(IconStated::STROKE_WIDTH)
            .then_some(icon.stroke_width)
            .flatten()
    };
    let (arrow, chevron) = (
        r.input.step_arrow(WidgetState::NONE),
        r.combo_box.chevron(WidgetState::NONE),
    );
    Some((
        size(&arrow).or(size(&chevron))?,
        stroke(&arrow).or(stroke(&chevron))?,
    ))
}

/// A two-state control's states, on and off, and what a click on it does
/// while it is enabled.
struct Toggled {
    on: &'static str,
    off: &'static str,
    click: &'static str,
}

/// A Checkbox's, upstream's and the theme-drawn one's alike.
const CHECKBOX: Toggled = Toggled {
    on: "checked",
    off: "unchecked",
    click: "checks or unchecks it; the showcase keeps the state",
};

/// A Switch's, upstream's and the theme-drawn one's alike.
const SWITCH: Toggled = Toggled {
    on: "on",
    off: "off",
    click: "turns it on or off; the showcase keeps the state",
};

/// `info` named by the state of a `control` -- `checked` or not, `disabled`
/// or not -- and given what a click does.
fn toggled(info: WidgetInfo, control: Toggled, checked: bool, disabled: bool) -> WidgetInfo {
    let state = if checked { control.on } else { control.off };
    if disabled {
        info.variant(format!("{state}, disabled")).instance(
            "click",
            "none: it is disabled, and the showcase gives it no handler",
        )
    } else {
        info.variant(state).instance("click", control.click)
    }
}

/// gpui-component's indicator and label text sizes in rems at `Size::Medium`,
/// the default, which the showcase's own check boxes and radios take
/// (gpui-component `checkbox.rs`, `RenderOnce for Checkbox`, and `radio.rs`,
/// `RenderOnce for Radio`: `indicator_rem`, `label_rem`).
pub(crate) const MEDIUM_INDICATOR_AND_LABEL_REMS: (f32, f32) = (1.0, 0.875);

/// The same at `Size::Large` (the same symbols).
const LARGE_INDICATOR_AND_LABEL_REMS: (f32, f32) = (1.125, 1.0);

/// The label's first line in ems of its text, on which gpui-component centres
/// the indicator: the label's line height of 1.25 em (the same symbols,
/// `indicator_offset`).
const LABEL_LINE_EMS: f32 = 1.25;

/// How far below the row's top gpui-component puts the indicator of a check
/// box or a radio whose indicator and label text are `(indicator, label)`
/// rems: the label's first line, its line height of [`LABEL_LINE_EMS`] at the
/// label's size, less the indicator, halved, and never above the row's top
/// (gpui-component `checkbox.rs`, `RenderOnce for Checkbox`, and `radio.rs`,
/// `RenderOnce for Radio`, `indicator_offset`).
pub(crate) fn indicator_offset((indicator, label): (f32, f32)) -> gpui::Rems {
    gpui::rems(((LABEL_LINE_EMS * label - indicator) / 2.0).max(0.0))
}

/// `info` with the place gpui-component gives the indicator of its own
/// check box or radio at the default size and at Large, `source` naming
/// where upstream computes it.
fn indicator_place(info: WidgetInfo, t: &Theme, source: &str) -> WidgetInfo {
    let (medium, large) = (
        MEDIUM_INDICATOR_AND_LABEL_REMS,
        LARGE_INDICATOR_AND_LABEL_REMS,
    );
    info.not_themeable("indicator place", format!(
        "{} below the row's top at Size::Medium, the default, and {} at Size::Large: the indicator ({} rem, {} rem) is centred on the label's first line, a line height of {} em at the label's text size ({} rem, {} rem), so it stands half their difference lower, in rems of the theme's font size ({source}): literals",
        super::rems_text(indicator_offset(medium), t),
        super::rems_text(indicator_offset(large), t),
        medium.0,
        large.0,
        LABEL_LINE_EMS,
        medium.1,
        large.1,
    ))
}

/// Where gpui-component computes its own check box's indicator place.
const CHECKBOX_PLACE: &str = "gpui-component/checkbox.rs, RenderOnce for Checkbox";

/// Where gpui-component computes its own radio's indicator place.
const RADIO_PLACE: &str = "gpui-component/radio.rs, RenderOnce for Radio";

/// A `Checkbox` reading `label`, `checked` or not, `disabled` or not. Its
/// geometry line is recorded where `demo::checkbox` applies the builder.
pub fn checkbox(t: &Theme, label: &'static str, checked: bool, disabled: bool) -> WidgetInfo {
    let info = WidgetInfo::new("Checkbox").not_themeable(
        "own icons",
        super::own_icons(
            "the check mark, Check, drawn while it is checked (checkbox.rs, checkbox_check_icon)",
        ),
    );
    // The disabled style is resolved after the checked one, so it wins
    // (gpui-base/checkbox.rs:308-322).
    let info = match (checked, disabled) {
        (true, false) => info
            .color(claim(
                "checked bg",
                "primary",
                t.primary,
                "gpui-component/checkbox.rs:368",
            ))
            .color(claim(
                "checked border",
                "primary",
                t.primary,
                "gpui-component/checkbox.rs:307",
            ))
            .color(claim(
                "checkmark",
                "primary_foreground",
                t.primary_foreground,
                "gpui-component/checkbox.rs:243",
            )),
        (false, false) => info.color(input_background(t)).color(claim(
            "unchecked border",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/checkbox.rs:265",
        )),
        (true, true) => info
            .color(claim(
                "checked bg, at 50%",
                "primary",
                t.primary.opacity(0.5),
                "gpui-component/checkbox.rs:309",
            ))
            .color(claim(
                "checkmark, at 50%",
                "primary_foreground",
                t.primary_foreground.opacity(0.5),
                "gpui-component/checkbox.rs:241",
            )),
        (false, true) => info.color(disabled_input_background(t)).color(claim(
            "unchecked border, at 50%",
            "muted_foreground",
            t.muted_foreground.opacity(0.5),
            "gpui-component/checkbox.rs:265",
        )),
    };
    let info = if disabled {
        info.color(claim(
            "label, at 50%",
            "foreground",
            t.foreground.opacity(0.5),
            "gpui-component/checkbox.rs:407",
        ))
    } else {
        info.color(claim(
            "label",
            "foreground",
            t.foreground,
            "gpui-component/checkbox.rs:407",
        ))
        .not_themeable("focus look", "on the row of box and label, rounded at half the theme's radius: while Theme::focus_ring is on, the 3px band in ring at alpha 0.5 round it, otherwise a 1px line at its edge in ring (gpui-component/checkbox.rs, Checkbox::render; gpui-component/styled.rs, focus_style). It is drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press, whatever Theme::focus_ring says (gpui-component/styled.rs, is_focus_visible)")
    };
    let info = info
        .config("indicator radius", format!("radius, capped at 4px: {}px", t.radius.as_f32().min(4.0)))
        .not_themeable("font colour", "carried as size and weight only. Upstream wraps a Checkbox label in a div that sets foreground itself, and draws the label and custom children of a disabled one at half opacity (gpui-component/checkbox.rs, Checkbox::render), so a carried colour would never reach the label (native-theme-gpui/mapping/geometry.rs, checkbox)")
        .not_themeable("unchecked fill", "input_background(), as an Input's: the window background in light mode, input faded toward transparent in dark (gpui-component/checkbox.rs, Checkbox::render)")
        .not_themeable("indicator size", "rems(0.75 / 0.875 / 1 / 1.125) per Size (gpui-component/checkbox.rs, Checkbox::render indicator_size), so the box already scales with the platform font -- the rem is Theme::font_size. What has no route is checkbox.indicator(NONE).min_size[0], which the model states in absolute px: Size::Size falls into the same catch-all arm as Medium. Tier U for the px, not for the scaling")
        .instance("label", label);
    toggled(
        indicator_place(info, t, CHECKBOX_PLACE),
        CHECKBOX,
        checked,
        disabled,
    )
}

/// A horizontal `RadioGroup` of Radios reading `labels`, the one at
/// `selected` selected. Its geometry line is recorded where
/// `demo::radio_group` applies the builder.
pub fn radio_group(t: &Theme, labels: &[&'static str], selected: Option<usize>) -> WidgetInfo {
    let selected = selected
        .and_then(|ix| labels.get(ix).copied())
        .unwrap_or("none");
    indicator_place(WidgetInfo::new("RadioGroup"), t, RADIO_PLACE)
        .variant("horizontal")
        .color(claim(
            "selected fill and border",
            "primary",
            t.primary,
            "gpui-component/radio.rs:205",
        ))
        .color(claim(
            "unselected border",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/checkbox.rs:265",
        ))
        // The unselected Radios' fill: Radio::render takes
        // input_background() for an unchecked one (gpui-component/radio.rs:203).
        .color(input_background(t))
        .color(claim(
            "upstream label",
            "foreground",
            t.foreground,
            "gpui-component/radio.rs:228",
        ))
        .not_themeable("unselected fill", "input_background(), as an Input's. Disabled halves the fill, and the border of an unchecked one; a checked one then has none (gpui-component/radio.rs, Radio::render)")
        .not_themeable("corner radius", "a circle, through radius_full() -- and square where the theme's radius is 0, since radius_full() follows it (gpui-component/styled.rs, rounded_full_style). The radius * 0.5 is the row's, which only the focus ring shows (gpui-component/radio.rs, Radio::render)")
        .not_themeable("indicator size", "rems per the Size enum, so it follows the root font size rather than the theme's checkbox metrics (gpui-component/radio.rs, Radio::render indicator_size)")
        .instance("radios", format!("{}. RadioGroup::child takes an Into<Radio>, not an element a target could wrap, so they report through the group (radio.rs, RadioGroup::child)", labels.join(", ")))
        .instance("selected", selected)
        .instance("keyboard", "the group is one Tab stop, and the arrow keys move the focus and the selection to the next or previous enabled radio (gpui-base/radio_group.rs, RadioGroup)")
        .not_themeable("focus look", "on the focused radio's row of circle and label, rounded at half the theme's radius: while Theme::focus_ring is on, the 3px band in ring at alpha 0.5 round it, otherwise a 1px line at its edge in ring (gpui-component/radio.rs, Radio::render; gpui-component/styled.rs, focus_style). It is drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press, whatever Theme::focus_ring says (gpui-component/styled.rs, is_focus_visible)")
}

/// A column of Radios reading `labels`, the one at `selected` selected,
/// built Radio by Radio: what a `RadioGroup` paints on each (`radio_group`),
/// in the showcase's own column. Its geometry lines are recorded where
/// `demo::radio_column` applies the builders.
pub fn radio_column(t: &Theme, labels: &[&'static str], selected: Option<usize>) -> WidgetInfo {
    let mut info = radio_group(t, labels, selected).variant("vertical");
    info.instance
        .retain(|note| note.what != "radios" && note.what != "keyboard");
    info.instance("radios", format!("{}, each built with Radio::new and reporting through this column, which the showcase lays out widget_gap apart itself; a RadioGroup lays its Radios on the group element, gap_3 apart, and its style reaches that gap (gpui-component/radio.rs, RenderOnce for RadioGroup)", labels.join(", ")))
}

/// A `Switch` reading `label`, `checked` or not, `disabled` or not, its
/// checked track handed `native`'s `switch.track(CHECKED).fill` through
/// `native_theme_gpui::variants::switch_color` where a 0.8.0 theme it maps is installed.
pub fn switch(
    t: &Theme,
    label: &'static str,
    checked: bool,
    disabled: bool,
    native: Option<&NtTheme>,
) -> WidgetInfo {
    // The label's side the showcase hands `Switch::label_side`
    // (`demo::switch`), where the installed theme states one.
    let info = WidgetInfo::new("Switch").instance(
        "label side",
        match native.and_then(|r| r.switch.label_side) {
            Some(native_theme::LabelSide::Leading) => "switch.label_side Leading: the label before the track, in the reading direction, through Side::Left, which upstream keeps before the track in a right-to-left layout too (gpui-component/switch.rs, Switch::label_side)",
            Some(native_theme::LabelSide::Trailing) => "switch.label_side Trailing: the label after the track, in the reading direction, through Side::Right, which upstream keeps after the track in a right-to-left layout too (gpui-component/switch.rs, Switch::label_side)",
            None => "none stated at switch.label_side: gpui-component's own, the label after the track (gpui-component/switch.rs, Switch::label_side, Side::Right)",
        },
    );
    // Where `variants::switch_color` cannot map the installed theme's checked
    // track, the switch keeps upstream's and the info names the home.
    let info = match native.map(native_theme_gpui::variants::switch_color) {
        Some(read) => info.fill_read("on track", &read),
        None => info,
    };
    // The theme whose checked track the showcase hands `Switch::color`
    // (`demo::switch`): one `variants::switch_color` maps.
    let native = native.filter(|r| native_theme_gpui::variants::switch_color(r).is_ok());
    // A disabled Switch fades its track to half alpha (gpui-component
    // switch.rs:213); the disabled style is resolved after the checked one
    // (gpui-base switch.rs:117-127). The checked track is the colour
    // `Switch::color` was handed, primary where it was handed none
    // (gpui-component switch.rs:204-207).
    let info = match (checked, disabled, native) {
        (true, false, Some(r)) => info.colors(stated_claim(
            "on track",
            "switch.track(CHECKED).fill",
            fill_of(
                &r.switch.track(WidgetState::CHECKED),
                "switch.track(CHECKED).fill",
            ),
            "showcase",
        )),
        (true, true, Some(r)) => info.colors(stated_claim(
            "on track, at 50%",
            "switch.track(CHECKED).fill",
            fill_of(
                &r.switch.track(WidgetState::CHECKED),
                "switch.track(CHECKED).fill",
            )
            .map(|fill| fill.map(|fill| fill.opacity(0.5))),
            "showcase",
        )),
        _ => info,
    };
    let info = match (checked, disabled) {
        (true, _) if native.is_some() => info,
        (true, false) => info.color(claim(
            "on track",
            "primary",
            t.primary,
            "gpui-component/switch.rs:207",
        )),
        (false, false) => info.color(claim(
            "off track",
            "switch",
            t.switch,
            "gpui-component/switch.rs:208",
        )),
        (true, true) => info.color(claim(
            "on track, at 50%",
            "primary",
            t.primary.opacity(0.5),
            "gpui-component/switch.rs:207",
        )),
        (false, true) => info.color(claim(
            "off track, at 50%",
            "switch",
            t.switch.opacity(0.5),
            "gpui-component/switch.rs:208",
        )),
    };
    let info = info.color(if disabled {
        claim(
            "thumb, at 50%",
            "switch_thumb",
            t.switch_thumb.opacity(0.5),
            "gpui-component/switch.rs:214",
        )
    } else {
        claim(
            "thumb",
            "switch_thumb",
            t.switch_thumb,
            "gpui-component/switch.rs:214",
        )
    });
    // 0.7.0: the track draws the focus ring while focused (switch.rs,
    // `Switch::render`); a disabled switch takes no focus.
    let info = if disabled {
        info
    } else if t.focus_ring {
        info.color(claim(
            "focus ring, ring at 50% alpha",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/styled.rs:417",
        ))
    } else {
        // With the band off the bordered track (gpui-component/switch.rs:304),
        // focused through focus_ring_style (:315-316), has its border tinted
        // (gpui-component/styled.rs:426-427).
        info.color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/styled.rs:427",
        ))
        .config("focus ring", NO_BAND)
    };
    let info = if disabled {
        info
    } else {
        info.not_themeable("focus trigger", KEYBOARD_FOCUS_LOOK)
    };
    let info = if disabled {
        info.not_themeable(
            "disabled label",
            "the text colour the Switch inherits, at half opacity (gpui-component/switch.rs, Switch::render)",
        )
    } else {
        info
    };
    // The track takes the theme's radius only under 4px; from 4px up it is
    // rounded by its own height (gpui-component/switch.rs:226-230).
    let info = if t.radius.as_f32() < 4.0 {
        info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
    } else {
        info.config("border-radius", format!("fully round: the theme's radius, {}px, is 4px or more, so the track is rounded by its own height instead", t.radius.as_f32()))
    };
    let info = match native {
        Some(_) => info.config("on track", "switch.track(CHECKED).fill, through variants::switch_color, which the showcase hands Switch::color, a per-instance receiver: ThemeColor has no field for it, so the connector cannot install it (gpui-component/switch.rs, Switch::color)"),
        None => info.not_themeable("on track", "primary: no installed 0.8.0 theme states switch.track(CHECKED).fill in a form gpui can take, so the showcase has no checked track to hand Switch::color (gpui-component/switch.rs, Switch::color)"),
    };
    let info = info
        .not_themeable("disabled", "the track at 50%, and the thumb at 50% over an opaque disc of the background's colour: gpui multiplies each primitive's alpha rather than fading the subtree as a group, so a faded thumb alone would let the track show through (gpui-component/switch.rs, Switch::render disabled_bg)")
        .not_themeable("size", "Tier U: track and thumb are rem literals per Size, on children of the wrapper the refinement lands on (gpui-component/switch.rs, Switch::render), while the model states switch.track(NONE).min_size[0], switch.track(NONE).min_size[1] and switch.thumb(CHECKED).min_size[0]")
        .not_themeable("corner radius", "fully round unless the theme's radius is under 4px, in which case the theme's is used (gpui-component/switch.rs, Switch::render radius). switch.track(NONE).corners is modelled and has no receiver")
        .not_themeable("animation timing", "reads the theme's spring_move (gpui-component/switch.rs, Switch), the same writable Theme::motion the Accordion and Collapsible use; the connector leaves the spring at its default: gpui-component has one for many parts, where a theme states a transition for each part")
        .instance("label", label);
    toggled(info, SWITCH, checked, disabled)
}

/// A `Slider`.
pub fn slider(t: &Theme, vertical: bool, range: bool) -> WidgetInfo {
    slider_shape(WidgetInfo::new("Slider"), vertical, range)
        .color(claim(
            "track",
            "slider_bar",
            t.slider_bar,
            "gpui-component/slider.rs:219",
        ))
        .color(claim(
            "thumb",
            "slider_thumb",
            t.slider_thumb,
            "gpui-component/slider.rs:225",
        ))
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/slider.rs:379",
        ))
        .not_themeable("track height", "Tier U, not an absence: slider.track(NONE).min_size[1] is modelled and carried. Upstream sets h_1p5() on SliderIndicator, a child of the element the refinement lands on (gpui-component/slider.rs, Slider::render)")
        .not_themeable("thumb size", "Tier U, not an absence: slider.thumb(NONE).min_size[0] is modelled and carried. The thumb is built by a closure inside the indicator, deeper still than the track (gpui-component/slider.rs, Slider::render)")
        .not_themeable("focus ring", "a ring round the thumb in ring, the theme's focus ring colour, with its alpha set to 0.5, 3px wide, two literals the theme's focus_ring.stroke.width and focus_ring.offset do not reach (gpui-component/slider.rs, THUMB_RING_WIDTH, THUMB_RING_OPACITY), grown on a spring while the slider has the focus or the pointer is over the thumb or drags it; the keys move the end thumb, which carries it (gpui-component/slider.rs:76, focused; :266, ring_color; :272-276, end_ring)")
}

/// A slider's variant: a range state's two thumbs, a vertical one's axis.
fn slider_shape(info: WidgetInfo, vertical: bool, range: bool) -> WidgetInfo {
    let info = match (vertical, range) {
        (true, true) => info.variant("vertical range"),
        (true, false) => info.variant("vertical"),
        (false, true) => info.variant("range"),
        (false, false) => info,
    };
    let info = if range {
        info.instance("range", "a thumb at each end of the range and the fill between them; a press moves the nearer thumb (gpui-base/slider.rs, SliderTrack)")
    } else {
        info
    };
    if vertical {
        info.instance("axis", "vertical: the minimum at the bottom, as gpui-base maps the pointer (gpui-base/slider.rs, SliderState::update_value_by_position)")
    } else {
        info
    }
}

/// When gpui-component's own Button, Toggle, Checkbox, Radio and Switch draw
/// their focus look.
const KEYBOARD_FOCUS_LOOK: &str = "the focus look is drawn only while the last input was the keyboard, so after a key press and until the next pointer move or press, whatever Theme::focus_ring says (gpui-component/styled.rs, is_focus_visible)";

/// The note an upstream control's info takes in place of the band claim
/// where `Theme::focus_ring` is off.
const NO_BAND: &str = "no band for this focus: Theme::focus_ring is off where the theme's ring has no width, and, where the theme says the platform shows its ring for keyboard focus only, for a focus that did not follow a key press (native-theme-gpui/colors.rs, focus_band; native-theme-gpui/lib.rs, FocusBand)";

/// Where the theme-drawn widgets read what they paint.
#[cfg(feature = "widgets")]
const DRAWN_BY: &str = "native_theme_gpui::widgets, on gpui-base's headless primitive, every part from the theme (docs/archive/todo_gpui-widgets-spec.md)";

/// What the showcase draws its theme-drawn controls on, which a disabled one
/// is faded over as one (`CheckboxLook::faded_over`,
/// `SwitchLook::faded_over`): the window's `colors.window.background`, the
/// widgets' own where no backdrop is handed them, and the showcase hands
/// none; `None` where the theme states none and the widget draws
/// gpui-component's own control in its place
/// (native-theme-gpui/widgets/mod.rs, `ThemeSource::background`).
#[cfg(feature = "widgets")]
fn ground(r: &NtTheme) -> Option<Hsla> {
    r.colors.window.background.map(stated)
}

/// The home a theme-drawn checkbox's or radio's label font is read at,
/// `home`, where the theme gives no font gpui can letter it in there: the
/// widget then draws gpui-component's own control in its place
/// (native-theme-gpui/widgets/mod.rs, `LabelFont::of`, through the
/// connector's own check, `native_theme_gpui::label_font_unmapped`); `None` where it
/// gives one.
#[cfg(feature = "widgets")]
fn unstated_label_font(text: &TextStyle, home: &'static str) -> Option<&'static str> {
    native_theme_gpui::label_font_unmapped(text, home).map(|unstated| unstated.home())
}

/// The `label font` line of a theme-drawn switch: each property of `font`
/// (`SwitchLabelFont::of`) at `switch.label(NONE)` where the theme
/// states it, else gpui-component's own, its switch's label setting no
/// family, weight or slant and the size `input_text_size(Size::Medium)`.
#[cfg(feature = "widgets")]
fn switch_label_font_text(font: Option<&SwitchLabelFont>) -> String {
    let Some(font) = font else {
        return "none gpui can take at switch.label(NONE)".to_owned();
    };
    let family = font.family.as_ref().map_or_else(
        || "the window's family (none stated at switch.label(NONE).family)".to_owned(),
        |family| format!("switch.label(NONE).family {family}"),
    );
    let size = font.size.map_or_else(
        || "gpui-component's own size, text_sm, input_text_size(Size::Medium) (none stated at switch.label(NONE).size_px)".to_owned(),
        |size| format!("switch.label(NONE).size_px {}", length_text(size)),
    );
    let weight = font.weight.map_or_else(
        || "the window's weight (none stated at switch.label(NONE).weight)".to_owned(),
        |weight| format!("switch.label(NONE).weight {}", weight.0),
    );
    let style = font.style.map_or_else(
        || "the window's slant (none stated at switch.label(NONE).style)".to_owned(),
        |style| format!("switch.label(NONE).style {style:?}"),
    );
    let line = font.line.map_or_else(
        || {
            format!(
                "typography.line_height_multiplier {} times the size (none stated at switch.label(NONE).line_height)",
                font.line_height
            )
        },
        |line| format!("switch.label(NONE).line_height {}", length_text(line)),
    );
    format!(
        "{family}, {size}, {weight}, {style}, one line tall, {line} (native-theme-gpui/widgets/switch.rs, SwitchLabelFont::of; gpui-component/switch.rs, Switch::render)"
    )
}

/// Whether a theme-drawn switch, `checked` or not, is hovered in a colour
/// of its own, as `SwitchLook::of` reads it: where a rule states the
/// hovered track's fill, as 0.8.0 spec §2's two queries say ([`two_queries`]), an
/// unchecked one in `switch.track(HOVER).fill`, a checked one in
/// `switch.track(HOVER|CHECKED).fill`, whatever its value.
#[cfg(feature = "widgets")]
pub(crate) fn switch_hover_stated(r: &NtTheme, checked: bool) -> bool {
    let hover = r.switch.track(WidgetState::HOVER);
    if checked {
        two_queries(
            WidgetState::HOVER,
            WidgetState::HOVER | WidgetState::CHECKED,
        )
        .into_iter()
        .any(|query| r.switch.track(query).from_state.contains(PartStated::FILL))
    } else {
        drawn_state_fill(&hover).is_some()
    }
}

/// 0.8.0 spec §2's two queries of a connector that keeps its own treatment of
/// `flag` on a part drawn at `at` (`from_state`): the part with `flag` alone,
/// and at `at` asking `flag`; the theme states a property for `flag` where
/// either has its bit.
#[cfg(feature = "widgets")]
pub(crate) fn two_queries(flag: WidgetState, at: WidgetState) -> [native_theme::StyleQuery; 2] {
    [flag.into(), native_theme::StyleQuery::new(at).asking(flag)]
}

/// What a theme-drawn checkbox or radio is drawn from: its `look`, where the
/// theme states it, over `ground`, the window's colour, with its label
/// font stated (`unstated_font` none); else the first home the theme leaves
/// without a value gpui can take, the look's, the ground's or the label
/// font's, and the widget draws gpui-component's own control in its place
/// ([`drawn_by_upstream`]).
#[cfg(feature = "widgets")]
pub(crate) fn drawn_or_upstream<L>(
    look: Result<L, &'static str>,
    ground: Option<Hsla>,
    unstated_font: Option<&'static str>,
) -> Result<(L, Hsla), &'static str> {
    let look = look?;
    let ground = ground.ok_or("colors.window.background")?;
    match unstated_font {
        Some(home) => Err(home),
        None => Ok((look, ground)),
    }
}

/// The `drawn by` line of a theme-drawn `control` that draws
/// gpui-component's own in its place, the theme stating no value gpui can
/// take at `home` (native-theme-gpui/widgets/checkbox.rs, `Parts::render`).
#[cfg(feature = "widgets")]
pub(crate) fn drawn_by_upstream(info: WidgetInfo, control: &str, home: &str) -> WidgetInfo {
    info.config(
        "drawn by",
        format!(
            "gpui-component's own {control}, in upstream's colours and sizes: the theme states no value gpui can take at {home}, so widgets::{control} draws upstream's in its place (native-theme-gpui/widgets/checkbox.rs, Parts::render)"
        ),
    )
}

/// A length of a connector Look as Widget Info prints one.
#[cfg(feature = "widgets")]
fn length_text(length: Pixels) -> String {
    format!("{}px", px_text(f32::from(length)))
}

/// A theme-drawn `widgets::Checkbox` (spec §2.1 of
/// docs/archive/todo_gpui-widgets-spec.md) reading `label`, `checked` or not,
/// `disabled` or not, under the installed 0.8.0 theme `r`: what
/// `CheckboxLook::of` gives it, the one source the widget draws from,
/// faded as the widget fades a disabled one.
#[cfg(feature = "widgets")]
pub fn native_checkbox(
    r: &NtTheme,
    label: &'static str,
    checked: bool,
    disabled: bool,
) -> WidgetInfo {
    drawn_checkbox(r, label, checked, disabled, false)
}

/// A theme-drawn `widgets::Checkbox` reading `label` in the mixed state,
/// `indeterminate(true)`, under `r`, with no handler: drawn as a checked one,
/// gpui-component's dash in place of the check (native-theme-gpui
/// widgets/checkbox.rs, `Checkbox::indeterminate`).
#[cfg(feature = "widgets")]
pub fn native_mixed_checkbox(r: &NtTheme, label: &'static str) -> WidgetInfo {
    drawn_checkbox(r, label, true, false, true)
}

/// What a theme-drawn `widgets::Checkbox`, `checked` or not, `disabled` or
/// not, is drawn from under `r` ([`drawn_or_upstream`]): its look and the
/// window's colour, or the first home the theme leaves without a value gpui
/// can take, and the widget draws gpui-component's own in its place.
#[cfg(feature = "widgets")]
pub(crate) fn checkbox_drawn(
    r: &NtTheme,
    checked: bool,
    disabled: bool,
) -> Result<(CheckboxLook, Hsla), &'static str> {
    drawn_or_upstream(
        CheckboxLook::of(r, checked, disabled).map_err(|unstated| unstated.home()),
        ground(r),
        unstated_label_font(&r.checkbox.label(WidgetState::NONE), "checkbox.label(NONE)"),
    )
}

/// [`checkbox_drawn`] of a mixed `widgets::Checkbox`, whose look is
/// `CheckboxLook::mixed`'s.
#[cfg(feature = "widgets")]
pub(crate) fn mixed_checkbox_drawn(
    r: &NtTheme,
    disabled: bool,
) -> Result<(CheckboxLook, Hsla), &'static str> {
    drawn_or_upstream(
        CheckboxLook::mixed(r, disabled).map_err(|unstated| unstated.home()),
        ground(r),
        unstated_label_font(&r.checkbox.label(WidgetState::NONE), "checkbox.label(NONE)"),
    )
}

/// [`native_checkbox`], `mixed` or not.
#[cfg(feature = "widgets")]
fn drawn_checkbox(
    r: &NtTheme,
    label: &'static str,
    checked: bool,
    disabled: bool,
    mixed: bool,
) -> WidgetInfo {
    let info = WidgetInfo::new("Checkbox");
    let text = r.checkbox.label(WidgetState::NONE);
    let drawn = if mixed {
        mixed_checkbox_drawn(r, disabled)
    } else {
        checkbox_drawn(r, checked, disabled)
    };
    let (rest, ground) = match drawn {
        Ok(drawn) => drawn,
        Err(home) => {
            let info = drawn_by_upstream(info, "Checkbox", home);
            return checkbox_state(info.instance("label", label), checked, disabled, mixed);
        }
    };
    let look = rest.faded_over(ground);
    let info = native_indicator(
        info.config("drawn by", DRAWN_BY),
        r,
        false,
        &look,
        checked,
        disabled,
    );
    let info = info
        .config(
            "indicator",
            format!(
                "checkbox.indicator(NONE).min_size[0]: {} square",
                length_text(look.indicator)
            ),
        )
        .config(
            "corner radius",
            format!(
                "checkbox.indicator(NONE).corners: {}",
                length_text(look.radius)
            ),
        )
        .config(
            "label gap",
            format!("checkbox.label_gap: {}", length_text(look.label_gap)),
        )
        .config(
            "label font",
            format!(
                "checkbox.label(NONE): {}",
                drawn_font(&text, LINE_AT_THE_MULTIPLIER)
            ),
        );
    let inside = if look.mark_padded {
        "checkbox.indicator(NONE).padding, and inside its stroke on a side the theme leaves unstated"
    } else {
        "its stroke"
    };
    let info = match (look.mark_stroke, mixed) {
        (Some(stroke), false) => info.config("check mark", format!(
            "the connector strokes upstream's check polyline at checkbox.checkmark(NONE).stroke_width, {}, in a {} square, the box inside {inside} (native-theme-gpui/widgets/checkbox.rs, stroked_check)",
            length_text(stroke),
            length_text(look.mark_size),
        )),
        (Some(stroke), true) => info.config("mixed mark", format!(
            "the connector strokes upstream's dash, the line of its Minus icon, at checkbox.checkmark(NONE).stroke_width, {}, in a {} square, the box inside {inside}, in the mixed look's mark colour (native-theme-gpui/widgets/checkbox.rs, MINUS_POINTS; stroked_check)",
            length_text(stroke),
            length_text(look.mark_size),
        )),
        (None, false) => info.not_themeable("check mark", super::own_icons("Check, the mark gpui-component's own checkbox draws (checkbox.rs, checkbox_check_icon), which widgets::Checkbox draws where the theme states no checkbox.checkmark(NONE).stroke_width, filling the box inside its stroke")),
        (None, true) => info.not_themeable("mixed mark", super::own_icons("Minus, the dash gpui-component's own checkbox draws in the mixed state (checkbox.rs, checkbox_check_icon), which widgets::Checkbox draws through the application's icon resolver where the theme states no checkbox.checkmark(NONE).stroke_width, filling the box inside its stroke, in the mixed look's mark colour")),
    };
    let comes = match (r.checkbox.check_reveal, r.checkbox.check_reveal_transition) {
        (Some(_), Some(t)) => format!(
            "drawn along its line over checkbox.check_reveal_transition, {}ms, whole in opacity from the first frame, and gone with the box's fill",
            t.duration_ms
        ),
        (Some(_), None) => "drawn along its line and faded in over checkbox.indicator's transition (checkbox.check_reveal), gone at once".to_string(),
        (None, _) => "whole at once where checkbox.indicator states a transition, else on gpui-component's spring: the theme states no checkbox.check_reveal".to_string(),
    };
    let info = if mixed {
        info
    } else {
        info.config("check mark comes", comes)
    };
    let info = if mixed {
        info.config("mixed look","checkbox.indicator(INDETERMINATE)'s fill and stroke and checkbox.checkmark(INDETERMINATE).color, each read as the checked box reads its own (DISABLED and HOVER with it), where a rule states it for INDETERMINATE; else the checked state's, as gpui-component draws a mixed box as a checked one (gpui-component/checkbox.rs:370-374), with the dash in place of the check (native-theme-gpui/widgets/checkbox.rs, CheckboxLook::mixed)")
    } else {
        info
    };
    let info = if disabled {
        info.config("disabled", if rest.opacity < 1. {
            format!("checkbox.disabled_opacity {}: the whole control faded as one over the window's colors.window.background, so each colour above is composited over what it is drawn on and faded by it (native-theme-gpui/widgets/checkbox.rs, CheckboxLook::faded_over)", percent_text(rest.opacity))
        } else {
            format!("checkbox.disabled_opacity {}: no fade, the colours above as the theme states them (native-theme-gpui/widgets/checkbox.rs, CheckboxLook::faded_over)", percent_text(rest.opacity))
        })
    } else {
        info
    };
    // While focused the row draws the theme's focus ring; a disabled checkbox
    // takes no focus.
    let info = if disabled {
        info
    } else {
        let at = if checked || mixed {
            WidgetState::FOCUSED | WidgetState::CHECKED
        } else {
            WidgetState::FOCUSED
        };
        let unmapped = CheckboxLook::focus_unmapped(r);
        focus_ring(
            container_focus(info, unmapped.map(|unmapped| unmapped.home())),
            r,
            RingControl::Checkbox,
            "row",
            &r.checkbox.indicator(at),
            "indicator",
            RingHomes::CHECKBOX,
        )
    };
    checkbox_state(info.instance("label", label), checked, disabled, mixed)
}

/// `info` with the focus the theme states for a whole checkbox or radio that
/// the connector does not draw, at its home, `unmapped`, where there is one
/// (`CheckboxLook::focus_unmapped`, `CheckboxLook::radio_focus_unmapped`).
#[cfg(feature = "widgets")]
fn container_focus(info: WidgetInfo, unmapped: Option<&'static str>) -> WidgetInfo {
    match unmapped {
        Some(home) => info.config(
            "focus look",
            format!(
                "not mapped: {home}: the connector draws a ring round the whole control or a line under its label, and of this neither (native-theme-gpui/widgets/checkbox.rs, container_focus_unmapped)"
            ),
        ),
        None => info,
    }
}

/// `info` named by a checkbox's state, as [`toggled`] names it, or as the
/// mixed state, which the showcase gives no handler.
fn checkbox_state(info: WidgetInfo, checked: bool, disabled: bool, mixed: bool) -> WidgetInfo {
    if mixed {
        info.variant("mixed").instance(
            "click",
            "none: the showcase gives it no handler, so it stays mixed",
        )
    } else {
        toggled(info, CHECKBOX, checked, disabled)
    }
}

/// gpui-component's own `Checkbox` reading `label` in the mixed state,
/// `indeterminate(true)`, with no handler. Its geometry line is recorded
/// where `demo::mixed_checkbox` applies the builder.
pub fn mixed_checkbox(t: &Theme, label: &'static str) -> WidgetInfo {
    let info = WidgetInfo::new("Checkbox")
        .color(claim(
            "mixed bg",
            "primary",
            t.primary,
            "gpui-component/checkbox.rs:373",
        ))
        .color(claim(
            "mixed border",
            "primary",
            t.primary,
            "gpui-component/checkbox.rs:307",
        ))
        .color(claim(
            "dash",
            "primary_foreground",
            t.primary_foreground,
            "gpui-component/checkbox.rs:243",
        ))
        .color(claim(
            "label",
            "foreground",
            t.foreground,
            "gpui-component/checkbox.rs:407",
        ))
        .not_themeable("mixed look", "the checked state's: its border in primary and its fill in tokens.primary, which the connector fills from the same accent (gpui-component/checkbox.rs:370-374, indeterminate)")
        .not_themeable("mark", "IconName::Minus, a dash, in place of the check, asked of the application's icon resolver first, in primary_foreground (gpui-component/checkbox.rs:381-388, CheckboxState::Indeterminate; :259, resolve_icon_path; :240-244, primary_foreground)")
        .not_themeable("own icons", super::own_icons("the dash, Minus, drawn while it is mixed (checkbox.rs, checkbox_check_icon)"))
        .config("indicator radius", format!("radius, capped at 4px: {}px", t.radius.as_f32().min(4.0)))
        .instance("label", label);
    checkbox_state(indicator_place(info, t, CHECKBOX_PLACE), true, false, true)
}

/// What a theme-drawn switch draws its focus ring round at `at`: the track
/// and its label where the theme states a focus for `switch.container`, else
/// the track (native-theme-gpui/widgets/switch.rs, `switch_rings`): its name,
/// the part and the homes of its ring.
#[cfg(feature = "widgets")]
pub(crate) fn switch_ring_part(
    r: &NtTheme,
    at: WidgetState,
) -> (&'static str, native_theme::PartStyle, RingHomes) {
    let content = r.switch.container(at);
    if content.stated.contains(PartStated::FOCUS) {
        ("content", content, RingHomes::SWITCH_CONTAINER)
    } else {
        ("track", r.switch.track(at), RingHomes::SWITCH)
    }
}

/// The focus ring a theme-drawn control draws round its `part` while focused
/// under the installed 0.8.0 theme, as `FocusRing::of` reads it
/// (native-theme-gpui/widgets/mod.rs): `focus_ring.stroke`'s colour, a band
/// of its width outward from the base line, the part's edge moved out by
/// `focus_ring.offset`, its corners `focus_ring.corners` where stated, else
/// the part's grown by the offset, floored at 0; the second ring
/// `focus_ring.inner_stroke` states a band inward from the same line; drawn
/// over the part, inside its edge too, for a focus that followed a key press
/// only where `focus_ring.trigger` says keyboard only, and where it states no
/// trigger by the rule gpui-component's own `control` rings by. A ring the
/// controls cannot draw (`widgets::focus_ring_unmapped`) is named at its home.
///
/// Where the theme states a ring of the part's own (`own`, the part at its
/// focused state, whose fields' homes are `homes`; 0.8.0 spec §2,
/// `FocusIndicator`: `PartStyle.focus`), that ring in its place, round
/// `own_part` (`widgets::part_focus`), and none where it states the part has
/// none.
#[cfg(feature = "widgets")]
pub(crate) fn focus_ring(
    info: WidgetInfo,
    r: &NtTheme,
    control: RingControl,
    part: &str,
    own: &native_theme::PartStyle,
    own_part: &str,
    homes: RingHomes,
) -> WidgetInfo {
    let own_home = homes.kind.strip_suffix(".kind").unwrap_or(homes.kind);
    let Some((f, homes)) = native_theme_gpui::widgets::part_focus(r, own, homes) else {
        return info.config(
            "focus ring",
            format!(
                "none: the theme states {own_home} with no indicator, so the {own_part} has none (native-theme-gpui/widgets/mod.rs, part_focus)"
            ),
        );
    };
    let part = if homes == RingHomes::GLOBAL {
        part
    } else {
        own_part
    };
    let at = homes.kind.strip_suffix(".kind").unwrap_or(homes.kind);
    if let Some(unmapped) = native_theme_gpui::widgets::part_ring_unmapped(r, own, homes) {
        return info.config(
            "focus ring",
            format!(
                "none: the theme states no value gpui can take at {} (native-theme-gpui/widgets/mod.rs, FocusRing::indicator)",
                unmapped.home()
            ),
        );
    }
    let offset = f.offset;
    let stroke = match &f.stroke {
        Stroke::Uniform { width, .. }
            if width.is_finite() && offset.is_finite() && *width > 0.0 =>
        {
            Some(*width)
        }
        _ => None,
    };
    let Some(width) = stroke else {
        return info.config(
            "focus ring",
            format!(
                "none: the theme states no ring, its {at}.stroke.width not positive, or its {at}.offset not finite (native-theme-gpui/widgets/mod.rs, FocusRing::indicator)"
            ),
        );
    };
    let corners = match f.corners {
        Some(_) => format!("{at}.corners, as stated"),
        None => format!("the {part}'s corners grown by the offset, floored at 0"),
    };
    let inner = match &f.inner_stroke {
        Stroke::Uniform { width, .. } if width.is_finite() && *width > 0.0 => Some(*width),
        _ => None,
    };
    let info = if homes == RingHomes::GLOBAL {
        info.colors(stated_claim(
            "focus ring",
            "focus_ring.stroke.color",
            ring_stroke_color_of(&r.focus_ring.stroke),
            "native-theme-gpui/widgets/mod.rs:569",
        ))
        .colors(inner.and_then(|_| {
            stated_claim(
                "focus ring inner",
                "focus_ring.inner_stroke.color",
                ring_stroke_color_of(&r.focus_ring.inner_stroke),
                "native-theme-gpui/widgets/mod.rs:570",
            )
        }))
    } else {
        info.config(
            "focus ring",
            format!(
                "the {own_part}'s own ring in place of the global one: {} and, where stated, {}, as stated (native-theme-gpui/widgets/mod.rs, part_focus, FocusRing::indicator)",
                homes.stroke, homes.inner_stroke
            ),
        )
    };
    info.config(
        "focus ring",
        format!(
            "{at}.stroke.width {}px wide outward from the base line, the {part}'s edge moved {}px out by {at}.offset, its corners {corners}{}, painted over the {part}, inside its edge too (native-theme-gpui/widgets/mod.rs, FocusRing::draw), coming over {at}.transition and going over {at}.exit_transition by its colours and, where {at}.travel states how far outside its place it begins, its edges, at once where that one is unstated or 0ms long (native-theme-gpui/widgets/ring_fade.rs, RingFade){}",
            px_text(width),
            px_text(offset),
            match inner {
                Some(inner) => format!(
                    ", and {at}.inner_stroke {}px wide inward from it",
                    px_text(inner)
                ),
                None => String::new(),
            },
            match (f.trigger, control) {
                (Some(FocusTrigger::KeyboardOnly), _) => format!(
                    ", for a focus that followed a key press only, {at}.trigger (native-theme-gpui/widgets/mod.rs, ThemeSource::ring)"
                ),
                (Some(_), _) => String::new(),
                (None, RingControl::Field) => ", on any focus: the theme states no trigger, and gpui-component's own field shows its focused line on any focus (gpui-component/input/input.rs, Input::render; native-theme-gpui/widgets/mod.rs, OwnTrigger)".to_string(),
                (None, RingControl::Slider) => ", on any focus: the theme states no trigger, and gpui-component's own slider rings its end thumb on any focus (gpui-component/slider.rs:272, is_focused; native-theme-gpui/widgets/mod.rs, OwnTrigger)".to_string(),
                (None, control) => format!(
                    ", for a focus that followed a key press only: the theme states no trigger, and gpui-component's own {} rings a keyboard focus only (gpui-component/styled.rs, is_focus_visible; native-theme-gpui/widgets/mod.rs, OwnTrigger)",
                    control.name()
                ),
            }
        ),
    )
}

/// The theme-drawn control a ring line is for: where the theme states no
/// trigger, the slider rings on any focus and the others a focus that
/// followed a key press only, each as gpui-component's own control does
/// (native-theme-gpui/widgets/mod.rs, `OwnTrigger`).
#[cfg(feature = "widgets")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RingControl {
    Checkbox,
    Radio,
    Switch,
    Slider,
    Button,
    Field,
}

#[cfg(feature = "widgets")]
impl RingControl {
    /// The control as a line names it.
    fn name(self) -> &'static str {
        match self {
            Self::Checkbox => "check box",
            Self::Radio => "radio",
            Self::Switch => "switch",
            Self::Slider => "slider",
            Self::Button => "button",
            Self::Field => "field",
        }
    }
}

/// The indicator's colours for a checkbox, or a `radio`, in this state,
/// `look`'s, each claim naming the home `CheckboxLook::of` (or
/// `radio`) reads it at in that state and citing the line that names it
/// (widgets/checkbox.rs, `CheckboxLook::sized`), the fill at rest where
/// no rule states the hovered one. The mark is claimed where it is painted:
/// the widget fades it out while unchecked.
#[cfg(feature = "widgets")]
fn native_indicator(
    info: WidgetInfo,
    r: &NtTheme,
    radio: bool,
    look: &CheckboxLook,
    checked: bool,
    disabled: bool,
) -> WidgetInfo {
    let indicator = |state: native_theme::StyleQuery| {
        if radio {
            r.radio.indicator(state)
        } else {
            r.checkbox.indicator(state)
        }
    };
    let off = WidgetState::DISABLED
        | if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
    // Whether a rule states the indicator's `bit` for `DISABLED` ([`two_queries`]).
    let ruled = |bit| {
        two_queries(WidgetState::DISABLED, off)
            .into_iter()
            .any(|query| indicator(query).from_state.contains(bit))
    };
    // A disabled fill a rule states replaces the box's;
    // with none the fill is the enabled one dimmed once, at half strength as
    // gpui-component's own or by the theme's opacity (CheckboxLook::of).
    let stated_disabled = disabled && ruled(PartStated::FILL);
    let dimmed = disabled && !stated_disabled;
    let info = info.color(match (radio, stated_disabled, checked) {
        (false, false, true) if dimmed => claim(
            "fill, disabled, none stated: the enabled fill, dimmed once",
            "checkbox.indicator(CHECKED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:237",
        ),
        (true, false, true) if dimmed => claim(
            "fill, disabled, none stated: the enabled fill, dimmed once",
            "radio.indicator(CHECKED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:238",
        ),
        (true, false, false) if dimmed => claim(
            "fill, disabled, none stated: the enabled fill, dimmed once",
            "radio.indicator(NONE).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:231",
        ),
        (false, false, false) if dimmed => claim(
            "fill, disabled, none stated: the enabled fill, dimmed once",
            "checkbox.indicator(NONE).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:230",
        ),
        (false, true, false) => claim(
            "fill",
            "checkbox.indicator(DISABLED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:182",
        ),
        (false, true, true) => claim(
            "fill",
            "checkbox.indicator(DISABLED|CHECKED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:183",
        ),
        (true, true, false) => claim(
            "fill",
            "radio.indicator(DISABLED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:184",
        ),
        (true, true, true) => claim(
            "fill",
            "radio.indicator(DISABLED|CHECKED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:185",
        ),
        (false, false, true) => claim(
            "fill",
            "checkbox.indicator(CHECKED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:237",
        ),
        (true, false, true) => claim(
            "fill",
            "radio.indicator(CHECKED).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:238",
        ),
        (false, false, false) => claim(
            "fill",
            "checkbox.indicator(NONE).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:230",
        ),
        (true, false, false) => claim(
            "fill",
            "radio.indicator(NONE).fill",
            look.fill,
            "native-theme-gpui/widgets/checkbox.rs:231",
        ),
    });
    // An unset hover is the box at rest (CheckboxLook::of); the swatch
    // is the fill drawn under the pointer, the layer composited over the
    // fill.
    // Checked, the fill resolved at HOVER|CHECKED, claimed where it is not the
    // checked fill, the only case the look draws one.
    let hover_stated = drawn_state_fill(&indicator(WidgetState::HOVER.into())).is_some();
    let info = info.colors(match (radio, hover_stated || checked) {
        (false, true) if checked => stated_claim(
            "hover, checkbox.indicator(HOVER|CHECKED).fill in place of the fill",
            "checkbox.indicator(HOVER|CHECKED).fill",
            look.hover_fill,
            "native-theme-gpui/widgets/checkbox.rs:1026",
        ),
        (true, true) if checked => stated_claim(
            "hover, radio.indicator(HOVER|CHECKED).fill in place of the fill",
            "radio.indicator(HOVER|CHECKED).fill",
            look.hover_fill,
            "native-theme-gpui/widgets/checkbox.rs:1028",
        ),
        (false, true) => stated_claim(
            "hover, checkbox.indicator(HOVER).fill over the fill",
            "checkbox.indicator(HOVER).fill",
            look.hover_fill,
            "native-theme-gpui/widgets/checkbox.rs:1025",
        ),
        (true, true) => stated_claim(
            "hover, radio.indicator(HOVER).fill over the fill",
            "radio.indicator(HOVER).fill",
            look.hover_fill,
            "native-theme-gpui/widgets/checkbox.rs:1027",
        ),
        (false, false) => stated_claim(
            "hover, none stated: the fill at rest",
            "checkbox.indicator(NONE).fill",
            look.hover_fill,
            "native-theme-gpui/widgets/checkbox.rs:230",
        ),
        (true, false) => stated_claim(
            "hover, none stated: the fill at rest",
            "radio.indicator(NONE).fill",
            look.hover_fill,
            "native-theme-gpui/widgets/checkbox.rs:231",
        ),
    });
    let width = Some(f32::from(look.border_width));
    let info = info.colors(match (radio, checked) {
        (false, false) => edge_claim(
            "hovered edge",
            "checkbox.indicator(HOVER).stroke.color",
            look.hover_border,
            width,
            "native-theme-gpui/widgets/checkbox.rs:195",
        ),
        (false, true) => edge_claim(
            "hovered edge",
            "checkbox.indicator(HOVER|CHECKED).stroke.color",
            look.hover_border,
            width,
            "native-theme-gpui/widgets/checkbox.rs:196",
        ),
        (true, false) => edge_claim(
            "hovered edge",
            "radio.indicator(HOVER).stroke.color",
            look.hover_border,
            width,
            "native-theme-gpui/widgets/checkbox.rs:197",
        ),
        (true, true) => edge_claim(
            "hovered edge",
            "radio.indicator(HOVER|CHECKED).stroke.color",
            look.hover_border,
            width,
            "native-theme-gpui/widgets/checkbox.rs:198",
        ),
    });
    // Disabled, the stroke a rule states for `DISABLED`; with none
    // the enabled one dimmed once, and none round a checked box in the box's
    // own colour where that is gpui-component's dimming (CheckboxLook::of).
    let stroked_disabled = disabled && ruled(PartStated::STROKE);
    let info = info.colors(match (radio, checked, disabled, stroked_disabled) {
        (false, false, _, true) => edge_claim(
            "border",
            "checkbox.indicator(DISABLED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:334",
        ),
        (false, true, _, true) => edge_claim(
            "border",
            "checkbox.indicator(DISABLED|CHECKED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:336",
        ),
        (true, false, _, true) => edge_claim(
            "border",
            "radio.indicator(DISABLED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:338",
        ),
        (true, true, _, true) => edge_claim(
            "border",
            "radio.indicator(DISABLED|CHECKED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:339",
        ),
        (false, true, true, false) => edge_claim(
            "border, disabled, none stated: the enabled border, dimmed once",
            "checkbox.indicator(CHECKED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:252",
        ),
        (true, true, true, false) => edge_claim(
            "border, disabled, none stated: the enabled border, dimmed once",
            "radio.indicator(CHECKED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:253",
        ),
        (false, false, true, false) => edge_claim(
            "border, disabled, none stated: the enabled border, dimmed once",
            "checkbox.indicator(NONE).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:259",
        ),
        (true, false, true, false) => edge_claim(
            "border, disabled, none stated: the enabled border, dimmed once",
            "radio.indicator(NONE).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:260",
        ),
        (false, true, false, _) => edge_claim(
            "border",
            "checkbox.indicator(CHECKED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:252",
        ),
        (true, true, false, _) => edge_claim(
            "border",
            "radio.indicator(CHECKED).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:253",
        ),
        (false, false, false, _) => edge_claim(
            "border",
            "checkbox.indicator(NONE).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:259",
        ),
        (true, false, false, _) => edge_claim(
            "border",
            "radio.indicator(NONE).stroke.color",
            Some(look.border),
            width,
            "native-theme-gpui/widgets/checkbox.rs:260",
        ),
    });
    // Disabled, the mark a rule states for `DISABLED`; with none,
    // the enabled one dimmed once (CheckboxLook::of).
    let mark_ruled = disabled
        && two_queries(
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::CHECKED,
        )
        .into_iter()
        .any(|query| {
            if radio {
                r.radio.dot(query).from_state.contains(PartStated::FILL)
            } else {
                r.checkbox
                    .checkmark(query)
                    .from_state
                    .contains(IconStated::COLOR)
            }
        });
    let info = info.colors(match (radio, disabled, mark_ruled) {
        (false, true, true) => stated_claim(
            "mark",
            "checkbox.checkmark(DISABLED|CHECKED).color",
            checked.then_some(look.mark),
            "native-theme-gpui/widgets/checkbox.rs:973",
        ),
        (true, true, true) => stated_claim(
            "mark",
            "radio.dot(DISABLED|CHECKED).fill",
            checked.then_some(look.mark),
            "native-theme-gpui/widgets/checkbox.rs:318",
        ),
        (false, true, false) => stated_claim(
            "mark, disabled, none stated: the enabled mark, dimmed once",
            "checkbox.checkmark(CHECKED).color",
            checked.then_some(look.mark),
            "native-theme-gpui/widgets/checkbox.rs:212",
        ),
        (true, true, false) => stated_claim(
            "mark, disabled, none stated: the enabled mark, dimmed once",
            "radio.dot(CHECKED).fill",
            checked.then_some(look.mark),
            "native-theme-gpui/widgets/checkbox.rs:207",
        ),
        (false, false, _) => stated_claim(
            "mark",
            "checkbox.checkmark(CHECKED).color",
            checked.then_some(look.mark),
            "native-theme-gpui/widgets/checkbox.rs:212",
        ),
        (true, false, _) => stated_claim(
            "mark",
            "radio.dot(CHECKED).fill",
            checked.then_some(look.mark),
            "native-theme-gpui/widgets/checkbox.rs:207",
        ),
    });
    // Disabled, the label a rule states for `DISABLED`; with none,
    // the enabled one dimmed once (CheckboxLook::of).
    let label_ruled = two_queries(WidgetState::DISABLED, off)
        .into_iter()
        .any(|query| {
            if radio {
                r.radio.label(query)
            } else {
                r.checkbox.label(query)
            }
            .from_state
            .contains(TextStated::COLOR)
        });
    info.color(match (radio, disabled, label_ruled, checked) {
        (false, true, false, _) => claim(
            "label, disabled, none stated: the enabled label, dimmed once",
            "checkbox.label(NONE).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:268",
        ),
        (true, true, false, _) => claim(
            "label, disabled, none stated: the enabled label, dimmed once",
            "radio.label(NONE).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:270",
        ),
        (false, true, true, false) => claim(
            "label",
            "checkbox.label(DISABLED).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:281",
        ),
        (false, true, true, true) => claim(
            "label",
            "checkbox.label(DISABLED|CHECKED).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:282",
        ),
        (true, true, true, false) => claim(
            "label",
            "radio.label(DISABLED).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:283",
        ),
        (true, true, true, true) => claim(
            "label",
            "radio.label(DISABLED|CHECKED).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:284",
        ),
        (false, false, _, _) => claim(
            "label",
            "checkbox.label(NONE).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:268",
        ),
        (true, false, _, _) => claim(
            "label",
            "radio.label(NONE).color",
            look.label,
            "native-theme-gpui/widgets/checkbox.rs:270",
        ),
    })
}

/// A column of theme-drawn `widgets::Radio`s reading `labels`, the one at
/// `selected` selected (gpui-widgets spec §2.2), under the installed 0.8.0 theme `r`:
/// what `CheckboxLook::radio` gives a selected radio and an unselected
/// one, the one source the widget draws from.
#[cfg(feature = "widgets")]
pub fn native_radio_column(
    r: &NtTheme,
    labels: &[&'static str],
    selected: Option<usize>,
) -> WidgetInfo {
    let chosen = selected
        .and_then(|ix| labels.get(ix).copied())
        .unwrap_or("none");
    let info = WidgetInfo::new("RadioGroup").variant("vertical");
    let radios = labels.join(", ");
    let drawn = drawn_or_upstream(
        CheckboxLook::radio(r, true, false)
            .and_then(|on| CheckboxLook::radio(r, false, false).map(|off| (on, off)))
            .map_err(|unstated| unstated.home()),
        ground(r),
        unstated_label_font(&r.radio.label(WidgetState::NONE), "radio.label(NONE)"),
    );
    let ((on, off), ground) = match drawn {
        Ok(drawn) => drawn,
        Err(home) => {
            return drawn_by_upstream(info, "Radio", home)
                .instance("radios", radios)
                .instance("selected", chosen)
                .instance("keyboard", "the group is one Tab stop, and the arrow keys move the focus and the selection to the next or previous enabled radio (gpui-base/radio_group.rs, RadioGroup)");
        }
    };
    // The page's radios are never disabled, so `faded_over` leaves both
    // looks as they are; they go through it as the widget's do.
    let unselected = off.faded_over(ground);
    // The selected radio's colours, then the unselected ones'.
    let info = native_indicator(
        info.config("drawn by", DRAWN_BY),
        r,
        true,
        &on.faded_over(ground),
        true,
        false,
    );
    let info = info.color(claim(
        "unselected fill",
        "radio.indicator(NONE).fill",
        unselected.fill,
        "native-theme-gpui/widgets/checkbox.rs:231",
    ));
    let width = Some(f32::from(unselected.border_width));
    let info = info.colors(edge_claim(
        "unselected border",
        "radio.indicator(NONE).stroke.color",
        Some(unselected.border),
        width,
        "native-theme-gpui/widgets/checkbox.rs:260",
    ));
    let info = info.colors(
        if drawn_state_fill(&r.radio.indicator(WidgetState::HOVER)).is_some() {
            stated_claim(
                "unselected hover, radio.indicator(HOVER).fill over an unselected fill",
                "radio.indicator(HOVER).fill",
                unselected.hover_fill,
                "native-theme-gpui/widgets/checkbox.rs:1027",
            )
        } else {
            stated_claim(
                "unselected hover, none stated: an unselected fill at rest",
                "radio.indicator(NONE).fill",
                unselected.hover_fill,
                "native-theme-gpui/widgets/checkbox.rs:231",
            )
        },
    );
    let info = info
        .config("indicator", format!("radio.indicator(NONE).min_size[0]: a circle {} across (platform-facts §2.5: radio buttons are circular)", length_text(on.indicator)))
        .config(
            "label gap",
            format!("radio.label_gap: {}", length_text(on.label_gap)),
        );
    let info = match (on.dot, on.mark_stroke) {
        (Some(dot), _) => info.config("dot", format!("radio.dot(NONE).min_size[0]: a dot {} across in radio.dot(CHECKED).fill, centred in the circle (platform-facts §2.5)", length_text(dot))),
        (None, Some(stroke)) => info.config("mark", format!(
            "the theme states no radio dot size (radio.dot(NONE).min_size[0]), so the connector strokes upstream's check polyline at checkbox.checkmark(NONE).stroke_width, {}, in a {} square inside the circle (native-theme-gpui/widgets/checkbox.rs, stroked_check)",
            length_text(stroke),
            length_text(on.mark_size)
        )),
        (None, None) => info.not_themeable("mark", super::own_icons("Check, gpui-component's check glyph, which widgets::Radio draws where the theme states no radio dot size (radio.dot(NONE).min_size[0]) and no checkbox.checkmark(NONE).stroke_width (native-theme-gpui/widgets/checkbox.rs, indicator_and_label)")),
    };
    let info = info.instance(
        "radios",
        format!("{radios}, each a widgets::Radio told its place in the group, widget_gap apart"),
    );
    // With none selected the unselected colours are those shown at rest.
    let info = if selected.is_none() {
        let mut info = info;
        for claim in &mut info.colors {
            claim.role = match claim.role {
                "fill" => "selected fill",
                "border" => "selected border",
                "unselected fill" => "fill",
                "unselected border" => "border",
                role => role,
            };
        }
        info
    } else {
        info
    };
    // The focused radio's row draws the ring, as gpui-component's and the
    // egui connector's do.
    let at = if selected.is_some() {
        WidgetState::FOCUSED | WidgetState::CHECKED
    } else {
        WidgetState::FOCUSED
    };
    let unmapped = CheckboxLook::radio_focus_unmapped(r);
    focus_ring(
        container_focus(info, unmapped.map(|unmapped| unmapped.home()))
            .instance("selected", chosen)
            .instance("keyboard", radio_keys(r)),
        r,
        RingControl::Radio,
        "row",
        &r.radio.indicator(at),
        "indicator",
        RingHomes::RADIO,
    )
}

/// A theme-drawn switch's `info` where the theme states no value gpui can
/// take at `home`, and `widgets::Switch` draws gpui-component's own in its
/// place (native-theme-gpui/widgets/switch.rs, `Switch::row`): the switch
/// reading `label`, `checked` or not, `disabled` or not.
#[cfg(feature = "widgets")]
pub(crate) fn switch_by_upstream(
    info: WidgetInfo,
    home: &str,
    label: &'static str,
    checked: bool,
    disabled: bool,
) -> WidgetInfo {
    let info = info.config("drawn by", format!("gpui-component's own Switch, in upstream's colours and sizes: the theme states no value gpui can take at {home}, so widgets::Switch draws upstream's in its place (native-theme-gpui/widgets/switch.rs, Switch::row)"));
    toggled(info.instance("label", label), SWITCH, checked, disabled)
}

/// A theme-drawn `widgets::Switch` reading `label`, `checked` or not,
/// `disabled` or not (gpui-widgets spec §2.3), under the installed 0.8.0 theme `r`: what
/// `SwitchLook::of` gives it, the one source the widget draws from,
/// faded as the widget fades a disabled one.
#[cfg(feature = "widgets")]
pub fn native_switch(
    r: &NtTheme,
    label: &'static str,
    checked: bool,
    disabled: bool,
) -> WidgetInfo {
    let info = WidgetInfo::new("Switch");
    let font = SwitchLabelFont::of(r);
    let drawn = drawn_or_upstream(
        SwitchLook::of(r, checked, disabled).map_err(|unstated| unstated.home()),
        ground(r),
        font.as_ref().err().map(|unstated| unstated.home()),
    );
    let (rest, ground) = match drawn {
        Ok(drawn) => drawn,
        Err(home) => return switch_by_upstream(info, home, label, checked, disabled),
    };
    let look = rest.faded_over(ground);
    let info = info.config("drawn by", DRAWN_BY);
    // Each claim names the home SwitchLook::of reads in this state and
    // cites the line that spells it (widgets/switch.rs,
    // SwitchLook::of); a state no rule states reads as the switch at
    // rest. A disabled track no rule states is the enabled one dimmed once.
    let off = WidgetState::DISABLED
        | if checked {
            WidgetState::CHECKED
        } else {
            WidgetState::NONE
        };
    let track_ruled = two_queries(WidgetState::DISABLED, off)
        .into_iter()
        .any(|query| r.switch.track(query).from_state.contains(PartStated::FILL));
    let info = info.color(match (checked, disabled && !track_ruled, disabled) {
        (false, true, _) => claim(
            "track, disabled, none stated: the enabled track, dimmed once",
            "switch.track(NONE).fill",
            look.track,
            "native-theme-gpui/widgets/switch.rs:197",
        ),
        (true, true, _) => claim(
            "track, disabled, none stated: the enabled track, dimmed once",
            "switch.track(CHECKED).fill",
            look.track,
            "native-theme-gpui/widgets/switch.rs:198",
        ),
        (false, false, false) => claim(
            "track",
            "switch.track(NONE).fill",
            look.track,
            "native-theme-gpui/widgets/switch.rs:197",
        ),
        (true, false, false) => claim(
            "track",
            "switch.track(CHECKED).fill",
            look.track,
            "native-theme-gpui/widgets/switch.rs:198",
        ),
        (false, false, true) => claim(
            "track",
            "switch.track(DISABLED).fill",
            look.track,
            "native-theme-gpui/widgets/switch.rs:199",
        ),
        (true, false, true) => claim(
            "track",
            "switch.track(DISABLED|CHECKED).fill",
            look.track,
            "native-theme-gpui/widgets/switch.rs:200",
        ),
    });
    // The swatch is the track drawn under the pointer, the layer composited
    // over it, the track at rest where no rule states one; a disabled
    // switch has none.
    let info = info.colors(match (checked, switch_hover_stated(r, checked)) {
        (false, true) => stated_claim(
            "hover, switch.track(HOVER).fill over the track",
            "switch.track(HOVER).fill",
            look.hover_track,
            "native-theme-gpui/widgets/switch.rs:180",
        ),
        (true, true) => stated_claim(
            "hover, switch.track(HOVER|CHECKED).fill over the track",
            "switch.track(HOVER|CHECKED).fill",
            look.hover_track,
            "native-theme-gpui/widgets/switch.rs:175",
        ),
        (false, false) => stated_claim(
            "hover, none stated: the track at rest",
            "switch.track(NONE).fill",
            look.hover_track,
            "native-theme-gpui/widgets/switch.rs:167",
        ),
        (true, false) => stated_claim(
            "hover, none stated: the track at rest",
            "switch.track(CHECKED).fill",
            look.hover_track,
            "native-theme-gpui/widgets/switch.rs:167",
        ),
    });
    // The track's outline and the thumb's, where the theme states the colour
    // and the width (SwitchLook::of).
    let width = Some(f32::from(look.track_border_width));
    let info = info.colors(match (checked, disabled) {
        (false, false) => edge_claim(
            "track outline",
            "switch.track(NONE).stroke.color",
            look.track_border,
            width,
            "native-theme-gpui/widgets/switch.rs:217",
        ),
        (true, false) => edge_claim(
            "track outline",
            "switch.track(CHECKED).stroke.color",
            look.track_border,
            width,
            "native-theme-gpui/widgets/switch.rs:218",
        ),
        (false, true) => edge_claim(
            "track outline",
            "switch.track(DISABLED).stroke.color",
            look.track_border,
            width,
            "native-theme-gpui/widgets/switch.rs:219",
        ),
        (true, true) => edge_claim(
            "track outline",
            "switch.track(DISABLED|CHECKED).stroke.color",
            look.track_border,
            width,
            "native-theme-gpui/widgets/switch.rs:220",
        ),
    });
    let width = Some(f32::from(look.thumb_border_width));
    let info = info.colors(match (checked, disabled) {
        (false, false) => edge_claim(
            "thumb outline",
            "switch.thumb(NONE).stroke.color",
            look.thumb_border,
            width,
            "native-theme-gpui/widgets/switch.rs:227",
        ),
        (true, false) => edge_claim(
            "thumb outline",
            "switch.thumb(CHECKED).stroke.color",
            look.thumb_border,
            width,
            "native-theme-gpui/widgets/switch.rs:228",
        ),
        (false, true) => edge_claim(
            "thumb outline",
            "switch.thumb(DISABLED).stroke.color",
            look.thumb_border,
            width,
            "native-theme-gpui/widgets/switch.rs:229",
        ),
        (true, true) => edge_claim(
            "thumb outline",
            "switch.thumb(DISABLED|CHECKED).stroke.color",
            look.thumb_border,
            width,
            "native-theme-gpui/widgets/switch.rs:230",
        ),
    });
    // While focused the track draws the theme's focus ring; a disabled switch
    // takes no focus.
    let info = if disabled {
        info
    } else {
        let at = if checked {
            WidgetState::FOCUSED | WidgetState::CHECKED
        } else {
            WidgetState::FOCUSED
        };
        let (part, own, homes) = switch_ring_part(r, at);
        focus_ring(info, r, RingControl::Switch, part, &own, part, homes)
    };
    let info = info.color(match (checked, disabled) {
        (false, false) => claim(
            "thumb",
            "switch.thumb(NONE).fill",
            look.thumb_color,
            "native-theme-gpui/widgets/switch.rs:208",
        ),
        (true, false) => claim(
            "thumb",
            "switch.thumb(CHECKED).fill",
            look.thumb_color,
            "native-theme-gpui/widgets/switch.rs:209",
        ),
        (false, true) => claim(
            "thumb",
            "switch.thumb(DISABLED).fill",
            look.thumb_color,
            "native-theme-gpui/widgets/switch.rs:210",
        ),
        (true, true) => claim(
            "thumb",
            "switch.thumb(DISABLED|CHECKED).fill",
            look.thumb_color,
            "native-theme-gpui/widgets/switch.rs:211",
        ),
    });
    // The label at the switch's own home where the theme states its colour,
    // else gpui-component's own, the window's text its switch inherits, at
    // the home the connector fills that token from; disabled where no rule
    // states it, the enabled one dimmed once.
    let info = info.color(match SwitchLook::label_home(r, checked, disabled) {
        Ok(SwitchLabelHome::Rest) => claim(
            "label",
            "switch.label(NONE).color",
            look.label,
            "native-theme-gpui/widgets/switch.rs:383",
        ),
        Ok(SwitchLabelHome::Checked) => claim(
            "label",
            "switch.label(CHECKED).color",
            look.label,
            "native-theme-gpui/widgets/switch.rs:384",
        ),
        Ok(SwitchLabelHome::Disabled) => claim(
            "label",
            "switch.label(DISABLED).color",
            look.label,
            "native-theme-gpui/widgets/switch.rs:385",
        ),
        Ok(SwitchLabelHome::DisabledChecked) => claim(
            "label",
            "switch.label(DISABLED|CHECKED).color",
            look.label,
            "native-theme-gpui/widgets/switch.rs:386",
        ),
        _ => claim(
            "label",
            "colors.window.foreground",
            look.label,
            "native-theme-gpui/widgets/switch.rs:445",
        ),
    });
    let thumb_home = if checked {
        "switch.thumb(CHECKED).min_size[0]"
    } else {
        "switch.thumb(NONE).min_size[0]"
    };
    // An outline is drawn where the theme states its colour and its width.
    let outline =
        |edge: Option<Hsla>, sides: Option<[Hsla; 4]>, width: Pixels, home: &str| match edge
            .filter(|_| width > gpui::px(0.))
        {
            Some(_) => format!(
                "{home}, {}{}",
                length_text(width),
                super::side_colours_text(sides)
            ),
            None => "none".to_owned(),
        };
    let info = info
        .config(
            "track",
            format!(
                "switch.track(NONE).min_size: {} × {}, corners switch.track(NONE).corners {}",
                length_text(look.track_width),
                length_text(look.track_height),
                length_text(look.track_radius)
            ),
        )
        .config(
            "thumb",
            format!(
                "{thumb_home}: {}, centred on the track's axis, over the switch.thumb.shadows of its state (native-theme-gpui/widgets/frame.rs, PartFrame)",
                length_text(look.thumb)
            ),
        )
        .config(
            "outlines",
            format!(
                "track: {}; thumb: {}; each inside its part, drawn where the theme states its colour and its width, its fill ending under it as the stroke's alignment says; with the pointer on the row and with the keyboard's focus the lines stated for HOVER and FOCUS_VISIBLE (native-theme-gpui/widgets/switch.rs, SwitchLook::of, Frames::of)",
                outline(look.track_border, look.track_border_colors, look.track_border_width, "switch.track(NONE).stroke.width"),
                outline(look.thumb_border, look.thumb_border_colors, look.thumb_border_width, "switch.thumb(NONE).stroke.width"),
            ),
        )
        .config(
            "motion",
            match r.switch.slide_fill {
                Some(native_theme::SlideFill::BreezeTrack) => "the thumb slides over switch.thumb.transition; switch.slide_fill BreezeTrack: the checked fill lies over the track up to the thumb as it slides, and the track's line changes at once (native-theme-gpui/widgets/switch.rs, Switch::row, Frames::of)",
                _ => "the thumb slides over switch.thumb.transition and the track goes from colour to colour over switch.track.transition, each as stated for the state it goes to, at once where the track states none (native-theme-gpui/widgets/switch.rs, Switch::row, Frames::of)",
            },
        )
        .config("label font", switch_label_font_text(font.ok().as_ref()))
        .config(
            "label gap",
            match look.label_gap {
                Some(gap) => format!(
                    "switch.label_gap: {} (native-theme-gpui/widgets/switch.rs, SwitchLook::of)",
                    length_text(gap)
                ),
                None => "none stated at switch.label_gap: gpui-component's own gap_2 (gpui-component/switch.rs, Switch::render)".to_owned(),
            },
        )
        .config(
            "label side",
            match r.switch.label_side {
                Some(native_theme::LabelSide::Leading) => "switch.label_side Leading: the label before the track, in the reading direction (native-theme-gpui/widgets/switch.rs, Switch::row)",
                Some(native_theme::LabelSide::Trailing) => "switch.label_side Trailing: the label after the track, in the reading direction (native-theme-gpui/widgets/switch.rs, Switch::row)",
                None => "none stated at switch.label_side: gpui-component's own, the label after the track (gpui-component/switch.rs, label_side, Side::Right)",
            },
        )
        .config(
            "label gap stretches",
            match r.switch.label_gap_stretches {
                Some(true) => "switch.label_gap_stretches true: a row laid out wider than its content puts the width left over between the label and the track, the two at its ends (native-theme-gpui/widgets/switch.rs, Switch::row)",
                Some(false) => "switch.label_gap_stretches false: a row laid out wider than its content keeps the label and the track together at the gap, at its start (native-theme-gpui/widgets/switch.rs, Switch::row)",
                None => "none stated at switch.label_gap_stretches: gpui-component's own, the label and the track together at the gap, at the row's start (gpui-component/switch.rs, Switch::render)",
            },
        )
        .config(
            "state glyphs",
            if r.switch.show_state_glyphs == Some(true) {
                "switch.show_state_glyphs true: switch.on_mark and switch.off_mark, each where it states a fill or a line for the state, on the track under the thumb, centred across it at the margin it states from its end of the track (native-theme-gpui/widgets/switch/marks.rs)"
            } else {
                "none: switch.show_state_glyphs false or unstated"
            },
        );
    let info = if disabled {
        info.config("disabled", if rest.opacity < 1. {
            format!("switch.disabled_opacity {}: the whole control faded as one over the window's colors.window.background, so each colour above is composited over what it is drawn on and faded by it (native-theme-gpui/widgets/switch.rs, SwitchLook::faded_over)", percent_text(rest.opacity))
        } else {
            format!("switch.disabled_opacity {}: no fade, the colours above as the theme states them (native-theme-gpui/widgets/switch.rs, SwitchLook::faded_over)", percent_text(rest.opacity))
        })
    } else {
        info
    };
    toggled(info.instance("label", label), SWITCH, checked, disabled)
}

/// A theme-drawn slider's `info` where the theme states no value gpui can
/// take at `home`, and `widgets::Slider` draws gpui-component's own in its
/// place (native-theme-gpui/widgets/slider.rs, `Slider::render`), with the
/// keyboard line of a `range` one or a single thumb.
#[cfg(feature = "widgets")]
pub(crate) fn slider_by_upstream(info: WidgetInfo, home: &str, range: bool) -> WidgetInfo {
    let info = info.config("drawn by", format!("gpui-component's own Slider, in upstream's colours and sizes: the theme states no value gpui can take at {home}, so widgets::Slider draws upstream's in its place (native-theme-gpui/widgets/slider.rs, Slider::render)"));
    slider_keys(info, range, None)
}

/// A theme-drawn `widgets::Slider` (gpui-widgets spec §2.4) under the installed 0.8.0
/// theme `r`: what `SliderLook::of` and `ThumbOutline::of` give
/// it, the one source the widget draws from.
#[cfg(feature = "widgets")]
pub fn native_slider(r: &NtTheme, vertical: bool, range: bool) -> WidgetInfo {
    let info = slider_shape(WidgetInfo::new("Slider"), vertical, range);
    let drawn = drawn_or_upstream(
        SliderLook::of(r, false).map_err(|unstated| unstated.home()),
        ground(r),
        None,
    );
    let (rest, ground) = match drawn {
        Ok(drawn) => drawn,
        Err(home) => return slider_by_upstream(info, home, range),
    };
    let look = rest.faded_over(ground);
    // Each claim names the home SliderLook::of reads and cites the line
    // that spells it (widgets/slider.rs, SliderLook::of). The hover
    // swatch is the thumb drawn under the pointer, the layer composited over
    // it, the thumb at rest where no rule states one.
    let info = info
        .config("drawn by", DRAWN_BY)
        .color(claim(
            "rail",
            "slider.track(NONE).fill",
            look.track,
            "native-theme-gpui/widgets/slider.rs:257",
        ))
        .color(claim(
            "filled part",
            "slider.active_track(NONE).fill",
            look.fill,
            "native-theme-gpui/widgets/slider.rs:262",
        ))
        .colors(edge_claim(
            "rail line",
            "slider.track(NONE).stroke.color",
            stroke_color_of(&r.slider.track(WidgetState::NONE)),
            stroke_width_of(&r.slider.track(WidgetState::NONE)),
            "native-theme-gpui/widgets/slider.rs:1088",
        ))
        .colors(edge_claim(
            "filled part's line",
            "slider.active_track(NONE).stroke.color",
            stroke_color_of(&r.slider.active_track(WidgetState::NONE)),
            stroke_width_of(&r.slider.active_track(WidgetState::NONE)),
            "native-theme-gpui/widgets/slider.rs:1096",
        ))
        .color(claim(
            "thumb",
            "slider.thumb(NONE).fill",
            look.thumb_color,
            "native-theme-gpui/widgets/slider.rs:268",
        ));
    let info = info.colors(
        if drawn_state_fill(&r.slider.thumb(WidgetState::HOVER)).is_some() {
            stated_claim(
                "hover, slider.thumb(HOVER).fill over the thumb",
                "slider.thumb(HOVER).fill",
                look.hover_thumb,
                "native-theme-gpui/widgets/slider.rs:271",
            )
        } else {
            stated_claim(
                "hover, none stated: the thumb at rest",
                "slider.thumb(NONE).fill",
                look.hover_thumb,
                "native-theme-gpui/widgets/slider.rs:270",
            )
        },
    );
    let info = info
        .config(
            "rail",
            format!(
                "slider.track(NONE).min_size[1]: {}",
                length_text(look.track_height)
            ),
        )
        .config(
            "thumb",
            format!(
                "slider.thumb(NONE).min_size[0]: {}; its centre travels the width less a radius at each end; over the slider.thumb.shadows of its state (native-theme-gpui/widgets/frame.rs, PartFrame)",
                length_text(look.thumb)
            ),
        )
        .config(
            "rail radius",
            if r.slider.track(WidgetState::NONE).stated.contains(PartStated::CORNERS) {
                "slider.track(NONE).corners (native-theme-gpui/widgets/slider.rs, groove)"
            } else {
                "a pill, gpui-component's radius_full (gpui-component/slider.rs, Slider::render): the theme states no slider.track(NONE).corners"
            },
        );
    // The whole slider's least size across its rail, where the theme states
    // one.
    let (axis, side) = if vertical {
        (native_theme::Orientation::Vertical, 0)
    } else {
        (native_theme::Orientation::Horizontal, 1)
    };
    let at = native_theme::StyleQuery::new(WidgetState::NONE).orientation(axis);
    let least = r.slider.container(at).min_size.get(side).copied().flatten();
    let info = match least {
        Some(least) => info.config(
            "least thickness",
            format!(
                "slider.container(NONE).min_size[{side}]: {}px, the whole slider across its rail, the rail and the thumb in its middle",
                px_text(least)
            ),
        ),
        None => info,
    };
    let info = native_thumb_outline(info, r, ground, &rest);
    let info = if vertical {
        info.not_themeable("length", "the caller's height; gpui-component's 120px where none is given (gpui-component/slider.rs, Slider::render): the model states no slider length")
    } else {
        info
    };
    // The focused end thumb draws the ring, and the whole slider the one the
    // theme states for it.
    let thumb = r.slider.thumb(WidgetState::FOCUSED);
    let whole = r.slider.container(WidgetState::FOCUSED);
    let own = |part: &native_theme::PartStyle| part.stated.contains(PartStated::FOCUS);
    let info = if own(&thumb) || !own(&whole) {
        focus_ring(
            info,
            r,
            RingControl::Slider,
            "end thumb",
            &thumb,
            "end thumb",
            RingHomes::SLIDER,
        )
    } else {
        info
    };
    let info = if own(&whole) {
        focus_ring(
            info,
            r,
            RingControl::Slider,
            "whole slider",
            &whole,
            "whole slider",
            RingHomes::SLIDER_CONTAINER,
        )
    } else {
        info
    };
    slider_keys(info, range, Some(r))
}

/// A theme-drawn slider's thumb outline in `info`, as the widget draws it
/// (widgets/slider.rs, `Slider::render`): `ThumbOutline::of` of `r`
/// faded over `ground` with `rest`, the slider's look before its own fade,
/// each colour claimed at the home the outline reads it at, its hovered and
/// focused colours where a rule states them; where the theme states no
/// stroke gpui can draw there, gpui-component's own ring.
#[cfg(feature = "widgets")]
fn native_thumb_outline(
    info: WidgetInfo,
    r: &NtTheme,
    ground: Hsla,
    rest: &SliderLook,
) -> WidgetInfo {
    let read = ThumbOutline::of(r, false);
    let Some(outline) = read.ok().flatten().map(|o| o.faded_over(ground, rest)) else {
        return upstream_thumb_outline(info, read.err().map(|unstated| unstated.home()));
    };
    if outline.width <= gpui::px(0.) {
        return info.config("thumb outline", "none: slider.thumb(NONE).stroke is none or 0 wide, so the thumb draws no outline in any state, gpui-component's ring included");
    }
    let width = Some(f32::from(outline.width));
    let ruled = |state| state_stroke_color_of(&r.slider.thumb(state)).is_some();
    info.colors(edge_claim("thumb outline", "slider.thumb(NONE).stroke.color", outline.rest, width, "native-theme-gpui/widgets/slider.rs:164"))
        .colors(edge_claim("thumb outline, hovered", "slider.thumb(HOVER).stroke.color", outline.hover.filter(|_| ruled(WidgetState::HOVER)), width, "native-theme-gpui/widgets/slider.rs:174"))
        .colors(edge_claim("thumb outline, focused", "slider.thumb(FOCUSED).stroke.color", outline.focus.filter(|_| ruled(WidgetState::FOCUSED)), width, "native-theme-gpui/widgets/slider.rs:178"))
        .config("thumb outline", format!("slider.thumb(NONE).stroke.width, {}, a band inside the thumb (widgets::ThumbOutline): slider.thumb(NONE).stroke.color at rest; slider.thumb(HOVER).stroke.color with the pointer on the thumb, and while it is dragged where the theme states fades for slider.thumb, by which the look then changes, else not while it is dragged, gpui applying no hover style during a drag (gpui/elements/div.rs, Interactivity::compute_style_internal); slider.thumb(FOCUSED).stroke.color on the end thumb while the slider has the focus, from a key or a press on the rail (a press on a thumb gives none: gpui-base/slider.rs, SliderThumb), the pointer's winning; each a rule does not state the rest colour (widgets/slider.rs, thumb)", length_text(outline.width)))
}

/// A theme-drawn slider's thumb outline in `info` where it is
/// gpui-component's own ring: the theme states no stroke gpui can draw at
/// `unstated`, or, where that is `None`, no `slider.thumb(NONE).stroke`.
#[cfg(feature = "widgets")]
pub(crate) fn upstream_thumb_outline(info: WidgetInfo, unstated: Option<&str>) -> WidgetInfo {
    let upstream_ring = "gpui-component's own: a 1px ring of the fill colour at half alpha (gpui-component/slider.rs, Slider::render)";
    info.not_themeable(
        "thumb outline",
        match unstated {
            Some(home) => {
                format!("{upstream_ring}; the theme states no stroke gpui can draw at {home}")
            }
            None => format!("{upstream_ring}; the theme states no slider.thumb(NONE).stroke"),
        },
    )
}

/// A theme-drawn slider's `info` with its keyboard line, a `range` one's
/// or a single thumb's.
#[cfg(feature = "widgets")]
fn slider_keys(info: WidgetInfo, range: bool, r: Option<&NtTheme>) -> WidgetInfo {
    use native_theme::SliderInteraction;
    let keys = match (range, r.and_then(|r| r.slider.interaction)) {
        (true, _) => {
            "Left/Down and Right/Up step the range's end, Home takes it down to the start, End to the maximum; the start stays"
        }
        (false, Some(SliderInteraction::WinUiSlider)) => {
            "Left/Down and Right/Up step it, Home and End go to the ends, Page Up and Page Down do nothing (slider.interaction WinUiSlider)"
        }
        (false, Some(SliderInteraction::NsSlider)) => {
            "Right moves it a twentieth of its range and no less than a step, with Option too, from left to right; from right to left Right, and Left, Down and Up, step it; Page Up and Page Down, End and Home go to the ends (slider.interaction NsSlider)"
        }
        (false, Some(SliderInteraction::GtkScale)) => {
            "Left/Down/- and Right/Up/+ step it, with Control ten steps, Page Up and Page Down ten, with Control to the left and to the right, Home and End go to the ends (slider.interaction GtkScale)"
        }
        (false, _) => "Left/Down and Right/Up step it, Home and End go to the ends",
    };
    let info = info.instance("keyboard", keys);
    if r.is_some_and(|r| r.button.takes_tab == Some(false)) {
        info.instance("Tab", TAB_PASSES)
    } else {
        info
    }
}

/// What a control says that Tab does not reach.
#[cfg(feature = "widgets")]
const TAB_PASSES: &str = "passes it by: button.takes_tab false";

/// The keys of a theme-drawn `widgets::RadioGroup` under the theme `r`.
#[cfg(feature = "widgets")]
fn radio_keys(r: &NtTheme) -> &'static str {
    if r.button.takes_tab == Some(false) {
        return "Tab passes the group by (button.takes_tab false); in it the arrow keys move the focus and the selection to the next or previous enabled radio (native-theme-gpui/widgets/checkbox.rs, RadioGroup)";
    }
    match r.button.interaction {
        Some(native_theme::ButtonInteraction::WinUiButton) => {
            "the group is one Tab stop; Down and Up move the focus and the selection to the next or previous enabled radio, stopping at the ends, Right and Left to the one that lies there, with Control the focus alone (button.interaction WinUiButton; native-theme-gpui/widgets/checkbox.rs, RadioGroup)"
        }
        _ => {
            "the group is one Tab stop, and the arrow keys move the focus and the selection to the next or previous enabled radio (gpui-base/radio_group.rs, RadioGroup)"
        }
    }
}

pub fn rating(t: &Theme, value: usize, disabled: bool) -> WidgetInfo {
    let info = WidgetInfo::new("Rating").not_themeable(
        "own icons",
        super::own_icons("Star, and StarFill for a star at or below the value (rating.rs, Rating)"),
    );
    let info = if disabled {
        info.variant("disabled")
    } else {
        info
    };
    // Rating colours only a filled or hovered star
    // (gpui-component/rating.rs:271-273), so an empty one takes the colour
    // the showcase sets on its window; a disabled Rating is drawn at half
    // opacity, its stars with it.
    let info = if disabled {
        info.color(claim(
            "active star, at 50%",
            "yellow",
            t.yellow.opacity(0.5),
            "gpui-component/rating.rs:198",
        ))
        .color(claim(
            "inactive star, inherited, at 50%",
            "foreground",
            t.foreground.opacity(0.5),
            "showcase",
        ))
    } else {
        info.color(claim(
            "active star",
            "yellow",
            t.yellow,
            "gpui-component/rating.rs:198",
        ))
        .color(claim(
            "inactive star, inherited",
            "foreground",
            t.foreground,
            "showcase",
        ))
    };
    let info = info
        .not_themeable("active colour", "cx.theme().yellow unless Rating::color overrides it (rating.rs, Rating::render active_color)")
        .not_themeable("inactive colour", "none of its own: Rating colours only a filled or hovered star, so an empty one takes the window's text colour (rating.rs, Rating::render)");
    let info = if disabled {
        info.not_themeable("hover preview", "none: a disabled Rating gives its stars no pointer handlers, so it neither previews a value nor takes a click (rating.rs, Rating::render)")
    } else {
        info.not_themeable(
            "hover preview",
            "upstream keeps its own hovered value (rating.rs, RaitingState::hovered_value)",
        )
    };
    let info = info.instance("value", format!("{value} of 5 stars"));
    if disabled {
        info
    } else {
        info.color(claim(
            "focus ring, a 2px shadow",
            "ring",
            t.ring,
            "gpui-component/rating.rs:231",
        ))
        .not_themeable("focus look", "the Rating is one Tab stop, the star of the value or the first, and its focused star is rounded at the theme's radius and given a box shadow in ring, spread 2px with no blur and no offset, while the last input was the keyboard (gpui-component/rating.rs, Rating::render, focus_visible); whatever Theme::focus_ring says, and no part's ring reaches it")
        .instance("click", "a star above the value sets it there, and one at or below it clears down to the star before (rating.rs, Rating::render); the showcase keeps the value")
    }
}

/// An `OtpInput`.
pub fn otp_input(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("OtpInput")
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/input/otp_input.rs:122",
        ))
        .color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/input/otp_input.rs:126",
        ))
        .color(input_background(t))
        .color(claim(
            "digit",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:214",
        ))
        .color(claim(
            "caret",
            "caret",
            t.caret,
            "gpui-component/input/otp_input.rs:163",
        ))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("fill", "input_background(), as an Input's, and the digits take the Input's foreground. The secondary_foreground and muted_foreground the panel had named colour a masked asterisk, and this OtpState is not masked (input/otp_input.rs, OtpInput)")
        .instance("digit count", "configurable")
        .instance("groups", "2")
}

/// `info` with the colours of the closed field a `widgets::DropDown` and a
/// `widgets::DateField` draw under `r`: its frame, label and arrow.
#[cfg(feature = "widgets")]
fn drop_down_field(info: WidgetInfo, r: &NtTheme) -> WidgetInfo {
    let width = stroke_width_of(&r.combo_box.field(WidgetState::NONE));
    info.colors(stated_claim(
        "fill",
        "combo_box.field(NONE).fill",
        fill_of(
            &r.combo_box.field(WidgetState::NONE),
            "combo_box.field(NONE).fill",
        ),
        "showcase",
    ))
    .colors(edge_claim(
        "edge",
        "combo_box.field(NONE).stroke.color",
        stroke_color_of(&r.combo_box.field(WidgetState::NONE)),
        width,
        "showcase",
    ))
    .colors(edge_claim(
        "hovered edge",
        "combo_box.field(HOVER).stroke.color",
        state_stroke_color_of(&r.combo_box.field(WidgetState::HOVER)),
        width,
        "showcase",
    ))
    .colors(edge_claim(
        "open edge",
        "combo_box.field(OPEN).stroke.color",
        state_stroke_color_of(&r.combo_box.field(WidgetState::OPEN)),
        width,
        "showcase",
    ))
    .colors(stated_claim(
        "text",
        "combo_box.label(NONE).color",
        text_color_of(&r.combo_box.label(WidgetState::NONE)),
        "showcase",
    ))
    .colors(stated_claim(
        "arrow",
        "combo_box.chevron(NONE).color",
        icon_color_of(&r.combo_box.chevron(WidgetState::NONE)),
        "showcase",
    ))
    .colors(stated_claim(
        "focused arrow",
        "combo_box.chevron(FOCUSED).color",
        state_icon_color_of(&r.combo_box.chevron(WidgetState::FOCUSED)),
        "showcase",
    ))
}

/// What `widgets::DropDown` draws under `r` (`demo::select` and the theme
/// settings' drop-downs): the field, its label and arrow, the open list's
/// panel and rows; the home `DropDownLook::of` names where the trigger is
/// drawn in gpui-component's look instead.
#[cfg(feature = "widgets")]
pub fn drop_down(r: &NtTheme) -> native_theme_gpui::Mapped<WidgetInfo> {
    let (info, home) = drop_down_closed(r)?;
    // The rows are drawn from `combo_box.item`, and counted, where the theme
    // states anything on it in a row's states, else as a list's rows
    // (native-theme-gpui/widgets/drop_down.rs, DropRow, panel).
    let own_rows = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::SELECTED,
    ]
    .into_iter()
    .any(|s| !r.combo_box.item(s).stated.is_empty());
    let most_rows = r.combo_box.max_rows.filter(|_| own_rows);
    let at_most = match most_rows {
        Some(rows) => format!("at most {rows} of them (combo_box.max_rows)"),
        None => "as many of them as its height holds".to_string(),
    };
    let info = info.config("open list", format!("{home}, touching the field and as wide as it less the part's side margins, its rows from combo_box.item where stated with combo_box.row_padding, {at_most}, the pointer moving the current row, an icon before a row's text where the application gives one (DropDown::row_icon), none here; gpui-component's List inside it, its own search field where searchable (native-theme-gpui/widgets/drop_down.rs, panel)"));
    let info = info
        .config("open list's height", match r.combo_box.list(WidgetState::NONE).max_size[1] {
            Some(most) => format!(
                "at most combo_box.list(NONE).max_size[1], {}px, its padding included{}",
                px_text(most),
                if most_rows.is_some() {
                    ", and never more than the rows combo_box.max_rows names"
                } else {
                    ""
                }
            ),
            None => "by its rows: the theme states no combo_box.list(NONE).max_size[1]".to_string(),
        })
        .config("chosen row's mark", match r.combo_box.item_check_placement {
            Some(native_theme::RowCheckPlacement::Leading { inset, room }) => format!("marks.check at combo_box.item_check, its square {}px inside the item's box, in a room of {}px before every row's text: combo_box.item_check_placement", px_text(inset), px_text(room)),
            Some(_) => "marks.check at combo_box.item_check, its square ending at the row's trailing padding: combo_box.item_check_placement".to_string(),
            None => "none: the theme states no combo_box.item_check_placement, and only a list of several chosen values marks its rows".to_string(),
        });
    Ok(if own_rows {
        let info = info.colors(stated_claim(
            "current row",
            "combo_box.item(SELECTED).fill",
            fill_of(
                &r.combo_box.item(WidgetState::SELECTED),
                "combo_box.item(SELECTED).fill",
            ),
            "showcase",
        ));
        if r.combo_box.item_label(WidgetState::NONE).stated.is_empty() {
            info.colors(stated_claim(
                "row text",
                "list.item_label(NONE).color",
                text_color_of(&r.list.item_label(WidgetState::NONE)),
                "showcase",
            ))
        } else {
            info.colors(stated_claim(
                "row text",
                "combo_box.item_label(NONE).color",
                text_color_of(&r.combo_box.item_label(WidgetState::NONE)),
                "showcase",
            ))
        }
    } else {
        info.config("rows", "the theme states nothing on combo_box.item, so the rows are a list's, widgets::ListRow, rounded by the theme's radius less 4px, gpui-component's own row's, where list.highlight(SELECTED) states no corners (native-theme-gpui/widgets/drop_down.rs, DropRow)")
    })
}

/// What [`drop_down`] tells but for the rows, and the open list's home.
#[cfg(feature = "widgets")]
fn drop_down_closed(r: &NtTheme) -> native_theme_gpui::Mapped<(WidgetInfo, &'static str)> {
    native_theme_gpui::widgets::DropDownLook::of(r, WidgetState::NONE)?;
    let home = if r.combo_box.list(WidgetState::NONE).stated.is_empty() {
        "popover.panel"
    } else {
        "combo_box.list"
    };
    let info = drop_down_field(WidgetInfo::new("DropDown"), r)
        .config("drawn by", "native_theme_gpui::widgets::DropDown over a DropDownState: the trigger a frame of combo_box.field at rest, hovered, pressed, open, focused or disabled, the label in combo_box.label's font and colour, the arrow marks.arrow at combo_box.chevron's size and stroke in its own column combo_box.arrow_area_width wide at the line's inner edge, turning with the focus (FOCUSED except HOVER), the ring the field's (native-theme-gpui/widgets/drop_down.rs, themed); given no width, as wide as the field's leading line and padding, the widest text, a row's or the placeholder's, 7 times the advance of x without rows, and combo_box.text_end_room, measured again only when the rows, the placeholder or the font change; each text by the advance gpui lays it out at, where QComboBox widens each glyph's box to whole pixels (native-theme-gpui/widgets/drop_down.rs, DropDownState::sized)")
        .config("keys", match r.combo_box.interaction {
            Some(ComboBoxInteraction::QComboBox) => "QComboBox's: closed, Up, Down, Page Up, Page Down, Home, End and a letter choose without opening, Space, Alt+Down and F4 open, Enter is the parent's; open, Up, Down, Home and End move the current row, Enter chooses, Escape closes (native-theme-gpui/widgets/drop_down.rs, DropDownState::key)",
            Some(ComboBoxInteraction::GtkDropDown) => "GtkDropDown's: closed, Space and Enter open, Up and Down move the focus to the next control; open, the first row is the current one, the moving keys and Space put the check mark on a row, Tab goes through the rows alone, Enter chooses the marked row or the one the pointer was on last, Escape closes (gnome-rows.md GN-28, GN-86.1 to GN-86.4; native-theme-gpui/widgets/drop_down.rs, DropDown)",
            Some(ComboBoxInteraction::NsPopUpButton) => "NSPopUpButton's: closed, Space, Down and Alt+Down open and a letter does nothing; open, Down stops at the last row, a letter goes to the first row that begins with it, Escape closes (macos-rows.md F2I-5.1, F2I-11.1, F2I-11.2; native-theme-gpui/widgets/drop_down.rs, DropDown)",
            Some(ComboBoxInteraction::WinUiComboBox) => "ComboBox's: closed, Up, Down, Home, End, letters and the wheel with the focus choose without opening, Space, Enter, F4, Alt+Up and Alt+Down open; open, the moving keys move, Enter and Space choose, letters choose at once, F4, Alt+Up, Alt+Down and Tab close and choose nothing, Control with Enter or Space on the chosen row clears the choice and closes nothing, Escape brings the old choice back (windows.md E56, E57, E59 to E61, E103, E105, E124; native-theme-gpui/widgets/drop_down.rs, DropDown)",
            _ => "the theme states no combo_box.interaction: closed, Space and Enter open; open, the keys are gpui-component's List's (native-theme-gpui/widgets/drop_down.rs, DropDown)",
        })
        .config("after a click on a row", super::chrome::lingers(r));
    let info = if home == "combo_box.list" {
        info.colors(stated_claim(
            "list fill",
            "combo_box.list(NONE).fill",
            fill_of(
                &r.combo_box.list(WidgetState::NONE),
                "combo_box.list(NONE).fill",
            ),
            "showcase",
        ))
    } else {
        info.colors(stated_claim(
            "list fill",
            "popover.panel.fill",
            fill_of(&r.popover.panel, "popover.panel.fill"),
            "showcase",
        ))
    };
    let info = no_edge(
        info,
        &r.combo_box.field(WidgetState::NONE),
        "combo_box.field",
    );
    let list = r.combo_box.list(WidgetState::NONE);
    let panel = if home == "combo_box.list" {
        &list
    } else {
        &r.popover.panel
    };
    let info = super::unstated_shadow(info, panel, home, "the list's popover_shadow, two layers");
    Ok((info, home))
}

/// `info` of the connector's drop-down built searchable, with
/// `highlight_matches(true)`: the match on `native`'s
/// `colors.find_highlight`, or unmarked.
#[cfg(feature = "widgets")]
pub fn drop_down_match(info: WidgetInfo, native: Option<&NtTheme>) -> WidgetInfo {
    let info = info
        .variant("searchable, highlight_matches(true)")
        .instance("highlight", "typed into its search field, the query filters the rows, and each case-insensitive match in a row's text is set on a fill, the letters keeping the row's own colour (native-theme-gpui/widgets/drop_down.rs, match_highlighted)");
    match native.filter(|r| r.colors.find_highlight.is_some()) {
        Some(r) => info.colors(stated_claim(
            "match fill",
            "colors.find_highlight",
            r.colors.find_highlight.map(stated),
            "showcase",
        )),
        None => info.not_themeable(
            "match fill",
            "none: no native theme is installed, or it states no colors.find_highlight, so a match is not marked (native-theme-gpui/widgets/drop_down.rs, match_highlighted)",
        ),
    }
}

/// What `widgets::ColorField` draws under `native`: a drop-down whose rows
/// and field show a colour (KDE's `KColorCombo`).
#[cfg(feature = "widgets")]
pub fn color_field(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let stated = native
        .filter(|r| r.combo_box.swatch.is_some())
        .and_then(|r| Some(color_rows(drop_down_closed(r).ok()?.0, r)));
    let info = match stated {
        Some(info) => info,
        None => select(t, native).not_themeable("swatch", "none stated: the theme states no combo_box.swatch, so the box fills its room with no inset and no rounding, in a drop-down's rows"),
    };
    info.variant("ColorField")
        .config("drawn by", "native_theme_gpui::widgets::ColorField, a DropDown over ColorChoice rows: the field shows the chosen colour as a box inset by combo_box.swatch.field_inset, each row its colour as a box the line high, rounded at combo_box.swatch.radius, the row inset by combo_box.swatch.row_inset on every side (native-theme-gpui/widgets/drop_down.rs, colour_box in the field; ColorChoice::render in a row, with colour_box where no swatch is stated)")
        .instance("colours", "sample data of this showcase: gpui's named red, yellow, green, blue, black and white (demo::color_field_choices)")
        .instance("custom row", "the first, ColorChoice::custom: choosing it gives the field the colour of the ColorPicker on this page, as an application would its own picker's (demo::color_field)")
}

/// `info` with the rows a colour field's list draws under `r`, which states
/// `combo_box.swatch`: a list's, not a drop-down's.
#[cfg(feature = "widgets")]
fn color_rows(info: WidgetInfo, r: &NtTheme) -> WidgetInfo {
    info.config("rows", "a list's, at most combo_box.swatch.max_rows of them: list.highlight laid combo_box.swatch.highlight_margin inside the row under the colour's box, on the current row, and on the pointer's where a key moved that away; the custom row's text at combo_box.swatch.row_inset and text_inset from the row's left and top, over its colour black or white as combo_box.swatch.text_on says (native-theme-gpui/widgets/drop_down.rs, DropRow::coloured)")
        .colors(stated_claim(
            "current row",
            "list.highlight(SELECTED).fill",
            fill_of(
                &r.list.highlight(WidgetState::SELECTED),
                "list.highlight(SELECTED).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "pointer's row",
            "list.highlight(HOVER).fill",
            fill_of(
                &r.list.highlight(WidgetState::HOVER),
                "list.highlight(HOVER).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "row text",
            "list.item_label(NONE).color",
            text_color_of(&r.list.item_label(WidgetState::NONE)),
            "showcase",
        ))
}

/// What `widgets::EditableDropDown` draws under `native`: an editable combo
/// box, the field gpui-component's `Input` in the theme's input frame with
/// the drop-down's arrow column and open list.
#[cfg(feature = "widgets")]
pub fn editable_select(native: Option<&NtTheme>) -> WidgetInfo {
    let info = WidgetInfo::new("EditableDropDown")
        .config("drawn by", "native_theme_gpui::widgets::EditableDropDown: gpui-component's Input drawn as a TextField (input.field's frame and ring, its corners combo_box.edit_field's where stated, else combo_box.field's, the editor's letters), with the arrow in its own column combo_box.arrow_area_width wide, combo_box.edit_arrow_inset from the trailing edge where stated, else, without a column, inside the trailing padding of a plain drop-down's field, as large as combo_box.chevron where edit_chevron states no size, on combo_box.edit_arrow_button's box at the field's end where stated, a ring of its own where combo_box.edit_arrow_focus is, and the open list of a DropDown below it (native-theme-gpui/widgets/drop_down.rs, EditableDropDown)")
        .config("keys", match native.and_then(|r| r.combo_box.interaction) {
            Some(ComboBoxInteraction::QComboBox) => "the editor's own, and QComboBox's while closed: Up and Down choose the next row, Alt+Down and F4 open the list (native-theme-gpui/widgets/drop_down.rs, DropDownState::edit_key)",
            Some(ComboBoxInteraction::NsPopUpButton) => "the editor's own, and NSComboBox's while closed: Down opens the list, and Alt+Down does not (macos-rows.md F2I-5.2; native-theme-gpui/widgets/drop_down.rs, EditableDropDown)",
            Some(ComboBoxInteraction::WinUiComboBox) => "the editor's own, the typed text, not a pasted or an undone one, completed by the first row that begins with it, and ComboBox's: Up, Down, Alt+Up, Alt+Down and F4 open the list, the moving keys write their row, Enter, Tab and F4 take the text, Escape brings the old one back; the wheel with the focus chooses without opening; the arrow opens and closes the list at its release, the text focused and selected (windows.md E58, E104, E106, E122, E123, W-127; native-theme-gpui/widgets/drop_down.rs, EditableDropDown)",
            Some(ComboBoxInteraction::GtkDropDown) => "the editor's own; Alt+Down opens the list, Up and Down take the word before or after, Page Up and Page Down the first and the last, on the arrow Home and End too; a typed text is no word's; the arrow, the Tab stop after the text, takes the focus at its press and opens the list at its release, and by Space and Enter; the first row is the current one, which Enter chooses; a press takes a row, and one beside the list closes it; as the list closes the text has the focus, all of it selected (gnome-rows.md GN-92.22 to GN-92.35; native-theme-gpui/widgets/drop_down.rs, EditableDropDown)",
            _ => "the editor's own; the arrow opens the list (native-theme-gpui/widgets/drop_down.rs, EditableDropDown)",
        })
        .instance("rows", "the Inputs page's searchable rows; choosing one sets the text");
    // The arrow takes `combo_box.edit_chevron`'s colour, else a plain
    // drop-down's arrow's (native-theme-gpui/widgets/drop_down.rs,
    // edit_arrow).
    let own =
        native.filter(|r| icon_color_of(&r.combo_box.edit_chevron(WidgetState::NONE)).is_some());
    let plain = native.filter(|r| icon_color_of(&r.combo_box.chevron(WidgetState::NONE)).is_some());
    match (own, plain) {
        (Some(r), _) => info.colors(stated_claim(
            "arrow",
            "combo_box.edit_chevron(NONE).color",
            icon_color_of(&r.combo_box.edit_chevron(WidgetState::NONE)),
            "showcase",
        )),
        (None, Some(r)) => info.colors(stated_claim(
            "arrow, a drop-down's",
            "combo_box.chevron(NONE).color",
            icon_color_of(&r.combo_box.chevron(WidgetState::NONE)),
            "showcase",
        )),
        (None, None) => info.not_themeable(
            "arrow",
            "gpui-component's muted_foreground: no native theme is installed, or it states a colour of neither combo_box.edit_chevron nor combo_box.chevron (native-theme-gpui/widgets/drop_down.rs, edit_arrow)",
        ),
    }
}

/// A `Select`. Its geometry line is recorded where `demo::select` applies
/// the builder.
pub fn select(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    // The connector's drop-down draws gpui-component's look where the theme
    // does not state its own (native-theme-gpui/widgets/drop_down.rs,
    // fallback).
    #[cfg(feature = "widgets")]
    let (info, native) = match native.map(drop_down) {
        Some(Ok(info)) => return info,
        Some(Err(unmapped)) => (
            unstated_combo_fill(
                WidgetInfo::new("Select"),
                t,
                false,
                unmapped.home(),
                "which widgets::DropDown needs to draw the trigger in the theme's look; it draws upstream's",
            ),
            None::<&NtTheme>,
        ),
        None => (
            upstream_combo_fill(WidgetInfo::new("Select"), t, false),
            None,
        ),
    };
    #[cfg(not(feature = "widgets"))]
    let info = combo_fill(WidgetInfo::new("Select"), t, native, false);
    // The trigger sets text_color(foreground) and then refines its style
    // (gpui-component/select.rs, SelectState::render), so geometry::select's
    // combo_box.label(NONE) colour wins where it applies.
    let refined = native.filter(|r| native_theme_gpui::geometry::select(r).is_ok());
    let info = match refined {
        Some(_) => info.instance("trigger text", "combo_box.label(NONE).color, which geometry::select letters the trigger in over upstream's foreground: the trigger sets its text colour and then refines its style (gpui-component/select.rs, SelectState::render)"),
        None => info.color(claim(
            "upstream trigger text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:214",
        )),
    };
    info.color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/select.rs:687",
        ))
        .color(claim(
            "placeholder",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/select.rs:579",
        ))
        .instance("open", "opens scrolled to its chosen row: on each opening the open list puts the chosen item in view before it lays itself out (gpui-component/select.rs, SelectState::set_open and SelectState::render; list/list.rs, ListState::scroll_to_selected_item)")
        .not_themeable("caret", "its colour is themed -- upstream paints it with muted_foreground (select.rs, Caret) -- and its size is not: Caret maps Size::Size into the same arm as Medium (gpui-component/select.rs, Caret::render), so combo_box.chevron(NONE).size has no route at all, not even through the Size::Size escape hatch a DataTable row accepts. Tier U for the size")
        .not_themeable("own icons", super::own_icons("the caret's ChevronDown (select.rs, Caret), and in its open list Check beside the chosen row (searchable_list/item.rs, SearchableListItemElement) and Inbox while the list is empty (gpui-component/select.rs, SelectState::new)"))
}

/// `info` of a `Select` built searchable, with `highlight_matches(true)`:
/// the colour its rows draw a match in, where it comes from, and, where
/// `native` (a native theme is installed), the limit of that colour.
#[cfg(not(feature = "widgets"))]
pub fn match_highlight(info: WidgetInfo, t: &Theme, native: bool) -> WidgetInfo {
    let info = info
        .variant("searchable, highlight_matches(true)")
        .color(claim(
            "match",
            "list_highlight_foreground",
            t.list_highlight_foreground,
            "gpui-component/label.rs:281",
        ))
        .instance("highlight", "typed into its search field, the query filters the rows, and each row's text that matches it, case-insensitively, is drawn in list_highlight_foreground; the rest of the row keeps the row's own colour (gpui-component/label.rs, highlight_matches; searchable_list/delegate.rs, render_highlighted)")
        .not_themeable("search field", "at the top of its open list, with a rule in border under it: gpui-component's own Input without its frame, led by a Search icon in muted_foreground, gpui-component's own whichever icon theme is chosen, and cleanable (gpui-component/list/list.rs:1514-1534, query_input)");
    if native {
        info.config("match colour", "list_highlight_foreground, which the connector fills with the window's text colour, colors.window.foreground: the model states no colour for a match (native-theme-gpui/mapping.rs, slice_colors; native-theme-gpui/colors.rs, assign_list_table_slice). So the match reads as the rest of the row at rest only: a hovered row and the selected row alike are lettered accent_foreground, which the connector fills with menu.item_label(HOVER).color (native-theme-gpui/mapping.rs, widget_colors; native-theme-gpui/colors.rs, assign_core; gpui-component/searchable_list/item.rs, SearchableListItemElement), and on both the match stands out in the resting colour")
            .not_themeable("match limit", "no one colour reads in all three row states on every preset: this one is the resting row's own text colour, which reads there, and nothing says it reads on the selected row's fill too, so there a match can be hard to see. Upstream's highlight replaces the row's text colour with the one colour; SearchableListItem::render_highlighted is the way to draw a match that keeps the row's text colour")
    } else {
        info.not_themeable("match colour", "list_highlight_foreground, gpui-component's own: no native theme is installed, so its built-in theme's, blue-600 in light mode and blue-400 in dark (gpui-component/theme/default-theme.json), where a theme that states none falls back to its blue (gpui-component/theme/schema.rs, apply_config)")
    }
}

/// A drop-down trigger's fill and edge: under a 0.8.0 theme `native` that
/// states the trigger's look (`demo::combo_look`),
/// `combo_box.field(NONE).fill`, `geometry::combo_box_fill`'s, which the
/// showcase paints under the trigger (`demo::combo_surface`), and
/// `combo_box.field(NONE).stroke.color`, which the showcase refines the
/// trigger with over upstream's (`demo::combo_fill`); upstream's
/// `input_background()` and `input` otherwise, the edge read by a
/// `Combobox` where `combobox`, by a `Select` where not.
pub fn combo_fill(
    info: WidgetInfo,
    t: &Theme,
    native: Option<&NtTheme>,
    combobox: bool,
) -> WidgetInfo {
    let look = native.map(|r| (r, crate::demo::combo_look(r)));
    match look {
        Some((r, Ok(_))) => {
            let width = stroke_width_of(&r.combo_box.field(WidgetState::NONE));
            let info = info
                .colors(stated_claim(
                    "trigger fill",
                    "combo_box.field(NONE).fill",
                    fill_of(
                        &r.combo_box.field(WidgetState::NONE),
                        "combo_box.field(NONE).fill",
                    ),
                    "showcase",
                ))
                .colors(edge_claim(
                    "trigger border",
                    "combo_box.field(NONE).stroke.color",
                    stroke_color_of(&r.combo_box.field(WidgetState::NONE)),
                    width,
                    "showcase",
                ))
                .colors(stated_claim(
                    "hover layer, over the fill",
                    "combo_box.field(HOVER).fill",
                    state_fill_of(
                        &r.combo_box.field(WidgetState::HOVER),
                        "combo_box.field(HOVER).fill",
                    ),
                    "showcase",
                ))
                .colors(edge_claim(
                    "hovered edge, in place of the trigger's",
                    "combo_box.field(HOVER).stroke.color",
                    state_stroke_color_of(&r.combo_box.field(WidgetState::HOVER)),
                    width,
                    "showcase",
                ))
                .geometry("combo_box_fill");
            let info = match super::state_stroke_unmapped(
                &r.combo_box.field(WidgetState::HOVER),
                "combo_box.field(HOVER).stroke",
                "hover",
                "the trigger keeps combo_box.field(NONE)'s edge under the pointer (demo::ComboLook::hover_edges)",
            ) {
                Some(text) => info.config("hovered edge", text),
                None => info,
            };
            info.config("fill", "geometry::combo_box_fill's combo_box.field(NONE).fill, and combo_box.field(HOVER).fill over it under the pointer where a rule states it, which the showcase paints on the element under the trigger and leaves the trigger without a fill: upstream's trigger sets no hover and is not an InteractiveElement (gpui-component/select.rs, Select::render; gpui-component/combobox.rs, Combobox::render); the trigger's edge is combo_box.field(NONE)'s stroke, none where it is 0 wide, over the input edge it paints first, which the showcase sets: geometry::select and geometry::combobox carry no edge colour, since the trigger of a Select or Combobox built with appearance(false) keeps a transparent edge the refinement would colour (gpui-component/select.rs, Select::render; gpui-component/combobox.rs, Combobox::render); and, where a rule states it, combo_box.field(HOVER).stroke.color in place of that edge under the pointer, none where the rule states no stroke, for the same reason: the showcase then draws the edge on an element under the trigger, combo_box.field(NONE)'s at rest, and leaves the trigger's own transparent, so the focused trigger's ring edge stays over it")
        }
        Some((_, Err(home))) => unstated_combo_fill(
            info,
            t,
            combobox,
            home,
            "which the trigger's fill and edge the showcase draws need; the trigger keeps upstream's",
        ),
        None => upstream_combo_fill(info, t, combobox),
    }
}

/// A drop-down whose installed 0.8.0 theme leaves `home` without a value
/// gpui can take, which the trigger's own look needs (`demo::combo_look` for
/// gpui-component's own, `widgets::DropDownLook::of` for the theme-drawn
/// one): the trigger keeps upstream's fill and edge, and says at which home,
/// and by `drawn` who needs it.
pub(crate) fn unstated_combo_fill(
    info: WidgetInfo,
    t: &Theme,
    combobox: bool,
    home: &str,
    drawn: &str,
) -> WidgetInfo {
    upstream_combo_fill(info, t, combobox).config(
        "surface",
        format!("none: the theme states no value gpui can take at {home}, {drawn}"),
    )
}

/// A drop-down trigger that keeps upstream's fill and edge: `combo_fill`'s
/// without a theme that states its look, and the connector's drop-down's
/// where it draws gpui-component's look.
pub(crate) fn upstream_combo_fill(info: WidgetInfo, t: &Theme, combobox: bool) -> WidgetInfo {
    info.color(input_background(t))
            .color(if combobox {
                claim(
                    "trigger border",
                    "input",
                    t.input,
                    "gpui-component/combobox.rs:1095",
                )
            } else {
                claim(
                    "trigger border",
                    "input",
                    t.input,
                    "gpui-component/select.rs:679",
                )
            })
            .not_themeable("fill", "input_background(), as an Input's: the window background in light mode, and input mixed toward transparent in dark -- one accessor, two sources (theme/mod.rs, input_background)")
}

/// A `ColorPicker`.
pub fn color_picker(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("ColorPicker")
        .color(claim(
            "popover",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        ))
        .color(claim(
            "featured red",
            "red",
            t.red,
            "gpui-component/color_picker.rs:223",
        ))
        .color(claim(
            "featured red light",
            "red_light",
            t.red_light,
            "gpui-component/color_picker.rs:224",
        ))
        .color(claim(
            "featured blue",
            "blue",
            t.blue,
            "gpui-component/color_picker.rs:225",
        ))
        .color(claim(
            "featured blue light",
            "blue_light",
            t.blue_light,
            "gpui-component/color_picker.rs:226",
        ))
        .color(claim(
            "featured green",
            "green",
            t.green,
            "gpui-component/color_picker.rs:227",
        ))
        .color(claim(
            "featured green light",
            "green_light",
            t.green_light,
            "gpui-component/color_picker.rs:228",
        ))
        .color(claim(
            "featured yellow",
            "yellow",
            t.yellow,
            "gpui-component/color_picker.rs:229",
        ))
        .color(claim(
            "featured yellow light",
            "yellow_light",
            t.yellow_light,
            "gpui-component/color_picker.rs:230",
        ))
        .color(claim(
            "featured cyan",
            "cyan",
            t.cyan,
            "gpui-component/color_picker.rs:231",
        ))
        .color(claim(
            "featured cyan light",
            "cyan_light",
            t.cyan_light,
            "gpui-component/color_picker.rs:232",
        ))
        .color(claim(
            "featured magenta",
            "magenta",
            t.magenta,
            "gpui-component/color_picker.rs:233",
        ))
        .color(claim(
            "featured magenta light",
            "magenta_light",
            t.magenta_light,
            "gpui-component/color_picker.rs:234",
        ))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("swatch", "the picked colour itself, edged with it darkened by 30%: background and input frame only an empty swatch, and this one starts with a value (color_picker.rs, ColorPickerButton)")
        .not_themeable("palette grid", "the rows under the featured swatches are gpui-component's own colour scales, not the platform's (color_picker.rs, color_palettes)")
        .not_themeable("swatch focus", "each swatch of the open palette takes a Tab stop and shows no focus look: gpui-base's ColorSwatch tracks focus with a tab stop by default, and gpui-component builds the palette's swatches with no focus style, which the caller cannot reach (gpui-base/color_picker.rs, RenderOnce for ColorSwatch; gpui-component/color_picker.rs, ColorPicker::render_item)")
}

/// A `ColorSelect`, empty until a colour is `picked`.
pub fn color_select(t: &Theme, picked: bool) -> WidgetInfo {
    let info = WidgetInfo::new("ColorSelect")
        .color(input_background(t))
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/color_picker.rs:954",
        ))
        .color(claim(
            "caret",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/color_picker.rs:993",
        ))
        .color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/color_picker.rs:959",
        ));
    let info = if t.focus_ring {
        info.color(claim(
            "focus ring, ring at 50% alpha",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/styled.rs:417",
        ))
    } else {
        info.config("focus ring", NO_BAND)
    };
    let info = if picked {
        info.color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:214",
        ))
        .instance("swatch", "the picked colour, edged in it darkened by 30% (color_picker.rs, ColorPickerButton::render_field)")
    } else {
        info.color(claim(
            "placeholder",
            "muted_foreground",
            t.muted_foreground,
            "gpui-component/color_picker.rs:987",
        ))
        .color(claim(
            "swatch edge",
            "input",
            t.input,
            "gpui-component/color_picker.rs:967",
        ))
    };
    info.not_themeable("frame", "the field is an inner element that sets its own height, padding and text size from the Input ladder (color_picker.rs, ColorPickerButton::render_field); a refinement lands on the outer wrapper and reaches only its width, so no geometry builder is applied")
        .not_themeable("own icons", super::own_icons("the caret's ChevronDown (select.rs, Caret)"))
}

/// A `SpeechWaveform` of `kind` over the showcase's synthetic input.
pub fn speech_waveform(t: &Theme, kind: WaveformKind) -> WidgetInfo {
    let info = WidgetInfo::new("SpeechWaveform")
        .instance("signal", "the showcase's own synthetic level envelope (speech.rs), no microphone; nothing is recognised");
    match kind {
        WaveformKind::Bars => info
            .variant("bars")
            .color(claim(
                "bars, capturing",
                "primary",
                t.primary,
                "gpui-component/speech/waveform.rs:137",
            ))
            .color(claim(
                "bars, idle",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/speech/waveform.rs:139",
            ))
            .not_themeable("size", "96px wide and 12 / 16 / 20 / 24px tall per Size, literals (speech/waveform.rs, DEFAULT_WIDTH and SpeechWaveform::height)")
            .not_themeable("motion", "one bar per 80ms of audio, scrolling while capturing; the bars stand still under reduced motion (speech/level.rs, LEVEL_INTERVAL; speech/waveform.rs, SpeechWaveform::render)"),
        WaveformKind::Liquid => info
            .variant("liquid")
            .color(claim(
                "surface, capturing",
                "primary",
                t.primary,
                "gpui-component/speech/waveform.rs:137",
            ))
            .color(claim(
                "surface, idle",
                "muted_foreground",
                t.muted_foreground,
                "gpui-component/speech/waveform.rs:139",
            ))
            .color(claim(
                "water at the crest, capturing, at 16%",
                "primary",
                t.primary.opacity(0.16),
                "gpui-component/speech/waveform.rs:137",
            ))
            .color(claim(
                "water at the crest, idle, at 16%",
                "muted_foreground",
                t.muted_foreground.opacity(0.16),
                "gpui-component/speech/waveform.rs:139",
            ))
            .not_themeable("size", "20px tall at the default Size, a literal, and as wide as its row, the showcase's w_full in place of upstream's 96px (gpui-component/speech/waveform.rs, SpeechWaveform::height and DEFAULT_WIDTH)")
            .not_themeable("surface", "a ribbon a tenth of the height thick in the middle, at least 2px, thinning to a quarter of that at its ends; crests reach 0.42 of the height, flattened by tanh at 1.4; the water fades from 16% at the crest to clear at the bottom (gpui-component/speech/waveform.rs:192-204, liquid; :26, CREST_RATIO; :30, CREST_SOFTNESS; :33, LINE_TAPER; :41, WATER_OPACITY): literals")
            .not_themeable("motion", "while capturing the surface is advanced every frame and the window redraws; under reduced motion it holds a ripple that grows with the level (gpui-component/speech/waveform.rs:132-135, :199-201, :209-217)"),
    }
}

/// The Inputs page's `SpeechButton`, over the page's synthetic input, which
/// is `capturing` or not.
pub fn speech_button(t: &Theme, capturing: bool) -> WidgetInfo {
    let info = WidgetInfo::new("SpeechButton");
    let info = if capturing {
        info.variant("capturing")
            .color(claim(
                "selected bg",
                "secondary_active",
                t.secondary_active,
                "gpui-component/button/button.rs:1442",
            ))
            .color(claim(
                "bars and stop glyph",
                "secondary_foreground",
                t.secondary_foreground,
                "gpui-component/button/button.rs:1160",
            ))
    } else {
        info.colors(ghost_colours(t, GhostContent::Icon))
    };
    info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable(
            "box",
            "the square of an icon Button at the default Size, which it keeps round the indicator while capturing (speech/button.rs, RenderOnce for SpeechButton); a caller's Size or style would change it",
        )
        .not_themeable(
            "variant",
            "gpui-component's own .ghost(), which the widget gives its Button, selected while capturing (speech/button.rs, RenderOnce for SpeechButton)",
        )
        .not_themeable(
            "own icons",
            super::own_icons("Mic at rest; while capturing, the indicator's stop glyph under the pointer and the Button's under keyboard focus, both Square (speech/button.rs, RenderOnce for SpeechButton; speech/indicator.rs, SpeechIndicator::render)"),
        )
        .instance("signal", "the showcase's own synthetic level envelope (speech.rs), no microphone; without a recognizer the widget would draw nothing (speech/button.rs, SpeechButton::show_when_unsupported)")
        .instance("click", "starts the session, or stops it")
        .instance("tooltip", "gpui-component's own words, which are its accessible name too (speech/button.rs, RenderOnce for SpeechButton)")
}

/// The square of the speech indicator's stop Button, where the installed
/// 0.8.0 theme states it: the resting button body's minimum height, the
/// side, and its corner radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct StopSquare {
    /// `button.body(NONE).min_size[1]`.
    pub(crate) side: f32,
    /// An icon-only button's width: the glyph's, `toolbar.button_icon(NONE)
    /// .size`, between `button.body(NONE)`'s side padding; the side where the
    /// theme leaves one of the three unstated.
    pub(crate) width: f32,
    /// `button.body(NONE).corners`, as one radius.
    pub(crate) radius: f32,
}

impl StopSquare {
    /// `r`'s square, `None` where it states no minimum height or no one
    /// radius for the resting button body.
    pub(crate) fn of(r: &NtTheme) -> Option<Self> {
        let body = r.button.body(WidgetState::NONE);
        let side = body.min_size[1]?;
        let [_, right, _, left] = native_theme_gpui::padding_of(&body);
        let glyph = match native_theme_gpui::geometry::icon_size_toolbar(r) {
            Ok(gpui_component::Size::Size(glyph)) => Some(glyph.as_f32()),
            _ => None,
        };
        let width = match (left, glyph, right) {
            (Some(left), Some(glyph), Some(right)) => left + glyph + right,
            _ => side,
        };
        Some(Self {
            side,
            width,
            radius: super::radius_of(&body)?,
        })
    }
}

/// The `SpeechIndicator` the Inputs page shows while its synthetic input
/// captures: the only child of a selected Ghost Button that stops the
/// session, a square of `square`'s side where the installed 0.8.0 theme,
/// `native`, states one. `keyboard` is whether the Button has keyboard
/// focus, under which it shows its name in place of the indicator.
pub fn speech_indicator(
    t: &Theme,
    native: Option<&NtTheme>,
    square: Option<StopSquare>,
    keyboard: bool,
) -> WidgetInfo {
    let info = super::buttons::native_ghost_selected(
        WidgetInfo::new("SpeechIndicator").variant(if keyboard {
            "in a stop Button, keyboard focus"
        } else {
            "in a stop Button"
        }),
        t,
        native,
    )
    .instance("signal", "the showcase's own synthetic level envelope (speech.rs), no microphone; the Button is shown only while that input captures, which is what the indicator is for (speech/indicator.rs:45, SpeechState)")
    .instance("click", "stops the session")
    .instance("colour", "the Button's text colour, the text claim: the indicator paints in the text colour it is drawn in (speech/indicator.rs:109-110, text_style), and so does its stop glyph (icon.rs:299-304, text_style)");
    let info = if keyboard {
        info.instance("keyboard focus", "the Button shows its name, Stop, in place of the indicator: keyboard focus has no pointer to reveal the stop glyph, so the indicator's doc asks for the glyph instead (speech/indicator.rs:55-57, SpeechButton), and the chosen icon theme has no stop icon, while another theme's is never shown")
    } else {
        info
    };
    let padding = if keyboard {
        "with upstream's side padding round the name, px_2p5 at the default Size (button/button.rs:780-783, px_2p5), so a longer name widens it"
    } else {
        "with no padding, so the indicator fills the Button as its doc asks (speech/indicator.rs:52-54, SpeechButton)"
    };
    let square = match square {
        Some(s) => info.config(
            "square",
            format!(
                "{}px high, button.body(NONE).min_size[1], and {}px wide, the glyph's toolbar.button_icon(NONE).size between button.body(NONE)'s side padding where the theme states them, else the height, rounded by button.body(NONE).corners, {}px, {padding}; the showcase sets them on the Button (demo::speech_indicator)",
                px_text(s.side),
                px_text(s.width),
                px_text(s.radius.max(0.))
            ),
        ),
        None => info.not_themeable(
            "square",
            format!(
                "size_8, the square upstream gives an icon Button at the default Size, {padding}; a Button with a child is laid out as a labelled one (button/button.rs:764-770, size_8), so the showcase sets it, where the installed 0.8.0 theme states no value gpui can take at button.body(NONE).min_size[1] or button.body(NONE).corners"
            ),
        ),
    };
    square
        .not_themeable("bars", "four, each 0.085 of the indicator's shorter side wide and 0.075 apart, a full one 0.46 of it tall (speech/indicator.rs:16, BARS; :41-43, HEIGHT_RATIO), side by side round the centre and grown from the midline, never shorter than wide (speech/indicator.rs, bar_rects): literals")
        .not_themeable("motion", "each bar follows the level read at a playhead gliding between levels 80ms apart (speech/level.rs, LEVEL_INTERVAL; speech/indicator.rs:143-145, playhead), weighted 0.65 / 1 / 0.85 / 0.55 and lagging 1 / 0 / 0.5 / 1.5 levels (speech/indicator.rs:20, WEIGHTS; :24, LAGS); in silence they breathe up to 0.12 of the way from a dot to a full bar, at 2.4 radians per second and 0.9 radians apart (speech/indicator.rs:31, BREATH; :34, BREATH_RATE; :37, BREATH_SPREAD); before any audio they are dots (speech/indicator.rs:139-142, bar_heights); under reduced motion they hold still at 0.4 / 0.7 / 0.55 / 0.35 (speech/indicator.rs:27, STILL; :85-86, reduce_motion); the window redraws every frame while capturing, unless motion is reduced (speech/indicator.rs:92-94, request_animation_frame): literals")
        .not_themeable("hover", "under the pointer the bars fade out and the stop glyph, gpui-component's Square, fades in at the Size the indicator is given (speech/indicator.rs:104, group_hover; :128-130, Square): geometry::icon_size_toolbar where the installed 0.8.0 theme states toolbar.button_icon(NONE).size, the default Size otherwise")
        .not_themeable("own icons", super::own_icons("the stop glyph's Square (speech/indicator.rs, SpeechIndicator::render)"))
}

/// A `DatePicker`.
pub fn date_picker(t: &Theme) -> WidgetInfo {
    WidgetInfo::new("DatePicker")
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/time/date_picker.rs:815",
        ))
        .color(claim(
            "popover",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        ))
        .color(claim(
            "selected day",
            "primary",
            t.primary,
            "gpui-component/time/calendar.rs:195",
        ))
        .config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("calendar icon", "an IconName::Calendar built inline with no setter (time/date_picker.rs, DatePicker)")
        .not_themeable("own icons", super::own_icons("the trigger's Calendar (time/date_picker.rs, DatePicker), and ChevronLeft and ChevronRight on the month buttons of the Calendar it opens (time/calendar.rs, Calendar)"))
        .not_themeable("format", "%Y/%m/%d unless the application sets another, whatever the locale (time/date_picker.rs, DatePickerState::date_format)")
}

/// A `Calendar`.
/// `native` is the installed theme, by whose `calendar.container` the sample
/// is refined where it states anything.
pub fn calendar(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let states = |bit| native.filter(|r| r.calendar.container.stated.contains(bit));
    let info = WidgetInfo::new("Calendar");
    let info = match states(PartStated::STROKE) {
        Some(r) => info.colors(edge_claim(
            "border",
            "calendar.container.stroke.color",
            stroke_color_of(&r.calendar.container),
            stroke_width_of(&r.calendar.container),
            "showcase",
        )),
        None => info.color(claim(
            "border",
            "border",
            t.border,
            "gpui-component/time/calendar.rs:205",
        )),
    };
    let info = match states(PartStated::FILL) {
        Some(r) => info.colors(stated_claim(
            "fill",
            "calendar.container.fill",
            fill_of(&r.calendar.container, "calendar.container.fill"),
            "showcase",
        )),
        None => info.not_themeable("fill", "none: a Calendar sets an edge, a radius and a padding but no background, so the window shows through, where calendar.container states no fill (time/calendar.rs, Calendar)"),
    };
    let corners = states(PartStated::CORNERS).and_then(|r| radius_of(&r.calendar.container));
    let info = match corners {
        Some(radius) => info.config(
            "border-radius",
            format!("calendar.container.corners: {radius}px"),
        ),
        None => info.config(
            "border-radius",
            format!("radius_lg: {}px", t.radius_lg.as_f32()),
        ),
    };
    info
        .color(claim(
            "selected day",
            "primary",
            t.primary,
            "gpui-component/time/calendar.rs:195",
        ))
        .color(claim(
            "today",
            "accent",
            t.accent,
            "gpui-component/time/calendar.rs:199",
        ))
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/time/calendar.rs:190",
        ))
        .not_themeable("month navigation", "ChevronLeft and ChevronRight built inline with no setter (time/calendar.rs, Calendar)")
        .instance("month and year", "the month before the year, or the year first in gpui-component's Japanese, Korean and Chinese locales: it takes the order from its own locale, and the application sets the locale, not the order (gpui-component/time/calendar.rs, year_first)")
        .not_themeable("own icons", super::own_icons("ChevronLeft and ChevronRight on its month buttons (time/calendar.rs, Calendar)"))
}

/// What `widgets::DateField` draws under `native`: its closed field, and the
/// calendar it opens, put together from `calendar` and the parts of a list,
/// a tool button, a field and a menu.
#[cfg(feature = "widgets")]
pub fn date_field(t: &Theme, native: Option<&NtTheme>) -> WidgetInfo {
    let drawn = native
        .filter(|r| native_theme_gpui::widgets::DropDownLook::of(r, WidgetState::NONE).is_ok());
    let info = match drawn {
        Some(r) => drop_down_field(WidgetInfo::new("DateField"), r),
        None => select(t, native).variant("DateField"),
    };
    let info = info
        .config("drawn by", "native_theme_gpui::widgets::DateField over a DateFieldState: the closed field a DropDown's, the calendar ours over gpui-base's CalendarState in menu.panel's frame, appearing and leaving as a menu does (native-theme-gpui/widgets/date_field.rs, DateField; native-theme-gpui/widgets/popup.rs, Popup)")
        .config("keys", match native.and_then(|r| r.calendar.interaction) {
            Some(native_theme::CalendarInteraction::KDatePicker) => "calendar.interaction KDatePicker: closed, Up and Down a day on and back, Page Up and Page Down a month, Space, Alt+Down and F4 open; in the grid the arrows a day and a week, Minus and Plus a day, N today, Enter takes the date, Page Up, Page Down, Home and End nothing; Escape closes and keeps the date there was (native-theme-gpui/widgets/date_field.rs, DateFieldState::field_key, DateFieldState::grid_key)",
            _ => "no calendar.interaction, gpui-component's DatePicker's and gpui-base's calendar's: closed, Enter opens, Delete and Backspace take the date away; in the grid the arrows a day and a week, Home and End the week's ends, Page Up and Page Down a month, with Shift a year, Enter and Space take the date; Escape closes and keeps the date there was (native-theme-gpui/widgets/date_field.rs, DateFieldState::field_key, DateFieldState::grid_key)",
        })
        .instance("locale", "this showcase's: DateLocale's default, the week from Monday, English names, ISO 8601 dates and weeks; an application gives its own");
    let Some(r) = native else {
        return info.not_themeable("calendar", "no native theme is installed, so its colours and sizes are gpui-component's calendar's (native-theme-gpui/widgets/date_field.rs, CalendarLook::upstream)");
    };
    let kdate = r.calendar.table_placement == Some(native_theme::DateTablePlacement::KDateTable);
    let info = if kdate {
        info.colors(stated_claim(
            "days' ground",
            "colors.view.background",
            r.colors.view.background.map(stated),
            "showcase",
        ))
        .colors(stated_claim(
            "weekday names",
            "colors.window.foreground",
            r.colors.window.foreground.map(stated),
            "showcase",
        ))
        .colors(stated_claim(
            "another month's day",
            "list.item_label(DISABLED).color",
            text_color_of(&r.list.item_label(WidgetState::DISABLED)),
            "showcase",
        ))
        .colors(stated_claim(
            "today, in bold",
            "link.label(VISITED).color",
            text_color_of(&r.link.label(WidgetState::VISITED)),
            "showcase",
        ))
    } else {
        let names = &r.calendar.weekday_label;
        let info = if names.stated.is_empty() {
            info.config("weekday names", "gpui-component's calendar's muted colour in the normal weight: calendar.weekday_label states nothing (native-theme-gpui/widgets/date_field.rs, CalendarLook::of)")
        } else {
            info.config("weekday names", "calendar.weekday_label, what it leaves unstated as the days' own text (native-theme-gpui/widgets/date_field.rs, CalendarLook::of)")
        };
        info.config("names' ground, other months, today", "gpui-component's calendar's: no ground and no line with the names, the days with no ground, the other months' days muted, today on its accent; calendar.table_placement does not state KDE's date table, whose roles alone the theme gives for these (native-theme-gpui/widgets/date_field.rs, CalendarLook::of, CalendarLook::upstream)")
    };
    let info = match r.calendar.refused_day_strike {
        Some(strike) => info.config("a day that may not be chosen", format!("struck through by calendar.refused_day_strike: {}px wide, over a square of {} of its number's sizes, in its own colour, on today in calendar.day_label's; every day here may be chosen (native-theme-gpui/widgets/date_field/strike.rs, struck)", px_text(strike.width), px_text(strike.side_em))),
        None => info,
    };
    let info = own_days(info, r, kdate);
    let day = stated_claim(
        "day",
        "calendar.day_label(NONE).color",
        text_color_of(&r.calendar.day_label(WidgetState::NONE)),
        "showcase",
    )
    .or_else(|| {
        stated_claim(
            "day",
            "list.item_label(NONE).color",
            text_color_of(&r.list.item_label(WidgetState::NONE)),
            "showcase",
        )
    });
    let chosen = stated_claim(
        "chosen day",
        "calendar.day_label(SELECTED).color",
        text_color_of(&r.calendar.day_label(WidgetState::SELECTED)),
        "showcase",
    )
    .or_else(|| {
        stated_claim(
            "chosen day",
            "list.item_label(SELECTED).color",
            text_color_of(&r.list.item_label(WidgetState::SELECTED)),
            "showcase",
        )
    });
    let own_box = stated_claim(
        "chosen day's highlight",
        "calendar.day(SELECTED).fill",
        fill_of(
            &r.calendar.day(WidgetState::SELECTED),
            "calendar.day(SELECTED).fill",
        ),
        "showcase",
    );
    let chosen_box = match own_box.read {
        Ok(None) => stated_claim(
            "chosen day's highlight",
            "list.highlight(SELECTED).fill",
            fill_of(
                &r.list.highlight(WidgetState::SELECTED),
                "list.highlight(SELECTED).fill",
            ),
            "showcase",
        ),
        _ => own_box,
    };
    let info = info
        .colors(day)
        .colors(chosen)
        .colors(chosen_box)
        .colors(stated_claim(
            "Sundays and free days' names",
            "calendar.holiday",
            r.calendar.holiday.map(stated),
            "showcase",
        ));
    let metric = |v: Option<f32>, home: &str, own: &str| match v {
        Some(v) => format!("{home}, {}px", px_text(v)),
        None => format!("{own}: {home} is not stated"),
    };
    let info = if r
        .list
        .highlight(WidgetState::SELECTED)
        .stated
        .contains(native_theme::PartStated::CORNERS)
    {
        info
    } else {
        info.config("highlight's corners", "layout.corner_radius, as gpui-component's calendar rounds its days: the theme states no list.highlight(SELECTED).corners (native-theme-gpui/widgets/date_field.rs, CalendarLook::of)")
    };
    let info = info
        .config("row height", metric(r.calendar.cell_min_height, "calendar.cell_min_height", "a list row's"))
        .config("column width", format!("the seventh part of the calendar's, at least the widest weekday name in bold and {}", metric(r.calendar.cell_extra_width, "calendar.cell_extra_width", "nothing more")))
        .config("highlight's inset", match &r.calendar.highlight_margin {
            Some(m) => format!("calendar.highlight_margin: {}px from the cell's left and {}px from its top, the column's width (the days' width over seven) less {}px and {}px and the row's height less {}px and {}px, each made whole, a half up; at the same place in a cell right to left, as KDE's date table (native-theme-gpui/widgets/date_field.rs, highlight_box)", px_text(m.left), px_text(m.top), px_text(m.left), px_text(m.right), px_text(m.top), px_text(m.bottom)),
            None => "list.highlight's margin: calendar.highlight_margin is not stated".to_owned(),
        })
        .config("names' line", if !kdate { "none, as gpui-component's calendar draws none, the days centred in their whole cell: calendar.table_placement does not state KDE's date table (native-theme-gpui/widgets/date_field.rs, CalendarLook::of)".to_owned() } else { let kd = native_theme::DateTablePlacement::KDateTable; format!("a pen of {} in colors.view.foreground centred {} above the names' row's bottom, on the device rows whose centres lie in it, ending as the names' ground does where KDE's date table ends them: above scale 1 a device pixel before the row's right end, at scale 1 a pixel before it where the sum of doubles Qt ends its pen at falls short of the table's last pixel (the row's width and its left edge in the panel), else at it; the ground ending at the line's lower edge over the view's; the names and the days centred across in their cell less {} at the right and the bottom, their baseline on the device row KDE's date table puts it on in that cell (native-theme-gpui/widgets/date_field.rs, KDATE, in_cell, names_end; the pen, its centre and the cell's less are DateTablePlacement::KDateTable's names_line_width, names_line_centre and cell_text_less)", px_text(kd.names_line_width()), px_text(kd.names_line_centre()), px_text(kd.cell_text_less())) })
        .config("year's field", match (r.calendar.year_bevel, r.calendar.year_field_chars) {
            (Some(_), Some(chars)) => format!("calendar.year_popup's box, its padding from the box's edge, calendar.year_bevel's raised frame in its outermost pixels, the entry alone in typography.body and colors.view.foreground, calendar.year_field_chars, {} advances of an x, wide; its top as far below the year button's top as the month's button is high (native-theme-gpui/widgets/date_field.rs, YearBox)", px_text(chars)),
            (Some(_), None) => "calendar.year_popup's box with calendar.year_bevel's raised frame, the entry as wide as the month's button less the box's padding: calendar.year_field_chars is not stated (native-theme-gpui/widgets/date_field.rs, YearBox)".to_owned(),
            (None, _) => "the theme's own field in menu.panel's frame under the year's button: calendar.year_bevel is not stated (native-theme-gpui/widgets/date_field.rs, navigation)".to_owned(),
        })
        .config("rows of dates", match r.calendar.popup_date_actions {
            Some(true) => "calendar.popup_date_actions: a menu's separator and rows below the calendar, next year to last year counted from today, without the dates that may not be chosen (native-theme-gpui/widgets/date_field/actions.rs, rows; native-theme-gpui/widgets/menu/laid_rows.rs, laid_rows)",
            Some(false) => "none: calendar.popup_date_actions is false",
            None => "none: calendar.popup_date_actions is not stated",
        });
    if r.calendar.holiday.is_some() {
        info
    } else {
        info.not_themeable(
            "free days",
            "lettered as the other days: the theme states no calendar.holiday",
        )
    }
}

/// `info` with what `r` states of today and of another month's day, over the
/// list's highlight and text and gpui-component's today: each day's box, and
/// its number's colour but in KDE's date table (`kdate`), which states
/// theirs; and the line that tells where the days' own looks come from.
#[cfg(feature = "widgets")]
fn own_days(info: WidgetInfo, r: &NtTheme, kdate: bool) -> WidgetInfo {
    use native_theme::CalendarDay;
    let info = info
        .colors(stated_claim(
            "day's box",
            "calendar.day(InMonth).fill",
            fill_of(
                &r.calendar.day(CalendarDay::InMonth),
                "calendar.day(InMonth).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "today's box",
            "calendar.day(Today).fill",
            fill_of(
                &r.calendar.day(CalendarDay::Today),
                "calendar.day(Today).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "today's number",
            "calendar.day_label(Today).color",
            text_color_of(&r.calendar.day_label(CalendarDay::Today)).filter(|_| !kdate),
            "showcase",
        ))
        .colors(stated_claim(
            "another month's box",
            "calendar.day(OtherMonth).fill",
            fill_of(
                &r.calendar.day(CalendarDay::OtherMonth),
                "calendar.day(OtherMonth).fill",
            ),
            "showcase",
        ))
        .colors(stated_claim(
            "another month's number",
            "calendar.day_label(OtherMonth).color",
            text_color_of(&r.calendar.day_label(CalendarDay::OtherMonth)).filter(|_| !kdate),
            "showcase",
        ));
    let box_size = r.calendar.day(CalendarDay::InMonth).min_size;
    info.config("days' own look", match box_size {
        [None, None] => "calendar.day and calendar.day_label where they state one, over list.highlight and list.item_label; they state no size, so the box is the cell less the highlight's inset (native-theme-gpui/widgets/date_field/day_look.rs, DayLook)".to_owned(),
        size => {
            let [width, height] = size.map(|side| side.map_or_else(|| "the cell's".to_owned(), |v| format!("{}px", px_text(v))));
            format!("calendar.day and calendar.day_label where they state one, over list.highlight and list.item_label; the box is at least calendar.day(NONE).min_size, {width} by {height}, and holds the number, centred in a cell that is no smaller (native-theme-gpui/widgets/date_field/day_look.rs, DayLook)")
        }
    })
}

/// The time field `widgets::TextField::time` draws under `r`:
/// [`framed_field`]'s frame, letters and ring round gpui-base's `TimeField`.
#[cfg(feature = "widgets")]
pub fn framed_time(r: &NtTheme) -> WidgetInfo {
    framed_field(WidgetInfo::new("TimeField"), r, false)
        .color(claim(
            "edited part",
            "colors.text_selection.background",
            stated(r.colors.text_selection.background),
            "showcase",
        ))
        .config("drawn by", "native_theme_gpui::widgets::TextField::time: gpui-base's TimeField in input.field's frame, the part being edited filled and lettered as selected text (native-theme-gpui/widgets/text_field.rs, time_field)")
        .not_themeable("figures", "tabular figures, a font feature the field sets itself, as gpui-component's does (native-theme-gpui/widgets/text_field.rs, tabular_figures)")
        .instance("value", "none until one is typed: TimeFieldState::new holds no time (gpui-base/time_field.rs, TimeFieldState::new)")
}

/// The Inputs page's `TimeField` (GPUI Kit 0.7 spec §8.3), enabled and empty: a field of
/// hour, minute and period segments over the state `Showcase::new` builds.
pub fn time_field(t: &Theme) -> WidgetInfo {
    let info = WidgetInfo::new("TimeField")
        .color(super::chrome::input_background(t))
        .color(claim(
            "text",
            "foreground",
            t.foreground,
            "gpui-component/input/input.rs:214",
        ))
        .color(claim(
            "border",
            "input",
            t.input,
            "gpui-component/time/time_field.rs:118",
        ))
        .color(claim(
            "border, invalid",
            "danger",
            t.danger,
            "gpui-component/time/time_field.rs:126",
        ))
        .color(claim(
            "selected segment",
            "selection",
            t.selection,
            "gpui-component/time/time_field.rs:145",
        ));
    let info = if t.focus_ring {
        info.color(claim(
            "focus ring, ring at 50% alpha",
            "ring",
            t.ring.alpha(0.5),
            "gpui-component/styled.rs:417",
        ))
    } else {
        // With the band off the bordered field (time/time_field.rs:117),
        // focused through focus_ring_style (:124), has its border tinted
        // (gpui-component/styled.rs:426-427).
        info.color(claim(
            "focused border",
            "ring",
            t.ring,
            "gpui-component/styled.rs:427",
        ))
        .config("focus ring", NO_BAND)
    };
    info.config("border-radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("segment radius", "half the theme's radius (time/time_field.rs, TimeField)")
        .not_themeable("size", "input_h and the input text size of its Size, Medium unless the caller sizes it -- rems, so the platform's font (time/time_field.rs, TimeField; sizing.rs, input_h)")
        .not_themeable("figures", "tabular figures, a font feature the field sets itself (time/time_field.rs, tabular_figures)")
        .instance("value", "none until one is typed: TimeFieldState::new holds no time (gpui-base/time_field.rs, TimeFieldState::new)")
}

/// `info`, an `Input`'s, for one that holds an inline token (GPUI Kit 0.7 spec §8.3),
/// drawn as upstream's `InputToken` chip; the token is not selected.
pub fn with_token(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.variant("with an inline token")
        .color(claim(
            "token bg",
            "muted",
            t.muted,
            "gpui-component/input/token.rs:91",
        ))
        .color(claim(
            "token border",
            "border",
            t.border,
            "gpui-component/input/token.rs:91",
        ))
        .color(claim(
            "token bg, selected",
            "selection",
            t.selection,
            "gpui-component/input/token.rs:88",
        ))
        .color(claim(
            "token text",
            "foreground",
            t.foreground,
            "gpui-component/input/token.rs:94",
        ))
        .config("token radius", format!("radius: {}px", t.radius.as_f32()))
        .not_themeable("token", "an InputToken chip the Input's token renderer draws, one line tall, gap_1 and px_1 inside a 1px border (input/token.rs, InputToken)")
        .instance("token", "@native-theme, a mention inserted once when the state is built (gpui-base/input/base/inline_tokens.rs, InlineToken::new)")
}

/// [`with_token`] under a 0.8.0 theme: an unselected chip refined with
/// `geometry::input_token` (`demo::text_field`), so its fill, line, corners
/// and text are `tag.container(NONE)`'s and `tag.label(NONE)`'s where
/// stated, and upstream's where not; a selected chip, upstream's, takes
/// `geometry::input_token_selected`'s text.
pub fn with_native_token(info: WidgetInfo, t: &Theme, r: &NtTheme) -> WidgetInfo {
    let chip = r.tag.container(WidgetState::NONE);
    let radius = match radius_of(&chip) {
        Some(radius) => format!("tag.container(NONE).corners: {}px", px_text(radius)),
        None => format!("radius: {}px", t.radius.as_f32()),
    };
    info.variant("with an inline token")
        .colors(
            stated_claim(
                "token bg",
                "tag.container(NONE).fill",
                fill_of(
                    &r.tag.container(WidgetState::NONE),
                    "tag.container(NONE).fill",
                ),
                "showcase",
            )
            .or_own(claim(
                "token bg",
                "muted",
                t.muted,
                "gpui-component/input/token.rs:91",
            )),
        )
        .color(
            edge_claim(
                "token border",
                "tag.container(NONE).stroke.color",
                stroke_color_of(&r.tag.container(WidgetState::NONE)),
                stroke_width_of(&chip),
                "showcase",
            )
            .unwrap_or_else(|| {
                claim(
                    "token border",
                    "border",
                    t.border,
                    "gpui-component/input/token.rs:91",
                )
            }),
        )
        .color(claim(
            "token bg, selected",
            "selection",
            t.selection,
            "gpui-component/input/token.rs:88",
        ))
        .color(
            stated_claim(
                "token text",
                "tag.label(NONE).color",
                text_color_of(&r.tag.label(WidgetState::NONE)),
                "showcase",
            )
            .unwrap_or_else(|| {
                claim(
                    "token text",
                    "foreground",
                    t.foreground,
                    "gpui-component/input/token.rs:94",
                )
            }),
        )
        .color(claim(
            "token text, selected",
            "colors.text_selection.foreground",
            stated(r.colors.text_selection.foreground),
            "showcase",
        ))
        .config("token radius", radius)
        .not_themeable("token", "an InputToken chip the Input's token renderer draws, one line tall, gap_1 and px_1 inside a 1px border (input/token.rs, InputToken)")
        .instance("token", "@native-theme, a mention inserted once when the state is built (gpui-base/input/base/inline_tokens.rs, InlineToken::new)")
}

/// An `InputToken` outside an input (`InputToken::label`) showing `label`,
/// selected; its text `geometry::input_token_selected`'s under `native`, the
/// installed 0.8.0 theme.
pub fn token_label(t: &Theme, native: Option<&NtTheme>, label: &str) -> WidgetInfo {
    WidgetInfo::new("InputToken")
        .variant("label, selected")
        .color(claim(
            "bg",
            "selection",
            t.selection,
            "gpui-component/input/token.rs:88",
        ))
        // Upstream takes selection as a fill and selection made opaque as
        // its edge.
        .color(claim(
            "border",
            "selection",
            t.selection.alpha(1.),
            "gpui-component/input/token.rs:89",
        ))
        .color(match native {
            Some(r) => claim(
                "text",
                "colors.text_selection.foreground",
                stated(r.colors.text_selection.foreground),
                "showcase",
            ),
            None => claim(
                "text",
                "foreground",
                t.foreground,
                "gpui-component/input/token.rs:94",
            ),
        })
        .config(
            "radius",
            format!("radius: {}px (input/token.rs:82)", t.radius.as_f32()),
        )
        .not_themeable("token", "the chip an Input draws for its inline tokens, drawn here outside one: one line of the surrounding text tall, gap_1 and px_1 inside a 1px border (input/token.rs, InputToken::label)")
        .instance("label", format!("{label}, selected (Selectable::selected)"))
}

/// `info`, an `Input`'s, for one that offers a suggestion list
/// (`Input::list`): the popup upstream draws under the field while it has
/// focus and rows to show, and the rows of `demo::SuggestionListDelegate` in
/// it, `ListItem`s.
pub fn with_list(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    let info = info
        .variant("with a suggestion list")
        .color(claim(
            "popup bg",
            "popover",
            t.popover,
            "gpui-component/styled.rs:324",
        ))
        .color(claim(
            "popup text",
            "popover_foreground",
            t.popover_foreground,
            "gpui-component/styled.rs:325",
        ))
        // POPOVER_RING_INK, a literal 0.1 (gpui-component/styled.rs:39).
        .color(claim(
            "popup edge ring, at 10%",
            "foreground",
            t.foreground.alpha(0.1),
            "gpui-component/styled.rs:155",
        ))
        .color(claim(
            "hovered row",
            "list_hover",
            t.list_hover,
            "gpui-component/list/list_item.rs:243",
        ));
    // A selected row takes list_active where the theme's list settings ask
    // for the active highlight (list/list_item.rs:271), else accent.
    let info = if t.list.active_highlight {
        info.color(claim(
            "selected row",
            "list_active",
            t.list_active,
            "gpui-component/list/list_item.rs:272",
        ))
    } else {
        info.color(claim(
            "selected row",
            "accent",
            t.accent,
            "gpui-component/list/list_item.rs:274",
        ))
        .color(claim(
            "selected row text",
            "accent_foreground",
            t.accent_foreground,
            "gpui-component/list/list_item.rs:275",
        ))
    };
    info.config(
        "popup radius",
        format!(
            "radius: {}px, the popup's corners (gpui-component/styled.rs, popover_style)",
            px_text(t.radius.as_f32())
        ),
    )
    .not_themeable("popup edge", "no border: popover_style draws none; the edge is the 1px shadow ring of foreground at 10%, a literal (gpui-component/styled.rs, popover_style and popover_ring)")
    .not_themeable("popup", "Input::list builds the popup itself and offers no hook for geometry::popover; its padding is a literal (gpui-component/sizing.rs, DROPDOWN_LIST_PADDING)")
    .instance("row text", "the rows letter themselves over the popup's text: upstream's ListItem sets foreground, over which geometry::list_item sets list.item_label(NONE)'s colour, and the selected row geometry::list_item_selected's (demo::SuggestionListDelegate, render_item; gpui-component/list/list_item.rs, ListItem::render)")
    .instance("suggestions", "the Select's five icon themes (demo::HIGHLIGHT_SELECT_ROWS), those holding what is typed, ignoring case, all five while the field is empty; Down opens the popup and moves through it, Enter writes the row into the field (demo::SuggestionListDelegate)")
}

/// `info`, an `Input`'s, for one whose state checks its spelling with
/// `demo::SampleSpellChecker`: each word it does not know is underlined.
pub fn with_spelling(info: WidgetInfo, t: &Theme) -> WidgetInfo {
    info.variant("with spell checking")
        .color(claim(
            "misspelling underline",
            "red",
            t.red,
            "gpui-component/highlighter/registry.rs:368",
        ))
        .instance("underline colour", "red: the editor's error colour is the installed highlight scheme's status.error, which it does not state -- upstream's default scheme states only its error fills, and the connector replaces only the editor's two fills (native-theme-gpui/config.rs, highlight_style_of) -- so it falls back to red (gpui-component/highlighter/registry.rs, StatusColors::error), which the connector writes from the theme's danger colour (native-theme-gpui/colors.rs, assign_base_hues)")
        .instance("underline", "wavy and 1px, literals (gpui-base/input/base/element.rs, diagnostic_highlight_style): the stroke snapped to whole device pixels on both engines and the band three strokes tall, of the snapped stroke on official GPUI (gpui/window.rs, underline_bounds), of the 1px scaled but not snapped on GPUI Fast 0.1.23, so at a fractional scale its wave follows the scale there, not the rounded stroke; under every misspelled word but one the caret ends while typing (gpui-base/input/base/spelling.rs, misspellings_shown)")
        .instance("checker", "a fixed list of two words, teh and recieve, the showcase's own (demo::SampleSpellChecker); the context menu on one lists its guess and Learn Spelling (gpui-component/input/input.rs, spelling_context_menu)")
        .not_themeable("misspelling colour", "the model states no spelling colour")
}
