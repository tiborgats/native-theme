//! What GNOME derives from the accent (gnome.md 1.3, 1.6, 1.7, 3.6, 3.7,
//! 3.18), for its nine accents, under a palette and beside one.

use super::tests::{distinct_palette, solid};
use super::*;

use crate::preset::Theme;
use crate::query::ListQuery;

/// GNOME's nine accents, as its portal sends them and libadwaita fills with
/// them (gnome-rows.md GN-72, measured).
const ACCENTS: [(&str, u32); 9] = [
    ("blue", 0x3584_e4ff),
    ("teal", 0x2190_a4ff),
    ("green", 0x3a94_4aff),
    ("yellow", 0xc888_00ff),
    ("orange", 0xed5b_00ff),
    ("red", 0xe62d_42ff),
    ("pink", 0xd561_99ff),
    ("purple", 0x9141_acff),
    ("slate", 0x6f83_96ff),
];

const SCHEMES: [Scheme; 2] = [Scheme::Light, Scheme::Dark];

/// The preset with `accent` as the system's.
fn with_system_accent(accent: Color, scheme: Scheme) -> ResolvedTheme {
    Theme::preset(Preset::Adwaita)
        .with_system_overrides(SystemOverrides {
            accent: Some(accent),
            ..SystemOverrides::default()
        })
        .resolve(&ThemeContext::default().with_scheme(scheme))
}

/// `color` at `alpha`, 8-bit.
fn at(color: Color, alpha: u8) -> Color {
    let [r, g, b, _] = color.to_srgb8();
    Color::from_srgb8(r, g, b, alpha)
}

/// GNOME's own blue as the system's accent gives exactly the preset: what the
/// preset states by hand for its blue is what its functions derive. Without
/// the derived link, or with a tint laid in one of the two places only, the
/// themes differ.
#[test]
fn gnome_s_blue_as_the_system_s_accent_is_the_preset() {
    for scheme in SCHEMES {
        for contrast in [Contrast::Normal, Contrast::High] {
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_contrast(contrast);
            let preset = Theme::preset(Preset::Adwaita).resolve(&ctx);
            let read = Theme::preset(Preset::Adwaita)
                .with_system_overrides(SystemOverrides {
                    accent: Some(srgb8(0x3584_e4ff)),
                    ..SystemOverrides::default()
                })
                .resolve(&ctx);
            assert_eq!(read, preset, "{scheme:?} {contrast:?}");
        }
    }
}

/// Each of the nine accents fills the accent's places, tints the selected row
/// at 25, 32 and 39 % and the selected text at 30 %, each in the text's own
/// colour, and gives the links and the focus ring its standalone colour; the
/// accent's text stays white, on yellow too (GN-3). A tint left at the
/// preset's blue, or a solid one, fails for the eight others.
#[test]
fn all_nine_accents_reach_every_derived_colour() {
    for scheme in SCHEMES {
        let text = Theme::preset(Preset::Adwaita)
            .resolve(&ThemeContext::default().with_scheme(scheme))
            .typography
            .body
            .color;
        for (name, accent) in ACCENTS {
            let accent = srgb8(accent);
            let theme = with_system_accent(accent, scheme);
            let (colors, own) = (&theme.colors, standalone(accent, scheme));
            assert_eq!(colors.accent.fill, accent, "{name}");
            assert_eq!(colors.accent.foreground, Color::WHITE, "{name}");
            let row = at(accent, 0x40);
            assert_eq!(
                colors.selection,
                SelectionColors::new(row, text, Some(row), Some(text)),
                "{scheme:?} {name}"
            );
            assert_eq!(
                colors.text_selection,
                SelectionColors::new(
                    at(accent, 0x4d),
                    text,
                    Some(layer_of(text, 0.1)),
                    Some(text)
                ),
                "{scheme:?} {name}"
            );
            for (state, alpha) in [
                (WidgetState::SELECTED, 0x40),
                (WidgetState::SELECTED | WidgetState::HOVER, 0x52),
                (WidgetState::SELECTED | WidgetState::PRESSED, 0x63),
                (
                    WidgetState::SELECTED | WidgetState::HOVER | WidgetState::DISABLED,
                    0x40,
                ),
            ] {
                let query = ListQuery::new(state);
                assert_eq!(
                    solid(&theme.list.highlight(query).fill),
                    Some(at(accent, alpha)),
                    "{scheme:?} {name} {state:?}"
                );
                assert_eq!(theme.list.item_label(query).color, text);
            }
            assert_eq!(colors.link, own, "{scheme:?} {name}");
            assert_eq!(colors.focus_ring, at(own, 0x80), "{scheme:?} {name}");
            assert_eq!(
                theme.expander.arrow(WidgetState::OPEN).color,
                own,
                "{scheme:?} {name}"
            );
        }
    }
}

/// The links of the accents that were measured (GN-3: purple, slate, yellow;
/// GN-59: blue, hovered and visited). Hovered and visited colours derived
/// from the clamped or the rounded standalone colour miss the blue's.
#[test]
fn a_link_s_colours_are_the_measured_ones() {
    for (scheme, accent, want) in [
        (Scheme::Light, 0x3584_e4ff, 0x0461_beff),
        (Scheme::Dark, 0x3584_e4ff, 0x81d0_ffff),
        (Scheme::Light, 0x9141_acff, 0x8939_a4ff),
        (Scheme::Dark, 0x9141_acff, 0xfba7_ffff),
        (Scheme::Light, 0x6f83_96ff, 0x5266_78ff),
        (Scheme::Dark, 0xc888_00ff, 0xffc0_57ff),
    ] {
        let theme = with_system_accent(srgb8(accent), scheme);
        assert_eq!(theme.colors.link, srgb8(want), "{scheme:?} {accent:08x}");
    }
    for (scheme, hovered, visited) in [
        (Scheme::Light, 0x006a_dbff, 0x0351_9ff5),
        (Scheme::Dark, 0xcced_ffff, 0x9ada_ffff),
    ] {
        let theme = with_system_accent(srgb8(0x3584_e4ff), scheme);
        let label = |state| theme.link.label(state).color;
        assert_eq!(label(WidgetState::HOVER), srgb8(hovered), "{scheme:?}");
        assert_eq!(label(WidgetState::VISITED), srgb8(visited), "{scheme:?}");
        assert_eq!(theme.colors.link_visited, Some(srgb8(visited)));
    }
}

/// An accent without a hue, white or black, whose lightness is at an end of
/// HSL's, gives finite greys: without the guard the division by the chroma's
/// reach there gives a wild channel.
#[test]
fn a_grey_accent_s_hovered_link_is_grey() {
    for scheme in SCHEMES {
        for accent in [Color::WHITE, Color::BLACK, srgb8(0x8080_80ff)] {
            let theme = with_system_accent(accent, scheme);
            let [r, g, b, a] = theme.link.label(WidgetState::HOVER).color.to_srgb8();
            assert!(
                r.abs_diff(g) <= 1 && g.abs_diff(b) <= 1,
                "{scheme:?} {accent:?}"
            );
            assert_eq!(a, 0xff);
        }
    }
}

/// The selected side bar item is the text at 10, 13 and 19 %, in its own
/// colour (gnome.md 3.6), whatever the accent; under a palette, of the
/// palette's text. The selection's colour there, as up to 0.8.3, follows the
/// accent.
#[test]
fn the_side_bar_s_selection_never_follows_the_accent() {
    for (scheme, rest, hovered, pressed) in [
        (Scheme::Light, 0x0000_0614, 0x0000_061b, 0x0000_0627),
        (Scheme::Dark, 0xffff_ff1a, 0xffff_ff21, 0xffff_ff30),
    ] {
        let selected = WidgetState::SELECTED;
        for (_, accent) in ACCENTS {
            let theme = with_system_accent(srgb8(accent), scheme);
            for (state, want) in [
                (selected, rest),
                (selected | WidgetState::HOVER, hovered),
                (selected | WidgetState::PRESSED, pressed),
                (selected | WidgetState::HOVER | WidgetState::DISABLED, rest),
            ] {
                assert_eq!(
                    solid(&theme.sidebar.item(state).fill),
                    Some(srgb8(want)),
                    "{scheme:?} {state:?}"
                );
            }
        }
        let p = distinct_palette(scheme);
        let theme = Theme::preset(Preset::Adwaita)
            .with_palette(p.clone())
            .resolve(&ThemeContext::default().with_scheme(scheme));
        assert_eq!(
            solid(&theme.sidebar.item(selected).fill),
            Some(layer_of(p.foreground, 0.1))
        );
        assert_eq!(theme.sidebar.item_label(selected).color, p.foreground);
    }
}

/// A palette keeps the link and the selection it brings, in every state of a
/// row, its hovered and visited link derived from its own link where that is
/// readable on the palette ([`Palette::link_shade`]); an accent given beside it replaces them with the accent's.
#[test]
fn a_palette_s_link_and_selection_give_way_to_an_accent_beside_it_alone() {
    for scheme in SCHEMES {
        let p = distinct_palette(scheme);
        let ctx = ThemeContext::default().with_scheme(scheme);
        let palette = Theme::preset(Preset::Adwaita).with_palette(p.clone());
        let system = SystemOverrides {
            accent: Some(srgb8(0x9141_acff)),
            ..SystemOverrides::default()
        };
        let hovered = WidgetState::SELECTED | WidgetState::HOVER;
        for theme in [
            palette.clone().resolve(&ctx),
            palette.clone().with_system_overrides(system).resolve(&ctx),
        ] {
            assert_eq!(theme.colors.link, p.link, "{scheme:?}");
            assert_eq!(
                theme.link.label(WidgetState::HOVER).color,
                p.link_shade(layer_of(link_hovered(p.link), 1.0))
            );
            assert_eq!(
                theme.colors.link_visited,
                Some(p.link_shade(layer_of(p.link.mix_srgb(p.foreground, 0.2), 1.0)))
            );
            for state in [WidgetState::SELECTED, hovered] {
                assert_eq!(
                    solid(&theme.list.highlight(ListQuery::new(state)).fill),
                    Some(p.selection_bg),
                    "{scheme:?} {state:?}"
                );
            }
        }
        let accent = srgb8(0x2190_a4ff);
        let beside = palette.with_accent(accent).resolve(&ctx);
        assert_eq!(beside.colors.link, standalone(accent, scheme));
        assert_eq!(
            solid(&beside.list.highlight(ListQuery::new(hovered)).fill),
            Some(at(accent, 0x52))
        );
    }
}
