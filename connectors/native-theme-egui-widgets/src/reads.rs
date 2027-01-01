//! The widgets on the 0.8.0 model ([`native_theme`](native_theme_egui::native_theme)):
//! the reads each widget's `of` builds its look from.
//!
//! A part's or a text style's value is read through the connector's own readers
//! ([`native_theme_egui`]), so the widgets draw a stated value as the connector hands it
//! to egui: each gives a value where the theme states it, `None` where it does not, so the
//! widget keeps egui's own there (spec §10, rule 0); a fill stated as none is transparent and a
//! stroke stated as none is no outline (spec §10, rule 2); a fill stated as layers without one
//! colour, a radial gradient's, is egui's own too, and a [`Note::Unmapped`] at its home ([`fill`],
//! [`crate::fills_unmapped`]; spec §10, rule 4). Kept here are only the reads the
//! connector has no reader for: a state's value read where a rule for the state states it, the
//! corners of a pill, and the colours no part's `stated` bits govern.

pub(crate) use native_theme_egui::{
    disabled_text_color, fill_of, radius_of, state_text_color_of, stroke_color_of, stroke_width_of,
    text_color_of, to_color32,
};

use native_theme_egui::Note;
use native_theme_egui::convert::u8_from_f32_saturating;
use native_theme_egui::egui::{self, Color32, Image};
use native_theme_egui::native_theme::icons::{gray, lightened};
use native_theme_egui::native_theme::{
    ButtonInteraction, Color, CornerRadius, Corners, IconRenderingMode, IconStated, IconStyle,
    ListInteraction, PartStated, PartStyle, ResolvedTheme, TextStated, TextStyle,
};

/// [`fill_of`] `part` at `home`: the fill where the theme states it, `None` where it does not,
/// egui's own there (spec §10, rule 0); where it states the fill as layers without one colour, a
/// radial gradient's, which egui cannot paint, `None` too, egui's own drawn there, and a
/// [`Note::Unmapped`] at `home` in `unmapped` (spec §10, rule 4).
pub(crate) fn fill(
    part: &PartStyle,
    home: &'static str,
    unmapped: &mut Vec<Note>,
) -> Option<Color32> {
    fill_of(part, home).unwrap_or_else(|e| {
        let note = Note::unmapped(e.home());
        if !unmapped.contains(&note) {
            unmapped.push(note);
        }
        None
    })
}

/// [`radius_of`] `part` at `home`: the corners as one radius where the theme states them so,
/// `None` where it does not, egui's own there (spec §10, rule 0); where it states them in a form
/// egui cannot draw as one radius (radii that differ corner by corner, a concentric radius),
/// `None` too, egui's own drawn there, and a [`Note::Unmapped`] at `home` in `unmapped`
/// (spec §10, rule 4).
pub(crate) fn corners(
    part: &PartStyle,
    home: &'static str,
    unmapped: &mut Vec<Note>,
) -> Option<f32> {
    let radius = radius_of(part);
    if radius.is_none() && part.stated.contains(PartStated::CORNERS) {
        let note = Note::unmapped(home);
        if !unmapped.contains(&note) {
            unmapped.push(note);
        }
    }
    radius
}

/// [`fill`] `part` at `home` where the theme states the fill for a state's flag (spec §2,
/// `from_state`, the two queries): `ruled`, the part queried with the flag alone, or `part`, the
/// part's own query asking the flag, has its bit: a state's fill laid over another state
/// (`HOVER|CHECKED`), read only where the theme states one for the state.
pub(crate) fn ruled_fill(
    ruled: &PartStyle,
    part: &PartStyle,
    home: &'static str,
    unmapped: &mut Vec<Note>,
) -> Option<Color32> {
    if ruled.from_state.contains(PartStated::FILL) || part.from_state.contains(PartStated::FILL) {
        fill(part, home, unmapped)
    } else {
        None
    }
}

/// [`stroke_color_of`] `part` where the theme states the stroke for a state's flag: `ruled`, the
/// part queried with the flag alone, or `part`, the part's own query asking the flag, has its
/// bit.
pub(crate) fn ruled_stroke(ruled: &PartStyle, part: &PartStyle) -> Option<Color32> {
    (ruled.from_state.contains(PartStated::STROKE) || part.from_state.contains(PartStated::STROKE))
        .then(|| stroke_color_of(part))
        .flatten()
}

/// [`text_color_of`] `text` where the theme states the colour for a state's flag: `ruled`, the
/// text queried with the flag alone, or `text`, the text's own query asking the flag, has its
/// bit (spec §2, `from_state`, the two queries).
pub(crate) fn ruled_text(ruled: &TextStyle, text: &TextStyle) -> Option<Color32> {
    (ruled.from_state.contains(TextStated::COLOR) || text.from_state.contains(TextStated::COLOR))
        .then(|| text_color_of(text))
        .flatten()
}

/// Whether a disabled row of a list takes the pointer's look: where the theme runs its lists as
/// Qt's item view (`list.interaction` `QtItemView`), whose disabled rows were measured under the
/// pointer (kde-more.md K275 (1), K1007); elsewhere it keeps its own, as egui hovers no disabled
/// widget.
pub(crate) fn disabled_row_lights(r: &ResolvedTheme) -> bool {
    r.list.interaction == Some(ListInteraction::QtItemView)
}

/// [`disabled_row_lights`] of a control that is no list's row: where the theme runs its buttons as
/// Qt's (`button.interaction` `QAbstractButton`), whose disabled controls were measured under the
/// pointer (K223).
pub(crate) fn disabled_control_lights(r: &ResolvedTheme) -> bool {
    r.button.interaction == Some(ButtonInteraction::QAbstractButton)
}

/// A part's corner radius on a box `width` × `height`: [`radius_of`], or for a pill, half the
/// shorter side of a box whose size is known (on another, [`radius_of`]'s pill, which epaint
/// clamps to half the shorter side); `None` where it is not stated or stated in a form egui
/// cannot draw as one radius.
pub(crate) fn radius(part: &PartStyle, width: Option<f32>, height: Option<f32>) -> Option<f32> {
    match (part.corners.radius, width.zip(height)) {
        (CornerRadius::Pill, Some((width, height)))
            if part.stated.contains(PartStated::CORNERS) =>
        {
            Some(0.5 * width.min(height))
        }
        _ => radius_of(part),
    }
}

/// `part`'s corners, each its own, where stated so or as one radius; `None` where they are not
/// stated or concentric.
pub(crate) fn corner_radii(part: &PartStyle) -> Option<egui::CornerRadius> {
    match part.corners.radius {
        CornerRadius::PerCorner {
            top_left,
            top_right,
            bottom_right,
            bottom_left,
        } if part.stated.contains(PartStated::CORNERS) => Some(egui::CornerRadius {
            nw: u8_from_f32_saturating(top_left),
            ne: u8_from_f32_saturating(top_right),
            sw: u8_from_f32_saturating(bottom_left),
            se: u8_from_f32_saturating(bottom_right),
        }),
        _ => radius_of(part).map(|r| egui::CornerRadius::same(u8_from_f32_saturating(r))),
    }
}

/// `part` with `corners` in place of its own, where given.
pub(crate) fn with_corners(mut part: PartStyle, corners: Option<Corners>) -> PartStyle {
    if let Some(corners) = corners {
        part.corners = corners;
        part.stated |= PartStated::CORNERS;
    }
    part
}

/// An icon's colour, where stated: its grey where the theme states
/// [`IconRenderingMode::Grayscale`], at the stated opacity (kde-breeze's disabled icons are half
/// their grey, kde-more.md K224).
pub(crate) fn icon(i: &IconStyle) -> Option<Color32> {
    icon_ink(i).map(|color| at_icon_opacity(color, i))
}

/// [`icon`] without its opacity: what an icon is loaded in that a widget shows as a picture, at
/// the opacity ([`picture`]).
pub(crate) fn icon_ink(i: &IconStyle) -> Option<Color32> {
    i.stated.contains(IconStated::COLOR).then(|| {
        to_color32(if is_grayscale(i) {
            gray(i.color)
        } else {
            i.color
        })
    })
}

/// [`icon_ink`], else `would`, the colour an icon of one colour takes where the theme states
/// none, through [`unstated_ink`].
pub(crate) fn icon_ink_or(i: &IconStyle, would: Color32) -> Color32 {
    icon_ink(i).unwrap_or_else(|| unstated_ink(i, would).unwrap_or(would))
}

/// Where the theme states no colour for an icon of one colour and draws it lightened
/// ([`IconRenderingMode::Lightened`]), `native_theme::icons::lightened` of `would`, the colour
/// the icon takes where the theme states none (the core's `Lightened`); `None` elsewhere.
pub(crate) fn unstated_ink(i: &IconStyle, would: Color32) -> Option<Color32> {
    let lit = !i.stated.contains(IconStated::COLOR)
        && rendering_mode(i) == Some(IconRenderingMode::Lightened);
    lit.then(|| {
        let [r, g, b, a] = would.to_srgba_unmultiplied();
        to_color32(lightened(Color::from_srgb8(r, g, b, a)))
    })
}

/// Whether the theme draws the icon in the greys of its colours.
fn is_grayscale(i: &IconStyle) -> bool {
    i.stated.contains(IconStated::RENDERING_MODE)
        && matches!(i.rendering_mode, IconRenderingMode::Grayscale)
}

/// `color` at the icon's opacity, where stated.
pub(crate) fn at_icon_opacity(color: Color32, i: &IconStyle) -> Color32 {
    if i.stated.contains(IconStated::OPACITY) && i.opacity.is_finite() {
        color.gamma_multiply(i.opacity.clamp(0.0, 1.0))
    } else {
        color
    }
}

/// A caller's `image` as the theme draws an icon of the style `i`: at its opacity, and where the
/// theme draws it in greys, the `grey` picture where the caller gives one, where it draws it
/// lightened, the `lit` one (egui's tint, which multiplies, makes neither).
pub(crate) fn picture<'a>(
    image: Image<'a>,
    (grey, lit): (Option<Image<'a>>, Option<Image<'a>>),
    i: &IconStyle,
) -> Image<'a> {
    let image = match rendering_mode(i) {
        Some(IconRenderingMode::Grayscale) => grey.unwrap_or(image),
        Some(IconRenderingMode::Lightened) => lit.unwrap_or(image),
        _ => image,
    };
    let tint = image.image_options().tint;
    image.tint(at_icon_opacity(tint, i))
}

/// The rendering mode of the icon, where stated.
fn rendering_mode(i: &IconStyle) -> Option<IconRenderingMode> {
    i.stated
        .contains(IconStated::RENDERING_MODE)
        .then_some(i.rendering_mode)
}

/// The window's background, `colors.window.background`, where stated: the ground a disabled
/// widget is faded over as one.
pub(crate) fn window_background(r: &ResolvedTheme) -> Option<Color32> {
    r.colors.window.background.map(to_color32)
}

/// The body text's colour, `typography.body.color`, where stated.
pub(crate) fn body_text(r: &ResolvedTheme) -> Option<Color32> {
    text_color_of(&r.typography.body)
}
