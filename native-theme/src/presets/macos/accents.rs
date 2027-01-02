//! What AppKit paints from the accent, as fitted to the eight accents of
//! System Settings (`docs/todo_v0.8.3_correct-values-facts/fits-accents.md`,
//! from macos-rows.md MAC-50 and MAC-56.2): on macOS 26 and 27 mixes and lines, on macOS 12 to 15
//! tables, a gradient for most parts. An accent no table holds is painted as
//! it is.

use std::sync::Arc;

use super::{layer_above, srgb8};
use crate::color::Color;
use crate::geometry::{Stroke, StrokeAlign};
use crate::paint::{BlendMode, GradientStop, Paint, PaintLayer};
use crate::query::{Contrast, Scheme};
use crate::rules::PartProp;

/// The fills of one generation's accented parts under one accent.
pub(super) struct AccentPaints {
    /// The default button.
    pub(super) button: Paint,
    pub(super) button_pressed: Paint,
    /// The square behind a pop-up button's arrows; `None` where the arrows
    /// stand on the button itself.
    pub(super) arrow_square: Option<Paint>,
    /// A push button that is switched on.
    pub(super) toggle: Paint,
    pub(super) toggle_pressed: Paint,
    pub(super) toggle_disabled: Paint,
    /// The checked and the half-checked box, and the chosen circle.
    pub(super) check: Paint,
    pub(super) check_pressed: Paint,
    /// `None` where the disabled box holds no accent.
    pub(super) check_disabled: Option<Paint>,
    /// The selected segment; `None` where it holds no accent.
    pub(super) segment: Option<Paint>,
    pub(super) segment_pressed: Option<Paint>,
    /// `None` where the disabled one's was not read.
    pub(super) segment_disabled: Option<Paint>,
    pub(super) switch: Paint,
    pub(super) switch_pressed: Paint,
    pub(super) switch_disabled: Paint,
    /// The slider's filled part.
    pub(super) slider: Paint,
    /// `None` where it is the rest one.
    pub(super) slider_pressed: Option<Paint>,
    pub(super) progress: Paint,
    /// A toolbar button that is switched on, at rest and pressed; `None`
    /// where it holds no accent.
    pub(super) toolbar: Option<[Paint; 2]>,
    /// The highlighted row of a menu.
    pub(super) menu_row: Color,
    /// The same where the menu's panel is opaque; `None` where it is the same
    /// or the scheme states it ([`SchemeColors::menu_row`](super::SchemeColors)).
    pub(super) menu_row_opaque: Option<Color>,
    /// The line of what holds the accent, 1 wide inside it; `None` where it
    /// has none.
    pub(super) edge: Option<Color>,
    /// The same disabled, the pixel read there, the fill included.
    pub(super) edge_disabled: Option<Color>,
    /// The default button's line and a switched on button's, as
    /// [`edge`](Self::edge).
    pub(super) button_edge: Option<Color>,
    /// The label on these two and the arrows on the square of a pop-up button;
    /// `None` where they are in the accent's text.
    pub(super) button_text: Option<Color>,
    /// The checked and the half-checked box's and the chosen circle's line, as
    /// [`edge`](Self::edge).
    pub(super) check_edge: Option<Color>,
    /// The same disabled, as [`edge_disabled`](Self::edge_disabled).
    pub(super) check_edge_disabled: Option<Color>,
    /// The selected segment's line, as [`edge`](Self::edge), held where it is
    /// another than at rest, and disabled, as
    /// [`edge_disabled`](Self::edge_disabled).
    pub(super) segment_edge: Option<Color>,
    pub(super) segment_edge_pressed: Option<Color>,
    pub(super) segment_edge_disabled: Option<Color>,
    /// A disabled switch's that is on, as [`edge`](Self::edge), or, where it
    /// is translucent, as [`edge_disabled`](Self::edge_disabled).
    pub(super) switch_edge_disabled: Option<Color>,
}

impl AccentPaints {
    /// The line of what holds the accent, or none.
    pub(super) fn contrast_stroke(&self) -> PartProp {
        edge_stroke(self.edge)
    }

    /// The default button's and a switched on button's, or none.
    pub(super) fn button_stroke(&self) -> PartProp {
        edge_stroke(self.button_edge)
    }

    /// The checked box's and the chosen circle's, or none.
    pub(super) fn check_stroke(&self) -> PartProp {
        edge_stroke(self.check_edge)
    }

    /// A disabled switch's that is on; `None` where it has none.
    pub(super) fn disabled_switch_stroke(&self) -> Option<PartProp> {
        self.switch_edge_disabled.map(|edge| {
            if edge.a < 1.0 {
                whole_stroke(edge)
            } else {
                edge_stroke(Some(edge))
            }
        })
    }

    /// The line of what holds the accent while it is disabled; `None` where it
    /// has none.
    pub(super) fn disabled_contrast_stroke(&self) -> Option<PartProp> {
        self.edge_disabled.map(whole_stroke)
    }
}

/// The line `edge`, 1 wide, a pixel read with the fill included, which ends at
/// its inner side.
pub(super) fn whole_stroke(edge: Color) -> PartProp {
    PartProp::Stroke(Stroke::uniform_aligned(1.0, edge, StrokeAlign::Outside))
}

/// The line `edge`, 1 wide inside its part, or none.
pub(super) fn edge_stroke(edge: Option<Color>) -> PartProp {
    PartProp::Stroke(edge.map_or(Stroke::None, |edge| Stroke::uniform(1.0, edge)))
}

/// The accents of System Settings as AppKit reports them
/// (`controlAccentColor`), the keys of every table: graphite, red, orange,
/// yellow, green, blue, purple, pink. Multicolour is blue (MAC-50.2).
const ACCENTS_LIGHT: [u32; 8] = [
    0x9898_98ff,
    0xe038_3eff,
    0xf782_1bff,
    0xffc7_26ff,
    0x62ba_46ff,
    0x007a_ffff,
    0x953d_96ff,
    0xf74f_9eff,
];
const ACCENTS_DARK: [u32; 8] = [
    0x8c8c_8cff,
    0xff52_57ff,
    0xf782_1bff,
    0xffc6_00ff,
    0x62ba_46ff,
    0x007a_ffff,
    0xa550_a7ff,
    0xf74f_9eff,
];

/// One value per accent of [`ACCENTS_LIGHT`] or [`ACCENTS_DARK`].
type Table<T> = [T; 8];

/// The entry of `table` for `accent`; `None` for an accent of the user's own.
fn entry<T: Copy>(table: &Table<T>, accent: Color, scheme: Scheme) -> Option<T> {
    let accents = match scheme {
        Scheme::Light => &ACCENTS_LIGHT,
        Scheme::Dark => &ACCENTS_DARK,
    };
    accents
        .iter()
        .zip(table)
        .find(|(key, _)| srgb8(**key).to_srgb8() == accent.to_srgb8())
        .map(|(_, value)| *value)
}

/// A gradient's stops from the top (0) to the bottom (1), or one colour.
type Stops = &'static [(f32, u32)];

/// The paint of `stops`, at `alpha` in place of its own where given: one
/// colour for one stop, else the gradient ([`down`]).
fn gradient(stops: Stops, alpha: Option<u8>) -> Paint {
    let color = |rgba: u32| {
        let color = srgb8(rgba);
        alpha.map_or(color, |a| color.with_alpha(f32::from(a) / 255.0))
    };
    if let [(_, only)] = stops {
        return Paint::Solid(color(*only));
    }
    down(
        stops
            .iter()
            .map(|&(offset, rgba)| GradientStop {
                offset,
                color: color(rgba),
            })
            .collect(),
    )
}

/// The paint of a fill from `top` to `bottom`: one colour where the two are
/// the same, else the gradient ([`down`]).
pub(super) fn top_to_bottom([top, bottom]: [Color; 2]) -> Paint {
    if top == bottom {
        return Paint::Solid(top);
    }
    down(Arc::new([
        GradientStop {
            offset: 0.0,
            color: top,
        },
        GradientStop {
            offset: 1.0,
            color: bottom,
        },
    ]))
}

/// The gradient of `stops` from the top down, over its middle colour where
/// it is opaque, which stands for it where no gradient is drawn
/// ([`Paint::fallback_color`]).
fn down(stops: Arc<[GradientStop]>) -> Paint {
    let opaque = stops.iter().all(|stop| stop.color.a >= 1.0);
    let middle = stops.windows(2).find_map(|pair| match pair {
        [a, b] if b.offset >= 0.5 && b.offset > a.offset => {
            let t = (0.5 - a.offset) / (b.offset - a.offset);
            Some(a.color.mix_srgb(b.color, t))
        }
        _ => None,
    });
    let gradient = PaintLayer::LinearGradient {
        // from the top to the bottom, as CSS counts the angle
        angle_deg: 180.0,
        stops,
        blend: BlendMode::Normal,
    };
    match middle.filter(|_| opaque) {
        Some(color) => Paint::layers([
            PaintLayer::Solid {
                color: color.with_alpha(1.0),
                blend: BlendMode::Normal,
            },
            gradient,
        ]),
        None => Paint::layers([gradient]),
    }
}

/// The alpha of every focus ring but graphite's in light
/// (`keyboardFocusIndicatorColor`; fits-accents.md, 2.1).
const FOCUS_RING_ALPHA: u8 = 0x7f;

/// The weight of the colour macOS 26 mixes, at normal contrast
/// ([`OnLook`]), into the accent for a part that is
/// on (a toggle, a box, a circle, a segment, a slider's filled part): 0.025,
/// in sRGB, black in light and white in dark (fits-accents.md, 2.2; for the
/// toggle `docs/facts/macos/button.toml` on `v0.8.0-rc1` at `78ee0efd`,
/// os-probe run 41006842699, `os-probe-macos-26/tiebreak-derivations.toml`,
/// `derivation.checked_fill_*`).
const CHECKED_MIX: f32 = 0.025;

/// The same pressed: 0.12 (the same sources, `derivation.checked_pressed_fill_*`).
const CHECKED_PRESSED_MIX: f32 = 0.12;

/// The same of a disabled toggle, box and circle, which is then at alpha
/// [`CHECKED_DISABLED_ALPHA`]: 0.04 (the same sources,
/// `derivation.checked_disabled_fill_*`).
const CHECKED_DISABLED_MIX: f32 = 0.04;
const CHECKED_DISABLED_ALPHA: f32 = 0.44;

/// The disabled toggle's alpha on macOS 27, whose box and circle hold no
/// accent: b3 read in light and b4 in dark (macos-rows.md MAC-57.23).
const CHECKED_DISABLED_ALPHA_27: f32 = 0.70;

/// What macOS 26 makes of the accent for a part that is on, at one contrast
/// level: the weights of the black (light) or white (dark) mixed into it.
#[derive(Clone, Copy)]
struct OnLook {
    /// A toggle, a box, a circle and a segment.
    checked: f32,
    /// A slider's filled part: what is mixed in, and its weight.
    slider: (Color, f32),
    disabled: f32,
    /// The disabled part's alpha, and macOS 27's.
    disabled_alphas: [f32; 2],
    /// What each channel of the checked fill, of 0 to 255, moves by for the
    /// part's line; `None` where it has none.
    edge: Option<f32>,
    /// The same of the disabled fill, and the line's alpha.
    edge_disabled: Option<(f32, f32)>,
}

impl OnLook {
    /// The look at `contrast` in `scheme`. Increase Contrast's are fitted to
    /// the one accent read there, the default's #0040dd / #1774da, each
    /// within 1 of 255 in every channel: the checked fill #003bca / #297fdd
    /// with its line #000024 / #cfffff, the slider's #0039c6 / #287bd7
    /// (measured/macos-rows.md MAC-CTC-3.5, MAC-57.27), the disabled toggle's
    /// #0036bd7a / #3586df78, macOS 27's #0036bebe / #3585debc, which over
    /// the window is the disabled switch's too, but for macOS 27's in light
    /// ([`golden_gate`]; MAC-57.28, MAC-58.50), and its line #00005c8b /
    /// #80ceff7f, within 2 (MAC-60.27). The pressed fills read there are in
    /// [`tahoe`]; one that was not keeps its weight.
    fn new(scheme: Scheme, contrast: Contrast) -> Self {
        let alpha = |byte: u8| f32::from(byte) / f32::from(u8::MAX);
        match (contrast, scheme) {
            (Contrast::Normal, scheme) => Self {
                checked: CHECKED_MIX,
                slider: (mixed_in(scheme), CHECKED_MIX),
                disabled: CHECKED_DISABLED_MIX,
                disabled_alphas: [CHECKED_DISABLED_ALPHA, CHECKED_DISABLED_ALPHA_27],
                edge: None,
                edge_disabled: None,
            },
            (_, Scheme::Light) => Self {
                checked: 0.084,
                slider: (Color::BLACK, 0.105),
                disabled: 0.145,
                disabled_alphas: [alpha(0x7a), alpha(0xbe)],
                edge: Some(-166.0),
                edge_disabled: Some((-97.0, alpha(0x8b))),
            },
            (_, Scheme::Dark) => Self {
                checked: 0.079,
                slider: (srgb8(0xbcbc_bcff), 0.103),
                disabled: 0.13,
                disabled_alphas: [alpha(0x78), alpha(0xbc)],
                edge: Some(166.0),
                edge_disabled: Some((74.0, alpha(0x7f))),
            },
        }
    }
}

/// What macOS 26 and 27 mix into the accent: black in light, white in dark.
fn mixed_in(scheme: Scheme) -> Color {
    match scheme {
        Scheme::Light => Color::BLACK,
        Scheme::Dark => Color::WHITE,
    }
}

/// Each channel of `accent`, of 0 to 255, times `slope` plus `offset`, held
/// within sRGB, or within the accent's own channel where that lies outside it.
pub(super) fn line(accent: Color, slope: f32, offset: f32) -> Color {
    let channel = |v: f32| {
        let level = (v * 255.0).round();
        (level * slope + offset)
            .round()
            .clamp(level.min(0.0), level.max(255.0))
            / 255.0
    };
    Color::rgb(channel(accent.r), channel(accent.g), channel(accent.b))
}

/// `selectedContentBackgroundColor` of `accent`, the selection's fill, on
/// every generation (fits-accents.md, 2.1); under Increase Contrast the
/// accent itself (os-probe run 40348854007, `increase-contrast-on/probe.toml`,
/// `controlAccentColor` and `selectedContentBackgroundColor` #0040dd /
/// #1774da both).
pub(super) fn selection(accent: Color, scheme: Scheme, contrast: Contrast) -> Color {
    match (contrast, scheme) {
        (Contrast::Normal, Scheme::Light) => line(accent, 0.941, -15.0),
        (Contrast::Normal, Scheme::Dark) => line(accent, 0.900, -20.7),
        _ => accent.with_alpha(1.0),
    }
}

/// `selectedTextBackgroundColor` of `accent`, the pale ground of selected
/// text, on every generation (fits-accents.md, 2.1), and under Increase
/// Contrast, where the fit gives the #b3c6f5 / #466280 read of its accent
/// (the same `probe.toml`).
pub(super) fn text_selection(accent: Color, scheme: Scheme) -> Color {
    match scheme {
        Scheme::Light => accent.with_alpha(1.0).mix_srgb(Color::WHITE, 0.702),
        Scheme::Dark => line(accent, 0.298, 63.0),
    }
}

/// `keyboardFocusIndicatorColor` of `accent`, on every generation
/// (fits-accents.md, 2.1 and 6): in light a line but for graphite, for which
/// AppKit reports an opaque grey. Under Increase Contrast it is opaque, a
/// line through the channels of the one accent read there, the default's:
/// #0022af / #469af5 of #0040dd / #1774da (os-probe run 40348854007,
/// `increase-contrast-on/probe.toml`).
pub(super) fn focus_ring(accent: Color, scheme: Scheme, contrast: Contrast) -> Color {
    let ring = match (contrast, scheme) {
        (Contrast::Normal, Scheme::Light)
            if accent.to_srgb8() == srgb8(ACCENTS_LIGHT[0]).to_srgb8() =>
        {
            return srgb8(0x9999_9eff);
        }
        (Contrast::Normal, Scheme::Light) => line(accent, 1.062, -26.5),
        (Contrast::Normal, Scheme::Dark) => line(accent, 1.178, 27.7),
        (_, Scheme::Light) => return line(accent, 0.898, -23.5),
        (_, Scheme::Dark) => return line(accent, 0.897, 49.8),
    };
    ring.with_alpha(f32::from(FOCUS_RING_ALPHA) / f32::from(u8::MAX))
}

/// macOS 26 (fits-accents.md, 2.2 and 3.1). Under Increase Contrast every
/// weight was read with the default accent alone, its held, its disabled and
/// its line's too, and is carried to the others, where nothing was read.
pub(super) fn tahoe(accent: Color, scheme: Scheme, contrast: Contrast) -> AccentPaints {
    let with = mixed_in(scheme);
    let menu_rows = match scheme {
        Scheme::Light => &MENU_ROW_TAHOE_LIGHT,
        Scheme::Dark => &MENU_ROW_TAHOE_DARK,
    };
    let on = OnLook::new(scheme, contrast);
    let mix = |t: f32| Paint::Solid(accent.mix_srgb(with, t));
    let towards = |with: u32, t: f32| accent.mix_srgb(srgb8(with), t);
    let solid = Paint::Solid(accent);
    let checked = accent.mix_srgb(with, on.checked);
    let check = Paint::Solid(checked);
    let check_pressed = mix(CHECKED_PRESSED_MIX);
    let (slider_with, slider_mix) = on.slider;
    let [disabled_alpha, _] = on.disabled_alphas;
    let disabled = accent
        .mix_srgb(with, on.disabled)
        .with_alpha(disabled_alpha);
    let [
        button_pressed,
        switch,
        switch_pressed,
        switch_disabled,
        toolbar_pressed,
    ] = match scheme {
        Scheme::Light => [
            accent.mix_srgb(with, 0.099),
            accent.mix_srgb(with, CHECKED_MIX),
            accent.mix_srgb(with, 0.124),
            towards(0x2222_22ff, 0.067),
            line(accent, 1.0, -25.0),
        ],
        Scheme::Dark => [
            accent.mix_srgb(with, 0.097),
            towards(0xc2c2_c2ff, 0.031),
            towards(0xf4f4_f4ff, 0.126),
            towards(0xcaca_caff, 0.057),
            line(accent, 1.0, 35.0),
        ],
    };
    // Increase Contrast's, each within 1 of 255 in every channel of the #003ac8 / #297edb and, held,
    // #002682 / #68a4e5 read (measured, macos-rows.md MAC-60.28).
    let [switch, switch_pressed, switch_disabled] = match (contrast, scheme) {
        (Contrast::Normal, _) => [
            switch,
            switch_pressed,
            switch_disabled.with_alpha(f32::from(0x72_u8) / 255.0),
        ],
        // disabled the #0036b97b / #3484da7a read (measured, macos-rows.md MAC-64.20)
        (_, Scheme::Light) => [
            accent.mix_srgb(with, 0.095),
            accent.mix_srgb(with, 0.41),
            accent
                .mix_srgb(with, 0.163)
                .with_alpha(f32::from(0x7b_u8) / 255.0),
        ],
        (_, Scheme::Dark) => [
            towards(0xe8e8_e8ff, 0.085),
            towards(0xfafa_faff, 0.356),
            towards(0xdddd_ddff, 0.148).with_alpha(f32::from(0x7a_u8) / 255.0),
        ],
    };
    // The disabled switch's line, #000e8c / #5baaff read, within 1 of 255 of its fill moved so
    // (measured, macos-rows.md MAC-64.20).
    let switch_edge_disabled = match (contrast, scheme) {
        (Contrast::Normal, _) => None,
        (_, Scheme::Light) => Some(line(switch_disabled, 0.96, -38.0)),
        (_, Scheme::Dark) => Some(line(switch_disabled, 1.0, 38.0)),
    };
    // Under Increase Contrast, each within 1 of 255 in every channel of what was read held
    // (measured, macos-rows.md MAC-62.14, MAC-62.16): a box and a circle #002683 / #69a5e7, a
    // slider's filled part #002682 / #68a3e4, the toolbar button #002a90 / #5c9ee5. The chosen
    // segment and a toggle were not read there.
    let [box_pressed, slider_pressed, toolbar_pressed] = match (contrast, scheme) {
        (Contrast::Normal, _) => [
            check_pressed.clone(),
            check_pressed.clone(),
            Paint::Solid(toolbar_pressed),
        ],
        (_, Scheme::Light) => [mix(0.407), mix(0.41), mix(0.347)],
        (_, Scheme::Dark) => [
            mix(0.353),
            Paint::Solid(towards(0xf5f5_f5ff, 0.365)),
            mix(0.299),
        ],
    };
    let edge_disabled = on
        .edge_disabled
        .map(|(offset, alpha)| line(disabled, 1.0, offset).with_alpha(alpha));
    let disabled = Paint::Solid(disabled);
    let edge = on.edge.map(|offset| line(checked, 1.0, offset));
    AccentPaints {
        button: solid.clone(),
        button_pressed: Paint::Solid(button_pressed),
        arrow_square: None,
        toggle: check.clone(),
        toggle_pressed: check_pressed.clone(),
        toggle_disabled: disabled.clone(),
        check: check.clone(),
        check_pressed: box_pressed,
        check_disabled: Some(disabled.clone()),
        segment: Some(check),
        segment_pressed: Some(check_pressed),
        // the disabled box's: over the window with the track under it #006cdd7b and #218bff7b,
        // within 3 of 255 (measured, macos-rows.md MAC-62.7)
        segment_disabled: Some(disabled),
        switch: Paint::Solid(switch),
        switch_pressed: Paint::Solid(switch_pressed),
        switch_disabled: Paint::Solid(switch_disabled),
        slider: Paint::Solid(accent.mix_srgb(slider_with, slider_mix)),
        slider_pressed: Some(slider_pressed),
        progress: solid.clone(),
        toolbar: Some([solid, toolbar_pressed]),
        // read at the normal level, at which purple's accent in light is the one it has under
        // Increase Contrast (macos-rows.md MAC-50.1, MAC-65.54)
        menu_row: entry(menu_rows, accent, scheme)
            .filter(|_| contrast == Contrast::Normal)
            .map_or(accent, srgb8),
        menu_row_opaque: menu_row_opaque(accent, scheme, contrast),
        edge,
        edge_disabled,
        button_edge: edge,
        button_text: None,
        check_edge: edge,
        check_edge_disabled: edge_disabled,
        segment_edge: edge,
        segment_edge_pressed: None,
        segment_edge_disabled: edge_disabled,
        switch_edge_disabled,
    }
}

/// macOS 27: macOS 26's but for the disabled parts, the checked toolbar
/// button pressed and the menu's highlighted row (fits-accents.md, 2.2), and
/// for the line of Increase Contrast, which it has not (macos-rows.md
/// MAC-57.27).
pub(super) fn golden_gate(accent: Color, scheme: Scheme, contrast: Contrast) -> AccentPaints {
    let with = mixed_in(scheme);
    let on = OnLook::new(scheme, contrast);
    let [_, disabled_alpha] = on.disabled_alphas;
    let disabled = accent
        .mix_srgb(with, on.disabled)
        .with_alpha(disabled_alpha);
    let (switch_disabled, toolbar_pressed) = match scheme {
        Scheme::Light => (
            accent.mix_srgb(with, 0.051).with_alpha(180.0 / 255.0),
            line(accent, 1.0, -20.0),
        ),
        Scheme::Dark => (
            accent
                .mix_srgb(srgb8(0xbdbd_bdff), 0.062)
                .with_alpha(181.0 / 255.0),
            line(accent, 1.0, 20.0),
        ),
    };
    // Under Increase Contrast over the window #4169cb, which the switched on button's mix misses by
    // 3 levels of blue, and #2e69aa, which it gives: the switch's own reading and the later one
    // (derived, macos-rows.md MAC-58.50; the button's, MAC-57.28).
    let switch_disabled = match (contrast, scheme) {
        (Contrast::Normal, _) => switch_disabled,
        (_, Scheme::Light) => accent.mix_srgb(with, 0.16).with_alpha(disabled_alpha),
        (_, Scheme::Dark) => disabled,
    };
    AccentPaints {
        // macOS 26's mix at another alpha: #0075f5b3 and #0b80ffb4 on the default accent (measured,
        // macos-rows.md MAC-57.23)
        toggle_disabled: Paint::Solid(disabled),
        // no accent (macos-rows.md MAC-56.2, MAC-57.38)
        check_disabled: None,
        // the disabled toggle's: with the track under it #0071edb9 and #1384feba, under Increase
        // Contrast #0033b3c9 and #408ce1c8, each within 2 of 255 (measured, macos-rows.md
        // MAC-66.9, MAC-65.12)
        segment_disabled: Some(Paint::Solid(disabled)),
        // Increase Contrast's held looks were read on macOS 26 alone (macos-rows.md MAC-62.14)
        check_pressed: Paint::Solid(accent.mix_srgb(with, CHECKED_PRESSED_MIX)),
        slider_pressed: Some(Paint::Solid(accent.mix_srgb(with, CHECKED_PRESSED_MIX))),
        switch_disabled: Paint::Solid(switch_disabled),
        toolbar: Some([Paint::Solid(accent), Paint::Solid(toolbar_pressed)]),
        menu_row: accent,
        menu_row_opaque: None,
        edge: None,
        edge_disabled: None,
        button_edge: None,
        check_edge: None,
        check_edge_disabled: None,
        segment_edge: None,
        segment_edge_disabled: None,
        switch_edge_disabled: None,
        ..tahoe(accent, scheme, contrast)
    }
}

/// macOS 12 to 15, read on 15 (fits-accents.md, 3); under Increase Contrast
/// the parts [`Contrasted`] holds, from the eight accents there.
pub(super) fn monterey(accent: Color, scheme: Scheme, contrast: Contrast) -> AccentPaints {
    let normal = monterey_at_normal_contrast(accent, scheme);
    if contrast == Contrast::Normal {
        return normal;
    }
    // A menu's highlighted row was read at the normal level, at which purple's accent in light is
    // the one it has here (macos-rows.md MAC-50.1, MAC-65.54).
    let paints = AccentPaints {
        menu_row: accent,
        menu_row_opaque: None,
        ..normal
    };
    let table = match scheme {
        Scheme::Light => &CONTRASTED_LIGHT,
        Scheme::Dark => &CONTRASTED_DARK,
    };
    let read = table
        .iter()
        .find(|read| srgb8(read.accent).to_srgb8() == accent.to_srgb8());
    let Some(read) = read else {
        return paints;
    };
    let button = gradient(read.button, None);
    let switch = gradient(read.switch, None);
    AccentPaints {
        // the default button's within 1 of 255 (MAC-64.19), under the other accents within 5
        // (MAC-65.55)
        arrow_square: Some(button.clone()),
        toggle: button.clone(),
        toggle_pressed: gradient(read.toggle_pressed, None),
        button,
        button_pressed: gradient(read.button_pressed, None),
        button_edge: read.edge.map(srgb8),
        button_text: read.button_text.map(srgb8),
        check: gradient(read.check, None),
        check_pressed: gradient(read.check_pressed, None),
        check_edge: read.check_edge.map(srgb8),
        // the held switch was read under blue alone: another accent's stays as it is at rest
        switch_pressed: read
            .switch_pressed
            .map_or_else(|| switch.clone(), |stops| gradient(stops, None)),
        switch,
        switch_disabled: gradient(read.switch_disabled, Some(read.switch_disabled_alpha)),
        slider: Paint::Solid(srgb8(read.filled)),
        progress: Paint::Solid(read.progress),
        ..paints
    }
}

/// What macOS 15 paints under Increase Contrast from one of the eight accents
/// of System Settings there, whose own values its tables have as keys: in the
/// order of [`ACCENTS_LIGHT`] (measured, measured/macos-rows.md MAC-65.54 to
/// MAC-65.56, each gradient's rows within 3.6 of 255). Blue's are an earlier
/// reading's, which the later one confirms within 2 (MAC-60.57, MAC-64.18 to
/// MAC-64.20).
struct Contrasted {
    accent: u32,
    button: Stops,
    /// The default button held, and a button that is on held.
    button_pressed: Stops,
    toggle_pressed: Stops,
    /// Their line, at rest and held; `None` where their outermost rows alone
    /// are darker, black at about 0.07 above and 0.13 below over the fill.
    edge: Option<u32>,
    /// The label on them, where the accent's white cannot be read there.
    button_text: Option<u32>,
    /// The box and the circle, on, and their line.
    check: Stops,
    check_pressed: Stops,
    check_edge: Option<u32>,
    switch: Stops,
    /// `None` where it was not read.
    switch_pressed: Option<Stops>,
    /// Disabled, and the strength it is drawn at.
    switch_disabled: Stops,
    switch_disabled_alpha: u8,
    /// The filled part of a slider, and a progress bar's.
    filled: u32,
    progress: Color,
}

/// An accent whose button, box and circle are filled alike, whose disabled
/// switch is the one at rest at half strength, and whose slider and progress
/// bar are filled alike: each but blue, and graphite in dark.
const fn contrasted(
    accent: u32,
    button: Stops,
    held: Stops,
    switch: Stops,
    filled: u32,
    edge: Option<u32>,
) -> Contrasted {
    Contrasted {
        accent,
        button,
        button_pressed: held,
        toggle_pressed: held,
        edge,
        button_text: None,
        check: button,
        check_pressed: held,
        check_edge: edge,
        switch,
        switch_pressed: None,
        switch_disabled: switch,
        switch_disabled_alpha: 0x80,
        filled,
        progress: srgb8(filled),
    }
}

const CONTRASTED_LIGHT: [Contrasted; 8] = [
    contrasted(
        0x6b6b_6bff,
        &[(0.0, 0x6868_68ff), (1.0, 0x4b4b_4bff)],
        &[(0.0, 0x3e3e_3eff), (1.0, 0x2d2d_2dff)],
        &[(0.0, 0x4a4a_4aff), (1.0, 0x6767_67ff)],
        0x5959_59ff,
        None,
    ),
    contrasted(
        0xc426_2bff,
        &[(0.0, 0xaa15_1aff), (1.0, 0x8410_15ff)],
        &[(0.0, 0x660c_0fff), (1.0, 0x500a_0dff)],
        &[(0.0, 0x8310_14ff), (1.0, 0xa814_1aff)],
        0x9712_18ff,
        None,
    ),
    contrasted(
        0xbd56_00ff,
        &[(0.0, 0xd55e_00ff), (1.0, 0xa549_00ff)],
        &[(0.0, 0x8039_00ff), (1.0, 0x632c_00ff)],
        &[(0.0, 0xa348_00ff), (1.0, 0xd25d_00ff)],
        0xbd53_00ff,
        None,
    ),
    contrasted(
        0x9c6b_00ff,
        &[(0.0, 0xb379_00ff), (1.0, 0x8b5e_00ff)],
        &[(0.0, 0x6b49_00ff), (1.0, 0x5338_00ff)],
        &[(0.0, 0x895d_00ff), (1.0, 0xb178_00ff)],
        0x9f6b_00ff,
        None,
    ),
    contrasted(
        0x3a85_24ff,
        &[(0.0, 0x3f95_20ff), (1.0, 0x3174_1aff)],
        &[(0.0, 0x2659_13ff), (1.0, 0x1d45_10ff)],
        &[(0.0, 0x3072_19ff), (1.0, 0x3e93_21ff)],
        0x3884_1dff,
        None,
    ),
    Contrasted {
        toggle_pressed: &[(0.0, 0x0015_66ff), (1.0, 0x0010_50ff)],
        check: &[(0.0, 0x0162_c5ff), (1.0, 0x004b_96ff)],
        check_pressed: &[(0.0, 0x013b_76ff), (1.0, 0x002e_5aff)],
        switch_pressed: Some(&[(0.0, 0x002d_59ff), (1.0, 0x003a_74ff)]),
        switch_disabled: &[(0.0, 0x001c_89ff), (1.0, 0x0022_a3ff)],
        ..contrasted(
            0x0040_ddff,
            &[(0.0, 0x0022_a8ff), (1.0, 0x001b_88ff)],
            &[(0.0, 0x003a_73ff), (1.0, 0x002e_5cff)],
            &[(0.0, 0x004a_95ff), (1.0, 0x0061_c2ff)],
            0x001f_98ff,
            None,
        )
    },
    contrasted(
        0x953d_96ff,
        &[(0.0, 0x822d_81ff), (1.0, 0x6522_65ff)],
        &[(0.0, 0x4e1b_4dff), (1.0, 0x3d15_3cff)],
        &[(0.0, 0x6423_63ff), (1.0, 0x802c_80ff)],
        0x7428_73ff,
        None,
    ),
    contrasted(
        0xcf30_7aff,
        &[(0.0, 0xb91d_6eff), (1.0, 0x8f16_56ff)],
        &[(0.0, 0x6f11_42ff), (1.0, 0x560d_34ff)],
        &[(0.0, 0x8e16_55ff), (1.0, 0xb61c_6dff)],
        0xa41a_62ff,
        None,
    ),
];

const CONTRASTED_DARK: [Contrasted; 8] = [
    // Graphite's button is white and its box and its circle are blue. The text on that white was
    // not read: black, as an explicit accent's text on white is (`text_on_accent`). The bar's
    // #ffffffa8 holds the groove's #ffffff26 under it, as its white at the normal level does.
    Contrasted {
        button_text: Some(0x0000_00ff),
        check: &[(0.0, 0x177c_e8ff), (1.0, 0x166e_ccff)],
        check_pressed: &[(0.0, 0x25a2_f5ff), (1.0, 0x2093_e4ff)],
        check_edge: Some(0x6eb1_ffff),
        switch_disabled_alpha: 0x4d,
        progress: layer_above(srgb8(0xffff_ffa8), srgb8(0xffff_ff26)),
        ..contrasted(
            0x7575_75ff,
            &[(0.0, 0xffff_ffff)],
            &[(0.0, 0xe6e6_e6ff)],
            &[(0.0, 0xffff_ffff)],
            0xffff_ffcc,
            Some(0xffff_ffff),
        )
    },
    contrasted(
        0xdd36_3cff,
        &[(0.0, 0xd033_39ff), (1.0, 0xb62c_32ff)],
        &[(0.0, 0xde41_49ff), (1.0, 0xce3a_42ff)],
        &[(0.0, 0xb52c_31ff), (1.0, 0xcf32_39ff)],
        0xce32_38ff,
        Some(0xee81_85ff),
    ),
    contrasted(
        0xb75e_10ff,
        &[(0.0, 0xce61_00ff), (1.0, 0xb554_00ff)],
        &[(0.0, 0xdb6a_0aff), (1.0, 0xcc61_07ff)],
        &[(0.0, 0xb454_00ff), (1.0, 0xcd5f_00ff)],
        0xcc5f_00ff,
        Some(0xeda1_5cff),
    ),
    contrasted(
        0x9b6d_05ff,
        &[(0.0, 0xa476_09ff), (1.0, 0x9068_09ff)],
        &[(0.0, 0xb181_17ff), (1.0, 0xa476_13ff)],
        &[(0.0, 0x8f68_09ff), (1.0, 0xa375_0aff)],
        0xa275_0aff,
        Some(0xcfb0_65ff),
    ),
    contrasted(
        0x3a85_24ff,
        &[(0.0, 0x498b_35ff), (1.0, 0x3f7a_30ff)],
        &[(0.0, 0x5898_43ff), (1.0, 0x508d_3dff)],
        &[(0.0, 0x3f79_2eff), (1.0, 0x488a_36ff)],
        0x4889_35ff,
        Some(0x90be_83ff),
    ),
    Contrasted {
        check: &[(0.0, 0x127d_ebff), (1.0, 0x106c_cdff)],
        check_pressed: &[(0.0, 0x218e_f8ff), (1.0, 0x1981_e6ff)],
        switch_pressed: Some(&[(0.0, 0x1a81_e5ff), (1.0, 0x1f8d_f7ff)]),
        switch_disabled: &[(0.0, 0x1270_cfff), (1.0, 0x147c_e5ff)],
        ..contrasted(
            0x1774_daff,
            &[(0.0, 0x127b_e8ff), (1.0, 0x106e_d0ff)],
            &[(0.0, 0x1f8d_f6ff), (1.0, 0x1b82_e8ff)],
            &[(0.0, 0x106c_cbff), (1.0, 0x127c_eaff)],
            0x127b_e7ff,
            Some(0x6bb4_ffff),
        )
    },
    contrasted(
        0xc131_c3ff,
        &[(0.0, 0xa548_a6ff), (1.0, 0x913f_93ff)],
        &[(0.0, 0xaf55_b3ff), (1.0, 0xa34c_a7ff)],
        &[(0.0, 0x903f_91ff), (1.0, 0xa447_a6ff)],
        0xa347_a5ff,
        Some(0xd190_d2ff),
    ),
    contrasted(
        0xd431_7dff,
        &[(0.0, 0xd834_81ff), (1.0, 0xbd2d_72ff)],
        &[(0.0, 0xe542_92ff), (1.0, 0xd53b_87ff)],
        &[(0.0, 0xbc2d_71ff), (1.0, 0xd734_81ff)],
        0xd534_80ff,
        Some(0xf382_b8ff),
    ),
];

/// What [`monterey`] paints where [`Contrasted`] holds nothing.
fn monterey_at_normal_contrast(accent: Color, scheme: Scheme) -> AccentPaints {
    // The disabled toggle holds no accent: white at 0xe5 and at half alpha (os-probe run
    // 41006842699, the captures MAC-50.9 names, `regular-toggle_on` disabled, read 2027-01-01).
    let (tables, toggle_disabled) = match scheme {
        Scheme::Light => (&MONTEREY_LIGHT, 0xe5e5_e580),
        Scheme::Dark => (&MONTEREY_DARK, 0xffff_ff40),
    };
    let plain = Paint::Solid(accent);
    let of = |table: &Table<Stops>| {
        entry(table, accent, scheme).map_or_else(|| plain.clone(), |stops| gradient(stops, None))
    };
    let one = |table: &Table<u32>| entry(table, accent, scheme).map_or(accent, srgb8);
    let button = of(tables.button);
    let button_pressed = of(tables.check_pressed);
    let filled = Paint::Solid(one(tables.filled));
    // Graphite's translucent white in dark is halved as the others' opaque stops are.
    let disabled = entry(tables.switch, accent, scheme).map_or_else(
        || Paint::Solid(accent.with_alpha(f32::from(0x80_u8) / 255.0)),
        |stops| {
            let alpha = if matches!(stops, [_]) { 0x40 } else { 0x80 };
            gradient(stops, Some(alpha))
        },
    );
    AccentPaints {
        // The default button's gradient, within 4 of 255 in its rows; graphite's white in dark
        // too, which with the button's own #ffffff3f under it gives the #ffffffa0 read within 1
        // (macos-rows.md MAC-50.3, MAC-50.5, `popup_arrow_cell`).
        arrow_square: Some(button.clone()),
        toggle: button.clone(),
        toggle_pressed: button_pressed.clone(),
        toggle_disabled: Paint::Solid(srgb8(toggle_disabled)),
        button,
        button_pressed: button_pressed.clone(),
        check: of(tables.check),
        check_pressed: button_pressed,
        check_disabled: None,
        segment: None,
        segment_pressed: None,
        segment_disabled: None,
        switch: of(tables.switch),
        switch_pressed: of(tables.switch_pressed),
        switch_disabled: disabled,
        slider: filled.clone(),
        // as at rest (MAC-51.1)
        slider_pressed: None,
        progress: filled,
        toolbar: None,
        menu_row: one(tables.menu_row),
        menu_row_opaque: menu_row_opaque(accent, scheme, Contrast::Normal),
        edge: None,
        edge_disabled: None,
        button_edge: None,
        button_text: None,
        check_edge: None,
        check_edge_disabled: None,
        segment_edge: None,
        segment_edge_pressed: None,
        segment_edge_disabled: None,
        switch_edge_disabled: None,
    }
}

/// The tables of macOS 15 in one scheme.
struct Tables {
    button: &'static Table<Stops>,
    check: &'static Table<Stops>,
    /// The default button, the toggle, the box and the circle, pressed.
    check_pressed: &'static Table<Stops>,
    switch: &'static Table<Stops>,
    switch_pressed: &'static Table<Stops>,
    /// The filled part of a slider and of a progress bar.
    filled: &'static Table<u32>,
    menu_row: &'static Table<u32>,
}

const MONTEREY_LIGHT: Tables = Tables {
    button: &G1,
    check: &G1,
    check_pressed: &G3,
    switch: &G2,
    switch_pressed: &G4,
    filled: &FILLED_LIGHT,
    menu_row: &MENU_ROW_MONTEREY_LIGHT,
};

const MONTEREY_DARK: Tables = Tables {
    button: &G5,
    check: &G6,
    check_pressed: &G8,
    switch: &G7,
    switch_pressed: &G9,
    filled: &FILLED_DARK,
    menu_row: &MENU_ROW_MONTEREY_DARK,
};

// fits-accents.md, 3.1, the slider's row; the progress bar's is within 1 of it.
const FILLED_LIGHT: Table<u32> = [
    0x9696_96ff,
    0xdd21_28ff,
    0xf671_00ff,
    0xf0b4_02ff,
    0x43af_21ff,
    0x0a82_ffff,
    0xa21c_a6ff,
    0xeb51_99ff,
];
// Graphite's is white at half alpha, as its button's (MAC-50.5): the #ffffff8d read holds the
// groove's #ffffff1a under it.
const FILLED_DARK: Table<u32> = [
    0xffff_ff80,
    0xee40_44ff,
    0xf473_00ff,
    0xeab0_04ff,
    0x4cb1_2dff,
    0x177b_e5ff,
    0xcc2e_cbff,
    0xe64b_91ff,
];

// fits-accents.md, 3.1
const MENU_ROW_MONTEREY_LIGHT: Table<u32> = [
    0xa1a1_a1d8,
    0xdc20_28bf,
    0xf671_00bf,
    0xf0b4_03bf,
    0x43af_21bf,
    0x0b82_ffbf,
    0xa31c_a6bf,
    0xeb51_98bf,
];
const MENU_ROW_MONTEREY_DARK: Table<u32> = [
    0x7373_73d2,
    0xef40_44bf,
    0xf473_00bf,
    0xeab0_04bf,
    0x4cb2_2dbf,
    0x177b_e4bf,
    0xcc2d_cbbf,
    0xe64b_92bf,
];
const MENU_ROW_TAHOE_LIGHT: Table<u32> = [
    0xa2a2_a2d7,
    0xdc20_28bf,
    0xf671_00bf,
    0xf0b4_03bf,
    0x43af_21bf,
    0x0b82_ffbf,
    0xa31c_a6bf,
    0xeb51_98bf,
];
const MENU_ROW_TAHOE_DARK: Table<u32> = [
    0x7575_75d2,
    0xef40_44bf,
    0xf473_00bf,
    0xeab0_04bf,
    0x4cb2_2dbf,
    0x1769_e6bf,
    0xcc2d_cbbf,
    0xe64b_92bf,
];

// `menu.item(HOVER).fill` with Reduce Transparency on, macOS 15 and 26 alike but for blue's in
// dark, which each scheme states (measured, macos-rows.md MAC-65.23)
const MENU_ROW_OPAQUE_LIGHT: Table<Option<u32>> = [
    Some(0xb6b6_b6ff),
    Some(0xc115_1aff),
    Some(0xd860_00ff),
    Some(0xd49e_00ff),
    Some(0x3398_15ff),
    None,
    Some(0x8d10_8fff),
    Some(0xce41_82ff),
];
const MENU_ROW_OPAQUE_DARK: Table<Option<u32>> = [
    Some(0x7878_78ff),
    Some(0xda29_2cff),
    Some(0xe05f_00ff),
    Some(0xd69d_00ff),
    Some(0x349c_16ff),
    None,
    Some(0xb717_b5ff),
    Some(0xd234_7aff),
];

/// A menu's highlighted row on an opaque panel, under Increase Contrast read
/// with the default accent alone, which the scheme states.
fn menu_row_opaque(accent: Color, scheme: Scheme, contrast: Contrast) -> Option<Color> {
    let rows = match (contrast, scheme) {
        (Contrast::Normal, Scheme::Light) => &MENU_ROW_OPAQUE_LIGHT,
        (Contrast::Normal, Scheme::Dark) => &MENU_ROW_OPAQUE_DARK,
        _ => return None,
    };
    entry(rows, accent, scheme).flatten().map(srgb8)
}

// fits-accents.md, 3.2, each table under its name there
const G1: Table<Stops> = [
    &[(0.0, 0x8f8f_8fff), (1.0, 0x7b7b_7bff)],
    &[(0.0, 0xe23f_45ff), (1.0, 0xdb17_1dff)],
    &[(0.0, 0xf685_22ff), (0.76, 0xf671_00ff), (1.0, 0xf66b_00ff)],
    &[(0.0, 0xf3be_26ff), (0.79, 0xf0b4_00ff), (1.0, 0xefb1_00ff)],
    &[(0.0, 0x5dbb_40ff), (1.0, 0x3aab_18ff)],
    &[(0.0, 0x2c93_ffff), (0.98, 0x0079_ffff), (1.0, 0x0079_ffff)],
    &[(0.0, 0xb03b_b3ff), (1.0, 0x9f12_a2ff)],
    &[(0.0, 0xed69_a7ff), (1.0, 0xea4a_94ff)],
];
const G2: Table<Stops> = [
    &[(0.0, 0x7979_79ff), (1.0, 0x8f8f_8fff)],
    &[(0.0, 0xdb13_19ff), (1.0, 0xe13e_45ff)],
    &[(0.0, 0xf569_00ff), (0.32, 0xf672_00ff), (1.0, 0xf784_22ff)],
    &[(0.0, 0xf0b0_00ff), (0.28, 0xf1b4_00ff), (1.0, 0xf2be_25ff)],
    &[(0.0, 0x37aa_13ff), (1.0, 0x5dba_3fff)],
    &[(0.0, 0x0078_ffff), (0.1, 0x007a_ffff), (1.0, 0x2b93_ffff)],
    &[(0.0, 0x9d0d_9fff), (1.0, 0xaf3b_b3ff)],
    &[(0.0, 0xea47_92ff), (1.0, 0xed69_a6ff)],
];
const G3: Table<Stops> = [
    &[(0.0, 0x7b7b_7bff), (1.0, 0x6767_67ff)],
    &[(0.0, 0xcd29_30ff), (0.6, 0xca14_1aff)],
    &[(0.0, 0xe26e_0dff), (0.35, 0xe268_00ff), (0.6, 0xe263_00ff)],
    &[(0.0, 0xdea8_10ff), (0.39, 0xdda6_00ff), (1.0, 0xdca3_00ff)],
    &[(0.0, 0x48a5_28ff), (0.6, 0x369e_15ff)],
    &[(0.0, 0x177f_ebff), (0.55, 0x0071_ebff), (1.0, 0x0065_ebff)],
    &[(0.0, 0x9a25_9dff), (0.6, 0x9310_96ff)],
    &[(0.0, 0xda53_92ff), (0.65, 0xd743_88ff)],
];
const G4: Table<Stops> = [
    &[(0.0, 0x6565_65ff), (1.0, 0x7b7b_7bff)],
    &[(0.35, 0xca14_19ff), (1.0, 0xcc24_2cff)],
    &[(0.0, 0xe360_00ff), (0.7, 0xe367_00ff), (1.0, 0xe36a_0aff)],
    &[(0.0, 0xdea3_00ff), (0.64, 0xdea5_00ff), (1.0, 0xdda6_0dff)],
    &[(0.4, 0x349e_14ff), (1.0, 0x45a5_27ff)],
    &[(0.0, 0x0064_ebff), (0.51, 0x0072_ebff), (1.0, 0x187f_ebff)],
    &[(0.4, 0x9310_95ff), (1.0, 0x9721_9eff)],
    &[(0.3, 0xd742_87ff), (1.0, 0xd950_90ff)],
];
const G5: Table<Stops> = [
    &[(0.0, 0xffff_ff80)],
    &[(0.0, 0xf240_45ff), (1.0, 0xd438_3cff)],
    &[(0.0, 0xf874_00ff), (1.0, 0xd966_00ff)],
    &[(0.0, 0xedb3_04ff), (1.0, 0xd09c_04ff)],
    &[(0.0, 0x4cb4_2dff), (1.0, 0x439d_28ff)],
    &[(0.0, 0x187c_e8ff), (1.0, 0x146c_ccff)],
    &[(0.0, 0xcf2e_ceff), (1.0, 0xb528_b4ff)],
    &[(0.0, 0xea4c_93ff), (1.0, 0xcc42_81ff)],
];
const G6: Table<Stops> = [
    &[(0.0, 0xffff_ff80)],
    &[(0.0, 0xf242_45ff), (1.0, 0xd438_3cff)],
    &[(0.0, 0xf875_00ff), (1.0, 0xd965_00ff)],
    &[(0.0, 0xeeb3_05ff), (1.0, 0xcf9b_03ff)],
    &[(0.0, 0x4db4_2dff), (1.0, 0x429d_28ff)],
    &[(0.0, 0x176c_eaff), (1.0, 0x145d_ccff)],
    &[(0.0, 0xcf2f_ceff), (1.0, 0xb528_b4ff)],
    &[(0.0, 0xea4c_94ff), (1.0, 0xcc43_81ff)],
];
const G7: Table<Stops> = [
    &[(0.0, 0xffff_ff80)],
    &[(0.0, 0xd138_3cff), (1.0, 0xf140_45ff)],
    &[(0.0, 0xd665_00ff), (1.0, 0xf774_00ff)],
    &[(0.0, 0xcd9c_04ff), (1.0, 0xebb1_04ff)],
    &[(0.0, 0x429b_27ff), (1.0, 0x4cb3_2dff)],
    &[(0.0, 0x145c_caff), (1.0, 0x176b_e9ff)],
    &[(0.0, 0xb328_b1ff), (1.0, 0xcd2e_ceff)],
    &[(0.0, 0xc941_7fff), (1.0, 0xe84c_93ff)],
];
const G8: Table<Stops> = [
    &[(0.0, 0xffff_ff9e)],
    &[(0.0, 0xff4f_57ff), (1.0, 0xef46_4dff)],
    &[(0.0, 0xff7d_00ff), (0.38, 0xff79_00ff), (1.0, 0xf373_00ff)],
    &[(0.0, 0xfabb_12ff), (1.0, 0xe9ad_0dff)],
    &[(0.0, 0x5dc2_3cff), (1.0, 0x53b3_33ff)],
    &[(0.0, 0x257d_f6ff), (1.0, 0x1e71_e5ff)],
    &[(0.0, 0xd93c_dbff), (1.0, 0xcb34_cdff)],
    &[(0.0, 0xf75a_a4ff), (1.0, 0xe651_97ff)],
];
const G9: Table<Stops> = [
    &[(0.0, 0xffff_ff9e)],
    &[(0.0, 0xed46_4dff), (1.0, 0xfe4e_56ff)],
    &[(0.0, 0xf273_00ff), (0.7, 0xff79_00ff), (1.0, 0xff7c_00ff)],
    &[(0.0, 0xe8ad_0dff), (1.0, 0xf9bb_10ff)],
    &[(0.0, 0x53b2_34ff), (1.0, 0x5cc1_3bff)],
    &[(0.0, 0x1f71_e4ff), (1.0, 0x247b_f5ff)],
    &[(0.0, 0xca35_caff), (1.0, 0xd73a_dcff)],
    &[(0.0, 0xe550_96ff), (1.0, 0xf659_a4ff)],
];
