use super::*;

use crate::platform::kcu_overlay::{raster_composite, raster_source8};
use crate::platform::vectors;
use crate::preset::Theme;
use crate::query::{
    ButtonKind, ButtonQuery, Contrast, InputVariant, ListQuery, MotionPreference, StatusQuery,
    StyleQuery, TabQuery, TabVariant,
};
use crate::reader::KdeColorEffects;
use crate::reader::{OsSelectionColors, OsSurfaceOverrides, SystemOverrides};
use crate::style::{
    IconStated, IndicatorFill, IndicatorPass, PartStated, fade_states, indicator_passes,
    scrollbar_thumb_line_states,
};

/// A test's result.
type TestResult = Result<(), Box<dyn std::error::Error>>;

/// How far a layout sum may lie from Breeze's whole pixels: the 1.001 pens' and margins' f32 sums
/// carry rounding of about 1e-5 px, and a missed compensation is 0.001 px at least
/// (`reviews/design-frame-pen.md` §5).
const LAYOUT_TOLERANCE: f32 = 1e-4;

/// Whether `got` is `want` within [`LAYOUT_TOLERANCE`].
fn about(got: f32, want: f32) -> bool {
    (got - want).abs() <= LAYOUT_TOLERANCE
}

const SELECTION: Color = Color::rgb(0.0, 0.0, 1.0);
const DECORATION_FOCUS: Color = Color::rgb(0.0, 1.0, 0.0);
const PORTAL_ACCENT: Color = Color::rgb(1.0, 0.0, 0.0);

/// The light theme of [`system`].
fn with_system(accent: Option<Color>) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system(accent))
        .resolve(&ThemeContext::light())
}

/// A light system stating a selection colour and a decoration focus colour,
/// with `accent` as its portal accent.
fn system(accent: Option<Color>) -> SystemOverrides {
    let os = OsColors {
        selection: Some(OsSelectionColors {
            background: Some(SELECTION),
            ..OsSelectionColors::default()
        }),
        kde_decoration_focus: Some(DECORATION_FOCUS),
        ..OsColors::default()
    };
    SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
        scheme: Some(Scheme::Light),
        accent,
        ..SystemOverrides::default()
    }
}

/// The flat button draws Breeze's flat frame: nothing at rest and disabled;
/// hovered a Highlight pen; checked ButtonText at FLAT_CHECKED_ALPHA in the
/// button's pen; pressed the toolbar's pressed fill in a Highlight pen; checked
/// and disabled the Disabled group's ButtonText at FLAT_CHECKED_ALPHA in the
/// mix of the Disabled Button and ButtonText (breezehelper.cpp:665-712 at
/// breeze 6.8.2), #a8a9aa / #6d6f72 at 0x20 (platform-facts.md §2.1.6), as Qt's raster lays it
/// ([`raster_fill`]).
#[test]
fn a_flat_button_draws_breeze_s_flat_frame() {
    let pen = |stroke: &Stroke| match stroke {
        Stroke::Uniform { color, .. } => Some(*color),
        _ => None,
    };
    for (ctx, c, disabled_checked) in [
        (ThemeContext::light(), LIGHT, 0xa8a9aa),
        (ThemeContext::dark(), DARK, 0x6d6f72),
    ] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let of = |state: WidgetState| {
            let body = theme.button.body(ButtonQuery::flat().state(state));
            (body.fill, pen(&body.stroke))
        };
        let (checked, disabled) = (WidgetState::CHECKED, WidgetState::DISABLED);
        assert_eq!(of(WidgetState::NONE), (Paint::None, None));
        assert_eq!(of(disabled), (Paint::None, None));
        assert_eq!(of(disabled | WidgetState::HOVER), (Paint::None, None));
        assert_eq!(
            of(WidgetState::HOVER),
            (
                Paint::Solid(TOOLBAR_BUTTON_HOVER_BACKGROUND),
                Some(c.selection_background)
            )
        );
        assert_eq!(
            of(checked),
            (Paint::Solid(c.toolbar_button_checked), Some(c.button_frame))
        );
        assert_eq!(
            of(WidgetState::PRESSED),
            (
                Paint::Solid(c.toolbar_button_pressed),
                Some(c.selection_background)
            )
        );
        assert_eq!(
            of(checked | disabled),
            (
                Paint::Solid(raster_at(hex(disabled_checked), FLAT_CHECKED_ALPHA)),
                Some(mix(
                    c.button_disabled_background,
                    c.button_disabled_foreground,
                    c.frame_contrast
                ))
            )
        );
        assert_eq!(
            of(checked | disabled | WidgetState::HOVER),
            of(checked | disabled)
        );
    }
}

/// A Primary button keeps its accent fill hovered, pressed and checked, and states it there (its
/// `from_state` fill bit), so that a connector lays it rather than its toolkit's own hover, press
/// or checked fill (iced drew its #008fd2): hovered as Breeze's hover changes only the pen
/// (kde.md D25; platform-facts.md §2.3), pressed and checked by the model's design alone
/// (platform-facts.md §2.3), Breeze's own pressed fill (kde-more.md K193) not applied to the
/// Primary. At rest the fill is the variant's, not a state's.
#[test]
fn a_primary_button_states_its_fill_hovered_pressed_and_checked() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let rest = theme.button.body(ButtonQuery::primary());
        assert_eq!(
            rest.fill,
            Paint::Solid(theme.colors.accent.fill),
            "{scheme:?}"
        );
        assert!(!rest.from_state.contains(PartStated::FILL), "{scheme:?}");
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::PRESSED | WidgetState::HOVER,
            WidgetState::PRESSED | WidgetState::CHECKED,
            WidgetState::CHECKED,
            WidgetState::CHECKED | WidgetState::HOVER,
        ] {
            let body = theme.button.body(ButtonQuery::primary().state(state));
            assert_eq!(body.fill, rest.fill, "{scheme:?} {state:?}");
            assert!(
                body.from_state.contains(PartStated::FILL),
                "{scheme:?} {state:?}"
            );
            let asked = theme
                .button
                .body(ButtonQuery::primary().state(state).asking(
                    if state.contains(WidgetState::PRESSED) {
                        WidgetState::PRESSED
                    } else if state.contains(WidgetState::CHECKED) {
                        WidgetState::CHECKED
                    } else {
                        WidgetState::HOVER
                    },
                ));
            assert!(
                asked.from_state.contains(PartStated::FILL),
                "{scheme:?} {state:?} asked"
            );
        }
        let disabled = theme
            .button
            .body(ButtonQuery::primary().state(WidgetState::DISABLED | WidgetState::HOVER));
        assert_ne!(disabled.fill, rest.fill, "{scheme:?}");
    }
}

#[test]
fn a_portal_accent_replaces_the_accent_and_the_selection_but_not_the_kde_frames() {
    for (accent, fill, selection) in [
        (None, DECORATION_FOCUS, SELECTION),
        (Some(PORTAL_ACCENT), PORTAL_ACCENT, PORTAL_ACCENT),
    ] {
        let theme = with_system(accent);
        assert_eq!(theme.colors.accent.fill, fill, "{accent:?}");
        assert_eq!(theme.colors.selection.background, selection, "{accent:?}");
        assert_eq!(theme.colors.text_selection.background, selection);
        assert_eq!(theme.colors.focus_ring, focus_ring_of(selection));
        assert_eq!(
            theme
                .list
                .highlight(ListQuery::new(WidgetState::SELECTED))
                .fill,
            Paint::Solid(selection)
        );
        assert_eq!(
            theme.button.body(ButtonQuery::primary()).fill,
            Paint::Solid(fill)
        );
        // The frames 0.7.2 keeps on kdeglobals' colours.
        let stroke = |style: PartStyle| match style.stroke {
            Stroke::Uniform { color, .. } => Some(color),
            _ => None,
        };
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::FOCUS_VISIBLE,
        ] {
            assert_eq!(
                stroke(theme.button.body(ButtonQuery::new(state))),
                Some(SELECTION),
                "{accent:?} {state:?}"
            );
        }
        assert_eq!(
            stroke(theme.checkbox.indicator(WidgetState::CHECKED)),
            Some(SELECTION)
        );
        assert_eq!(
            stroke(theme.checkbox.indicator(WidgetState::HOVER)),
            Some(DECORATION_FOCUS)
        );
        assert_eq!(
            stroke(theme.radio.indicator(WidgetState::HOVER)),
            Some(DECORATION_FOCUS)
        );
    }
}

#[test]
fn system_colours_apply_only_to_their_scheme_and_contrast() {
    let [light, dark] = both_schemes();
    assert_ne!(with_system(None).colors, light.colors);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system(None))
        .resolve(&ThemeContext::dark());
    assert_eq!(theme.colors, dark.colors);
}

#[test]
fn the_constant_colours_are_their_8_bit_channels() {
    for v in 0..=u8::MAX {
        let rgba = u32::from_be_bytes([v, 0, u8::MAX, v]);
        assert_eq!(srgb8(rgba), Color::from_srgb8(v, 0, u8::MAX, v), "{v}");
    }
}

/// kde.md R4: QLineEdit draws its cursor in the View set's text, under a
/// system's DecorationFocus and an explicit accent too; a palette states its own.
#[test]
fn the_caret_is_the_view_text() {
    for theme in both_schemes() {
        assert_eq!(
            Some(theme.colors.caret),
            theme.colors.view.foreground,
            "{:?}",
            theme.context.scheme
        );
    }
    let view_text = |theme: &ResolvedTheme| theme.colors.view.foreground;
    let theme = with_system(None);
    assert_ne!(theme.colors.caret, DECORATION_FOCUS);
    assert_eq!(Some(theme.colors.caret), view_text(&theme));
    let mut overrides = system(None);
    for (_, os) in &mut overrides.color_schemes {
        os.surfaces = Some(OsSurfaceOverrides {
            view: Some(SurfaceColors::new(
                None,
                Some(hex(0x102030)),
                None,
                None,
                None,
            )),
            ..OsSurfaceOverrides::default()
        });
    }
    assert_eq!(light_with(overrides).colors.caret, hex(0x102030));
    let accented = Theme::preset(Preset::KdeBreeze)
        .with_accent(PORTAL_ACCENT)
        .resolve(&ThemeContext::light());
    assert_eq!(Some(accented.colors.caret), view_text(&accented));
}

#[test]
fn the_visited_link_is_breeze_s_else_the_system_s() {
    // `link.visited_text_color`: platform-facts.md (§2.28), [Colors:View] ForegroundVisited
    // 155,89,182 in both schemes.
    let visited = Color::from_srgb8(155, 89, 182, u8::MAX);
    for theme in both_schemes() {
        assert_eq!(theme.colors.link_visited, Some(visited));
    }
    assert_eq!(with_system(None).colors.link_visited, Some(visited));
    let stated = Color::rgb(0.5, 0.0, 0.5);
    let mut overrides = system(None);
    for (_, os) in &mut overrides.color_schemes {
        os.link_visited = Some(stated);
    }
    assert_eq!(light_with(overrides).colors.link_visited, Some(stated));
}

/// [`system`] with `edit` applied to its colours.
fn system_with(edit: impl Fn(&mut OsColors)) -> SystemOverrides {
    let mut overrides = system(Some(PORTAL_ACCENT));
    for (_, os) in &mut overrides.color_schemes {
        edit(os);
    }
    overrides
}

#[test]
fn the_scheme_s_accent_comes_before_the_portal_accent() {
    let scheme_accent = Color::rgb(1.0, 1.0, 0.0);
    let theme = light_with(system_with(|os| os.accent = Some(scheme_accent)));
    assert_eq!(theme.colors.accent.fill, scheme_accent);
    assert_eq!(theme.colors.selection.background, scheme_accent);
    assert_eq!(theme.colors.focus_ring, focus_ring_of(scheme_accent));
    // Without either accent, the decoration focus colour (`a_portal_accent_replaces_…`).
    assert_eq!(with_system(None).colors.accent.fill, DECORATION_FOCUS);
}

#[test]
fn a_stated_focus_ring_is_the_ring_s_colour_as_given() {
    let ring = Color::new(0.0, 1.0, 1.0, 0.5);
    let theme = light_with(system_with(|os| os.focus_ring = Some(ring)));
    assert_eq!(theme.colors.focus_ring, ring);
    assert_eq!(
        theme.focus_ring.stroke,
        Stroke::uniform(FOCUS_RING_WIDTH, ring)
    );
}

#[test]
fn a_stated_text_selection_replaces_the_text_selection_s_colours() {
    let [background, foreground] = [Color::rgb(0.1, 0.2, 0.3), Color::rgb(0.9, 0.8, 0.7)];
    let theme = light_with(system_with(|os| {
        os.text_selection = Some(OsSelectionColors::new(
            Some(background),
            None,
            None,
            Some(foreground),
        ))
    }));
    let text_selection = theme.colors.text_selection;
    assert_eq!(text_selection.background, background);
    // A colour it does not state stays the selection's.
    assert_eq!(text_selection.foreground, theme.colors.selection.foreground);
    assert_eq!(
        text_selection.unfocused_background,
        theme.colors.selection.unfocused_background
    );
    assert_eq!(text_selection.unfocused_foreground, Some(foreground));
    // The view's selection keeps the accent.
    assert_eq!(theme.colors.selection.background, PORTAL_ACCENT);
}

/// A text field without the focus draws its selection, as a view does its
/// rows, from the Inactive colour group: its Highlight, which
/// `[ColorEffects:Inactive] ChangeSelectionColor=true` has KColorScheme build
/// from the Window set, and its HighlightedText, `[Colors:Window]`
/// ForegroundNormal (the selection's unfocused pair, `SchemeColors`).
#[test]
fn a_text_field_without_the_focus_selects_in_the_inactive_group_s_colours() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let text_selection = theme.colors.text_selection;
        assert_eq!(
            text_selection.unfocused_background,
            Some(c.selection_unfocused_background)
        );
        assert_eq!(
            text_selection.unfocused_foreground,
            Some(c.selection_unfocused_foreground)
        );
        assert_eq!(
            (
                text_selection.unfocused_background,
                text_selection.unfocused_foreground
            ),
            (
                theme.colors.selection.unfocused_background,
                theme.colors.selection.unfocused_foreground
            )
        );
    }
}

/// The light theme of the scheme-independent settings `system`.
fn light_with(system: SystemOverrides) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(system)
        .resolve(&ThemeContext::light())
}

#[test]
fn a_pixel_ui_font_keeps_its_unit_in_the_headings() {
    let theme = light_with(SystemOverrides {
        ui_font: Some(OsFont::new(
            Some(Arc::from("Inter")),
            Some(FontSize::Px(13.0)),
            None,
            Some(FontStyle::Italic),
            None,
        )),
        ..SystemOverrides::default()
    });
    let body = &theme.typography.body;
    assert_eq!(&*body.family, "Inter");
    assert_eq!(body.defined_size, Some(FontSize::Px(13.0)));
    assert_eq!(body.size_px, 13.0);
    // The weight the font does not give is the preset's.
    assert_eq!(body.weight, FONT_WEIGHT);
    assert_eq!(body.style, FontStyle::Italic);
    // No face metrics given: the preset's face's text line (limits.md, the text line).
    assert_eq!(body.line_height, 18.0);
    for (entry, factor) in [
        (&theme.typography.headline, HEADING_LEVEL_2_FACTOR),
        (&theme.typography.title1, HEADING_LEVEL_1_FACTOR),
    ] {
        assert_eq!(
            entry.as_ref().map(|e| (e.defined_size, e.weight)),
            Some((Some(FontSize::Px(13.0 * factor)), HEADING_WEIGHT))
        );
    }
    // A label takes the body's family.
    assert_eq!(
        &*theme
            .button
            .label(ButtonQuery::new(WidgetState::NONE))
            .family,
        "Inter"
    );
}

/// kde-more.md K269 (4), K334 (4) (measured): kde-breeze states Kirigami's title placement in
/// both schemes, and with it the title kde-breeze lays at each body K334 read stands where
/// Kirigami's stood beside the close button's box, 34 high at y 8: at 7, 8, 9, 10, 11, 12, 13.5
/// and 14 pt at y 16, 15, 14, 13, 11, 11, 9 and 8, the odd spare pixel above the title.
#[test]
fn the_dialog_s_title_has_the_odd_pixel_above_as_kirigami_s() {
    use crate::layout::DialogTitlePlacement;
    for theme in both_schemes() {
        assert_eq!(
            theme.dialog.title_placement,
            Some(DialogTitlePlacement::RoundedHalfUp),
            "{:?}",
            theme.context.scheme
        );
    }
    let (box_top, box_high) = (8.0, 34.0);
    for (pt, y) in [
        (7.0, 16.0),
        (8.0, 15.0),
        (9.0, 14.0),
        (10.0, 13.0),
        (11.0, 11.0),
        (12.0, 11.0),
        (13.5, 9.0),
        (14.0, 8.0),
    ] {
        let theme = light_with(SystemOverrides {
            ui_font: Some(OsFont::new(
                Some(Arc::from(FONT_FAMILY)),
                Some(FontSize::Pt(pt)),
                None,
                None,
                None,
            )),
            ..SystemOverrides::default()
        });
        let high = theme.dialog.title.line_height;
        // RoundedHalfUp: r((b − h) / 2) below the box's top, K334's ceil((b − h) / 2) at a whole h
        let placed = box_top + ((box_high - high) / 2.0 + 0.5).floor();
        assert_eq!(placed, y, "{pt} pt, {high} high");
        assert_eq!(box_top + ((box_high - high) / 2.0).ceil(), y, "{pt} pt");
    }
}

/// kde-more.md K753, K754 (measured, probe Q33, scales 1, 1.25 and 1.5, light and dark):
/// `DialogTitlePlacement::RoundedHalfUp`'s two forms as its doc states them, `r((b − h) / 2)` on
/// the text's height and `ceil((b − ceil(h)) / 2)` on the laid-out one, give Kirigami's title y
/// beside the close button's box, 34 high at y 8, for Q33's whole and fractional heights; `ceil`
/// on a fractional height does not. The forms are the doc's arithmetic, checked against Q33's
/// readings in this test; no crate code computes them, so the test holds the doc to the rows and
/// the preset to the variant, nothing more.
#[test]
fn the_dialog_s_title_at_a_fractional_height_as_q33_read() {
    let (box_top, box_high) = (8.0_f64, 34.0_f64);
    let rounded = |h: f64| box_top + ((box_high - h) / 2.0 + 0.5).floor();
    let laid = |h: f64| box_top + ((box_high - h.ceil()) / 2.0).ceil();
    let ceiled = |h: f64| box_top + ((box_high - h) / 2.0).ceil();
    // K753: the whole heights of 7 to 13.5 pt.
    for (h, y) in [
        (18.0, 16.0),
        (21.0, 15.0),
        (22.0, 14.0),
        (24.0, 13.0),
        (25.0, 13.0),
        (26.0, 12.0),
        (28.0, 11.0),
        (29.0, 11.0),
        (33.0, 9.0),
    ] {
        assert_eq!([rounded(h), laid(h), ceiled(h)], [y; 3], "{h} high");
    }
    // K754: the fractional heights at 10 pt.
    for (h, y) in [
        (24.2, 13.0),
        (24.6, 13.0),
        (25.01, 12.0),
        (25.4, 12.0),
        (25.5, 12.0),
        (25.9, 12.0),
        (26.5, 12.0),
        (27.3, 11.0),
        (30.7, 10.0),
    ] {
        assert_eq!([rounded(h), laid(h)], [y; 2], "{h} high");
    }
    // K754: ceil on the fractional height misses 25.01 to 25.9 and 27.3, one pixel low.
    assert_eq!(
        [25.01, 25.4, 25.5, 25.9, 27.3].map(ceiled),
        [13.0, 13.0, 13.0, 13.0, 12.0]
    );
}

/// kde-more.md K334 (4), K255, K475, K476 (measured): a dialog's title, Kirigami's level-1
/// heading, and the headline, its level-2 heading, are laid at Kirigami's pixel sizes and as
/// high as Kirigami's at bodies of 7, 8, 9, 10, 11, 12, 13.5 and 14 pt, each heading at the
/// nearest half point of 1.35 and 1.2 times the body ([`heading_size`]): level 1's 10.8 pt laid
/// as 11, 15 px, and 16.2 as 16, 21 px, where the product's own 14 and 22 px are 20 and 30 high;
/// level 2's 10.8 pt at 9 pt as 11, 15 px, where the product's 14 px is 1 px off.
#[test]
fn the_dialog_s_title_is_as_high_as_kirigami_s() {
    // the body; level 1's pixel size and height; level 2's
    for (pt, [title_px, high], [headline_px, headline_high]) in [
        (7.0, [13.0, 18.0], [11.0, 15.0]),
        (8.0, [15.0, 21.0], [13.0, 18.0]),
        (9.0, [16.0, 22.0], [15.0, 21.0]),
        (10.0, [18.0, 25.0], [16.0, 22.0]),
        (11.0, [20.0, 28.0], [17.0, 24.0]),
        (12.0, [21.0, 29.0], [19.0, 26.0]),
        (13.5, [24.0, 33.0], [21.0, 29.0]),
        (14.0, [25.0, 35.0], [23.0, 32.0]),
    ] {
        let theme = light_with(SystemOverrides {
            ui_font: Some(OsFont::new(
                Some(Arc::from(FONT_FAMILY)),
                Some(FontSize::Pt(pt)),
                None,
                None,
                None,
            )),
            ..SystemOverrides::default()
        });
        assert_eq!(theme.dialog.title.line_height, high, "{pt} pt");
        let laid = |style: Option<&TextStyle>| style.map(|t| [t.size_px, t.line_height]);
        assert_eq!(
            laid(theme.typography.title1.as_ref()),
            Some([title_px, high]),
            "{pt} pt"
        );
        assert_eq!(
            laid(theme.typography.headline.as_ref()),
            Some([headline_px, headline_high]),
            "{pt} pt"
        );
    }
}

/// The face of `metrics`.
fn face(metrics: &FaceLineMetrics) -> Face {
    Face {
        metrics: metrics.clone(),
        whole_metrics: false,
    }
}

/// Design run 15, Q2 (measured, `kde-measure/design-run-15/out_fcfull_x1.txt`, the rows `px` of
/// Noto Sans and Hack): with fontconfig's hint style full at scale 1 Qt takes the ascent and the
/// descent in whole pixels, and the leading is the rounded sum less both.
#[test]
fn hinted_metrics_are_whole_pixels() {
    const PX: [f32; 14] = [
        9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 24.0,
    ];
    let noto = [
        (10, 3, -1),
        (11, 3, 0),
        (12, 3, 0),
        (13, 4, -1),
        (14, 4, 0),
        (15, 4, 0),
        (16, 4, 0),
        (17, 5, 0),
        (18, 5, 0),
        (19, 5, 1),
        (20, 6, 0),
        (21, 6, 0),
        (22, 6, 1),
        (26, 7, 0),
    ];
    let hack = [
        (8, 2, 0),
        (9, 2, 1),
        (10, 3, 0),
        (11, 3, 0),
        (12, 3, 0),
        (13, 3, 0),
        (14, 4, -1),
        (15, 4, 0),
        (16, 4, 0),
        (17, 4, 0),
        (18, 4, 0),
        (19, 5, -1),
        (19, 5, 0),
        (22, 6, 0),
    ];
    for (metrics, rows) in [(FONT_FACE, noto), (MONO_FACE, hack)] {
        let face = Face {
            metrics,
            whole_metrics: true,
        };
        for (px, (ascent, descent, leading)) in PX.into_iter().zip(rows) {
            let whole = |pixels: i32| f64::from(pixels) * 64.0;
            assert_eq!(
                qt_metrics(&face, px),
                QtMetrics {
                    ascent: whole(ascent),
                    descent: whole(descent),
                    leading: whole(leading),
                },
                "{face:?} {px}"
            );
        }
    }
}

/// Design run 15, Q1 (measured, `kde-measure/design-run-15/out_bitmap_x1.txt`): a face with an
/// `EBLC` table has FreeType's metrics, `hhea`'s ascent and descent rounded up to whole pixels,
/// and a strike's at its size with the leading of the scaled values; hinted or not.
#[test]
fn a_face_with_embedded_bitmaps_has_freetype_s_metrics() {
    const PX: [f32; 14] = [
        9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0, 18.0, 19.0, 20.0, 21.0, 24.0,
    ];
    // The three faces have the same strikes.
    let strikes = [
        (11, 9, 2),
        (12, 10, 2),
        (13, 10, 3),
        (14, 11, 3),
        (15, 12, 3),
        (16, 13, 3),
    ]
    .map(|(ppem, ascent, descent)| StrikeLineMetrics::new(ppem, ascent, descent));
    let new_sung = [
        (8, 2, -1),
        (9, 2, -1),
        (9, 2, -1),
        (10, 2, -1),
        (10, 3, -1),
        (11, 3, -1),
        (12, 3, -1),
        (13, 3, -1),
        (15, 3, 0),
        (16, 3, 0),
        (17, 3, 0),
        (18, 4, -1),
        (19, 4, -1),
        (22, 4, -1),
    ];
    let mono = [
        (8, 2, 0),
        (9, 2, 0),
        (9, 2, -1),
        (10, 2, -1),
        (10, 3, -1),
        (11, 3, -1),
        (12, 3, -1),
        (13, 3, -1),
        (15, 4, -1),
        (16, 4, -1),
        (17, 4, -1),
        (18, 4, -1),
        (19, 4, -1),
        (22, 5, -1),
    ];
    let ext_b = [
        (8, 2, -1),
        (9, 2, -1),
        (9, 2, -1),
        (10, 2, -1),
        (10, 3, -2),
        (11, 3, -2),
        (12, 3, -1),
        (13, 3, -1),
        (15, 3, -1),
        (16, 3, -1),
        (17, 3, -1),
        (18, 4, -2),
        (19, 4, -2),
        (21, 4, 0),
    ];
    for (name, (ascent, descent), rows) in [
        ("AR PL New Sung", (900, 159), new_sung),
        ("AR PL New Sung Mono", (900, 189), mono),
        ("AR PL New Sung ExtB", (880, 159), ext_b),
    ] {
        for whole_metrics in [false, true] {
            let face = Face {
                metrics: FaceLineMetrics::new(1024, ascent, descent)
                    .with_line_gap(6)
                    .with_freetype_strikes(strikes),
                whole_metrics,
            };
            for (px, (ascent, descent, leading)) in PX.into_iter().zip(rows) {
                let whole = |pixels: i32| f64::from(pixels) * 64.0;
                assert_eq!(
                    qt_metrics(&face, px),
                    QtMetrics {
                        ascent: whole(ascent),
                        descent: whole(descent),
                        leading: whole(leading),
                    },
                    "{name} {px}"
                );
            }
        }
    }
}

/// kde-more.md K321 (measured, `kde-measure/k266-k267/out_a2a6_m43_table_x1.txt`, 9 to 24 px, in
/// 1/64 px): the line metrics the reader gives the bitmap faces of the kinds measured
/// (`bitmap_faces_of_the_kinds_k321_measured_give_their_line_metrics`) lay every row of each
/// face's table: ascent, descent, leading, their sum (the line spacing) and the text line. The
/// face with `USE_TYPO_METRICS` and the one with `hhea` 0 and 0 have one table, as the `bdat`
/// face and the unpatched one have. Of Noto Color Emoji the text line is not compared: the probe's
/// text lies higher than the face's own line spacing at every size, as a line holding a fallback
/// face's glyphs does (limits.md, design run 15: a line that holds glyphs of a fallback face).
#[test]
fn faces_with_embedded_bitmaps_lay_k321_s_lines() {
    let strikes = [
        (11, 9, 2),
        (12, 10, 2),
        (13, 10, 3),
        (14, 11, 3),
        (15, 12, 3),
        (16, 13, 3),
    ]
    .map(|(ppem, ascent, descent)| StrikeLineMetrics::new(ppem, ascent, descent));
    let typo = [
        (512, 128, 0, 10),
        (576, 128, 0, 11),
        (576, 128, 0, 11),
        (640, 128, 0, 12),
        (640, 192, 0, 13),
        (704, 192, 0, 14),
        (768, 192, 0, 15),
        (832, 192, 0, 16),
        (960, 192, 0, 18),
        (1024, 192, 0, 19),
        (1088, 192, 0, 20),
        (1152, 192, 64, 21),
        (1216, 192, 64, 22),
        (1280, 192, 64, 23),
        (1344, 192, 64, 24),
        (1408, 192, 64, 25),
    ];
    let bdat = [
        (512, 128, -64, 10),
        (576, 128, -64, 11),
        (576, 128, -64, 11),
        (640, 128, -64, 12),
        (640, 192, -64, 13),
        (704, 192, -64, 14),
        (768, 192, -64, 15),
        (832, 192, -64, 16),
        (960, 192, 0, 18),
        (1024, 192, 0, 19),
        (1088, 192, 0, 20),
        (1152, 256, -64, 22),
        (1216, 256, -64, 23),
        (1280, 256, -64, 24),
        (1344, 256, -64, 25),
        (1408, 256, -64, 26),
    ];
    let cblc = [
        (468, 104, 0, 9),
        (522, 116, 0, 10),
        (576, 128, 0, 11),
        (640, 128, 0, 12),
        (640, 192, 0, 13),
        (704, 192, 0, 14),
        (768, 192, 0, 15),
        (832, 192, 0, 16),
        (884, 204, 0, 17),
        (936, 216, 0, 18),
        (988, 228, 0, 19),
        (1040, 240, 0, 20),
        (1092, 252, 0, 21),
        (1144, 264, 0, 22),
        (1196, 276, 0, 23),
        (1248, 288, 0, 24),
    ];
    let emoji = [
        (404, 108, 0),
        (505, 135, 0),
        (505, 135, 0),
        (606, 162, 0),
        (606, 162, 0),
        (707, 189, 0),
        (707, 189, 0),
        (808, 216, 0),
        (808, 216, 0),
        (909, 243, 0),
        (909, 243, 0),
        (1010, 270, 0),
        (1010, 270, 0),
        (1111, 297, 0),
        (1111, 297, 0),
        (1212, 324, 0),
    ]
    .map(|(ascent, descent, leading)| (ascent, descent, leading, None));
    let line = |rows: [(i32, i32, i32, i32); 16]| {
        rows.map(|(ascent, descent, leading, line)| (ascent, descent, leading, Some(line)))
    };
    let typo_face = FaceLineMetrics::new(1024, 900, 124)
        .with_line_gap(80)
        .with_freetype_strikes(strikes);
    for (name, metrics, rows) in [
        ("typo", typo_face.clone(), line(typo)),
        ("hhea0", typo_face, line(typo)),
        (
            "bdat",
            FaceLineMetrics::new(1024, 900, 159)
                .with_line_gap(6)
                .with_freetype_strikes(strikes),
            line(bdat),
        ),
        (
            "cblc",
            FaceLineMetrics::new(1024, 900, 124).with_color_strikes(strikes),
            line(cblc),
        ),
        (
            "Noto Color Emoji",
            FaceLineMetrics::new(2048, 1900, 500)
                .with_color_strikes([StrikeLineMetrics::new(109, 101, 27)]),
            emoji,
        ),
    ] {
        let face = Face {
            metrics,
            whole_metrics: false,
        };
        assert!(usable_face(&face.metrics), "{name}");
        for (px, (ascent, descent, leading, line)) in (9_u8..=24).map(f32::from).zip(rows) {
            let found = qt_metrics(&face, px);
            assert_eq!(
                found,
                QtMetrics {
                    ascent: f64::from(ascent),
                    descent: f64::from(descent),
                    leading: f64::from(leading),
                },
                "{name} {px}"
            );
            if let Some(line) = line {
                assert_eq!(text_line_px(&face, px), line as f32, "{name} {px}");
            }
        }
    }
}

/// K352 (measured, `kde-measure/k266-k267/out_p5_m43cblc_x1.txt`, 9 to 24 px, in 1/64 px): at a
/// size between two colour strikes FreeType takes the smallest strike of a larger size, and
/// divides by the strike's ascent plus descent: the faces of strikes 11 and 16, of 11, 13 and 16,
/// and of all six with 11's and 16's changed (the reader's
/// `colour_strikes_with_gaps_between_their_sizes_are_read`) lay every row of their tables.
#[test]
fn colour_strikes_with_gaps_lay_k352_s_lines() {
    let strike = |(ppem, ascent, descent)| StrikeLineMetrics::new(ppem, ascent, descent);
    let new_sung = [
        (11, 9, 2),
        (12, 10, 2),
        (13, 10, 3),
        (14, 11, 3),
        (15, 12, 3),
        (16, 13, 3),
    ];
    let [s11, s12, s13, s14, s15, s16] = new_sung.map(strike);
    let gap = [
        (468, 104, 9),
        (522, 116, 10),
        (576, 128, 11),
        (624, 144, 12),
        (676, 156, 13),
        (728, 168, 14),
        (780, 180, 15),
        (832, 192, 16),
        (884, 204, 17),
        (936, 216, 18),
        (988, 228, 19),
        (1040, 240, 20),
        (1092, 252, 21),
        (1144, 264, 22),
        (1196, 276, 23),
        (1248, 288, 24),
    ];
    let gap3 = [
        (468, 104, 9),
        (522, 116, 10),
        (576, 128, 11),
        (590, 177, 12),
        (640, 192, 13),
        (728, 168, 14),
        (780, 180, 15),
        (832, 192, 16),
        (884, 204, 17),
        (936, 216, 18),
        (988, 228, 19),
        (1040, 240, 20),
        (1092, 252, 21),
        (1144, 264, 22),
        (1196, 276, 23),
        (1248, 288, 24),
    ];
    let changed = [
        (512, 64, 9),
        (568, 71, 10),
        (624, 78, 11),
        (640, 128, 12),
        (640, 192, 13),
        (704, 192, 14),
        (768, 192, 15),
        (765, 255, 16),
        (810, 270, 17),
        (855, 285, 18),
        (900, 300, 19),
        (960, 320, 20),
        (1005, 335, 21),
        (1050, 350, 22),
        (1095, 365, 23),
        (1140, 380, 24),
    ];
    for (name, strikes, rows) in [
        ("cblcgap", vec![s11, s16], gap),
        ("cblcgap3", vec![s11, s13, s16], gap3),
        (
            "cblcad",
            vec![strike((11, 8, 1)), s12, s13, s14, s15, strike((16, 15, 5))],
            changed,
        ),
    ] {
        let face = Face {
            metrics: FaceLineMetrics::new(1024, 900, 124).with_color_strikes(strikes),
            whole_metrics: false,
        };
        assert!(usable_face(&face.metrics), "{name}");
        for (px, (ascent, descent, line)) in (9_u8..=24).map(f32::from).zip(rows) {
            assert_eq!(
                qt_metrics(&face, px),
                QtMetrics {
                    ascent: f64::from(ascent),
                    descent: f64::from(descent),
                    leading: 0.0,
                },
                "{name} {px}"
            );
            assert_eq!(text_line_px(&face, px), line as f32, "{name} {px}");
        }
    }
}

/// Colour strikes of a kind not measured are not taken: the face is the preset's (`face_of`), as
/// for a face the reader cannot read: none, two of one size, out of order, one whose ascent and
/// descent sum to 0, or one whose ascent is not above 0 or whose descent is below 0 though they
/// sum to more, as the reader refuses a `CBLC` table's (kde-more.md K321, K352; the fonts review
/// of round 23, minor 2).
#[test]
fn colour_strikes_not_measured_are_not_taken() {
    let strike = |ppem| StrikeLineMetrics::new(ppem, 9, 2);
    for strikes in [
        vec![],
        vec![strike(11), strike(11)],
        vec![strike(12), strike(11)],
        vec![StrikeLineMetrics::new(11, 0, 9)],
        vec![StrikeLineMetrics::new(11, -2, 9)],
        vec![StrikeLineMetrics::new(11, 9, -2)],
    ] {
        let metrics = FaceLineMetrics::new(1024, 900, 124).with_color_strikes(strikes.clone());
        assert!(!usable_face(&metrics), "{strikes:?}");
    }
    let zero =
        FaceLineMetrics::new(1024, 900, 124).with_color_strikes([StrikeLineMetrics::new(11, 0, 0)]);
    assert!(!usable_face(&zero));
}

/// Design run 15, Q2: the lines are laid by whole metrics where the hint style is medium or full
/// and the context tells a display's scale of 1; unhinted at every other scale, at one that is
/// not told, and at any other hint style (measured: Noto Sans 18 px and Hack 13 px in
/// `out_fcfull_x1.txt`, `out_fcmedium_x1.txt` and `out_fcfull_x2.txt`; and kde-more.md K322: medium
/// and full give the same figures, Hack hinted at 9 to 14 pt, 10 pt 15 high, at scale 2 medium
/// unhinted).
#[test]
fn medium_and_full_hinting_lay_whole_lines_at_scale_1() -> TestResult {
    let resolved = |hinting: FontHinting, scale: Option<f32>| {
        let mut ctx = ThemeContext::light();
        ctx.display_scale = scale;
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                text_rendering: Some(crate::typography::TextRendering::new(
                    None,
                    Some(hinting),
                    None,
                    None,
                    None,
                )),
                ..SystemOverrides::default()
            })
            .resolve(&ctx)
    };
    for (hinting, scale, mono, title, gap) in [
        (FontHinting::Full, Some(1.0), 15.0, 24.0, 1.0),
        (FontHinting::Medium, Some(1.0), 15.0, 24.0, 1.0),
        (FontHinting::Full, Some(1.25), 16.0, 25.0, 0.0),
        (FontHinting::Full, Some(2.0), 16.0, 25.0, 0.0),
        (FontHinting::Full, None, 16.0, 25.0, 0.0),
        (FontHinting::Slight, Some(1.0), 16.0, 25.0, 0.0),
        (FontHinting::None, Some(1.0), 16.0, 25.0, 0.0),
    ] {
        let theme = resolved(hinting, scale);
        let case = format!("{hinting:?} {scale:?}");
        assert_eq!(theme.typography.monospace.line_height, mono, "{case}");
        let title1 = theme.typography.title1.as_ref().ok_or("no first title")?;
        assert_eq!(title1.size_px, 18.0);
        assert_eq!(title1.line_height, title, "{case}");
        assert_eq!(title1.line_gap, Some(gap), "{case}");
        // K245: the baseline offset is the rounded ascent's and descent's too.
        let whole =
            scale == Some(1.0) && matches!(hinting, FontHinting::Medium | FontHinting::Full);
        let face = Face {
            metrics: FONT_FACE,
            whole_metrics: whole,
        };
        assert_eq!(
            title1.centre_baseline,
            Some(centre_baseline_px(&face, 18.0)),
            "{case}"
        );
        if whole {
            assert_eq!(title1.centre_baseline, Some(7.0));
        }
    }
    Ok(())
}

/// DejaVu Math TeX Gyre's line metrics: OS/2's typo values 792, 208 and the gap 200 of 1000
/// (kde-more.md K175, `kde-measure/design-run-15/scan_x1.txt`).
fn gyre() -> FaceLineMetrics {
    FaceLineMetrics::new(1000, 792, 208).with_line_gap(200)
}

/// The light theme with the UI, menu and tool bar font `family` at `px` in a face of `metrics`.
fn theme_in(family: &str, px: f32, metrics: &FaceLineMetrics) -> ResolvedTheme {
    let font = OsFont::new(
        Some(Arc::from(family)),
        Some(FontSize::Px(px)),
        None,
        None,
        None,
    )
    .with_line_metrics(metrics.clone());
    light_with(SystemOverrides {
        ui_font: Some(font.clone()),
        menu_font: Some(font.clone()),
        toolbar_font: Some(font),
        ..SystemOverrides::default()
    })
}

/// kde-more.md K175 (measured, design run 15): in a face with a gap Qt takes, a paragraph's lines
/// follow at the ascent, the descent and the leading rounded up together, so every paragraph
/// states the difference from its line; an item view's rows state none, a text area has the
/// leading in its line, a part of one line states nothing.
#[test]
fn a_face_s_line_gap_stands_between_a_paragraph_s_lines() -> TestResult {
    for (px, line, pitch, area) in [(11.0, 11.0, 14.0, 14.0), (13.0, 13.0, 16.0, 16.0)] {
        let theme = theme_in("DejaVu Math TeX Gyre", px, &gyre());
        let rest = WidgetState::NONE;
        let body = &theme.typography.body;
        let button = theme.button.label(ButtonQuery::new(rest));
        for (name, text) in [
            ("body", body),
            ("button", &button),
            ("check box", &theme.checkbox.label(rest)),
            ("radio button", &theme.radio.label(rest)),
            ("dialog", &theme.dialog.body),
            ("message", &theme.message.label(StatusQuery::default())),
        ] {
            assert_eq!(text.line_height, line, "{name} {px}");
            assert_eq!(text.line_gap, Some(pitch - line), "{name} {px}");
        }
        let headline = theme.typography.headline.as_ref().ok_or("no headline")?;
        assert_eq!(
            headline.line_gap,
            Some(line_gap_px(&face(&gyre()), headline.size_px))
        );
        for (name, text) in [
            ("list", theme.list.item_label(ListQuery::default())),
            ("sidebar", theme.sidebar.item_label(rest)),
            ("combo box", theme.combo_box.item_label(rest)),
        ] {
            assert_eq!(text.line_height, line, "{name} {px}");
            assert_eq!(text.line_gap, Some(0.0), "{name} {px}");
        }
        let text_area = theme.text_area.text(rest);
        assert_eq!(text_area.line_height, area, "{px}");
        assert_eq!(text_area.line_gap, Some(0.0), "{px}");
        for (name, text) in [
            ("field", theme.input.text(rest)),
            ("tab", theme.tab.label(rest)),
            ("menu item", theme.menu.item_label(rest)),
            ("menu section", theme.menu.section_label.clone()),
            ("tool button", theme.toolbar.button_label(rest)),
            ("breadcrumb", theme.breadcrumb.item_label(rest)),
            (
                "breadcrumb's last",
                theme.breadcrumb.item_label(WidgetState::SELECTED),
            ),
        ] {
            assert_eq!(text.line_gap, None, "{name} {px}");
        }
    }
    // A `QLabel` of one to three lines at 13 px (kde-more.md K175).
    let gyre = face(&gyre());
    let (line, gap) = (text_line_px(&gyre, 13.0), line_gap_px(&gyre, 13.0));
    assert_eq!(
        [1.0, 2.0, 3.0].map(|n: f32| n * line + (n - 1.0) * gap),
        [13.0, 29.0, 45.0]
    );
    Ok(())
}

/// The preset's own faces have no gap Qt takes (kde-more.md K175): nothing is added between two
/// lines of any text, at any size.
#[cfg(feature = "serde")]
#[test]
fn the_preset_s_own_faces_have_no_line_gap() -> TestResult {
    fn walk(value: &serde_json::Value, found: &mut usize) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(gap) = map.get("line_gap") {
                    assert_eq!(gap.as_f64(), Some(0.0));
                    *found += 1;
                }
                map.values().for_each(|v| walk(v, found));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| walk(v, found)),
            _ => {}
        }
    }
    let scaled =
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_text_scale(2.0));
    for theme in both_schemes().iter().chain([&scaled]) {
        assert_eq!(theme.typography.body.line_gap, Some(0.0));
        assert_eq!(theme.typography.monospace.line_gap, Some(0.0));
        let mut found = 0;
        walk(&serde_json::to_value(theme)?, &mut found);
        assert!(found > 15, "only {found} text styles");
    }
    Ok(())
}

/// kde-more.md K173 (measured, `kde-measure/design-run-4/`): Qt's text line
/// (`QTextLine::height()`) and font height (`QFontMetrics::height()`) of Noto
/// Sans and Hack at each measured pixel size, from the faces' metrics (K175).
#[test]
fn the_text_line_and_the_font_height_are_qt_s_at_every_measured_size() {
    const PX: [f32; 9] = [11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 19.0, 21.0];
    for (metrics, line, height) in [
        (
            FONT_FACE,
            [15.0, 17.0, 18.0, 20.0, 21.0, 22.0, 25.0, 26.0, 29.0],
            [15.0, 17.0, 18.0, 19.0, 20.0, 22.0, 24.0, 26.0, 28.0],
        ),
        (
            MONO_FACE,
            [13.0, 14.0, 16.0, 17.0, 18.0, 19.0, 21.0, 23.0, 25.0],
            [13.0, 14.0, 15.0, 16.0, 18.0, 19.0, 21.0, 22.0, 24.0],
        ),
    ] {
        let face = face(&metrics);
        assert_eq!(PX.map(|px| text_line_px(&face, px)), line, "{face:?}");
        assert_eq!(PX.map(|px| font_height_px(&face, px)), height, "{face:?}");
    }
}

/// Qt's text line is at most one pixel taller than its font height: the ascent and the
/// descent summed and rounded up against each rounded to the nearest, from the same metrics
/// (under 2 apart, so 1 at most in whole pixels). Over the faces these tests use, at every
/// whole-pixel size up to 200.
#[test]
fn the_text_line_is_at_most_a_pixel_over_the_font_height() {
    for metrics in [
        FONT_FACE,
        MONO_FACE,
        gyre(),
        FaceLineMetrics::new(2048, 1946, 512),
        FaceLineMetrics::new(1000, 1150, 250).with_line_gap(200),
        FaceLineMetrics::new(1000, 1150, 350),
        FaceLineMetrics::new(1000, 1200, 200),
    ] {
        let face = face(&metrics);
        for px in (1..=200_u16).map(f32::from) {
            let (line, height) = (text_line_px(&face, px), font_height_px(&face, px));
            assert!(line <= height + 1.0, "{face:?} at {px}: {line}, {height}");
        }
    }
}

/// kde-more.md K173, kde.md D37 corrected: every text style states Qt's text
/// line, whole logical pixels: the body 18, the caption 15, the headline 22,
/// the first title 25 and the monospace font (Hack) 16.
#[test]
fn every_text_style_states_qt_s_text_line() -> TestResult {
    for theme in both_schemes() {
        let typography = &theme.typography;
        let line = |slot: &Option<TextStyle>| {
            slot.as_ref()
                .filter(|s| s.stated.contains(TextStated::LINE_HEIGHT))
                .map(|s| s.line_height)
                .ok_or("a slot states no line height")
        };
        assert!(typography.body.stated.contains(TextStated::LINE_HEIGHT));
        assert!(
            typography
                .monospace
                .stated
                .contains(TextStated::LINE_HEIGHT)
        );
        assert_eq!(
            (
                typography.body.line_height,
                line(&typography.caption)?,
                line(&typography.headline)?,
                line(&typography.title1)?,
                typography.monospace.line_height,
            ),
            (18.0, 15.0, 22.0, 25.0, 16.0)
        );
        assert_eq!(typography.line_height_multiplier, LINE_HEIGHT);
    }
    Ok(())
}

/// kde-more.md K174: a single-line field (`QLineEdit`, `QSpinBox`) lays its
/// text at the font height, the rounded ascent plus the rounded descent, a
/// multi-line one at the text line: 18 and 18 at the default font, 19 and 20
/// at 14 px (Noto Sans 10.5 pt).
#[test]
fn a_single_line_field_s_text_is_the_font_height() {
    let rest = WidgetState::NONE;
    for theme in both_schemes() {
        assert_eq!(theme.input.text(rest).line_height, 18.0);
        assert_eq!(theme.text_area.text(rest).line_height, 18.0);
    }
    let theme = light_with(SystemOverrides {
        ui_font: Some(OsFont::new(
            Some(Arc::from(FONT_FAMILY)),
            Some(FontSize::Px(14.0)),
            None,
            None,
            None,
        )),
        ..SystemOverrides::default()
    });
    assert_eq!(theme.typography.body.line_height, 20.0);
    assert_eq!(theme.input.text(rest).line_height, 19.0);
    assert_eq!(theme.text_area.text(rest).line_height, 20.0);
}

/// kde-more.md K175: a system font's line follows its own face's metrics where
/// the reader gives them (`OsFont::line_metrics`), its headings and widget
/// texts with it; else the preset's face's (limits.md, the text line). Roboto
/// (2048 units per em, OS/2 win 1946 and 512) at 13 px: the text line 16, the
/// font height 15 (`kde-measure/design-run-4/tables_x1.txt`).
#[test]
fn a_system_font_s_line_follows_its_face_s_metrics() -> TestResult {
    let roboto = FaceLineMetrics::new(2048, 1946, 512);
    let font = |metrics: Option<FaceLineMetrics>| {
        let font = OsFont::new(
            Some(Arc::from("Roboto")),
            Some(FontSize::Px(13.0)),
            None,
            None,
            None,
        );
        match metrics {
            Some(metrics) => font.with_line_metrics(metrics),
            None => font,
        }
    };
    let theme = light_with(SystemOverrides {
        ui_font: Some(font(Some(roboto.clone()))),
        menu_font: Some(font(None)),
        ..SystemOverrides::default()
    });
    let rest = WidgetState::NONE;
    assert_eq!(theme.typography.body.line_height, 16.0);
    assert_eq!(theme.input.text(rest).line_height, 15.0);
    assert_eq!(
        theme.list.item_label(ListQuery::default()).line_height,
        16.0
    );
    let headline = theme.typography.headline.as_ref().ok_or("no headline")?;
    assert_eq!(
        headline.line_height,
        text_line_px(&face(&roboto), headline.size_px)
    );
    // The menu font names a family and gives no metrics: the preset's face's line.
    assert_eq!(theme.menu.item_label(rest).line_height, 18.0);
    // A face of 0 units per em, or whose ascent and descent sum to 0 or less, gives no line:
    // the preset's face's.
    for metrics in [
        FaceLineMetrics::new(0, 1946, 512),
        FaceLineMetrics::new(2048, 0, 0),
        FaceLineMetrics::new(2048, 512, -1946),
    ] {
        let theme = light_with(SystemOverrides {
            ui_font: Some(font(Some(metrics.clone()))),
            ..SystemOverrides::default()
        });
        assert_eq!(theme.typography.body.line_height, 18.0, "{metrics:?}");
    }
    Ok(())
}

/// The eight UI fonts of design run 5 (`kde-measure/design-run-5/`), in its
/// table's order: Noto Sans at 12, 13, 14, 15, 16, 18 and 19 px (9, 10, 10.5,
/// 11, 12, 13.5 and 14 pt), then Hack at 13 px (10 pt) with its face's
/// metrics; each the light theme with that UI font.
fn run_5_themes() -> Vec<ResolvedTheme> {
    let font = |family: &str, px: f32| {
        OsFont::new(
            Some(Arc::from(family)),
            Some(FontSize::Px(px)),
            None,
            None,
            None,
        )
    };
    [12.0, 13.0, 14.0, 15.0, 16.0, 18.0, 19.0]
        .map(|px| font(FONT_FAMILY, px))
        .into_iter()
        .chain([font(MONO_FAMILY, 13.0).with_line_metrics(MONO_FACE)])
        .map(|ui_font| {
            light_with(SystemOverrides {
                ui_font: Some(ui_font),
                ..SystemOverrides::default()
            })
        })
        .collect()
}

/// The width of a uniform stroke.
fn uniform_width(stroke: &Stroke) -> Option<f32> {
    match stroke {
        Stroke::Uniform { width, .. } => Some(*width),
        _ => None,
    }
}

/// The height of a push button's label box of `lines` lines of `line`:
/// rounded up to even where the button states it.
fn label_box(button: &ButtonWidget, line: f32, lines: f32) -> f32 {
    if button.even_label_box == Some(true) {
        2.0 * (lines * line / 2.0).ceil()
    } else {
        lines * line
    }
}

/// kde-more.md K180: a push button's label states the text line and the
/// button that the label's box, all its lines together, is made even, so its
/// visible frame, the box, the padding and the stroke, is Qt's 34, 34, 36,
/// 38, 38, 42, 42 and 32 less the row above and below the frame, and of two
/// lines 50, 52, 56, 58, 60, 66, 68 and 48 less them; the box of three lines
/// 52, 54, 60, 64, 66, 76 and 78 (measured, design run 5).
#[test]
fn a_push_button_is_qt_s_height_at_every_measured_font() -> TestResult {
    let rest = ButtonQuery::new(WidgetState::NONE);
    let mut lines = Vec::new();
    let mut heights = [Vec::new(), Vec::new()];
    let mut three = Vec::new();
    for theme in run_5_themes() {
        let button = &theme.button;
        let body = button.body(rest);
        let line = button.label(rest).line_height;
        assert_eq!(line, theme.typography.body.line_height);
        let stroke = uniform_width(&body.stroke).ok_or("the button's stroke is not uniform")?;
        lines.push(line);
        for (heights, count) in heights.iter_mut().zip([1.0, 2.0]) {
            heights.push(
                body.margin.top
                    + label_box(button, line, count)
                    + body.padding.top
                    + body.padding.bottom
                    + 2.0 * stroke
                    + body.margin.bottom,
            );
        }
        three.push(label_box(button, line, 3.0));
    }
    assert_eq!(lines, [17.0, 18.0, 20.0, 21.0, 22.0, 25.0, 26.0, 16.0]);
    let qt = [
        [34.0, 34.0, 36.0, 38.0, 38.0, 42.0, 42.0, 32.0],
        [50.0, 52.0, 56.0, 58.0, 60.0, 66.0, 68.0, 48.0],
    ];
    for (got, want) in heights.iter().flatten().zip(qt.iter().flatten()) {
        assert!(about(*got, *want), "{heights:?}");
    }
    assert_eq!(three, [52.0, 54.0, 60.0, 64.0, 66.0, 76.0, 78.0, 48.0]);
    Ok(())
}

/// kde-more.md K181: a menu item is its text line + 9, at least 29, padded 4
/// above and 5 below; its line centred between the paddings with an odd
/// pixel above it stands where Qt draws it (measured, design run 5: 6, 5,
/// then 4 from a line of 20 on; Hack 10 pt 6).
#[test]
fn a_menu_item_is_qt_s_height_and_its_odd_pixel_is_below() -> TestResult {
    let rest = WidgetState::NONE;
    let mut heights = Vec::new();
    let mut tops = Vec::new();
    for theme in run_5_themes() {
        let item = theme.menu.item(rest);
        assert_eq!((item.padding.top, item.padding.bottom), (4.0, 5.0));
        let line = theme.menu.item_label(rest).line_height;
        let least = item.min_size[1].ok_or("a menu item states no least height")?;
        let height = (line + item.padding.top + item.padding.bottom).max(least);
        let room = height - item.padding.top - item.padding.bottom - line;
        heights.push(height);
        tops.push(item.padding.top + (room / 2.0).ceil());
    }
    assert_eq!(heights, [29.0, 29.0, 29.0, 30.0, 31.0, 34.0, 35.0, 29.0]);
    assert_eq!(tops, [6.0, 5.0, 4.0, 4.0, 4.0, 4.0, 4.0, 6.0]);
    Ok(())
}

/// kde-more.md K182, K252: a tab is Qt's max(font height + 8, 30) high
/// (measured, design run 5: 32 at 13.5 pt, where the text line + 8 is 33)
/// and its label stands on the text line (K173), its room round it (the
/// selected tab's line and the padding) what the height leaves.
#[test]
fn a_tab_follows_the_font_height() -> TestResult {
    let rest = WidgetState::NONE;
    let mut lines = Vec::new();
    let mut heights = Vec::new();
    for theme in run_5_themes() {
        let tab = theme.tab.tab(rest);
        let room = tab_room(&theme, rest)?;
        let line = theme.tab.label(rest).line_height;
        let least = tab.min_size[1].ok_or("a tab states no least height")?;
        lines.push(line);
        heights.push((line + room.top + room.bottom).max(least));
    }
    assert_eq!(lines, [17.0, 18.0, 20.0, 21.0, 22.0, 25.0, 26.0, 16.0]);
    assert_eq!(heights, [30.0, 30.0, 30.0, 30.0, 30.0, 32.0, 34.0, 30.0]);
    Ok(())
}

/// kde-more.md K252 (measured 2026-12-22, `kde-measure/tab-underline-field-8pt/`, 128 readings of
/// 128): at 7, 8, 9, 10, 11, 12, 13.5 and 14 pt a tab is H = max(30, F + 8) high, its label's box
/// the text line L centred in it, and the focus line's row ceil((H + L) / 2) + 2 from the tab's
/// top: the box's lower edge rounded down the page and the indicator's offset. The selected tab's
/// box is the resting one's (S §2: every tab keeps its line's room), so its label lies where an
/// unselected one's does, in Qt's text rectangle, the tab inset 8 and 4.
#[test]
fn a_tab_s_label_and_focus_line_follow_k252() -> TestResult {
    let readings = [
        (7.0, 13.0, 30.0, 24.0),
        (8.0, 15.0, 30.0, 25.0),
        (9.0, 17.0, 30.0, 26.0),
        (10.0, 18.0, 30.0, 26.0),
        (11.0, 21.0, 30.0, 28.0),
        (12.0, 22.0, 30.0, 28.0),
        (13.5, 25.0, 32.0, 31.0),
        (14.0, 26.0, 34.0, 32.0),
    ];
    let chosen = WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE;
    for (points, text_line, high, row) in readings {
        let theme = ui_at_points(points);
        let rest = theme.tab.tab(WidgetState::NONE);
        let room = tab_room(&theme, WidgetState::NONE)?;
        let line = theme.tab.label(WidgetState::NONE).line_height;
        assert_eq!(line, text_line, "{points} pt: the label's line");
        assert_eq!(
            room.top + line + room.bottom,
            high,
            "{points} pt: the tab's height"
        );
        assert_eq!(
            room.top + line / 2.0,
            high / 2.0,
            "{points} pt: the label's centre"
        );
        assert!(rest.min_size[1].is_some_and(|least| least <= high));
        let selected = theme.tab.tab(chosen);
        assert_eq!(selected.padding, rest.padding, "{points} pt");
        assert_eq!((room.left, room.right), (8.0, 8.0));
        let focus = selected.focus.ok_or("a focused tab states no line")?;
        let lower = (room.top + line).ceil();
        assert_eq!(
            lower + focus.offset,
            row,
            "{points} pt: the focus line's row"
        );
    }
    Ok(())
}

/// kde-more.md K259 (measured 2026-12-22, `kde-measure/tab-label-rows/`, 540 readings of 540):
/// a tab's label is centred on the font's fractional ascent and descent, not on its text line,
/// so its baseline's device row is floor(D x (y + (H + A - Ds) / 2) + 1/2), y the tab's top in the
/// window, H its height, D the scale. The tab states it: its label's box is the text line centred
/// in the tab, and the label's `centre_baseline`, (A - Ds) / 2, is the baseline's distance below
/// that box's centre. The rows at the tab's tops 0, 37, 38, 39 and 40, at 7 to 14 pt and scales
/// 1, 1.25, 1.5 and 2 (the three tabs alike), where the text line's top plus the ascent stands a
/// row too high in 174 of K259's 540 readings.
#[test]
fn a_tab_s_label_baseline_falls_on_qt_s_row() -> TestResult {
    let tops = [0.0, 37.0, 38.0, 39.0, 40.0];
    let readings: [(f32, [[u32; 5]; 4]); 9] = [
        (
            7.0,
            [
                [18, 55, 56, 57, 58],
                [23, 69, 71, 72, 73],
                [28, 83, 85, 86, 88],
                [37, 111, 113, 115, 117],
            ],
        ),
        (
            8.0,
            [
                [19, 56, 57, 58, 59],
                [24, 70, 72, 73, 74],
                [29, 84, 86, 87, 89],
                [39, 113, 115, 117, 119],
            ],
        ),
        (
            9.0,
            [
                [20, 57, 58, 59, 60],
                [25, 71, 72, 73, 75],
                [29, 85, 86, 88, 89],
                [39, 113, 115, 117, 119],
            ],
        ),
        (
            10.0,
            [
                [20, 57, 58, 59, 60],
                [25, 71, 73, 74, 75],
                [30, 86, 87, 89, 90],
                [40, 114, 116, 118, 120],
            ],
        ),
        (
            10.5,
            [
                [20, 57, 58, 59, 60],
                [26, 72, 73, 74, 76],
                [31, 86, 88, 89, 91],
                [41, 115, 117, 119, 121],
            ],
        ),
        (
            11.0,
            [
                [21, 58, 59, 60, 61],
                [26, 72, 74, 75, 76],
                [31, 87, 88, 90, 91],
                [42, 116, 118, 120, 122],
            ],
        ),
        (
            12.0,
            [
                [21, 58, 59, 60, 61],
                [27, 73, 74, 75, 77],
                [32, 87, 89, 90, 92],
                [42, 116, 118, 120, 122],
            ],
        ),
        (
            13.5,
            [
                [23, 60, 61, 62, 63],
                [29, 75, 76, 77, 79],
                [34, 90, 91, 93, 94],
                [46, 120, 122, 124, 126],
            ],
        ),
        (
            14.0,
            [
                [24, 61, 62, 63, 64],
                [30, 77, 78, 79, 80],
                [37, 92, 94, 95, 97],
                [49, 123, 125, 127, 129],
            ],
        ),
    ];
    for (points, by_scale) in readings {
        let theme = ui_at_points(points);
        let tab = theme.tab.tab(WidgetState::NONE);
        let room = tab_room(&theme, WidgetState::NONE)?;
        let label = theme.tab.label(WidgetState::NONE);
        let least = tab.min_size[1].ok_or("a tab states no least height")?;
        let line = label.line_height;
        let high = (room.top + line + room.bottom).max(least);
        let centre = room.top + line / 2.0;
        assert_eq!(centre, high / 2.0, "{points} pt: the box centred");
        let below = label.centre_baseline.ok_or("no baseline offset")?;
        for (scale, rows) in [1.0_f32, 1.25, 1.5, 2.0].into_iter().zip(by_scale) {
            for (top, row) in tops.into_iter().zip(rows) {
                let baseline = (scale * (top + centre + below) + 0.5).floor();
                assert_eq!(
                    baseline, row as f32,
                    "{points} pt, scale {scale}, top {top}"
                );
            }
        }
    }
    Ok(())
}

/// The light kde-breeze theme under the preset's UI face at `points` pt.
fn ui_at_points(points: f32) -> ResolvedTheme {
    light_with(SystemOverrides {
        ui_font: Some(OsFont::new(
            None,
            Some(FontSize::Pt(points)),
            None,
            None,
            None,
        )),
        ..SystemOverrides::default()
    })
}

/// The room round a tab's label in `state`, as a connector lays it (`TabWidget`): the tab's
/// padding in `state` and, side by side, the width of the selected tab's line.
fn tab_room(theme: &ResolvedTheme, state: WidgetState) -> Result<Edges, String> {
    let padding = theme.tab.tab(state).padding;
    let line = match &theme.tab.tab(WidgetState::SELECTED).stroke {
        Stroke::None => Edges::ZERO,
        Stroke::Uniform { width, .. } => Edges::all(*width),
        Stroke::Complex(sides) => Edges::new(
            sides.top.width,
            sides.right.width,
            sides.bottom.width,
            sides.left.width,
        ),
    };
    let room = Edges::new(
        padding.top + line.top,
        padding.right + line.right,
        padding.bottom + line.bottom,
        padding.left + line.left,
    );
    if room.top < line.top || room.left < line.left || room.right < line.right {
        return Err(format!("{state:?}: a padding below zero: {padding:?}"));
    }
    Ok(room)
}

/// kde-more.md K252 (measured 2026-12-22, `kde-measure/tab-underline-field-8pt/`), K249: at 7 to
/// 14 pt a tab's label stands 8 from the tab's left and right edges and (H - L) / 2 below its top,
/// H = max(30, F + 8) the tab's height and L the text line, at rest, hovered and selected alike;
/// the selected tab's line lies at its left, its right and its top and takes its width off the
/// padding there (S §2: the padding counts from the line's inner edge), none at its bottom.
#[test]
fn a_tab_s_label_stands_8_from_its_sides_at_rest_and_selected() -> TestResult {
    let readings = [
        (7.0, 30.0),
        (8.0, 30.0),
        (9.0, 30.0),
        (10.0, 30.0),
        (11.0, 30.0),
        (12.0, 30.0),
        (13.5, 32.0),
        (14.0, 34.0),
    ];
    let states = [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::SELECTED,
        WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE,
    ];
    for (points, high) in readings {
        let theme = ui_at_points(points);
        for state in states {
            let tab = theme.tab.tab(state);
            let line = theme.tab.label(state).line_height;
            let room = tab_room(&theme, state)?;
            assert_eq!(
                (room.left, room.right),
                (8.0, 8.0),
                "{points} pt, {state:?}: the label from the sides"
            );
            assert_eq!(
                (room.top, room.bottom),
                ((high - line) / 2.0, (high - line) / 2.0),
                "{points} pt, {state:?}: the label from the top and the bottom"
            );
            assert_eq!(
                (tab.padding.left, tab.padding.top, tab.padding.right),
                (8.0 - 1.001, (high - line) / 2.0 - 1.001, 8.0 - 1.001),
                "{points} pt, {state:?}: the padding inside the line"
            );
        }
    }
    Ok(())
}

/// kde-more.md K254 (measured 2026-12-22, `kde-measure/tab-underline-field-8pt/` section 3: 144 of
/// 144 heights, 288 of 288 frames): a `QComboBox` is 12 more than
/// max(ceil(`QFontMetricsF::height()`) + 2, 20), plain or editable, the float font height rounded
/// up being the text line (K173); a
/// plain one's frame is that less 2, drawn 1 inside it, which the field states by its line, its
/// padding round the label's line and its least height, and by its margin of 1 on every side
/// (K250: the visible frame the widget less 1 at each side); an editable one's frame is the whole
/// widget, `edit_height`. K314 (measured 2026-12-23 at 9 to 14 pt, plain and editable): an
/// item's icon counts as the font's height does, max(ceil(height) + 2, 20, icon + 2) + 12; a 16 px
/// icon, KDE's default, changes nothing, a 22 px one gives 36, 36, 36, 36, 36, 39, 40 at 9, 10,
/// 10.5, 11, 12, 13.5 and 14 pt, the content the taller of the line and the icon
/// (`ComboBoxWidget::height_for`, `ComboBoxWidget::edit_height_for`).
#[test]
fn a_combo_box_grows_with_the_font_as_k254() -> TestResult {
    let readings = [
        (7.0, 13.0, 32.0, None),
        (8.0, 15.0, 32.0, None),
        (9.0, 17.0, 32.0, Some(36.0)),
        (10.0, 18.0, 32.0, Some(36.0)),
        (10.5, 20.0, 34.0, Some(36.0)),
        (11.0, 21.0, 35.0, Some(36.0)),
        (12.0, 22.0, 36.0, Some(36.0)),
        (13.5, 25.0, 39.0, Some(39.0)),
        (14.0, 26.0, 40.0, Some(40.0)),
    ];
    for (points, text_line, high, with_22) in readings {
        let theme = ui_at_points(points);
        let combo_box = &theme.combo_box;
        let line = combo_box.label(WidgetState::NONE).line_height;
        assert_eq!(line, text_line, "{points} pt: the label's line");
        let field = combo_box.field(WidgetState::NONE);
        let stroke = uniform_width(&field.stroke).ok_or("the field's line is not uniform")?;
        let least = field.min_size[1].ok_or("the field states no least height")?;
        let frame = (2.0 * stroke + field.padding.top + line + field.padding.bottom).max(least);
        assert!(
            about(frame, high - 2.0),
            "{points} pt: the plain frame {frame}"
        );
        assert_eq!(
            field.margin,
            Edges::all(1.0),
            "{points} pt: the frame inside the box"
        );
        let height = field.margin.top + frame + field.margin.bottom;
        assert!(about(height, high), "{points} pt: the plain box {height}");
        assert_eq!(
            combo_box.edit_height,
            Some(high),
            "{points} pt: the editable frame"
        );
        let none = WidgetState::NONE;
        let plain = combo_box.height_for(none, line);
        assert!(about(plain, high), "{points} pt: {plain}");
        assert_eq!(combo_box.edit_height_for(line), Some(high), "{points} pt");
        if let Some(with_22) = with_22 {
            // K314 measured the 16 px icon from 9 pt, where the line is already taller than 16:
            // this row is the plain row, as K314 found it
            let (plain_16, edit_16) = (
                combo_box.height_for(none, line.max(16.0)),
                combo_box.edit_height_for(line.max(16.0)),
            );
            assert!(about(plain_16, high), "{points} pt, 16: {plain_16}");
            assert_eq!(edit_16, Some(high), "{points} pt, 16");
            let (plain_22, edit_22) = (
                combo_box.height_for(none, line.max(22.0)),
                combo_box.edit_height_for(line.max(22.0)),
            );
            assert!(about(plain_22, with_22), "{points} pt, 22: {plain_22}");
            assert_eq!(edit_22, Some(with_22), "{points} pt");
        }
        // The field's margin is not an editable box's: its frame is the whole widget, as high
        // and, for the same text, as wide as a plain box with its margin (K250: the text + 38).
        let room = combo_box.text_end_room.ok_or("no room after the text")?;
        let edit = theme.input.field(WidgetState::NONE);
        let edit_line = uniform_width(&edit.stroke).ok_or("the text field's line")?;
        let plain_width =
            field.margin.left + stroke + field.padding.left + room + field.margin.right;
        let edit_width = edit_line + edit.padding.left + room;
        assert!(
            about(plain_width, 38.0) && edit_width == 38.0,
            "{points} pt: the boxes beside a text 0 wide {plain_width}, {edit_width}"
        );
    }
    Ok(())
}

/// kde-more.md K249 (measured at scales 1, 1.25 and 2): the selected tab has its line at the
/// left, the right and the top and none at the bottom, its corners 5 at the top and square at the
/// bottom, disabled too; the indicator the same corners, 3 high, at the top edge. The line is
/// Breeze's `PenWidth::Frame` pen, 1.001, on a path 0.5005 inside with corners of radius 4.5, so
/// the outline's 5.0005 (K440: probe G1's recordings); the indicator, not recorded, keeps 5.
#[test]
fn the_selected_tab_is_open_at_its_bottom() -> TestResult {
    let selected = WidgetState::SELECTED;
    let disabled = WidgetState::DISABLED;
    let top = |radius| CornerRadius::PerCorner {
        top_left: radius,
        top_right: radius,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };
    let (top_corners, indicator_corners) = (top(4.5 + 0.5005), top(5.0));
    for (theme, lines) in both_schemes()
        .iter()
        .zip([[0xc6c8c9, 0xd6d7d9], [0x4c4e51, 0x2d3033]])
    {
        for (state, line) in [selected, disabled | selected].into_iter().zip(lines) {
            let tab = theme.tab.tab(state);
            let Stroke::Complex(sides) = &tab.stroke else {
                return Err(format!("{state:?}: not a stroke per side").into());
            };
            for side in [&sides.left, &sides.right, &sides.top] {
                assert_eq!(side.width, 1.001, "{state:?}");
                let drawn = solid(&side.paint).ok_or("no solid paint")?;
                assert_eq!(rgb8(drawn), line, "{state:?}");
            }
            assert_eq!(sides.bottom, StrokeSide::default(), "{state:?}");
            assert_eq!(sides.align, StrokeAlign::Center, "{state:?}");
            assert_eq!(tab.corners.radius, top_corners, "{state:?}");
            // the path 0.5005 inside, half the 1.001 pen: the unstated inset
            assert_eq!(tab.stroke_inset, None, "{state:?}");
            let indicator = theme.tab.indicator(state);
            assert_eq!(indicator.corners.radius, indicator_corners, "{state:?}");
            assert_eq!(indicator.min_size, [None, Some(3.0)]);
            assert_eq!(indicator.max_size, [None, Some(3.0)]);
        }
        let rest = theme.tab.tab(WidgetState::NONE);
        assert_eq!(rest.stroke, Stroke::None);
        assert_eq!(theme.tab.indicator_side, Some(TabIndicatorSide::Top));
    }
    Ok(())
}

/// kde-more.md K1283 (read from K249's captures): an unselected first tab has its leading upper
/// corner round at 5 and an unselected last one its trailing one, every other corner square, the
/// pointer over it or not, and a selected end tab both upper ones, as every selected one.
#[test]
fn an_unselected_end_tab_is_round_at_the_bar_s_end() {
    let corner = |left: f32, right: f32| CornerRadius::PerCorner {
        top_left: left,
        top_right: right,
        bottom_right: 0.0,
        bottom_left: 0.0,
    };
    for direction in [Direction::Ltr, Direction::Rtl] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_direction(direction));
        let tab = |state: WidgetState, position| {
            theme
                .tab
                .tab(TabQuery::new(state).position(position))
                .corners
        };
        let (first, last) = match direction {
            Direction::Ltr => (corner(5.0, 0.0), corner(0.0, 5.0)),
            Direction::Rtl => (corner(0.0, 5.0), corner(5.0, 0.0)),
        };
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::DISABLED] {
            assert_eq!(tab(state, GroupPosition::First).radius, first, "{state:?}");
            assert_eq!(tab(state, GroupPosition::Last).radius, last, "{state:?}");
            let middle = tab(state, GroupPosition::Middle);
            assert_eq!(middle, Corners::default(), "{state:?}");
        }
        let selected = tab(WidgetState::SELECTED, GroupPosition::Single);
        for position in [GroupPosition::First, GroupPosition::Last] {
            assert_eq!(tab(WidgetState::SELECTED, position), selected);
        }
    }
}

/// kde-more.md K152 (measured 2026-12-15, `kde-measure/lists-tables/`): a hovered header section,
/// and one whose column (in the vertical header: whose row) holds a selected cell, is filled
/// #d6ecf8 / #2d4655, its separator and bottom line #b2c5ce / #566a76; at rest #fcfcfc, the lines
/// #d1d2d2 / #535558. Each line is the one stated line, WindowText at frameContrast 0.2, laid by
/// Qt's raster over the section's own fill in that state: no state states a line of its own.
#[test]
fn a_hovered_or_selected_header_section_s_lines_lie_over_its_fill() -> TestResult {
    let looks = [
        (
            WidgetState::NONE,
            [0xfcfcfc, 0x292c30],
            [0xd1d2d2, 0x535558],
        ),
        (
            WidgetState::HOVER,
            [0xd6ecf8, 0x2d4655],
            [0xb2c5ce, 0x566a76],
        ),
        (
            WidgetState::SELECTED,
            [0xd6ecf8, 0x2d4655],
            [0xb2c5ce, 0x566a76],
        ),
    ];
    for (at, theme) in both_schemes().iter().enumerate() {
        for (state, fills, lines) in looks {
            let header = theme.list.header(state);
            let ground = solid(&header.fill).map(rgb8).ok_or("no header fill")?;
            assert_eq!(Some(ground), fills.get(at).copied(), "{state:?}: the fill");
            let Stroke::Complex(sides) = &header.stroke else {
                return Err(format!("{state:?}: no line per side").into());
            };
            let bottom = solid(&sides.bottom.paint).ok_or("no bottom line")?;
            let separator =
                solid(&theme.list.header_separator(state).fill).ok_or("no separator colour")?;
            let want = lines.get(at).copied();
            assert_eq!(
                lay8(ground, bottom, 255),
                want,
                "{state:?}: the bottom line"
            );
            assert_eq!(
                lay8(ground, separator, 255),
                want,
                "{state:?}: the separator"
            );
        }
    }
    Ok(())
}

/// kde-more.md K248 (measured at scales 1, 1.25 and 2): the title of a section that holds a
/// selected cell is bold in the same size and colour, in a disabled view in its colour, and
/// centred by the UI font's bold face; normal in every other state.
#[test]
fn a_header_title_over_a_selected_cell_is_bold() {
    let regular = FaceLineMetrics::new(1000, 1069, 293);
    let bold = FaceLineMetrics::new(1000, 1150, 250).with_line_gap(200);
    let mut font = OsFont::new(
        Some(Arc::from(FONT_FAMILY)),
        Some(FontSize::Px(13.0)),
        None,
        None,
        None,
    )
    .with_line_metrics(regular.clone());
    font.bold_line_metrics = Some(bold.clone());
    let theme = light_with(SystemOverrides {
        ui_font: Some(font),
        ..SystemOverrides::default()
    });
    let title = |state: WidgetState| theme.list.header_label(state);
    let (selected, disabled) = (WidgetState::SELECTED, WidgetState::DISABLED);
    for state in [
        WidgetState::NONE,
        WidgetState::HOVER,
        WidgetState::PRESSED,
        disabled,
    ] {
        let rest = title(state);
        assert_eq!(rest.weight, 400, "{state:?}");
        assert_eq!(
            rest.centre_baseline,
            Some(centre_baseline_px(&face(&regular), 13.0))
        );
        let chosen = title(state | selected);
        assert_eq!(chosen.weight, 700, "{state:?}");
        assert_eq!(chosen.size_px, rest.size_px, "{state:?}");
        assert_eq!(chosen.color, rest.color, "{state:?}");
        assert_eq!(chosen.line_height, rest.line_height, "{state:?}");
        assert_eq!(
            chosen.centre_baseline,
            Some(centre_baseline_px(&face(&bold), 13.0)),
            "{state:?}"
        );
        assert_eq!(
            chosen.line_gap,
            Some(line_gap_px(&face(&bold), 13.0)),
            "{state:?}"
        );
    }
}

/// kde-more.md K183: a check box and a radio button stand in `container`'s
/// padding, 2 above, below and at the leading side, at least 20 x 20: as
/// high as the taller of the 16 px box and the label's line + 4, the box
/// centred with an odd pixel below it, the label after the gap, 24 from the
/// leading edge (measured, design run 5); mirrored right to left.
#[test]
fn a_check_box_and_a_radio_button_are_qt_s_height() -> TestResult {
    let rest = WidgetState::NONE;
    let mut heights = Vec::new();
    let mut box_tops = Vec::new();
    for theme in run_5_themes() {
        let controls = [
            (
                theme.checkbox.container(rest),
                theme.checkbox.indicator(rest),
                theme.checkbox.label(rest),
                theme.checkbox.label_gap,
            ),
            (
                theme.radio.container(rest),
                theme.radio.indicator(rest),
                theme.radio.label(rest),
                theme.radio.label_gap,
            ),
        ];
        let mut both = Vec::new();
        for (container, indicator, label, gap) in controls {
            assert_eq!(container.padding, Edges::new(2.0, 0.0, 2.0, 2.0));
            assert_eq!(container.min_size, [Some(20.0); 2]);
            let pad = container.padding;
            let side = indicator.min_size[1].ok_or("an indicator states no height")?;
            let width = indicator.min_size[0].ok_or("an indicator states no width")?;
            let least = container.min_size[1].ok_or("a container states no least height")?;
            let height = (side.max(label.line_height) + pad.top + pad.bottom).max(least);
            let room = height - pad.top - pad.bottom - side;
            // The width round a label of width 9, Qt's width less the text's (`QCheckBox`).
            assert_eq!(pad.left + width + gap + 9.0 + pad.right, 9.0 + 24.0);
            // Without a label: the box and the padding, at least 20 x 20.
            let least_width = container.min_size[0].ok_or("a container states no least width")?;
            assert_eq!(
                (
                    (pad.left + width + pad.right).max(least_width),
                    (side + pad.top + pad.bottom).max(least)
                ),
                (20.0, 20.0)
            );
            both.push((height, pad.top + (room / 2.0).floor()));
        }
        assert_eq!(both.first(), both.last());
        let (height, top) = both.first().copied().ok_or("no control")?;
        heights.push(height);
        box_tops.push(top);
    }
    assert_eq!(heights, [21.0, 22.0, 24.0, 25.0, 26.0, 29.0, 30.0, 20.0]);
    assert_eq!(box_tops, [2.0, 3.0, 4.0, 4.0, 5.0, 6.0, 7.0, 2.0]);
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    assert_eq!(
        rtl.checkbox.container(rest).padding,
        Edges::new(2.0, 2.0, 2.0, 0.0)
    );
    assert_eq!(
        rtl.radio.container(rest).padding,
        Edges::new(2.0, 2.0, 2.0, 0.0)
    );
    Ok(())
}

/// kde-more.md K184: a menu section's label states the font height of the
/// bold menu font, so a section is Breeze's max(font height, 20) + 8: 28,
/// then 30, 32 and 34 at 12, 13.5 and 14 pt (measured, design run 5).
#[test]
fn a_menu_section_follows_the_font_height() -> TestResult {
    let mut heights = Vec::new();
    for theme in run_5_themes() {
        let section = theme.menu.section.ok_or("no menu section")?;
        let line = theme.menu.section_label.line_height;
        heights.push((line + section.padding.top + section.padding.bottom).max(section.min_height));
    }
    assert_eq!(heights, [28.0, 28.0, 28.0, 28.0, 30.0, 32.0, 34.0, 28.0]);
    Ok(())
}

/// kde-more.md K188 (design run 6, `kde-measure/design-run-6/out_baseline_check.txt`, 50 of
/// 50): every text style states its face's baseline offset, half the ascent less half the descent
/// in Qt's 1/64 px, the readings' `m` to their four decimals, and `floor(H / 2 + centre_baseline +
/// 0.5)` is the row Qt drew the baseline on in a box H high: a label, a push button, a check box,
/// a radio button and a tab's text, at the ten fonts of design run 5. Noto Sans 13 px is exactly
/// 5.046875 and Hack 13 px 4.5 (C5).
#[test]
fn a_centred_text_s_baseline_is_qt_s_at_every_measured_font() -> TestResult {
    type Font = (&'static str, f32, f32, [(f32, f32); 5]);
    const MEASURED: [Font; 10] = [
        (
            FONT_FAMILY,
            12.0,
            4.6484,
            [
                (17.0, 13.0),
                (34.0, 22.0),
                (21.0, 15.0),
                (21.0, 15.0),
                (30.0, 20.0),
            ],
        ),
        (
            FONT_FAMILY,
            13.0,
            5.0469,
            [
                (18.0, 14.0),
                (34.0, 22.0),
                (22.0, 16.0),
                (22.0, 16.0),
                (30.0, 20.0),
            ],
        ),
        (
            FONT_FAMILY,
            14.0,
            5.4297,
            [
                (20.0, 15.0),
                (36.0, 23.0),
                (24.0, 17.0),
                (24.0, 17.0),
                (30.0, 20.0),
            ],
        ),
        (
            FONT_FAMILY,
            15.0,
            5.8203,
            [
                (21.0, 16.0),
                (38.0, 25.0),
                (25.0, 18.0),
                (25.0, 18.0),
                (30.0, 21.0),
            ],
        ),
        (
            FONT_FAMILY,
            16.0,
            6.2031,
            [
                (22.0, 17.0),
                (38.0, 25.0),
                (26.0, 19.0),
                (26.0, 19.0),
                (30.0, 21.0),
            ],
        ),
        (
            FONT_FAMILY,
            18.0,
            6.9844,
            [
                (25.0, 19.0),
                (42.0, 28.0),
                (29.0, 21.0),
                (29.0, 21.0),
                (32.0, 23.0),
            ],
        ),
        (
            FONT_FAMILY,
            19.0,
            7.3672,
            [
                (26.0, 20.0),
                (42.0, 28.0),
                (30.0, 22.0),
                (30.0, 22.0),
                (34.0, 24.0),
            ],
        ),
        (
            MONO_FAMILY,
            13.0,
            4.5,
            [
                (16.0, 13.0),
                (32.0, 21.0),
                (20.0, 15.0),
                (20.0, 15.0),
                (30.0, 20.0),
            ],
        ),
        (
            FONT_FAMILY,
            9.0,
            3.4922,
            [
                (13.0, 10.0),
                (30.0, 18.0),
                (20.0, 13.0),
                (20.0, 13.0),
                (30.0, 18.0),
            ],
        ),
        (
            MONO_FAMILY,
            12.0,
            4.1484,
            [
                (14.0, 11.0),
                (30.0, 19.0),
                (20.0, 14.0),
                (20.0, 14.0),
                (30.0, 19.0),
            ],
        ),
    ];
    let rest = WidgetState::NONE;
    for (family, px, measured, boxes) in MEASURED {
        let font = OsFont::new(
            Some(Arc::from(family)),
            Some(FontSize::Px(px)),
            None,
            None,
            None,
        );
        let font = if family == MONO_FAMILY {
            font.with_line_metrics(MONO_FACE)
        } else {
            font
        };
        let theme = light_with(SystemOverrides {
            ui_font: Some(font),
            ..SystemOverrides::default()
        });
        let offset = theme
            .typography
            .body
            .centre_baseline
            .ok_or("the body states no baseline offset")?;
        assert!(
            (offset - measured).abs() < 0.00005,
            "{family} {px}: {offset}"
        );
        for text in [
            theme.button.label(ButtonQuery::new(rest)),
            theme.checkbox.label(rest),
            theme.radio.label(rest),
            theme.tab.label(rest),
            theme.list.item_label(ListQuery::default()),
            theme.combo_box.label(rest),
            theme.text_area.text(rest),
        ] {
            assert_eq!(text.centre_baseline, Some(offset), "{family} {px}");
        }
        for (height, baseline) in boxes {
            assert_eq!(
                (height / 2.0 + offset + 0.5).floor(),
                baseline,
                "{family} {px} in {height}"
            );
        }
    }
    let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert_eq!(theme.typography.body.centre_baseline, Some(5.046875));
    assert_eq!(theme.typography.monospace.centre_baseline, Some(4.5));
    Ok(())
}

/// kde-more.md K240 (`kde-measure/field-baseline/out_check.txt`): a single-line field's text
/// stands in a box whose top is on a whole logical pixel, and the row of its baseline follows from
/// `text_box_height` and `centre_baseline` alone. Each font: its size in px, the field's natural
/// height, the box's, then the height and the baseline's row at scales 1, 1.25 and 2, of a
/// `QLineEdit` at its natural height and one more, and of an editable `QComboBox` at its own and
/// one more. At 18 px the box is 25 high and the field's line, which gives it its height, 24.
#[test]
fn a_field_s_baseline_is_qt_s_at_every_measured_font_and_scale() -> TestResult {
    type Row = (f32, [f32; 3]);
    type Font = (&'static str, f32, f32, f32, [Row; 4]);
    const MEASURED: [Font; 10] = [
        (
            FONT_FAMILY,
            9.0,
            28.0,
            13.0,
            [
                (28.0, [18.0, 22.0, 35.0]),
                (29.0, [18.0, 22.0, 35.0]),
                (32.0, [20.0, 25.0, 39.0]),
                (33.0, [20.0, 25.0, 39.0]),
            ],
        ),
        (
            FONT_FAMILY,
            11.0,
            29.0,
            15.0,
            [
                (29.0, [19.0, 23.0, 38.0]),
                (30.0, [20.0, 25.0, 40.0]),
                (32.0, [21.0, 26.0, 42.0]),
                (33.0, [21.0, 26.0, 42.0]),
            ],
        ),
        (
            FONT_FAMILY,
            12.0,
            31.0,
            17.0,
            [
                (31.0, [20.0, 25.0, 40.0]),
                (32.0, [21.0, 26.0, 42.0]),
                (32.0, [21.0, 26.0, 42.0]),
                (33.0, [21.0, 26.0, 42.0]),
            ],
        ),
        (
            FONT_FAMILY,
            13.0,
            32.0,
            18.0,
            [
                (32.0, [21.0, 26.0, 42.0]),
                (33.0, [22.0, 27.0, 44.0]),
                (32.0, [21.0, 26.0, 42.0]),
                (33.0, [22.0, 27.0, 44.0]),
            ],
        ),
        (
            FONT_FAMILY,
            14.0,
            33.0,
            19.0,
            [
                (33.0, [22.0, 27.0, 44.0]),
                (34.0, [23.0, 29.0, 46.0]),
                (34.0, [23.0, 29.0, 46.0]),
                (35.0, [23.0, 29.0, 46.0]),
            ],
        ),
        (
            FONT_FAMILY,
            15.0,
            34.0,
            20.0,
            [
                (34.0, [23.0, 29.0, 46.0]),
                (35.0, [24.0, 30.0, 48.0]),
                (35.0, [24.0, 30.0, 48.0]),
                (36.0, [24.0, 30.0, 48.0]),
            ],
        ),
        (
            FONT_FAMILY,
            16.0,
            36.0,
            22.0,
            [
                (36.0, [24.0, 30.0, 48.0]),
                (37.0, [25.0, 31.0, 50.0]),
                (36.0, [24.0, 30.0, 48.0]),
                (37.0, [25.0, 31.0, 50.0]),
            ],
        ),
        (
            FONT_FAMILY,
            18.0,
            38.0,
            25.0,
            [
                (38.0, [26.0, 33.0, 52.0]),
                (39.0, [26.0, 33.0, 52.0]),
                (39.0, [26.0, 33.0, 52.0]),
                (40.0, [27.0, 34.0, 54.0]),
            ],
        ),
        (
            FONT_FAMILY,
            19.0,
            40.0,
            26.0,
            [
                (40.0, [27.0, 34.0, 55.0]),
                (41.0, [28.0, 35.0, 57.0]),
                (40.0, [27.0, 34.0, 55.0]),
                (41.0, [28.0, 35.0, 57.0]),
            ],
        ),
        (
            MONO_FAMILY,
            13.0,
            29.0,
            15.0,
            [
                (29.0, [19.0, 24.0, 38.0]),
                (30.0, [20.0, 25.0, 40.0]),
                (32.0, [21.0, 26.0, 42.0]),
                (33.0, [21.0, 26.0, 42.0]),
            ],
        ),
    ];
    let rest = WidgetState::NONE;
    for (family, px, natural, text_box, rows) in MEASURED {
        let theme = with_ui_font(family, px);
        let at = format!("{family} {px}");
        let (field, text) = (theme.input.field(rest), theme.input.text(rest));
        let content = text.line_height + field.padding.top + field.padding.bottom + 2.0;
        let [_, least] = field.min_size;
        assert_eq!(
            content.max(least.ok_or("no least height")?),
            natural,
            "{at}"
        );
        assert_eq!(theme.input.text_box_height, Some(text_box), "{at}");
        let offset = text.centre_baseline.ok_or("no baseline offset")?;
        for (height, baselines) in rows {
            let top = ((height - text_box) / 2.0).ceil();
            let baseline = top + text_box / 2.0 + offset;
            let drawn = [1.0, 1.25, 2.0].map(|scale| (baseline * scale + 0.5).floor());
            assert_eq!(drawn, baselines, "{at} in {height}");
        }
    }
    Ok(())
}

/// kde-more.md K240 (`kde-measure/field-baseline/`, `wx_x1.txt`, `wx_x1.25.txt`, `wx_x2.txt`;
/// `check_window.py`, `out_check_window.txt`): a `QLineEdit` at its natural height with its top
/// 20, 21, 22 and 23 logical pixels down the window, at each font and scale of K240's run, has
/// its baseline on the device row the field's text states when the baseline is rounded once, in
/// the window: floor(D x (y + T + F / 2 + centre_baseline) + 1/2). Rounding D x y apart from the
/// rest misses 6 of the 40 readings at scale 1.25.
#[test]
fn a_field_s_baseline_is_rounded_in_the_window() -> TestResult {
    type Font = (&'static str, f32, [[f32; 4]; 3]);
    const MEASURED: [Font; 10] = [
        (
            FONT_FAMILY,
            9.0,
            [
                [38.0, 39.0, 40.0, 41.0],
                [47.0, 48.0, 50.0, 51.0],
                [75.0, 77.0, 79.0, 81.0],
            ],
        ),
        (
            FONT_FAMILY,
            11.0,
            [
                [39.0, 40.0, 41.0, 42.0],
                [48.0, 50.0, 51.0, 52.0],
                [78.0, 80.0, 82.0, 84.0],
            ],
        ),
        (
            FONT_FAMILY,
            12.0,
            [
                [40.0, 41.0, 42.0, 43.0],
                [50.0, 51.0, 52.0, 54.0],
                [80.0, 82.0, 84.0, 86.0],
            ],
        ),
        (
            FONT_FAMILY,
            13.0,
            [
                [41.0, 42.0, 43.0, 44.0],
                [51.0, 52.0, 54.0, 55.0],
                [82.0, 84.0, 86.0, 88.0],
            ],
        ),
        (
            FONT_FAMILY,
            14.0,
            [
                [42.0, 43.0, 44.0, 45.0],
                [52.0, 54.0, 55.0, 56.0],
                [84.0, 86.0, 88.0, 90.0],
            ],
        ),
        (
            FONT_FAMILY,
            15.0,
            [
                [43.0, 44.0, 45.0, 46.0],
                [54.0, 55.0, 56.0, 58.0],
                [86.0, 88.0, 90.0, 92.0],
            ],
        ),
        (
            FONT_FAMILY,
            16.0,
            [
                [44.0, 45.0, 46.0, 47.0],
                [55.0, 56.0, 58.0, 59.0],
                [88.0, 90.0, 92.0, 94.0],
            ],
        ),
        (
            FONT_FAMILY,
            18.0,
            [
                [46.0, 47.0, 48.0, 49.0],
                [58.0, 59.0, 60.0, 62.0],
                [92.0, 94.0, 96.0, 98.0],
            ],
        ),
        (
            FONT_FAMILY,
            19.0,
            [
                [47.0, 48.0, 49.0, 50.0],
                [59.0, 60.0, 62.0, 63.0],
                [95.0, 97.0, 99.0, 101.0],
            ],
        ),
        (
            MONO_FAMILY,
            13.0,
            [
                [39.0, 40.0, 41.0, 42.0],
                [49.0, 50.0, 51.0, 53.0],
                [78.0, 80.0, 82.0, 84.0],
            ],
        ),
    ];
    let rest = WidgetState::NONE;
    let tops = [20.0_f32, 21.0, 22.0, 23.0];
    let mut apart_misses = 0;
    for (family, px, by_scale) in MEASURED {
        let theme = with_ui_font(family, px);
        let at = format!("{family} {px}");
        let (field, text) = (theme.input.field(rest), theme.input.text(rest));
        let content = text.line_height + field.padding.top + field.padding.bottom + 2.0;
        let [_, least] = field.min_size;
        let height = content.max(least.ok_or("no least height")?);
        let text_box = theme.input.text_box_height.ok_or("no text box")?;
        let offset = text.centre_baseline.ok_or("no baseline offset")?;
        let below = ((height - text_box) / 2.0).ceil() + text_box / 2.0 + offset;
        for (scale, rows) in [1.0_f32, 1.25, 2.0].into_iter().zip(by_scale) {
            for (top, row) in tops.into_iter().zip(rows) {
                let drawn = (scale * (top + below) + 0.5).floor();
                assert_eq!(drawn, row, "{at}, scale {scale}, top {top}");
                let apart = (scale * top + 0.5).floor() + (scale * below + 0.5).floor();
                apart_misses += usize::from(apart != row);
            }
        }
    }
    assert_eq!(apart_misses, 6);
    Ok(())
}

/// kde-more.md K240 (`kde-measure/field-baseline/out_check_placeholder.txt`, 410 of 410 readings by
/// this rule): the placeholder stands in the text's box, at its own `centre_baseline` from the
/// box's centre. Each font: its size in px, then the height and the baseline's row at scales 1,
/// 1.25 and 2, of a `QLineEdit` at its natural height and one more.
#[test]
fn a_placeholder_s_baseline_is_qt_s_at_every_measured_font_and_scale() -> TestResult {
    type Row = (f32, [f32; 3]);
    const MEASURED: [(&str, f32, [Row; 2]); 10] = [
        (
            FONT_FAMILY,
            9.0,
            [(28.0, [18.0, 22.0, 36.0]), (29.0, [18.0, 22.0, 36.0])],
        ),
        (
            FONT_FAMILY,
            11.0,
            [(29.0, [19.0, 23.0, 38.0]), (30.0, [20.0, 25.0, 40.0])],
        ),
        (
            FONT_FAMILY,
            12.0,
            [(31.0, [20.0, 25.0, 40.0]), (32.0, [21.0, 26.0, 42.0])],
        ),
        (
            FONT_FAMILY,
            13.0,
            [(32.0, [21.0, 26.0, 42.0]), (33.0, [22.0, 28.0, 44.0])],
        ),
        (
            FONT_FAMILY,
            14.0,
            [(33.0, [22.0, 27.0, 44.0]), (34.0, [23.0, 29.0, 46.0])],
        ),
        (
            FONT_FAMILY,
            15.0,
            [(34.0, [23.0, 29.0, 46.0]), (35.0, [24.0, 30.0, 48.0])],
        ),
        (
            FONT_FAMILY,
            16.0,
            [(36.0, [24.0, 30.0, 48.0]), (37.0, [25.0, 32.0, 50.0])],
        ),
        (
            FONT_FAMILY,
            18.0,
            [(38.0, [26.0, 33.0, 53.0]), (39.0, [26.0, 33.0, 53.0])],
        ),
        (
            FONT_FAMILY,
            19.0,
            [(40.0, [27.0, 34.0, 55.0]), (41.0, [28.0, 35.0, 57.0])],
        ),
        (
            MONO_FAMILY,
            13.0,
            [(29.0, [19.0, 24.0, 38.0]), (30.0, [20.0, 25.0, 40.0])],
        ),
    ];
    for (family, px, rows) in MEASURED {
        let input = with_ui_font(family, px).input;
        let text_box = input.text_box_height.ok_or("no box")?;
        for state in [WidgetState::NONE, WidgetState::DISABLED] {
            let placeholder = input.placeholder(state);
            let offset = placeholder.centre_baseline.ok_or("no baseline offset")?;
            for (height, baselines) in rows {
                let top = ((height - text_box) / 2.0).ceil();
                let baseline = top + text_box / 2.0 + offset;
                let drawn = [1.0, 1.25, 2.0].map(|scale| (baseline * scale + 0.5).floor());
                assert_eq!(drawn, baselines, "{family} {px} in {height}");
            }
        }
    }
    Ok(())
}

/// The theme with this UI font, of the preset's own metrics where the family is one of its two.
fn with_ui_font(family: &str, px: f32) -> ResolvedTheme {
    let font = OsFont::new(
        Some(Arc::from(family)),
        Some(FontSize::Px(px)),
        None,
        None,
        None,
    );
    let font = if family == MONO_FAMILY {
        font.with_line_metrics(MONO_FACE)
    } else {
        font
    };
    light_with(SystemOverrides {
        ui_font: Some(font),
        ..SystemOverrides::default()
    })
}

/// kde-more.md K1302: the placeholder of a `QPlainTextEdit` stands where its text stands, every line
/// of it: its baseline offset and its line gap are the text's own, at another UI font too, and a
/// single-line field's placeholder states no gap.
#[test]
fn a_text_area_s_placeholder_stands_where_its_text_does() {
    let none = WidgetState::NONE;
    for theme in both_schemes() {
        let placeholder = theme.text_area.placeholder(none);
        assert_eq!(placeholder.centre_baseline, Some(5.046875));
        assert_eq!(placeholder.line_gap, Some(0.0));
        assert_eq!(theme.input.placeholder(none).line_gap, None);
    }
    for (family, px) in [
        (FONT_FAMILY, 12.0),
        (FONT_FAMILY, 16.0),
        (MONO_FAMILY, 13.0),
    ] {
        let theme = with_ui_font(family, px);
        let [placeholder, text] = [
            theme.text_area.placeholder(none),
            theme.text_area.text(none),
        ];
        assert!(text.centre_baseline.is_some(), "{px}");
        assert_eq!(placeholder.centre_baseline, text.centre_baseline, "{px}");
        assert_eq!(placeholder.line_gap, text.line_gap, "{px}");
    }
}

/// The text's box is a single-line field's under kde-breeze alone (K240):
/// the multi-line field and the other presets state none.
#[test]
fn only_the_single_line_field_states_its_text_s_box() {
    for theme in both_schemes() {
        assert_eq!(theme.input.text_box_height, Some(18.0));
        assert_eq!(theme.text_area.text_box_height, None);
    }
    for preset in Preset::ALL {
        if *preset != Preset::KdeBreeze {
            let theme = Theme::preset(*preset).resolve(&ThemeContext::light());
            assert_eq!(theme.input.text_box_height, None, "{preset:?}");
            let baseline = theme.input.placeholder(WidgetState::NONE).centre_baseline;
            // gnome-rows.md GN-91.1, windows-rows.md W-122, macos-rows.md MAC-60.6
            let desktop = !matches!(preset, Preset::Ios13 | Preset::Material3);
            assert_eq!(baseline.is_some(), desktop, "{preset:?}");
            assert_eq!(theme.text_area.text_box_height, None, "{preset:?}");
        }
    }
}

/// kde-more.md K184, the bold metrics (`kde-measure/bold-metrics/out_x1.txt`): the bold face's
/// ascent and descent in 1/64 px are the regular's at every font measured, so the menu's bold
/// section label and the badge's bold label keep their regular font's baseline offset, the bold
/// reading's `(a - d) / 2` at the fonts of design run 5.
#[test]
fn a_bold_label_keeps_the_regular_face_s_baseline_offset() -> TestResult {
    const BOLD: [f32; 8] = [
        4.6484375, 5.046875, 5.4296875, 5.8203125, 6.203125, 6.984375, 7.3671875, 4.5,
    ];
    let rest = WidgetState::NONE;
    for (theme, bold) in run_5_themes().iter().zip(BOLD) {
        let section = &theme.menu.section_label;
        assert_eq!(section.weight, 700);
        assert_eq!(section.centre_baseline, Some(bold));
        assert_eq!(
            section.centre_baseline,
            theme.menu.item_label(rest).centre_baseline
        );
        let badge = theme.badge.label(StatusQuery::default());
        let caption = theme.typography.caption.as_ref().ok_or("no caption")?;
        assert_eq!(badge.weight, 700);
        assert!(badge.centre_baseline.is_some());
        assert_eq!(badge.centre_baseline, caption.centre_baseline);
        let last = theme.breadcrumb.item_label(WidgetState::SELECTED);
        let body = theme.typography.body.centre_baseline;
        assert_eq!(last.weight, BREADCRUMB_LAST_WEIGHT);
        assert!(body.is_some());
        assert_eq!(last.centre_baseline, body);
        assert_eq!(theme.breadcrumb.item_label(rest).centre_baseline, body);
    }
    Ok(())
}

/// Core C8, extras item 1: the breadcrumb's bold last part takes its baseline offset from the bold
/// face the reader read for the UI font, where it differs from the regular face's; a bold face
/// that cannot lay a line is not taken.
#[test]
fn a_bold_breadcrumb_part_is_centred_by_the_bold_face() {
    let regular = FaceLineMetrics::new(1000, 1069, 293);
    let bold = FaceLineMetrics::new(1000, 1150, 250);
    let theme = |bold: FaceLineMetrics| {
        let mut font = OsFont::new(
            Some(Arc::from(FONT_FAMILY)),
            Some(FontSize::Px(13.0)),
            None,
            None,
            None,
        )
        .with_line_metrics(regular.clone());
        font.bold_line_metrics = Some(bold);
        light_with(SystemOverrides {
            ui_font: Some(font),
            ..SystemOverrides::default()
        })
    };
    let resolved = theme(bold.clone());
    let last = resolved.breadcrumb.item_label(WidgetState::SELECTED);
    let rest = resolved.breadcrumb.item_label(WidgetState::NONE);
    let offset = |metrics: &FaceLineMetrics| Some(centre_baseline_px(&face(metrics), 13.0));
    assert_eq!(last.centre_baseline, offset(&bold));
    assert_eq!(rest.centre_baseline, offset(&regular));
    assert_ne!(last.centre_baseline, rest.centre_baseline);
    let unusable = theme(FaceLineMetrics::new(0, 1150, 250));
    assert_eq!(
        unusable
            .breadcrumb
            .item_label(WidgetState::SELECTED)
            .centre_baseline,
        offset(&regular)
    );
}

/// Core C8, extras item 3: the badge's bold label, in the caption's size of the UI font, and the
/// menu's bold section label take their baseline offset and their line from the UI font's bold
/// face where it differs from the regular face's; a menu font that names a family, from that
/// font's own bold face.
#[test]
fn the_badge_and_the_menu_section_are_centred_by_the_bold_face() -> TestResult {
    let regular = FaceLineMetrics::new(1000, 1069, 293);
    let bold = FaceLineMetrics::new(1000, 1150, 350);
    let menu_bold = FaceLineMetrics::new(1000, 1200, 200);
    let ui_font = || {
        let mut font = OsFont::new(
            Some(Arc::from(FONT_FAMILY)),
            Some(FontSize::Px(13.0)),
            None,
            None,
            None,
        )
        .with_line_metrics(regular.clone());
        font.bold_line_metrics = Some(bold.clone());
        font
    };
    let offset = |metrics: &FaceLineMetrics, px: f32| Some(centre_baseline_px(&face(metrics), px));
    let height = |metrics: &FaceLineMetrics, px: f32| font_height_px(&face(metrics), px);
    let theme = light_with(SystemOverrides {
        ui_font: Some(ui_font()),
        ..SystemOverrides::default()
    });
    let caption = theme.typography.caption.as_ref().ok_or("no caption")?;
    let badge = theme.badge.label(StatusQuery::default());
    assert_eq!(badge.centre_baseline, offset(&bold, caption.size_px));
    assert_ne!(badge.centre_baseline, caption.centre_baseline);
    // Core C8c minor 4: the badge's line is the bold face's text line too, the menu section's
    // the bold face's font height.
    assert_eq!(
        badge.line_height,
        text_line_px(&face(&bold), caption.size_px)
    );
    assert_ne!(badge.line_height, caption.line_height);
    let section = &theme.menu.section_label;
    assert_eq!(section.centre_baseline, offset(&bold, section.size_px));
    assert_eq!(section.line_height, height(&bold, section.size_px));
    assert_ne!(section.line_height, height(&regular, section.size_px));
    assert_ne!(
        section.centre_baseline,
        theme.menu.item_label(WidgetState::NONE).centre_baseline
    );
    let mut menu_font = OsFont::new(
        Some(Arc::from(FONT_FAMILY)),
        Some(FontSize::Px(15.0)),
        None,
        None,
        None,
    )
    .with_line_metrics(regular.clone());
    menu_font.bold_line_metrics = Some(menu_bold.clone());
    let theme = light_with(SystemOverrides {
        ui_font: Some(ui_font()),
        menu_font: Some(menu_font),
        ..SystemOverrides::default()
    });
    let section = &theme.menu.section_label;
    assert_eq!(section.size_px, 15.0);
    assert_eq!(section.centre_baseline, offset(&menu_bold, 15.0));
    assert_eq!(section.line_height, height(&menu_bold, 15.0));
    Ok(())
}

/// kde-more.md K188: every text style of the typography and every widget text part that states a
/// line states the baseline offset of its face, in both schemes and at text scale 2; a prop of the
/// face or the size clears it, a colour keeps it.
#[cfg(feature = "serde")]
#[test]
fn every_text_part_with_a_line_states_its_baseline_offset() -> TestResult {
    fn walk(value: &serde_json::Value, path: &str, found: &mut usize) -> Result<(), String> {
        match value {
            serde_json::Value::Object(map) => {
                if map.contains_key("line_height") && map.contains_key("size_px") {
                    map.get("centre_baseline")
                        .and_then(serde_json::Value::as_f64)
                        .filter(|offset| *offset > 0.0)
                        .ok_or_else(|| format!("{path}: no baseline offset"))?;
                    *found += 1;
                }
                map.iter()
                    .try_for_each(|(key, v)| walk(v, &format!("{path}.{key}"), found))
            }
            serde_json::Value::Array(items) => items
                .iter()
                .enumerate()
                .try_for_each(|(i, v)| walk(v, &format!("{path}[{i}]"), found)),
            _ => Ok(()),
        }
    }
    let scaled =
        Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light().with_text_scale(2.0));
    for theme in both_schemes().iter().chain([&scaled]) {
        let mut found = 0;
        walk(&serde_json::to_value(theme)?, "", &mut found)?;
        assert!(found > 20, "only {found} text styles");
    }
    let label = both_schemes()[0]
        .button
        .label(ButtonQuery::new(WidgetState::NONE));
    let offset = label.centre_baseline;
    assert!(offset.is_some());
    assert_eq!(label.line_gap, Some(0.0));
    for (prop, kept) in [
        (TextProp::Color(Color::new(0.0, 1.0, 0.0, 1.0)), true),
        (TextProp::LineHeight(30.0), true),
        (TextProp::Family(Arc::from("Inter")), false),
        (TextProp::SizePx(20.0), false),
        (TextProp::Weight(700), false),
        (TextProp::Style(FontStyle::Italic), false),
        (TextProp::Width(crate::style::FontWidth::new(3)), false),
    ] {
        let mut text = label.clone();
        text.apply(&prop);
        assert_eq!(text.centre_baseline, offset.filter(|_| kept), "{prop:?}");
        assert_eq!(text.line_gap, label.line_gap.filter(|_| kept), "{prop:?}");
    }
    Ok(())
}

/// S §2: a part's box is computed with its resting, framed stroke; a state's
/// own outline or a flat look never changes its size. Qt's sizes take no
/// state: a flat `QPushButton` is 34 as a framed one (design run 5).
#[test]
fn a_state_s_outline_or_a_flat_look_never_changes_a_box_s_size() {
    let size = |part: &PartStyle| (part.padding, part.margin, part.min_size, part.max_size);
    for theme in both_schemes() {
        let rest = WidgetState::NONE;
        let item = theme.menu.item(rest);
        assert_eq!(size(&theme.menu.item(WidgetState::HOVER)), size(&item));
        let tab = theme.tab.tab(rest);
        assert_eq!(size(&theme.tab.tab(WidgetState::SELECTED)), size(&tab));
        let framed = theme.button.body(ButtonQuery::new(rest));
        for state in [rest, WidgetState::HOVER] {
            let flat = theme.button.body(ButtonQuery::flat().state(state));
            assert_eq!(size(&flat), size(&framed), "{state:?}");
        }
    }
}

/// kde-more.md K257 (measured): a text-only tab is max(80, W + 16) wide, W its
/// label's natural width (`fonts::qt_natural_width`), the same at scales 1,
/// 1.25 and 2; the tab states it by its least width and its room of 8 a side,
/// the selected tab's line 1.001 and the padding 6.999, no line at rest. The measured
/// labels, Noto Sans Regular: "First" at 7, 10
/// and 14 pt, "Second" at 7, 10 and 14 pt (82 wide: W 66), "tOsmK oqL19l;
/// 7FEiKő" at 7, 10 and 14 pt.
#[test]
fn a_text_only_tab_is_its_label_s_natural_width_and_padding_or_80() -> TestResult {
    let measured = [
        (20.0, 80.0),
        (27.0, 80.0),
        (39.0, 80.0),
        (31.0, 80.0),
        (45.0, 80.0),
        (66.0, 82.0),
        (92.0, 108.0),
        (133.0, 149.0),
        (195.0, 211.0),
    ];
    for theme in both_schemes() {
        let tab = theme.tab.tab(WidgetState::NONE);
        let room = tab_room(&theme, WidgetState::NONE)?;
        assert_eq!(tab.stroke, Stroke::None);
        assert_eq!(
            (tab.padding.left, tab.padding.right),
            (8.0 - 1.001, 8.0 - 1.001)
        );
        assert_eq!((room.left, room.right), (8.0, 8.0));
        let least = tab.min_size[0].ok_or("a tab states no least width")?;
        for (label, width) in measured {
            let content = label + room.left + room.right;
            assert_eq!(content.max(least), width, "W {label}");
        }
    }
    Ok(())
}

/// kde-more.md K258 (measured): a text-only auto-raised tool button is
/// W + 2s + 12 wide, W its label's natural width and s the space's advance rounded
/// (`fonts::qt_space_advance`), the same at scales 1, 1.25 and 2; the toolbar
/// button states it by two spaces of room and 6 a side round its content (the
/// margin 1, the resting line 1, the padding 4). The measured labels as the
/// tab's above, with s 2 at 7 pt, 3 at 10 pt, 5 at 14 pt.
#[test]
fn a_text_only_toolbar_button_is_its_label_two_spaces_and_6_a_side() -> TestResult {
    let measured = [
        (20.0, 2.0, 36.0),
        (27.0, 3.0, 45.0),
        (39.0, 5.0, 61.0),
        (31.0, 2.0, 47.0),
        (45.0, 3.0, 63.0),
        (66.0, 5.0, 88.0),
        (92.0, 2.0, 108.0),
        (133.0, 3.0, 151.0),
        (195.0, 5.0, 217.0),
    ];
    for theme in both_schemes() {
        let spaces = theme.toolbar.button_label_spaces.ok_or("no room")?;
        assert_eq!(spaces, 2.0);
        let button = theme.toolbar.button(WidgetState::NONE);
        let Stroke::Uniform { width: line, .. } = button.stroke else {
            return Err(format!("no uniform resting line: {:?}", button.stroke).into());
        };
        let side = |left: bool| {
            let pick = |edges: Edges| if left { edges.left } else { edges.right };
            pick(button.margin) + line + pick(button.padding)
        };
        assert_eq!((side(true), side(false)), (6.0, 6.0));
        for (label, space, width) in measured {
            let content = label + spaces * space;
            assert_eq!(content + side(true) + side(false), width, "W {label}");
        }
    }
    Ok(())
}

/// kde-more.md K173, K174: every text part of every widget that states a
/// size states a line height, a whole number of logical pixels, in both
/// schemes and at text scale 2.
#[cfg(feature = "serde")]
#[test]
fn every_text_part_states_a_whole_line_height() -> TestResult {
    fn walk(value: &serde_json::Value, path: &str, found: &mut usize) -> Result<(), String> {
        match value {
            serde_json::Value::Object(map) => {
                if map.contains_key("size_px") {
                    let line = map
                        .get("line_height")
                        .and_then(serde_json::Value::as_f64)
                        .ok_or_else(|| format!("{path}: no line height"))?;
                    if line.fract() != 0.0 || line <= 0.0 {
                        return Err(format!("{path}: line height {line}"));
                    }
                    *found += 1;
                }
                map.iter()
                    .try_for_each(|(key, v)| walk(v, &format!("{path}.{key}"), found))
            }
            serde_json::Value::Array(items) => items
                .iter()
                .enumerate()
                .try_for_each(|(i, v)| walk(v, &format!("{path}[{i}]"), found)),
            _ => Ok(()),
        }
    }
    for ctx in [
        ThemeContext::light(),
        ThemeContext::dark(),
        ThemeContext::light().with_text_scale(TEXT_SCALE_TWO),
    ] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let mut found = 0;
        walk(&serde_json::to_value(&theme)?, "theme", &mut found)?;
        // The five text styles and the widgets' text parts.
        assert!(found > 5, "{found}");
    }
    Ok(())
}

/// KDE has one icon theme setting, which holds in both schemes with its sizes (backlog 1671;
/// S §3.3): a theme read in the other scheme keeps the user's icon theme.
#[test]
fn the_icon_theme_holds_with_its_sizes_where_the_system_was_in_the_other_scheme() {
    let sizes = IconSizes::new(Some(24.0), None, Some(64.0), None, None);
    let system = |scheme| SystemOverrides {
        scheme: Some(scheme),
        icon_theme: Some(Arc::from("Papirus")),
        icon_sizes: Some(sizes),
        ..SystemOverrides::default()
    };
    let same = light_with(system(Scheme::Light));
    assert_eq!(same.icons.theme.as_deref(), Some("Papirus"));
    assert_eq!(same.icons.sizes.toolbar, Some(24.0));
    assert_eq!(same.icons.sizes.small, Some(ICON_SMALL));
    assert_eq!(same.icons.sizes.large, Some(64.0));
    let other = light_with(system(Scheme::Dark));
    assert_eq!(other.icons, same.icons);
}

/// A push button's and a combo box's focus band is the theme's ring with its inner edge on the
/// visible box, offset 0, rounded by `Frame_FrameRadius` 5, the outer edge concentric: both are
/// in `drawFocusFrame`'s branch that insets the widget's rectangle by 1, the box 1 inside the
/// widget (kde-more.md K139; breezestyle.cpp `Style::drawFocusFrame`,
/// `drawComboBoxComplexControl`, breezemetrics.h at breeze v6.8.4).
#[test]
fn a_push_button_s_focus_band_has_corners_of_5() {
    for theme in both_schemes() {
        for state in [WidgetState::NONE, WidgetState::FOCUS_VISIBLE] {
            let body = theme.button.body(ButtonQuery::new(state));
            let field = theme.combo_box.field(state);
            for (part, focus) in [
                ("button.body", body.focus),
                ("combo_box.field", field.focus),
            ] {
                let focus = focus.as_deref().ok_or("no focus").map_err(|e| e.to_owned());
                assert_eq!(
                    focus.map(|f| (f.corners, f.offset, f.stroke.clone(), f.trigger)),
                    Ok((
                        Some(Corners::uniform(5.0)),
                        0.0,
                        theme.focus_ring.stroke.clone(),
                        theme.focus_ring.trigger,
                    )),
                    "{part} {state:?}"
                );
            }
        }
    }
}

/// A push button's icon is the small icon size, the system's where it states one
/// (kstyle.cpp `KStyle::pixelMetric` `PM_ButtonIconSize` at frameworkintegration v6.33.0).
#[test]
fn a_push_button_s_icon_is_the_small_icon_size() {
    for theme in both_schemes() {
        let icon = theme.button.icon(ButtonQuery::new(WidgetState::NONE));
        assert_eq!(icon.size, ICON_SMALL);
        assert_eq!(Some(icon.size), theme.icons.sizes.small);
    }
    let theme = light_with(SystemOverrides {
        scheme: Some(Scheme::Light),
        icon_theme: Some(Arc::from("Papirus")),
        icon_sizes: Some(IconSizes::new(None, Some(22.0), None, None, None)),
        ..SystemOverrides::default()
    });
    assert_eq!(
        theme.button.icon(ButtonQuery::new(WidgetState::NONE)).size,
        22.0
    );
}

#[test]
fn a_caret_without_blink_keeps_the_preset_s_visible_half() {
    let theme = light_with(SystemOverrides {
        caret_blink_off_ms: Some(0),
        double_click_ms: Some(400),
        cursor_theme: Some(Arc::from("breeze_cursors")),
        cursor_size_px: Some(24.0),
        ..SystemOverrides::default()
    });
    assert_eq!(theme.caret.blink_on_ms, Some(CARET_BLINK_ON_MS));
    assert_eq!(theme.caret.blink_off_ms, Some(0));
    assert_eq!(theme.timings.double_click_ms, Some(400));
    assert_eq!(theme.layout.cursor_theme.as_deref(), Some("breeze_cursors"));
    assert_eq!(theme.layout.cursor_size_px, Some(24.0));
}

/// The resolved `kde-breeze` of both schemes, from its constants.
fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
        .map(|ctx| Theme::preset(Preset::KdeBreeze).resolve(&ctx))
}

/// A popover is rounded as qqc2-desktop-style's Popup rounds it,
/// `Kirigami.Units.cornerRadius` (5).
#[test]
fn a_popover_is_rounded_by_the_popup_s_radius() {
    for theme in both_schemes() {
        assert_eq!(theme.popover.panel.corners, Corners::uniform(5.0));
    }
}

#[test]
fn a_primary_button_keeps_the_accent_fill_when_pressed_checked_or_default() {
    for theme in both_schemes() {
        for state in [
            WidgetState::PRESSED,
            WidgetState::CHECKED,
            WidgetState::DEFAULT,
        ] {
            let query = ButtonQuery::primary().state(state);
            assert_eq!(
                theme.button.body(query).fill,
                Paint::Solid(theme.colors.accent.fill),
                "{:?} {state:?}",
                theme.context.scheme
            );
            assert_eq!(
                theme.button.label(query).color,
                theme.colors.accent.foreground,
                "{:?} {state:?}",
                theme.context.scheme
            );
            // A button of the default variant keeps its own fill in that state.
            assert_ne!(
                theme.button.body(ButtonQuery::new(state)).fill,
                Paint::Solid(theme.colors.accent.fill),
                "{:?} {state:?}",
                theme.context.scheme
            );
        }
        // Disabled, the primary button takes the disabled fill.
        let disabled = ButtonQuery::primary().state(WidgetState::DISABLED);
        assert_eq!(
            theme.button.body(disabled).fill,
            theme
                .button
                .body(ButtonQuery::new(WidgetState::DISABLED))
                .fill
        );
    }
}

#[test]
fn a_selected_row_has_no_hover_outline() {
    for theme in both_schemes() {
        let hover = theme.list.highlight(ListQuery::new(WidgetState::HOVER));
        let rest = theme.list.highlight(ListQuery::new(WidgetState::NONE));
        assert_ne!(hover.stroke, rest.stroke, "{:?}", theme.context.scheme);
        let selected = WidgetState::SELECTED;
        let hovered_selected = theme
            .list
            .highlight(ListQuery::new(selected.union(WidgetState::HOVER)));
        // kde.md D38: a selected row's outline is its own fill's colour, hovered or not.
        for row in [
            &hovered_selected,
            &theme.list.highlight(ListQuery::new(selected)),
        ] {
            assert_eq!(
                outline_color(&row.stroke).map(Paint::Solid),
                Some(row.fill.clone()),
                "{:?}",
                theme.context.scheme
            );
        }
        assert_eq!(
            hovered_selected.fill,
            Paint::Solid(lighter(
                theme.colors.selection.background,
                LIST_SELECTED_HOVER_LIGHTER
            ))
        );
    }
}

#[test]
fn pressed_darkens_only_an_indicator_s_fill_and_changes_nothing_on_a_row() {
    let pressed_hover = WidgetState::PRESSED.union(WidgetState::HOVER);
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        // kde-more.md K165 (measured): checked or partial, pressed changes only the fill, Button
        // `darker(110)` under the Highlight at Blend_Value 0.3, the frame staying the hovered one.
        let checked_pressed = match scheme {
            Scheme::Light => Color::from_srgb8(0xb2, 0xd4, 0xe6, 0xff),
            Scheme::Dark => Color::from_srgb8(0x2c, 0x50, 0x65, 0xff),
        };
        let checked_hover = StyleQuery::<()>::new(WidgetState::HOVER | WidgetState::CHECKED);
        let mut pressed = theme
            .radio
            .indicator(StyleQuery::<()>::new(pressed_hover | WidgetState::CHECKED));
        assert_eq!(pressed.fill, Paint::Solid(checked_pressed), "{scheme:?}");
        pressed.fill = theme.radio.indicator(checked_hover).fill;
        assert_eq!(pressed, theme.radio.indicator(checked_hover), "{scheme:?}");
        for on in [WidgetState::CHECKED, WidgetState::INDETERMINATE] {
            let on_hover = StyleQuery::<()>::new(WidgetState::HOVER | on);
            let mut pressed = theme
                .checkbox
                .indicator(StyleQuery::<()>::new(pressed_hover | on));
            assert_eq!(
                pressed.fill,
                Paint::Solid(checked_pressed),
                "{scheme:?} {on:?}"
            );
            pressed.fill = theme.checkbox.indicator(on_hover).fill;
            assert_eq!(
                pressed,
                theme.checkbox.indicator(on_hover),
                "{scheme:?} {on:?}"
            );
        }
        // Unchecked, the check box and the radio button alike, only the fill, Button
        // `darker(110)`, and pressed without the pointer over it (a key press) the resting
        // frame: the hover pen comes with `mouseOver` alone (kde-more.md K165, K166, measured,
        // c7-open Q10; breezehelper.cpp `renderCheckBoxBackground`, `renderRadioButtonBackground`,
        // `renderCheckBox`, `renderRadioButton` at breeze v6.8.4).
        let darker = match scheme {
            Scheme::Light => Color::from_srgb8(0xe5, 0xe5, 0xe5, 0xff),
            Scheme::Dark => Color::from_srgb8(0x25, 0x28, 0x2c, 0xff),
        };
        for (name, hover, pressed, pressed_alone) in [
            (
                "checkbox",
                theme.checkbox.indicator(WidgetState::HOVER),
                theme.checkbox.indicator(pressed_hover),
                theme.checkbox.indicator(WidgetState::PRESSED),
            ),
            (
                "radio",
                theme.radio.indicator(WidgetState::HOVER),
                theme.radio.indicator(pressed_hover),
                theme.radio.indicator(WidgetState::PRESSED),
            ),
        ] {
            let mut pressed = pressed;
            assert_eq!(pressed.fill, Paint::Solid(darker), "{scheme:?} {name}");
            pressed.fill = hover.fill.clone();
            assert_eq!(pressed, hover, "{scheme:?} {name}");
            assert_eq!(
                pressed_alone.fill,
                Paint::Solid(darker),
                "{scheme:?} {name}"
            );
            let resting = match name {
                "radio" => theme.radio.indicator(WidgetState::NONE),
                _ => theme.checkbox.indicator(WidgetState::NONE),
            };
            assert_eq!(pressed_alone.stroke, resting.stroke, "{scheme:?} {name}");
            assert_ne!(
                outline_color(&pressed_alone.stroke),
                Some(hex(0x3daee9)),
                "{scheme:?} {name}"
            );
        }
        for alternate in [false, true] {
            assert_eq!(
                theme
                    .list
                    .highlight(ListQuery::new(pressed_hover).alternate(alternate)),
                theme
                    .list
                    .highlight(ListQuery::new(WidgetState::HOVER).alternate(alternate)),
                "{scheme:?} alternate {alternate}"
            );
        }
        // Parts with a pressed rule keep pressed over hover.
        assert_eq!(
            theme.list.header(ListQuery::new(pressed_hover)),
            theme.list.header(ListQuery::new(WidgetState::PRESSED))
        );
        assert_eq!(
            theme.scrollbar.thumb(pressed_hover),
            theme.scrollbar.thumb(WidgetState::PRESSED)
        );
    }
}

/// A checked toolbar button keeps its fill under the pointer and takes the hover outline; pressed,
/// it takes the pressed fill and outline, as Breeze's flat button tests `down` before `checked`
/// (breezehelper.cpp `Helper::renderButtonFrame` at breeze v6.8.4).
#[test]
fn a_checked_toolbar_button_keeps_its_fill_and_takes_the_hover_outline() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let checked = theme.toolbar.button(WidgetState::CHECKED);
        let hover = theme.toolbar.button(WidgetState::HOVER);
        let pressed = theme.toolbar.button(WidgetState::PRESSED);
        assert_ne!(checked.stroke, hover.stroke, "{scheme:?}");
        assert_ne!(checked.fill, pressed.fill, "{scheme:?}");
        let hovered_checked = theme
            .toolbar
            .button(WidgetState::HOVER | WidgetState::CHECKED);
        assert_eq!(hovered_checked.fill, checked.fill, "{scheme:?}");
        assert_eq!(hovered_checked.stroke, hover.stroke, "{scheme:?}");
        for state in [
            WidgetState::PRESSED | WidgetState::CHECKED,
            WidgetState::PRESSED | WidgetState::CHECKED | WidgetState::HOVER,
        ] {
            let both = theme.toolbar.button(state);
            assert_eq!(both.fill, pressed.fill, "{scheme:?} {state:?}");
            assert_eq!(both.stroke, pressed.stroke, "{scheme:?} {state:?}");
        }
        let pressed_hover = WidgetState::PRESSED.union(WidgetState::HOVER);
        assert_eq!(
            theme.toolbar.button(pressed_hover),
            theme.toolbar.button(WidgetState::PRESSED),
            "{scheme:?}"
        );
    }
}

/// A toolbar button is rounded as Breeze rounds a tool button's frame, the
/// push button's (the path radius 4.5 and its inset 0.5015, probe FP), in
/// every state.
#[test]
fn a_toolbar_button_is_rounded_as_the_push_button_s_frame() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
            WidgetState::DISABLED,
        ] {
            assert_eq!(
                theme.toolbar.button(state).corners,
                Corners::uniform(4.5 + 0.5015),
                "{scheme:?} {state:?}"
            );
            assert_eq!(
                theme.toolbar.button(state).corners,
                theme.button.body(ButtonQuery::new(state)).corners,
                "{scheme:?} {state:?}"
            );
        }
    }
}

/// kde-more.md K149: a toolbar button's widget box is 34 square round a 22 px icon, its visible
/// box 1 inside it, its 1.001 px line there whether drawn or not (at rest unseen), its icon
/// 3.999 inside the line (`ToolButton_MarginWidth` 6 less the `shadowedRect` inset and the line;
/// measured 2026-12-15; the pen recorded by probe FP).
#[test]
fn a_toolbar_button_is_34_round_a_22_px_icon_its_box_1_inside() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::CHECKED,
            WidgetState::DISABLED,
        ] {
            let button = theme.toolbar.button(state);
            assert_eq!(button.margin, Edges::all(1.0), "{scheme:?} {state:?}");
            assert_eq!(
                button.padding,
                Edges::all(button.padding.left),
                "{scheme:?} {state:?}"
            );
            assert!(about(button.padding.left, 3.999), "{scheme:?} {state:?}");
            let icon = theme.toolbar.button_icon(state).size;
            assert_eq!(icon, 22.0, "{scheme:?} {state:?}");
            let line = match button.stroke.prevailing() {
                Stroke::Uniform { width, .. } => width,
                _ => 0.0,
            };
            let across = button.margin.left
                + line
                + button.padding.left
                + icon
                + button.padding.right
                + line
                + button.margin.right;
            assert!(about(across, 34.0), "{scheme:?} {state:?}: {across}");
        }
        let hovered = theme.toolbar.button(WidgetState::HOVER);
        assert_eq!(
            hovered.stroke.prevailing(),
            pen_line(1.001, theme.colors.selection.background).prevailing(),
            "{scheme:?}"
        );
        let rest = theme.toolbar.button(WidgetState::NONE);
        assert_eq!(
            rest.stroke.prevailing(),
            pen_line(1.001, theme.colors.selection.background.with_alpha(0.0)).prevailing(),
            "{scheme:?}"
        );
    }
}

/// The tool bar is square: Breeze draws no frame round it
/// (platform-facts.md (§2.13), `border.corner_radius` none).
#[test]
fn the_toolbar_is_square() {
    for theme in both_schemes() {
        let bar = theme.toolbar.bar(WidgetState::NONE);
        assert!(
            bar.stated.contains(PartStated::CORNERS),
            "{:?}",
            theme.context.scheme
        );
        assert_eq!(bar.corners, Corners::NONE, "{:?}", theme.context.scheme);
    }
}

#[test]
fn asked_about_disabled_the_disabled_checked_indicators_state_their_frame() {
    let disabled = WidgetState::DISABLED;
    let disabled_checked = StyleQuery::<()>::new(disabled | WidgetState::CHECKED);
    let asking = disabled_checked.asking(disabled);
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let c = match scheme {
            Scheme::Light => LIGHT,
            Scheme::Dark => DARK,
        };
        // The switch's track: the `DISABLED | CHECKED` rule requires `DISABLED`, so its outline
        // is the theme's for that state.
        let track = theme.switch.track(asking);
        assert_eq!(
            outline_color(&track.stroke),
            Some(c.disabled_highlight),
            "{scheme:?}"
        );
        assert!(track.from_state.contains(PartStated::STROKE), "{scheme:?}");
        assert_eq!(track, theme.switch.track(disabled_checked), "{scheme:?}");
        // The switch's thumb: the `DISABLED` rule, after the `CHECKED` one, states its fill and
        // the Disabled group's outline (kde.md D40), so asked about it both are the theme's for
        // that state.
        let thumb = theme.switch.thumb(asking);
        assert!(thumb.from_state.contains(PartStated::STROKE), "{scheme:?}");
        assert!(thumb.from_state.contains(PartStated::FILL), "{scheme:?}");
        assert_eq!(
            outline_color(&thumb.stroke),
            Some(c.switch_disabled_frame),
            "{scheme:?}"
        );
        // The disabled indicators, asked with the flag alone: the `DISABLED` rule states the fill
        // and the Disabled group's frame (kde.md B14).
        for (part, alone) in [
            ("checkbox", theme.checkbox.indicator(disabled)),
            ("radio", theme.radio.indicator(disabled)),
        ] {
            assert!(
                alone.from_state.contains(PartStated::STROKE),
                "{scheme:?} {part}"
            );
            assert_eq!(
                outline_color(&alone.stroke),
                Some(c.disabled_frame),
                "{scheme:?} {part}"
            );
            assert!(
                alone.from_state.contains(PartStated::FILL),
                "{scheme:?} {part}"
            );
        }
        // The checked and the mixed indicators: each `DISABLED | on` rule requires `DISABLED`,
        // so their frame is the theme's for that state.
        for (part, at) in [
            ("checkbox", WidgetState::CHECKED),
            ("checkbox", WidgetState::INDETERMINATE),
            ("radio", WidgetState::CHECKED),
        ] {
            let shown = StyleQuery::<()>::new(disabled | at);
            let asked = shown.asking(disabled);
            let (unasked, indicator) = match part {
                "radio" => (theme.radio.indicator(shown), theme.radio.indicator(asked)),
                _ => (
                    theme.checkbox.indicator(shown),
                    theme.checkbox.indicator(asked),
                ),
            };
            assert!(
                indicator.from_state.contains(PartStated::STROKE),
                "{scheme:?} {part} {at:?}"
            );
            assert_eq!(
                outline_color(&indicator.stroke),
                Some(c.disabled_highlight),
                "{scheme:?} {part} {at:?}"
            );
            assert_eq!(indicator.stroke, unasked.stroke, "{scheme:?} {part} {at:?}");
            assert_eq!(indicator.fill, unasked.fill, "{scheme:?} {part} {at:?}");
            assert_eq!(indicator.stated, unasked.stated, "{scheme:?} {part} {at:?}");
        }
        assert_eq!(
            theme.checkbox.indicator(disabled).from_state,
            theme
                .checkbox
                .indicator(StyleQuery::<()>::new(disabled).asking(disabled))
                .from_state,
            "{scheme:?}"
        );
    }
}

/// kde-more.md K167 (measured 2026-12-15, KPageView's page list): a side bar's rows are a framed
/// list's, drawn by the same `drawPanelItemViewItemPrimitive`: in every state the item's fill,
/// line and transition are `list.highlight`'s, so a hovered one without the focus is the list's
/// #ecf5fb / #16232b in a line #cce5f7 / #1a3a4b (tested on the list); without the focus the
/// selected row is the Inactive Highlight #c2e0f5 / #1b4155 lettered in the view's text #232629 /
/// #fcfcfc; a hovered selected item is lighter (L3), its label the selected one's.
#[test]
fn a_sidebar_item_draws_as_a_list_row() {
    for (theme, (selected_unfocused, text)) in both_schemes()
        .iter()
        .zip([(0xc2e0f5, 0x232629), (0x1b4155, 0xfcfcfc)])
    {
        let scheme = theme.context.scheme;
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
            WidgetState::SELECTED | WidgetState::HOVER,
            WidgetState::UNFOCUSED_VIEW,
            WidgetState::UNFOCUSED_VIEW | WidgetState::HOVER,
            WidgetState::UNFOCUSED_VIEW | WidgetState::SELECTED,
            WidgetState::UNFOCUSED_VIEW | WidgetState::SELECTED | WidgetState::HOVER,
        ] {
            let item = theme.sidebar.item(state);
            let row = theme.list.highlight(ListQuery::new(state));
            assert_eq!(item.fill, row.fill, "{scheme:?} {state:?}");
            assert_eq!(item.stroke, row.stroke, "{scheme:?} {state:?}");
            assert_eq!(item.transition, row.transition, "{scheme:?} {state:?}");
        }
        let unfocused = WidgetState::UNFOCUSED_VIEW;
        let item = |state| theme.sidebar.item(state);
        assert_eq!(
            solid(&item(unfocused | WidgetState::SELECTED).fill).map(Color::to_srgb8),
            Some(hex(selected_unfocused).to_srgb8()),
            "{scheme:?}"
        );
        assert_eq!(
            theme
                .sidebar
                .item_label(unfocused | WidgetState::SELECTED)
                .color
                .to_srgb8(),
            hex(text).to_srgb8(),
            "{scheme:?}"
        );
        let selected = WidgetState::SELECTED;
        let hovered_selected = selected.union(WidgetState::HOVER);
        assert_ne!(
            item(hovered_selected).fill,
            item(selected).fill,
            "{scheme:?}"
        );
        assert_eq!(
            theme.sidebar.item_label(hovered_selected),
            theme.sidebar.item_label(selected),
            "{scheme:?}"
        );
    }
}

/// kde-more.md K167 (measured 2026-12-15, KPageView's page list in its `FlatList` face, a row
/// (0, 0, 299, 26)): the fill 1 inside the row, (1, 1) to (297, 24), corners 5 (B11); the content
/// 3 / 6 from the row's edge, so the item's padding 2 / 5 inside its margin 1; the icon 16, x 5
/// to 20, 4 from the item's box; the text from x 28, 7 after the icon; rows of 26 with the icon,
/// 2 more than a text-only row's 24, edge to edge. The line is one edge in the frame's colour,
/// `list.container`'s, the same with the focus (S2 corrected), the leading one from right to left.
#[test]
fn a_sidebar_row_stands_where_the_page_list_draws_it() -> TestResult {
    const ROW: [f32; 2] = [299.0, 26.0];
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let sidebar = &theme.sidebar;
        let item = sidebar.item(WidgetState::NONE);
        assert_eq!(item.margin, Edges::all(1.0), "{scheme:?}");
        assert_eq!(item.padding, Edges::symmetric(2.0, 5.0), "{scheme:?}");
        // probe FP: the path radius 4.5, 0.5005 inside the outline
        assert_eq!(item.corners, Corners::uniform(4.5 + 0.5005), "{scheme:?}");
        let fill = (
            item.margin.left,
            item.margin.top,
            ROW[0] - 1.0 - item.margin.right,
            ROW[1] - 1.0 - item.margin.bottom,
        );
        assert_eq!(fill, (1.0, 1.0, 297.0, 24.0), "{scheme:?}");
        let icon = sidebar.item_icon(WidgetState::NONE).size;
        assert_eq!(icon, 16.0, "{scheme:?}");
        let inset = sidebar.icon_inset.ok_or("no icon inset")?;
        let gap = sidebar.icon_text_gap.ok_or("no icon text gap")?;
        let room = sidebar.icon_room.ok_or("no icon room")?;
        let icon_x = item.margin.left + inset;
        assert_eq!((icon_x, icon_x + icon - 1.0), (5.0, 20.0), "{scheme:?}");
        assert_eq!(icon_x + icon + gap, 28.0, "{scheme:?}");
        let text_line = sidebar.item_label(WidgetState::NONE).line_height;
        let height = text_line.max(icon)
            + room
            + item.margin.top
            + item.padding.top
            + item.padding.bottom
            + item.margin.bottom;
        assert_eq!(height, ROW[1], "{scheme:?}");
        assert_eq!(sidebar.item_gap, Some(0.0), "{scheme:?}");
        let rest = sidebar.container(WidgetState::NONE);
        for state in [
            WidgetState::FOCUSED,
            WidgetState::FOCUS_WITHIN,
            WidgetState::HOVER,
        ] {
            assert_eq!(sidebar.container(state).stroke, rest.stroke, "{scheme:?}");
        }
        let frame = line8(&theme.list.container(ListQuery::default()).stroke);
        let line = sides(&rest.stroke).ok_or("the side bar's line is not one side")?;
        assert_eq!(line.left, StrokeSide::default(), "{scheme:?}");
        let color = match line.right.paint {
            Paint::Solid(color) => Some(color.to_srgb8()),
            _ => None,
        };
        assert_eq!(
            color.map(|color| (line.right.width, color)),
            frame,
            "{scheme:?}"
        );
    }
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let stroke = rtl.sidebar.container(WidgetState::NONE).stroke;
    let line = sides(&stroke).ok_or("the side bar's line is not one side")?;
    assert_eq!(line.right, StrokeSide::default());
    assert_ne!(line.left, StrokeSide::default());
    Ok(())
}

/// The sides of a stroke drawn per side.
fn sides(stroke: &Stroke) -> Option<&crate::geometry::ComplexStroke> {
    match stroke {
        Stroke::Complex(sides) => Some(sides),
        _ => None,
    }
}

/// kde-more.md K164, K168 (`kde-measure/design-run-3/`: 96 readings of 96): a focused selected
/// tab draws no ring but a 1 px line in the View set's DecorationFocus, 2 below its label's box,
/// for the keyboard's focus alone (`Qt::TabFocus`); under a scheme whose focus colour differs
/// from Highlight it follows DecorationFocus (`focusColor`, `_viewFocusBrush`).
#[test]
fn a_focused_tab_draws_a_line_under_its_label() -> TestResult {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let tab = theme
            .tab
            .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE);
        assert!(tab.stated.contains(PartStated::FOCUS), "{scheme:?}");
        let focus = tab.focus.ok_or("a focused tab states no line")?;
        assert_eq!(focus.kind, FocusKind::Underline, "{scheme:?}");
        assert_eq!(
            focus.stroke,
            Stroke::uniform(1.0, srgb8(0x3dae_e9ff)),
            "{scheme:?}"
        );
        assert_eq!(focus.inner_stroke, Stroke::None, "{scheme:?}");
        assert_eq!(focus.offset, 2.0, "{scheme:?}");
        assert_eq!(focus.corners, None, "{scheme:?}");
        // K1009 (probe Q45): for every focus, the window made active again included
        assert_eq!(focus.trigger, Some(FocusTrigger::Always), "{scheme:?}");
    }
    let theme = light_with(hover_roles_system());
    let focus = theme
        .tab
        .tab(WidgetState::SELECTED | WidgetState::FOCUS_VISIBLE)
        .focus;
    assert_eq!(
        focus.map(|focus| focus.stroke.clone()),
        Some(Stroke::uniform(1.0, hex(0xff0000)))
    );
    Ok(())
}

/// kde-more.md K170 (measured 2026-12-15): a `QTableView`'s header centres its title.
#[test]
fn a_table_s_header_centres_its_title() {
    for theme in both_schemes() {
        assert_eq!(theme.list.header_align, Some(TitleAlign::Center));
    }
}

/// kde-more.md K133 (measured 2026-12-15, a `KColorCombo` 150 x 32): in the field the swatch is
/// the label's room (7, 7, 121, 18) and 1 px of the arrow's column, (7, 7, 122, 18); in a row
/// (0, 0, 129, 24) it is (3, 3, 123, 18); its corners 2. Right to left the 1 px is on the left.
#[test]
fn a_colour_combo_box_s_swatch_fills_the_label_s_room_and_a_pixel_more() -> TestResult {
    for theme in both_schemes() {
        let swatch = theme.combo_box.swatch.ok_or("no swatch")?;
        assert_eq!(swatch.field_inset, Edges::new(0.0, -1.0, 0.0, 0.0));
        assert_eq!(swatch.row_inset, 3.0);
        assert_eq!(swatch.radius, 2.0);
        let room = (7.0_f32, 7.0_f32, 121.0_f32, 18.0_f32);
        let inset = swatch.field_inset;
        assert_eq!(
            (
                room.0 + inset.left,
                room.1 + inset.top,
                room.2 - inset.left - inset.right,
                room.3 - inset.top - inset.bottom
            ),
            (7.0, 7.0, 122.0, 18.0)
        );
        let row = [129.0, 24.0];
        let r = swatch.row_inset;
        assert_eq!(
            (r, r, row[0] - 2.0 * r, row[1] - 2.0 * r),
            (3.0, 3.0, 123.0, 18.0)
        );
    }
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    assert_eq!(
        rtl.combo_box.swatch.map(|swatch| swatch.field_inset),
        Some(Edges::new(0.0, 0.0, 0.0, -1.0))
    );
    Ok(())
}

/// Core C11 (design run 12): kde-more.md K213, K214 (measured 2026-12-16): a colour combo box's
/// highlight lies 1 above and below and 2 at the sides inside its row, the same right to left; its
/// text 1 inside the box's room; black above the value 128 of 255; 13 rows, where a text list
/// keeps 10 (K131). No other preset states a swatch.
#[test]
fn a_colour_combo_box_s_list_states_kcolorcombo_s_four_facts() -> TestResult {
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    for theme in both_schemes().into_iter().chain([rtl]) {
        let swatch = theme.combo_box.swatch.ok_or("no swatch")?;
        assert_eq!(swatch.highlight_margin, Edges::new(1.0, 2.0, 1.0, 2.0));
        assert_eq!(swatch.text_inset, 1.0);
        assert_eq!(swatch.dark_text_above, 128.0 / 255.0);
        assert_eq!(swatch.max_rows, 13);
        assert_eq!(theme.combo_box.max_rows, Some(10));
    }
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(*preset).resolve(&ctx);
            assert_eq!(
                theme.combo_box.swatch.is_some(),
                *preset == Preset::KdeBreeze,
                "{preset:?}"
            );
        }
    }
    Ok(())
}

/// Core C11 (design run 12, ruling 1; kde-more.md K213, `kde-measure/kcolorcombo/` `out_kc_*`,
/// `out_kp_*`, light and dark, scales 1 and 2): a colour combo box's row is the list's in a view
/// with the focus: nothing at rest; under the pointer, pressed or not, Highlight at 0.3 in a line
/// at 0.8; the current row #3daee9, under the pointer #44bfff, a press adding nothing; corners 5;
/// both paints as Qt's raster lays them ([`raster_fill`]: the 8-bit premultiplied sources (18, 52,
/// 70) at 77 and (49, 139, 186) at 204, held unrounded), so over the list's panel the fill, and the
/// line over that pixel, composited here in floats and rounded once, are the measured pixels
/// exactly. Held in 8 bits (#3daee94d, #3daee9cc) they were one step off (#bde0f1 against
/// #bcdff1); `kcu_overlay` of the 8-bit colour at its 8-bit alpha gave #bce0f1, Qt's raster of a
/// paint whose alpha is 77 / 255, not 0.3.
#[test]
fn a_colour_combo_box_s_row_is_highlighted_as_the_list_s() -> TestResult {
    let (hover, pressed, selected) = (
        WidgetState::HOVER,
        WidgetState::PRESSED,
        WidgetState::SELECTED,
    );
    for (theme, (panel, hovered_fill, hovered_line)) in both_schemes().into_iter().zip([
        (0xf4f5f5, 0xbcdff1, 0x57b8ea),
        (0x1c1f22, 0x264a5e, 0x399acd),
    ]) {
        let scheme = theme.context.scheme;
        let list = theme.combo_box.list(WidgetState::NONE);
        assert_eq!(solid(&list.fill), Some(hex(panel)), "{scheme:?}");
        let look = |state| theme.list.highlight(ListQuery::new(state));
        let rest = look(WidgetState::NONE);
        assert_eq!((rest.fill, rest.stroke), (Paint::None, Stroke::None));
        for state in [hover, pressed, hover | pressed] {
            let row = look(state);
            let fill = solid(&row.fill).ok_or("no fill")?;
            let line = outline_color(&row.stroke).ok_or("no line")?;
            assert_eq!(fill.to_premultiplied_srgb8(), [18, 52, 70, 77], "{state:?}");
            assert_eq!(
                line.to_premultiplied_srgb8(),
                [49, 139, 186, 204],
                "{state:?}"
            );
            assert_eq!(row.corners, Corners::uniform(4.5 + 0.5005), "{state:?}");
            let filled = fill.composite_over(hex(panel));
            assert_eq!(
                filled.to_srgb8(),
                hex(hovered_fill).to_srgb8(),
                "{scheme:?} {filled:?}"
            );
            let lined = line.composite_over(hex(hovered_fill));
            assert_eq!(
                lined.to_srgb8(),
                hex(hovered_line).to_srgb8(),
                "{scheme:?} {lined:?}"
            );
        }
        for (state, color) in [
            (selected, 0x3daee9),
            (selected | hover, 0x44bfff),
            (selected | hover | pressed, 0x44bfff),
        ] {
            let row = look(state);
            assert_eq!(solid(&row.fill), Some(hex(color)), "{scheme:?} {state:?}");
            assert_eq!(
                outline_color(&row.stroke),
                Some(hex(color)),
                "{scheme:?} {state:?}"
            );
            assert_eq!(uniform_width(&row.stroke), Some(1.0), "{state:?}");
            assert_eq!(row.corners, Corners::uniform(4.5 + 0.5005), "{state:?}");
        }
    }
    Ok(())
}

/// Core C11 (kde-more.md K214, `out_kc_*`, `out_kp_*`): the text of a colour combo box's text row
/// is the list's: Text at rest and under the pointer, HighlightedText on the current row, hovered
/// or not.
#[test]
fn a_colour_combo_box_s_row_text_is_the_list_s() {
    let (hover, selected) = (WidgetState::HOVER, WidgetState::SELECTED);
    for (theme, text, highlighted) in both_schemes()
        .into_iter()
        .zip([(0x232629, 0xffffff), (0xfcfcfc, 0xfcfcfc)])
        .map(|(theme, (text, highlighted))| (theme, text, highlighted))
    {
        for (state, color) in [
            (WidgetState::NONE, text),
            (hover, text),
            (selected, highlighted),
            (selected | hover, highlighted),
        ] {
            assert_eq!(
                theme.list.item_label(ListQuery::new(state)).color,
                hex(color),
                "{:?} {state:?}",
                theme.context.scheme
            );
        }
    }
}

/// Core C11 (kde-more.md K133, K213): in a row (0, 0, 129, 24) the highlight is (2, 1, 125, 22),
/// the box over it (3, 3, 123, 18), so the highlight shows as a ring, 1 px at the sides and 2
/// above and below; 13 rows of the body's line and twice the row inset are the measured 312.
#[test]
fn a_colour_combo_box_s_highlight_is_a_ring_round_the_box() -> TestResult {
    const ROW: [f32; 2] = [129.0, 24.0];
    for theme in both_schemes() {
        let swatch = theme.combo_box.swatch.ok_or("no swatch")?;
        let inside = |m: Edges| {
            (
                m.left,
                m.top,
                ROW[0] - m.left - m.right,
                ROW[1] - m.top - m.bottom,
            )
        };
        let margin = swatch.highlight_margin;
        assert_eq!(inside(margin), (2.0, 1.0, 125.0, 22.0));
        assert_eq!(
            inside(Edges::all(swatch.row_inset)),
            (3.0, 3.0, 123.0, 18.0)
        );
        let ring = |side: f32| swatch.row_inset - side;
        assert_eq!(
            [margin.top, margin.right, margin.bottom, margin.left].map(ring),
            [2.0, 1.0, 2.0, 1.0]
        );
        let row = theme.typography.body.line_height + 2.0 * swatch.row_inset;
        assert_eq!(row, ROW[1]);
        let rows = u16::try_from(swatch.max_rows)?;
        assert_eq!(f32::from(rows) * row, 312.0);
    }
    Ok(())
}

/// Core C11 (kde-more.md K214, `kc_custom.py`, `out_kcu_*`): the text over a custom colour is
/// black where the colour's HSV value is above 128, white otherwise, in both schemes; the
/// colour's alpha is not read.
#[test]
fn the_text_over_a_swatch_is_black_above_the_value_128() -> TestResult {
    for theme in both_schemes() {
        let swatch = theme.combo_box.swatch.ok_or("no swatch")?;
        for (color, text) in [
            (0x123456, Color::WHITE),
            (0x800a0a, Color::WHITE),
            (0x810a0a, Color::BLACK),
            (0x008100, Color::BLACK),
            (0xc86432, Color::BLACK),
            (0xfafafa, Color::BLACK),
            (0x050505, Color::WHITE),
        ] {
            assert_eq!(swatch.text_on(hex(color)), text, "{color:06x}");
            let translucent = hex(color).with_alpha(0.25);
            assert_eq!(swatch.text_on(translucent), text, "{color:06x}");
        }
    }
    Ok(())
}

#[test]
fn an_open_combo_box_ignores_the_pointer_and_a_disabled_one_both() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let open = theme.combo_box.field(WidgetState::OPEN);
        assert_ne!(
            open,
            theme.combo_box.field(WidgetState::HOVER),
            "{scheme:?}"
        );
        assert_eq!(
            theme
                .combo_box
                .field(WidgetState::OPEN.union(WidgetState::HOVER)),
            open,
            "{scheme:?}"
        );
        let disabled = theme.combo_box.field(WidgetState::DISABLED);
        for state in [WidgetState::HOVER, WidgetState::OPEN] {
            assert_eq!(
                theme.combo_box.field(state.union(WidgetState::DISABLED)),
                disabled,
                "{scheme:?} {state:?}"
            );
        }
    }
}

#[test]
fn a_hovered_selected_segment_is_the_selected_segment() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let selected = WidgetState::SELECTED;
        assert_ne!(
            theme.segmented_control.segment(WidgetState::HOVER),
            theme.segmented_control.segment(selected),
            "{scheme:?}"
        );
        assert_eq!(
            theme
                .segmented_control
                .segment(selected.union(WidgetState::HOVER)),
            theme.segmented_control.segment(selected),
            "{scheme:?}"
        );
    }
}

/// The colour of a solid fill.
fn solid(paint: &Paint) -> Option<Color> {
    match paint {
        Paint::Solid(color) => Some(*color),
        _ => None,
    }
}

/// Breeze's line in `color`, centred on the edge of its fill (kde-more.md K215).
fn pen_line(width: f32, color: Color) -> Stroke {
    Stroke::uniform_aligned(width, color, StrokeAlign::Center)
}

/// The colour of a uniform outline.
fn outline_color(stroke: &Stroke) -> Option<Color> {
    match stroke {
        Stroke::Uniform { color, .. } => Some(*color),
        _ => None,
    }
}

const UNFOCUSED_HOVER: WidgetState = WidgetState::HOVER.union(WidgetState::UNFOCUSED_VIEW);

/// `L2`, a hovered row in a view without the focus, is derived: E5's hover
/// alphas, 0.3 for the fill and 0.8 for the outline, on the Inactive group's
/// Highlight, the inactive selection #c2e0f5 / #1b4155
/// (`selection_inactive_background`: platform-facts.md (§2.1.3)).
/// `docs/issues/0004_kde-leftovers-rationale.md` (L2) measures the row #ecf5fb /
/// #16232b and the outline's pixel #cce5f7 / #1a3a4b. Both paints are the
/// Inactive Highlight as Qt holds it (16 bits) as Qt's raster lays it, held
/// unrounded ([`raster_fill`]; the module doc's L2;
/// `docs/evidence/breeze-offscreen/2026-12-01/`): the fill at 0.3, the 8-bit
/// premultiplied source (58, 67, 73) / (8, 20, 26) at 77, its pixel exact;
/// the outline at 0.8, the source (155, 179, 196) / (22, 52, 68) at 204, its
/// pixel exact, the line lying half a pixel in over a half-covered edge
/// pixel (E5), composited in floating point and in Qt's 8-bit steps alike.
#[test]
fn a_hovered_row_in_a_view_without_the_focus_is_drawn_from_the_inactive_group() -> TestResult {
    let [light, dark] = both_schemes();
    for (theme, line_source, source, row_pixel, edge_pixel) in [
        (
            light,
            [155, 179, 196, 204],
            [58, 67, 73, 77],
            0x00ec_f5fb,
            [0xcc, 0xe5, 0xf7, 0xff],
        ),
        (
            dark,
            [22, 52, 68, 204],
            [8, 20, 26, 77],
            0x0016_232b,
            [0x1a, 0x3a, 0x4b, 0xff],
        ),
    ] {
        let scheme = theme.context.scheme;
        let row = theme.list.highlight(ListQuery::new(UNFOCUSED_HOVER));
        let fill = solid(&row.fill).ok_or("no fill")?;
        let stroke = outline_color(&row.stroke).ok_or("no outline")?;
        assert_eq!(fill.to_premultiplied_srgb8(), source, "{scheme:?}");
        assert_eq!(stroke.to_premultiplied_srgb8(), line_source, "{scheme:?}");
        let view = theme.colors.view.background.ok_or("no view background")?;
        let [r, g, b, _] = edge_pixel;
        assert_eq!(
            edge8(rgb8(view), fill, stroke, HALF, 255),
            Some(u32::from_be_bytes([0, r, g, b])),
            "{scheme:?} in 8-bit steps"
        );
        assert_eq!(
            fill.composite_over(view).to_srgb8(),
            hex(row_pixel).to_srgb8(),
            "{scheme:?} {fill:?}"
        );
        let half_covered = fill.with_alpha(fill.a * 0.5).composite_over(view);
        assert_eq!(
            stroke.composite_over(half_covered).to_srgb8(),
            edge_pixel,
            "{scheme:?} {stroke:?}"
        );
    }
    Ok(())
}

/// A focused view's hovered row, Highlight at 0.3, as Qt's raster lays it
/// ([`raster_fill`]: the 8-bit premultiplied source (18, 52, 70) at 77, held
/// unrounded): over Base and over an alternate row, composited here in
/// floating point and rounded once, the measured pixels exact, #c4e6f8 /
/// #204357 and #bee0f2 / #264a5e (kde.md U21;
/// `docs/issues/0004_kde-hand-overrides-rationale.md`); the side bar's
/// hovered item the same fill.
#[test]
fn a_focused_view_s_hovered_row_is_qt_s_raster_pixel() -> TestResult {
    for (theme, [base_px, alternate_px]) in both_schemes()
        .into_iter()
        .zip([[0xc4e6f8, 0xbee0f2], [0x204357, 0x264a5e]])
    {
        let scheme = theme.context.scheme;
        for (alternate, measured) in [(false, base_px), (true, alternate_px)] {
            let query = ListQuery::new(WidgetState::HOVER).alternate(alternate);
            let fill = solid(&theme.list.highlight(query).fill).ok_or("no fill")?;
            assert_eq!(fill.to_premultiplied_srgb8(), [18, 52, 70, 77]);
            let ground = solid(
                &theme
                    .list
                    .row(ListQuery::new(WidgetState::NONE).alternate(alternate))
                    .fill,
            )
            .or(theme.colors.view.background)
            .ok_or("no ground")?;
            assert_eq!(
                fill.composite_over(ground).to_srgb8(),
                hex(measured).to_srgb8(),
                "{scheme:?} alternate {alternate}"
            );
        }
        let item = theme.sidebar.item(WidgetState::HOVER);
        assert_eq!(
            solid(&item.fill),
            solid(
                &theme
                    .list
                    .highlight(ListQuery::new(WidgetState::HOVER))
                    .fill
            ),
            "{scheme:?}"
        );
    }
    Ok(())
}

/// `L2`'s precedences: over the hovered row, and under the selection, which
/// keeps no hover outline (the rationale, E5: "a hovered, unselected row").
#[test]
fn a_hovered_row_without_the_focus_is_over_the_hovered_row_and_under_the_selection() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        for alternate in [false, true] {
            let row = |state| {
                theme
                    .list
                    .highlight(ListQuery::new(state).alternate(alternate))
            };
            let (hover, unfocused) = (row(WidgetState::HOVER), row(UNFOCUSED_HOVER));
            assert_ne!(unfocused.fill, hover.fill, "{scheme:?} {alternate}");
            assert_ne!(unfocused.stroke, hover.stroke, "{scheme:?} {alternate}");
            // A selected row takes a selection's fill (`L3`) and no hover outline.
            let selected = row(WidgetState::SELECTED);
            let both = row(UNFOCUSED_HOVER.union(WidgetState::SELECTED));
            assert_ne!(both.fill, unfocused.fill, "{scheme:?} {alternate}");
            // kde.md D38: the selected row's outline is its own fill's colour.
            for row in [&selected, &both] {
                assert_eq!(
                    outline_color(&row.stroke).map(Paint::Solid),
                    Some(row.fill.clone()),
                    "{scheme:?} {alternate}"
                );
            }
        }
    }
}

/// `L2` on a colour scheme other than Breeze's: the hovered row of a view
/// without the focus takes that scheme's inactive selection colour at 0.3, as
/// Qt's raster lays it, and at 0.8 (E5). The file states no inactive selection; KColorScheme builds it
/// from the file's Window and Selection colours, and 0.7.2's KDE reader gives
/// #6d3b0e on this file (`selection_inactive_background`).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_hovered_row_without_the_focus_follows_the_system_s_inactive_selection() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/custom-accent.ini");
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context);
    let breeze = Theme::preset(Preset::KdeBreeze).resolve(&snapshot.context);
    let inactive = Color::from_srgb8(0x6d, 0x3b, 0x0e, 0xff);
    let row = theme.list.highlight(ListQuery::new(UNFOCUSED_HOVER));
    let fill = solid(&row.fill).ok_or("no fill")?;
    let stroke = outline_color(&row.stroke).ok_or("no outline")?;
    // The fill is Qt's raster source of that colour as Qt holds it (16 bits) at 0.3, the same
    // source as the 8-bit #6d3b0e's.
    assert_eq!(fill.to_premultiplied_srgb8(), [33, 18, 4, 77]);
    assert_eq!(fill, raster(inactive));
    assert_eq!(stroke.to_srgb8(), inactive.with_alpha(0.8).to_srgb8());
    // `S3` on the same file: the plain handle's fill, derived, in a view without the focus; in
    // the view that has it, derived from the file's Window background #31363b and View
    // DecorationFocus #f67400.
    let plain = theme.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW);
    assert_ne!(
        plain.fill,
        breeze.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW).fill
    );
    let (window, focus) = (hex(0x31363b), hex(0xf67400));
    assert_eq!(
        solid(&theme.scrollbar.thumb(WidgetState::NONE).fill),
        Some(overlay(window, focus, scrollbar_focused_handle_alpha()))
    );
    assert_eq!(
        solid(&theme.scrollbar.thumb(WidgetState::HOVER_WITHIN).fill),
        Some(overlay(window, focus, SCROLLBAR_HANDLE_ALPHA))
    );
    // `S4` on the same file: derived from the file's window colours.
    let bar_hover = theme.scrollbar.thumb(BAR_HOVER_UNFOCUSED);
    assert!(bar_hover.stated.contains(PartStated::FILL));
    assert_ne!(bar_hover.fill, plain.fill);
    assert_ne!(
        bar_hover.fill,
        breeze.scrollbar.thumb(BAR_HOVER_UNFOCUSED).fill
    );
    Ok(())
}

/// `L4`, a row's own box: the highlight's radius,
/// `docs/issues/0004_kde-leftovers-rationale.md` (E5, L4): "Breeze rounds a
/// list's highlight 4.5 and draws a table's square", 4.5 being the pen's
/// centre line, so 5.0005 as the outline's radius, the line's centre 0.5005 inside it (kde.md
/// B11; probe FP), so a highlight at rest,
/// an alternate row's too, states no corners; the highlight's margins a
/// framed view's, 1 on every side, counted from the viewport (kde-more.md
/// K150; kde.md D42), and a table's
/// none, its highlight covering the whole cell (spec §5, "The list's `row`
/// and `highlight`": Breeze's `QTableView`). The row itself
/// keeps the stripe and states neither margins nor corners nor the hover and
/// selection fills (spec §5, "The list's `row` and `highlight`").
#[test]
fn a_row_s_highlight_is_rounded_5_and_a_table_row_is_square() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        for alternate in [false, true] {
            let rest = theme
                .list
                .highlight(ListQuery::new(WidgetState::NONE).alternate(alternate));
            assert!(
                !rest.stated.contains(PartStated::CORNERS),
                "{scheme:?} {alternate}"
            );
            assert_eq!(rest.margin, Edges::all(1.0), "{scheme:?}");
        }
        for state in [
            WidgetState::HOVER,
            UNFOCUSED_HOVER,
            WidgetState::SELECTED,
            WidgetState::SELECTED.union(WidgetState::HOVER),
        ] {
            for alternate in [false, true] {
                let query = ListQuery::new(state).alternate(alternate);
                let highlight = theme.list.highlight(query);
                assert_eq!(
                    highlight.corners,
                    Corners::uniform(4.5 + 0.5005),
                    "{scheme:?} {state:?}"
                );
                assert_eq!(highlight.margin, Edges::all(1.0), "{scheme:?} {state:?}");
                let row = theme.list.row(query);
                let rest = theme
                    .list
                    .row(ListQuery::new(WidgetState::NONE).alternate(alternate));
                assert_eq!(row, rest, "{scheme:?} {state:?} {alternate}");
                let own = PartStated::MARGIN_TOP | PartStated::CORNERS | PartStated::STROKE;
                assert!(
                    !row.stated.intersects(own),
                    "{scheme:?} {state:?} {alternate}"
                );
                assert_eq!(
                    row.stated.contains(PartStated::FILL),
                    alternate,
                    "{scheme:?} {state:?}"
                );
            }
        }
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            UNFOCUSED_HOVER,
            WidgetState::SELECTED,
        ] {
            let table = theme
                .list
                .highlight(ListQuery::from(ListVariant::Table).state(state));
            assert_eq!(table.corners, Corners::NONE, "{scheme:?} {state:?}");
            assert!(table.stated.contains(PartStated::CORNERS));
            assert_eq!(table.margin, Edges::ZERO, "{scheme:?} {state:?}");
            assert!(table.stated.contains(PartStated::MARGIN_TOP));
        }
    }
}

/// Breeze's groove keeps 3 at each end for its arrows, and the handle, its
/// shortest 20 all drawn, begins behind them (kde-more.md K300, K172):
/// unstated, the handle would touch the ends of its view.
#[test]
fn the_scroll_handle_stays_clear_of_the_arrows_zones() {
    for theme in both_schemes() {
        let bar = &theme.scrollbar;
        assert_eq!(bar.min_thumb_length, 20.0);
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::DISABLED] {
            for (orientation, sides, padding) in [
                (
                    Orientation::Vertical,
                    PartStated::PADDING_TOP | PartStated::PADDING_BOTTOM,
                    Edges::symmetric(3.0, 0.0),
                ),
                (
                    Orientation::Horizontal,
                    PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT,
                    Edges::symmetric(0.0, 3.0),
                ),
            ] {
                let at: StyleQuery = StyleQuery::new(state).orientation(orientation);
                let track = bar.track(at);
                assert!(track.stated.contains(sides), "{orientation:?} {state:?}");
                assert_eq!(track.padding, padding, "{orientation:?} {state:?}");
                assert_eq!(bar.thumb(at).margin, Edges::all(0.0), "{state:?}");
            }
        }
    }
}

/// `S3`, the handle in the view that has the focus:
/// `docs/issues/0004_kde-leftovers-rationale.md` (S3) measures it #b1d9ef /
/// #2a546b; in a view without the focus, 0.7.2's plain handle, #cbcdcd /
/// #46494b (`scrollbar.thumb_color`: platform-facts.md (§2.8), measured). The
/// hovered and the pressed handle are over the view's focus.
#[test]
fn the_handle_of_the_focused_view_and_of_a_view_without_the_focus() {
    let [light, dark] = both_schemes();
    for (theme, focused, plain) in [
        (light, [0xb1, 0xd9, 0xef, 0xff], [0xcb, 0xcd, 0xcd, 0xff]),
        (dark, [0x2a, 0x54, 0x6b, 0xff], [0x46, 0x49, 0x4b, 0xff]),
    ] {
        let scheme = theme.context.scheme;
        let fill = |state| solid(&theme.scrollbar.thumb(state).fill).map(Color::to_srgb8);
        assert_eq!(fill(WidgetState::NONE), Some(focused), "{scheme:?}");
        assert_eq!(fill(WidgetState::UNFOCUSED_VIEW), Some(plain), "{scheme:?}");
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(
                theme
                    .scrollbar
                    .thumb(state.union(WidgetState::UNFOCUSED_VIEW)),
                theme.scrollbar.thumb(state),
                "{scheme:?} {state:?}"
            );
        }
    }
}

/// `S3` under the system's colours where the system states its focus colour
/// but not the window's: the focused handle is not derived, so that the
/// system's focus colour is not paired with Breeze's window colour, and the
/// handle at rest is filled as the plain handle in every view, as 0.7.2
/// draws it; its outline (`S2`) follows the view's focus, from the system's
/// DecorationFocus. 0.7.2's `scrollbar.thumb_color` is the handle in a view
/// without the focus, so that state's rule states the fill (spec §2,
/// `from_state`), and no rule the view with the focus. Such a system states
/// no `S4` either: those queries return the plain handle. No rule is dead.
#[test]
fn a_system_without_the_window_s_colours_keeps_the_plain_handle() -> TestResult {
    let overrides = system(None);
    let os = overrides
        .colors_for(Scheme::Light, Contrast::Normal)
        .ok_or("no light colours")?;
    let mut c = LIGHT;
    lay_system_over(&mut c, os);
    assert_eq!(c.scrollbar_thumb_focused, None);
    assert_eq!(c.scrollbar_thumb_focused_bar_hover, None);
    let theme = with_system(None);
    let [light, _] = both_schemes();
    let plain = light.scrollbar.thumb(WidgetState::UNFOCUSED_VIEW);
    for state in [
        WidgetState::NONE,
        WidgetState::UNFOCUSED_VIEW,
        WidgetState::HOVER_WITHIN,
        BAR_HOVER_UNFOCUSED,
    ] {
        let thumb = theme.scrollbar.thumb(state);
        assert_eq!(thumb.fill, plain.fill, "{state:?}");
        assert_eq!(
            thumb.from_state.contains(PartStated::FILL),
            state.contains(WidgetState::UNFOCUSED_VIEW),
            "{state:?}"
        );
    }
    assert_eq!(
        theme.scrollbar.thumb(WidgetState::NONE).stroke,
        Stroke::uniform_aligned(1.001, DECORATION_FOCUS.with_alpha(0.2), StrokeAlign::Center)
    );
    assert!(plain.stated.contains(PartStated::FILL));
    let dead: Vec<_> = theme
        .dead_rules()
        .into_iter()
        .filter(|(_, rules)| !rules.is_empty())
        .collect();
    assert!(dead.is_empty(), "{dead:?}");
    Ok(())
}

const BAR_HOVER_UNFOCUSED: WidgetState =
    WidgetState::HOVER_WITHIN.union(WidgetState::UNFOCUSED_VIEW);

/// `S4`, the handle with the pointer on the bar but off the handle: in a view
/// without the focus the idle handle's overlay at the factor 1, #bcbebf /
/// #57595b (`scrollbar.thumb_color`: platform-facts.md (§2.8), measured); in
/// the view that has the focus the focus colour's, #96cfed / #2f6888
/// (measured, `docs/evidence/breeze-offscreen/2026-12-01/`), with the focus
/// colour's outline of the handle at rest. The hovered and the pressed handle
/// are over both; without `HOVER_WITHIN`, the bar's fade's other end, only
/// their fill differs (kde-more.md K199).
#[test]
fn the_handle_with_the_pointer_on_the_bar_but_off_the_handle() {
    let [light, dark] = both_schemes();
    for (theme, bar_hover, focused_bar_hover) in [
        (light, [0xbc, 0xbe, 0xbf, 0xff], [0x96, 0xcf, 0xed, 0xff]),
        (dark, [0x57, 0x59, 0x5b, 0xff], [0x2f, 0x68, 0x88, 0xff]),
    ] {
        let scheme = theme.context.scheme;
        let thumb = |state| theme.scrollbar.thumb(state);
        assert_eq!(
            solid(&thumb(BAR_HOVER_UNFOCUSED).fill).map(Color::to_srgb8),
            Some(bar_hover),
            "{scheme:?}"
        );
        assert_eq!(
            solid(&thumb(WidgetState::HOVER_WITHIN).fill).map(Color::to_srgb8),
            Some(focused_bar_hover),
            "{scheme:?}"
        );
        assert_eq!(
            thumb(WidgetState::HOVER_WITHIN).stroke,
            thumb(WidgetState::NONE).stroke,
            "{scheme:?}"
        );
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            let on_bar = thumb(state.union(WidgetState::HOVER_WITHIN));
            assert_eq!(
                thumb(state.union(BAR_HOVER_UNFOCUSED)),
                on_bar,
                "{scheme:?} {state:?}"
            );
            let off_bar = thumb(state);
            assert_eq!(off_bar.stroke, on_bar.stroke, "{scheme:?} {state:?}");
            assert_ne!(off_bar.fill, on_bar.fill, "{scheme:?} {state:?}");
        }
    }
}

/// `S3` and `S4` in the view that has the focus are derived: the focus colour
/// from 1.0, times 0.7 off the bar or 1.0 on it, overlaid at 0.5 over the
/// window (`docs/evidence/breeze-offscreen/2026-12-01/`). On Breeze's own
/// colours the derivation gives Breeze's four measured constants to the
/// byte, and on the measured scheme of its own (Window #f0e0d0,
/// DecorationFocus #e03050) its measured #eaa3a3 and #e88890.
#[test]
fn the_focused_handle_is_derived_to_breeze_s_measured_pixels() {
    for (breeze, focused, focused_bar_hover) in
        [(LIGHT, 0xb1d9ef, 0x96cfed), (DARK, 0x2a546b, 0x2f6888)]
    {
        assert_eq!(breeze.scrollbar_thumb_focused, Some(hex(focused)));
        assert_eq!(
            breeze.scrollbar_thumb_focused_bar_hover,
            Some(hex(focused_bar_hover))
        );
        let stated = |value| Laid::stated(Some(value));
        let mut c = breeze;
        c.scrollbar_thumb_focused = None;
        c.scrollbar_thumb_focused_bar_hover = None;
        derive(
            &mut c,
            &Settings {
                window_bg: stated(breeze.window_background),
                focus: stated(breeze.accent),
                ..Settings::default()
            },
            Recompute::WhereEveryInputIsLaid,
        );
        assert_eq!(c.scrollbar_thumb_focused, Some(hex(focused)));
        assert_eq!(
            c.scrollbar_thumb_focused_bar_hover,
            Some(hex(focused_bar_hover))
        );
    }
    let (window, focus) = (hex(0xf0e0d0), hex(0xe03050));
    assert_eq!(
        overlay(window, focus, scrollbar_focused_handle_alpha()),
        hex(0xeaa3a3)
    );
    assert_eq!(
        overlay(window, focus, SCROLLBAR_HANDLE_ALPHA),
        hex(0xe88890)
    );
}

/// The measured scheme of its own (`docs/evidence/breeze-offscreen/2026-12-01/`,
/// `cfg-custom`): Window #f0e0d0, WindowText #204060, View DecorationFocus
/// #e03050 and DecorationHover #20b040, as a light system states them.
fn custom_system() -> SystemOverrides {
    let os = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors::new(
                Some(hex(0xf0e0d0)),
                Some(hex(0x204060)),
                None,
                None,
                None,
            )),
            ..OsSurfaceOverrides::default()
        }),
        kde_decoration_focus: Some(hex(0xe03050)),
        kde_decoration_hover: Some(hex(0x20b040)),
        ..OsColors::default()
    };
    SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    }
}

/// kde-more.md K172's test scheme (`kde-measure/hover-roles/`, `cfg-test`):
/// Breeze Light with DecorationFocus #ff0000, DecorationHover #00ff00 and the
/// selection's background, Highlight, #0000ff.
fn hover_roles_system() -> SystemOverrides {
    let os = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: Some(SurfaceColors::new(
                Some(hex(0xeff0f1)),
                Some(hex(0x232629)),
                None,
                None,
                None,
            )),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(hex(0x0000ff)),
            Some(hex(0xffffff)),
            None,
            None,
        )),
        kde_decoration_focus: Some(hex(0xff0000)),
        kde_decoration_hover: Some(hex(0x00ff00)),
        ..OsColors::default()
    };
    SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    }
}

/// kde-more.md K172 (measured 2026-12-15 under its test scheme, scale 1, the
/// fills at the handle's centre): in a view without the focus the handle is
/// WindowText over Window, #cbcdcd at rest and #bcbebf with the pointer on
/// the groove, DecorationHover with the pointer on the handle, #77f878; in
/// the view that has the focus, DecorationFocus, #f59c9d; each outlined in
/// its own role at frameContrast, Highlight in no state. A framed list's and
/// a text field's line: DecorationHover hovered, DecorationFocus focused,
/// hovered or not.
#[test]
fn the_handle_and_the_frame_take_the_measured_roles() {
    let theme = light_with(hover_roles_system());
    let (focus, hover, text) = (hex(0xff0000), hex(0x00ff00), hex(0x232629));
    let pen = |color| {
        Stroke::uniform_aligned(
            SCROLLBAR_HANDLE_PEN_WIDTH,
            raster_at(color, FRAME_CONTRAST_DEFAULT as f32),
            StrokeAlign::Center,
        )
    };
    for (state, measured, stroke) in [
        (WidgetState::UNFOCUSED_VIEW, 0xcbcdcd, pen(text)),
        (BAR_HOVER_UNFOCUSED, 0xbcbebf, pen(text)),
        (
            WidgetState::HOVER
                .union(WidgetState::HOVER_WITHIN)
                .union(WidgetState::UNFOCUSED_VIEW),
            0x77f878,
            pen(hover),
        ),
        (WidgetState::NONE, 0xf59c9d, pen(focus)),
    ] {
        let thumb = theme.scrollbar.thumb(state);
        assert_eq!(
            solid(&thumb.fill).map(Color::to_srgb8),
            Some(hex(measured).to_srgb8()),
            "{state:?}"
        );
        assert_eq!(thumb.stroke, stroke, "{state:?}");
    }
    let list = |state| outline_color(&theme.list.container(ListQuery::new(state)).stroke);
    let field = |state| outline_color(&theme.input.field(state).stroke);
    for (state, line) in [
        (WidgetState::HOVER, hover),
        (WidgetState::FOCUSED, focus),
        (WidgetState::HOVER | WidgetState::FOCUSED, focus),
    ] {
        assert_eq!(list(state), Some(line), "{state:?}");
        assert_eq!(field(state), Some(line), "{state:?}");
    }
}

/// Under a system that states the window's colours and two distinct
/// decorations, the handle of each state is derived from them, filled and
/// outlined in the colour `scrollBarHandleColor` picks (breezehelper.cpp:277-303
/// at breeze f0b1d75): at rest the focus colour at 0.35, with the pointer on
/// the bar the focus colour at 0.5 with the focus pen, not the hover pen; on
/// the handle the hover colour at 0.5 with the hover pen; in a view without
/// the focus with the pointer on the bar the window text at 0.25 with its
/// pen. Each fill is the measured pixel of that scheme
/// (`docs/evidence/breeze-offscreen/2026-12-01/scrollbar_custom.txt`). The
/// hovered handle without `HOVER_WITHIN`, the bar's fade's other end, the
/// hover colour at 0.35 (kde-more.md K199). No rule is dead.
#[test]
fn the_handle_s_states_under_a_system_with_distinct_decorations() {
    let theme = light_with(custom_system());
    let (window, window_text) = (hex(0xf0e0d0), hex(0x204060));
    let (focus, hover) = (hex(0xe03050), hex(0x20b040));
    let pen = |color| {
        Stroke::uniform_aligned(
            SCROLLBAR_HANDLE_PEN_WIDTH,
            raster_at(color, FRAME_CONTRAST_DEFAULT as f32),
            StrokeAlign::Center,
        )
    };
    for (state, fill, measured, stroke) in [
        (
            WidgetState::NONE,
            overlay(window, focus, scrollbar_focused_handle_alpha()),
            0xeaa3a3,
            pen(focus),
        ),
        (
            WidgetState::HOVER_WITHIN,
            overlay(window, focus, SCROLLBAR_HANDLE_ALPHA),
            0xe88890,
            pen(focus),
        ),
        (
            WidgetState::HOVER.union(WidgetState::HOVER_WITHIN),
            overlay(window, hover, SCROLLBAR_HANDLE_ALPHA),
            0x88c888,
            pen(hover),
        ),
        (
            BAR_HOVER_UNFOCUSED,
            overlay(window, window_text, SCROLLBAR_BAR_HOVER_HANDLE_ALPHA),
            0xbcb8b4,
            pen(window_text),
        ),
    ] {
        let thumb = theme.scrollbar.thumb(state);
        assert_eq!(solid(&thumb.fill), Some(fill), "{state:?}");
        assert_eq!(fill, hex(measured), "{state:?}");
        assert_eq!(thumb.stroke, stroke, "{state:?}");
    }
    let off_bar = theme.scrollbar.thumb(WidgetState::HOVER);
    assert_eq!(
        solid(&off_bar.fill),
        Some(overlay(window, hover, scrollbar_focused_handle_alpha()))
    );
    assert_eq!(off_bar.stroke, pen(hover));
    let dead: Vec<_> = theme
        .dead_rules()
        .into_iter()
        .filter(|(_, rules)| !rules.is_empty())
        .collect();
    assert!(dead.is_empty(), "{dead:?}");
}

const DECORATION_HOVER: Color = Color::rgb(1.0, 0.0, 1.0);

/// Breeze's light colours with the hover and the focus decorations told
/// apart (Breeze gives both #3daee9), so that the rule that wins shows, and
/// the roles and the globals of them.
fn distinct_decorations() -> (SchemeColors, ColorRoles, Typography, LayoutMetrics) {
    let mut c = LIGHT;
    c.decoration_hover = DECORATION_HOVER;
    c.accent = DECORATION_FOCUS;
    let colors = roles(&c, None, None, None, false, true);
    let typography = typography(&colors, None, font_units(None, &ThemeContext::default()));
    let layout = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light())
        .layout;
    (c, colors, typography, layout)
}

/// A text field's focus outline wins over its hover outline, and a disabled
/// field has no hover outline.
#[test]
fn a_text_field_s_focus_outline_wins_over_its_hover_outline() {
    let (c, colors, typography, layout) = distinct_decorations();
    let field = input(
        &c,
        &colors,
        &typography,
        &layout,
        Edges::all(0.0),
        None,
        (typography.body.line_height, None),
        None,
        CaretTyping::SolidUntilRelease,
        PartProp::Focus(None),
        FULL_MOTION,
    );
    let stroke = |state| field.field(state).stroke;
    assert_eq!(
        outline_color(&stroke(WidgetState::HOVER)),
        Some(DECORATION_HOVER)
    );
    assert_eq!(
        outline_color(&stroke(WidgetState::FOCUSED.union(WidgetState::HOVER))),
        Some(DECORATION_FOCUS)
    );
    assert_eq!(
        field.field(WidgetState::DISABLED.union(WidgetState::HOVER)),
        field.field(WidgetState::DISABLED)
    );
}

/// A hovered visited link takes the link colour, a pressed one the link
/// colour darkened, `Qt.darker` (kde.md D11: #14405c / #0e4d79), and a
/// disabled one the disabled colour, not underlined (D10, B18).
#[test]
fn a_link_s_hover_pressed_and_disabled_colours_win_over_visited() {
    for (theme, pressed) in both_schemes().into_iter().zip([0x1440_5cff, 0x0e4d_79ff]) {
        let scheme = theme.context.scheme;
        let color = |state| theme.link.label(state).color;
        assert_eq!(theme.colors.link_visited.map(|_| ()), Some(()));
        assert_ne!(color(WidgetState::VISITED), color(WidgetState::NONE));
        assert_eq!(
            color(WidgetState::HOVER.union(WidgetState::VISITED)),
            theme.colors.link,
            "{scheme:?}"
        );
        assert_eq!(
            color(WidgetState::PRESSED.union(WidgetState::VISITED)),
            srgb8(pressed),
            "{scheme:?}"
        );
        assert_eq!(
            theme.link.label(WidgetState::DISABLED).decoration.kind,
            DecorationKind::None,
            "{scheme:?}"
        );
        let disabled = WidgetState::DISABLED.union(WidgetState::VISITED);
        assert_eq!(
            color(disabled.union(WidgetState::HOVER)),
            color(WidgetState::DISABLED),
            "{scheme:?}"
        );
        assert_ne!(
            color(WidgetState::DISABLED),
            theme.colors.link,
            "{scheme:?}"
        );
    }
}

/// A slider handle's hover outline, which the pressed handle keeps, wins
/// over its focus outline.
#[test]
fn a_slider_handle_s_hover_outline_wins_over_its_focus_outline() {
    let (c, colors, ..) = distinct_decorations();
    let slider = slider(&c, &colors, FULL_MOTION);
    let stroke = |state| outline_color(&slider.thumb(state).stroke);
    assert_eq!(stroke(WidgetState::FOCUSED), Some(DECORATION_FOCUS));
    for state in [WidgetState::HOVER, WidgetState::PRESSED] {
        assert_eq!(
            stroke(state.union(WidgetState::FOCUSED)),
            Some(DECORATION_HOVER),
            "{state:?}"
        );
    }
}

/// An open menu-bar title is filled over a hovered one.
#[test]
fn an_open_menu_bar_title_is_filled_over_a_hovered_one() {
    let (c, colors, typography, _) = distinct_decorations();
    let menu_bar = menu_bar(&c, &colors, &typography.body, true);
    let fill = |state| solid(&menu_bar.item(state).fill);
    assert_eq!(fill(WidgetState::HOVER), Some(DECORATION_HOVER));
    assert_eq!(
        fill(WidgetState::OPEN.union(WidgetState::HOVER)),
        Some(DECORATION_FOCUS)
    );
}

/// A pressed menu item, asked with `PRESSED` alone (spec §2, `from_state`),
/// is filled in the opaque focus colour and outlined in it at the hover
/// outline's width, by a rule for `PRESSED`, and so under the pointer too;
/// a hovered selected tab keeps the selected tab's fill.
#[test]
fn pressed_and_selected_fills_win_over_hover() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let pressed = theme.menu.item(WidgetState::PRESSED);
        let hovered = theme.menu.item(WidgetState::HOVER);
        assert_ne!(pressed.fill, hovered.fill, "{scheme:?}");
        let hover_width = match hovered.stroke {
            Stroke::Uniform { width, .. } => Some(width),
            _ => None,
        };
        assert_eq!(
            Some(pressed.stroke.clone()),
            hover_width
                .zip(solid(&pressed.fill))
                .map(|(width, focus)| pen_line(width, focus)),
            "{scheme:?}"
        );
        assert!(
            pressed
                .from_state
                .contains(PartStated::FILL | PartStated::STROKE),
            "{scheme:?}"
        );
        assert_eq!(
            theme
                .menu
                .item(WidgetState::HOVER.union(WidgetState::PRESSED)),
            pressed,
            "{scheme:?}"
        );
        let selected = WidgetState::SELECTED;
        assert_eq!(
            theme.tab.tab(selected.union(WidgetState::HOVER)).fill,
            theme.tab.tab(selected).fill,
            "{scheme:?}"
        );
        assert_ne!(
            theme.tab.tab(WidgetState::HOVER).fill,
            theme.tab.tab(selected).fill,
            "{scheme:?}"
        );
    }
}

/// An inactive window has the inactive title bar and title colours, the
/// inactive frame line and a shadow of half the alphas, and nothing else
/// changes; a maximized window is square, without line or shadow, its title
/// bar the normal window's, square (kde-more.md K105).
#[test]
fn an_inactive_window_has_the_inactive_title_bar() {
    use crate::window::WindowState;

    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let scheme = ctx.scheme;
        let active = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let inactive =
            Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(false));
        let normal = WindowState::default();
        // kde.md D34, D35: the Header set's Inactive background and text.
        let (scheme_colors, [bar, text]) = match scheme {
            Scheme::Light => (LIGHT, [0xeff0_f1ff_u32, 0x2326_29ff]),
            Scheme::Dark => (DARK, [0x2023_26ff, 0xfcfc_fcff]),
        };
        assert_eq!(
            solid(&active.window.title_bar(normal).fill),
            Some(scheme_colors.title_bar_background),
            "{scheme:?}"
        );
        assert_eq!(
            solid(&inactive.window.title_bar(normal).fill),
            Some(srgb8(bar)),
            "{scheme:?}"
        );
        assert_eq!(
            inactive.window.title(normal).color,
            srgb8(text),
            "{scheme:?}"
        );
        assert_eq!(
            active.window.title(normal).color,
            active.typography.body.color,
            "{scheme:?}"
        );
        // kde.md B16: the inactive frame's line; kde-more.md K6: its shadow's alphas halved.
        let (frame, inactive_frame) = (active.window.frame(normal), inactive.window.frame(normal));
        assert_eq!(
            outline_color(&inactive_frame.stroke),
            Some(scheme_colors.title_bar_inactive_frame),
            "{scheme:?}"
        );
        let alphas = |part: &PartStyle| -> Vec<f32> {
            part.shadows
                .iter()
                .flat_map(|layers| layers.iter().map(|layer| layer.color.a))
                .collect()
        };
        assert_eq!(
            alphas(&inactive_frame),
            alphas(&frame).iter().map(|a| a / 2.0).collect::<Vec<_>>(),
            "{scheme:?}"
        );
        assert_eq!(
            PartStyle {
                stroke: frame.stroke.clone(),
                shadows: frame.shadows.clone(),
                ..inactive_frame
            },
            frame,
            "{scheme:?}"
        );
        // kde-more.md K105: maximized, no corners, no line, no shadow.
        let maximized = WindowState {
            maximized: true,
            ..WindowState::default()
        };
        let square = active.window.frame(maximized);
        assert_eq!(square.corners, Corners::NONE, "{scheme:?}");
        assert_eq!(square.stroke, Stroke::None, "{scheme:?}");
        assert_eq!(square.shadows, None, "{scheme:?}");
        assert_eq!(square.fill, frame.fill, "{scheme:?}");
        let (bar, square_bar) = (
            active.window.title_bar(normal),
            active.window.title_bar(maximized),
        );
        assert_eq!(square_bar.fill, bar.fill, "{scheme:?}");
        assert_eq!(square_bar.corners, Corners::NONE, "{scheme:?}");
        assert!(
            square_bar.stated.contains(PartStated::CORNERS),
            "{scheme:?}"
        );
    }
}

/// A window tiled to an edge keeps KWin's shadow and squares all four corners, whichever edges
/// it touches (kde-more.md K106: breezedecoration.cpp `recalculateBorders`, `paint` at breeze
/// v6.8.4).
#[test]
fn a_tiled_window_keeps_its_shadow_and_squares_every_corner() {
    use crate::window::{EdgeFlags, TiledFrame, WindowState};

    for theme in both_schemes() {
        assert_eq!(theme.window.tiled, Some(TiledFrame::new(true, true)));
        let normal = theme.window.frame(WindowState::default());
        assert!(normal.shadows.is_some());
        assert_ne!(normal.corners.radius, CornerRadius::None);
        for edges in [EdgeFlags::LEFT, EdgeFlags::LEFT | EdgeFlags::TOP] {
            let tiled = theme.window.frame(WindowState {
                tiled: edges,
                ..WindowState::default()
            });
            assert_eq!(tiled.shadows, normal.shadows, "{edges:?}");
            assert_eq!(tiled.corners.radius, CornerRadius::None, "{edges:?}");
            assert_eq!(tiled.stroke, normal.stroke, "{edges:?}");
        }
    }
}

/// The values the comparison of the two readings settled: a segmented control's track without
/// padding (kde-more.md K18) and no divider (K19); the radio's dot grows in 100 ms, linear in 10
/// steps (K53, K49); the menu separator's line 1 high (K87).
#[test]
fn the_settled_values_are_kde_s() {
    for theme in both_schemes() {
        let control = &theme.segmented_control;
        assert_eq!(control.track(WidgetState::NONE).padding, Edges::ZERO);
        assert_eq!(control.separator(WidgetState::NONE).fill, Paint::None);
        assert!(
            control
                .separator(WidgetState::NONE)
                .stated
                .contains(PartStated::FILL)
        );
        assert_eq!(
            theme.radio.dot(WidgetState::CHECKED).transition,
            Some(Transition {
                duration_ms: 100,
                delay_ms: 0,
                timing: Timing::Steps(10),
            })
        );
        assert_eq!(
            theme.menu.separator(WidgetState::NONE).min_size,
            [None, Some(1.0)]
        );
    }
}

/// The room the parity exceptions call unstated, as kde-breeze states it: the segmented control
/// with no track (kde-more.md K18), its segments sharing one line (K19) and padded 5 inside it
/// (K27); a menu-bar title padded 6 above and below (kde.md U63) and 10 at the sides
/// (platform-facts.md §2.6); a menu
/// separator's line 4 inside the items' width with 2 above and below (K86, K87); the expander's
/// arrow before the title, 9 from it, the content 20 in, no frame (U87 to U90).
#[test]
fn the_room_the_exceptions_call_unstated_is_kde_s() {
    let rest = WidgetState::NONE;
    for theme in both_schemes() {
        let control = &theme.segmented_control;
        let track = control.track(rest);
        assert_eq!((track.fill, track.stroke), (Paint::None, Stroke::None));
        assert_eq!(control.separator_width, 0.0);
        assert_eq!(control.segment_gap, Some(-1.0));
        assert_eq!(control.segment(rest).padding, Edges::all(5.0));
        assert_eq!(
            theme.menu_bar.item(rest).padding,
            Edges::symmetric(6.0, 10.0)
        );
        assert_eq!(
            theme.menu.separator(rest).margin,
            Edges::new(2.0, 4.0, 2.0, 4.0)
        );
        let expander = &theme.expander;
        assert_eq!(expander.arrow_side, Some(ArrowSide::Leading));
        assert_eq!(expander.arrow_gap, Some(9.0));
        assert_eq!(expander.content_indent, Some(20.0));
        assert_eq!(expander.frame_enabled, Some(false));
    }
}

const UNFOCUSED_SELECTED: WidgetState = WidgetState::SELECTED.union(WidgetState::UNFOCUSED_VIEW);

/// `L3`, a selected row under the pointer: Breeze fills it with
/// `Highlight.lighter(110)` (breezestyle.cpp:4876 at breeze f0b1d75), #44bfff,
/// measured (`docs/issues/0004_kde-leftovers-rationale.md`, L3); under the
/// system's colours, the system's selection colour through `qt_lighter`.
#[test]
fn a_hovered_selected_row_is_the_selection_lighter_110() {
    let query = ListQuery::new(WidgetState::SELECTED.union(WidgetState::HOVER));
    for theme in both_schemes() {
        assert_eq!(
            theme.list.highlight(query).fill,
            Paint::Solid(srgb8(0x44bf_ffff)),
            "{:?}",
            theme.context.scheme
        );
    }
    let theme = with_system(None);
    let [r, g, b, a] = qt_lighter(SELECTION.to_srgb8(), 110);
    let fill = theme.list.highlight(query).fill;
    assert_eq!(fill, Paint::Solid(Color::from_srgb8(r, g, b, a)));
    assert_ne!(fill, Paint::Solid(SELECTION));
}

/// A selected row in a view without the focus: such a view draws its rows
/// from the Inactive group (`docs/issues/0004_kde-leftovers-rationale.md`,
/// L2), so its selected row has the inactive selection's fill, #c2e0f5 /
/// #1b4155 (`selection_inactive_background`: platform-facts.md (§2.1.3)), and
/// text, `colors.selection`'s unfocused pair, no hover outline, and under the
/// pointer the Inactive Highlight `lighter(110)` in Qt's 16 bits, #d8efff /
/// #1e485e (`L3`; kde-more.md K307, measured; the 8-bit #1b4155 gives
/// #1e475d).
#[test]
fn a_selected_row_in_a_view_without_the_focus_takes_the_inactive_selection() -> TestResult {
    let [light, dark] = both_schemes();
    for (theme, inactive, hovered) in [
        (light, [0xc2, 0xe0, 0xf5, 0xff], 0xd8efff),
        (dark, [0x1b, 0x41, 0x55, 0xff], 0x1e485e),
    ] {
        let scheme = theme.context.scheme;
        let selection = theme.colors.selection;
        let background = selection
            .unfocused_background
            .ok_or("no unfocused selection")?;
        let foreground = selection
            .unfocused_foreground
            .ok_or("no unfocused selection text")?;
        assert_eq!(background.to_srgb8(), inactive, "{scheme:?}");
        for alternate in [false, true] {
            let query = |state| ListQuery::new(state).alternate(alternate);
            let row = theme.list.highlight(query(UNFOCUSED_SELECTED));
            assert_eq!(row.fill, Paint::Solid(background), "{scheme:?}");
            // kde.md D38: its outline is its own fill's colour.
            assert_eq!(outline_color(&row.stroke), Some(background), "{scheme:?}");
            assert_eq!(
                theme
                    .list
                    .highlight(query(UNFOCUSED_SELECTED.union(WidgetState::HOVER)))
                    .fill,
                Paint::Solid(hex(hovered)),
                "{scheme:?}"
            );
            assert_eq!(
                theme.list.item_label(query(UNFOCUSED_SELECTED)).color,
                foreground,
                "{scheme:?}"
            );
            assert_eq!(
                theme.list.item_label(query(WidgetState::SELECTED)).color,
                selection.foreground,
                "{scheme:?}"
            );
        }
    }
    Ok(())
}

/// `S1`, the groove's line along its inner edge: `Text` at alpha
/// frameContrast, #232629 / #fcfcfc at 0.2 as Qt's raster lays it
/// ([`raster_fill`]), 1 px, inside the groove, on its top
/// row when horizontal in both directions, on its left column when vertical
/// from left to right and on its right column from right to left
/// (`Style::drawScrollBarComplexControl`, breezestyle.cpp:8213-8232 at breeze
/// f0b1d75; `QStyle::alignedRect`, qstyle.cpp:2180-2212 at qtbase v6.11.0).
#[test]
fn the_groove_s_line_is_on_the_bar_s_own_side_for_each_orientation_and_direction() {
    for (scheme, text) in [(Scheme::Light, 0x232629), (Scheme::Dark, 0xfcfcfc)] {
        for direction in [Direction::Ltr, Direction::Rtl] {
            let ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_direction(direction);
            let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let line = StrokeSide {
                width: 1.0,
                paint: Paint::Solid(raster_at(hex(text), FRAME_CONTRAST_DEFAULT as f32)),
            };
            let (left, right) = match direction {
                Direction::Ltr => (line.clone(), StrokeSide::default()),
                Direction::Rtl => (StrokeSide::default(), line.clone()),
            };
            let track = |orientation| {
                theme
                    .scrollbar
                    .track(StyleQuery::new(WidgetState::NONE).orientation(orientation))
                    .stroke
            };
            assert_eq!(
                track(Orientation::Vertical),
                Stroke::sides(
                    StrokeSide::default(),
                    right,
                    StrokeSide::default(),
                    left,
                    StrokeAlign::Inside
                ),
                "{scheme:?} {direction:?}"
            );
            assert_eq!(
                track(Orientation::Horizontal),
                Stroke::sides(
                    line,
                    StrokeSide::default(),
                    StrokeSide::default(),
                    StrokeSide::default(),
                    StrokeAlign::Inside
                ),
                "{scheme:?} {direction:?}"
            );
        }
    }
}

/// `S2`, the handle's outline: a `PenWidth::Frame` pen of 1.001 px inside
/// the handle's box, on its rectangle inset by half a pen (kde.md U39: the
/// handle at columns 7..14, nothing outside), the fill ending at the pen's
/// centre line (kde-more.md K215), in the handle's own colour at
/// alpha frameContrast (`Helper::renderScrollBarHandle`, breezehelper.cpp:1274-1287, and
/// `scrollBarHandleColor`, :277-303 at breeze f0b1d75), as Qt's raster lays it
/// ([`raster_fill`]): WindowText, #232629 / #fcfcfc at 0.2, in a view without
/// the focus, with the pointer on the bar too; DecorationFocus, #3daee9 at
/// 0.2, in the view that has it; DecorationHover, #3daee9 at 0.2, hovered
/// and pressed in every view.
#[test]
fn the_handle_s_outline_is_its_own_colour_at_frame_contrast() {
    let [light, dark] = both_schemes();
    for (theme, text) in [(light, 0x232629), (dark, 0xfcfcfc)] {
        let scheme = theme.context.scheme;
        let pen = |rgb| {
            Stroke::uniform_aligned(
                1.001,
                raster_at(hex(rgb), FRAME_CONTRAST_DEFAULT as f32),
                StrokeAlign::Center,
            )
        };
        let stroke = |state| theme.scrollbar.thumb(state).stroke;
        assert_eq!(stroke(WidgetState::NONE), pen(0x3daee9), "{scheme:?}");
        for state in [WidgetState::UNFOCUSED_VIEW, BAR_HOVER_UNFOCUSED] {
            assert_eq!(stroke(state), pen(text), "{scheme:?} {state:?}");
        }
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
                assert_eq!(
                    stroke(state.union(view)),
                    pen(0x3daee9),
                    "{scheme:?} {state:?} {view:?}"
                );
            }
        }
    }
}

/// Core C10.1 (design run 11, ruling 2; kde-more.md K199): the bar's factor reaches the handle's
/// fill alone: Breeze sets the pen's alpha absolutely (breezehelper.cpp `renderScrollBarHandle` at
/// breeze v6.8.4), so the line is the same with and without the pointer on the bar in every state
/// the handle's rules name.
#[test]
fn the_pointer_on_the_bar_leaves_the_handle_s_line() {
    for theme in both_schemes() {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::HOVER | WidgetState::PRESSED,
        ] {
            for view in [WidgetState::NONE, WidgetState::UNFOCUSED_VIEW] {
                let off_bar = theme.scrollbar.thumb(state | view);
                let on_bar = theme
                    .scrollbar
                    .thumb(state | view | WidgetState::HOVER_WITHIN);
                assert_ne!(off_bar.stroke, Stroke::None);
                assert_eq!(
                    off_bar.stroke, on_bar.stroke,
                    "{:?} {state:?} {view:?}",
                    theme.context.scheme
                );
                assert_ne!(off_bar.fill, on_bar.fill, "{state:?} {view:?}");
            }
        }
    }
}

/// The handle's corners are one radius in every state, 4.0 on its path
/// (probe FP2; breezehelper.cpp:1274-1287 at breeze f0b1d75), and the
/// outline of every slider and progress bar groove, and of
/// the value part in it, is centred on the edge of its fill:
/// `renderSliderGroove` and `renderProgressBarGroove` draw a brush and the
/// `PenWidth::Frame` pen, 1.001, on the rectangle inset by 0.5 (kde.md B1, B2,
/// B3; breezehelper.cpp at breeze v6.8.4;
/// kde-more.md K130, K215: the groove at rows 7 to 12, nothing outside them).
#[test]
fn the_handle_is_a_pill_and_the_grooves_fill_to_their_line_s_centre() {
    for theme in both_schemes() {
        for state in [
            WidgetState::NONE,
            WidgetState::UNFOCUSED_VIEW,
            BAR_HOVER_UNFOCUSED,
            WidgetState::HOVER,
            WidgetState::PRESSED,
        ] {
            // one radius, 4.0 on the path (probe FP2), cut across the bar by the path builder
            assert_eq!(
                theme.scrollbar.thumb(state).corners,
                Corners::uniform(4.0 + 1.001 / 2.0),
                "{state:?}"
            );
        }
        for (name, stroke) in [
            (
                "progress_bar.track",
                theme.progress_bar.track(WidgetState::NONE).stroke,
            ),
            (
                "progress_bar.fill",
                theme.progress_bar.fill(WidgetState::NONE).stroke,
            ),
            ("slider.track", theme.slider.track(WidgetState::NONE).stroke),
            (
                "slider.track disabled",
                theme.slider.track(WidgetState::DISABLED).stroke,
            ),
            (
                "slider.active_track",
                theme.slider.active_track(WidgetState::NONE).stroke,
            ),
        ] {
            assert!(
                matches!(
                    stroke,
                    Stroke::Uniform {
                        width: 1.001,
                        align: StrokeAlign::Center,
                        ..
                    }
                ),
                "{name}: {stroke:?}"
            );
        }
    }
}

/// `L4`, a row's padding: a text-only row's content inset from the row's
/// rectangle in the viewport, 6 left and right (a framed view's highlight
/// margin 1, Breeze's `ItemView_ItemPaddingWidth` 2 and Qt's text margin 3)
/// and 3 above and below (the margin 1 and `ItemView_ItemPaddingHeight` 2)
/// (kde-more.md K150; kde.md D42; breezehelper.cpp:1759-1799,
/// breezemetrics.h:157-165, breezestyle.cpp:1060-1084 at breeze f0b1d75;
/// qcommonstyle.cpp:1002-1007 at qtbase v6.11.0).
#[test]
fn a_row_s_content_is_inset_by_the_margin_breeze_s_padding_and_qt_s_text_margin() {
    for theme in both_schemes() {
        for alternate in [false, true] {
            let row = theme
                .list
                .row(ListQuery::new(WidgetState::NONE).alternate(alternate));
            assert_eq!(row.padding, Edges::symmetric(3.0, 6.0), "{alternate}");
            assert!(row.stated.contains(
                PartStated::PADDING_TOP
                    | PartStated::PADDING_RIGHT
                    | PartStated::PADDING_BOTTOM
                    | PartStated::PADDING_LEFT
            ));
        }
    }
}

/// `Z2`: no source gives KDE's dialog size limits (spec §5, "Issue #4's
/// leftovers and their homes"), so the panel states neither.
#[test]
fn the_dialog_states_no_size_limits() {
    for theme in both_schemes() {
        assert_eq!(theme.dialog.panel.min_size, [None, None]);
        assert_eq!(theme.dialog.panel.max_size, [None, None]);
    }
}

/// `stroke` with its left and right sides swapped, where it has sides.
fn mirrored_stroke(stroke: Stroke) -> Stroke {
    match stroke {
        Stroke::Complex(sides) => Stroke::sides(
            sides.top.clone(),
            sides.left.clone(),
            sides.bottom.clone(),
            sides.right.clone(),
            sides.align,
        ),
        other => other,
    }
}

/// Right to left: the theme from left to right with every per-side value
/// mirrored, the menu item's, the status bar's, the combo box's and the
/// check box's and radio button's container's padding (stated for a
/// left-to-right layout), the vertical scroll bar's line
/// (`S1`), the sidebar's line (kde-more.md K167), the colour combo box's
/// swatch (K133), the segments' outer
/// corners (K26), the tab bar's padding (K814) and the title bar icon's
/// margin (K972: the title bar's direction is the application's where
/// `decoration_direction` is none), in every state; nothing else differs.
#[test]
fn right_to_left_is_left_to_right_mirrored() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let ltr = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let rtl = Theme::preset(Preset::KdeBreeze).resolve(&ctx.with_direction(Direction::Rtl));
        let padded = |part: PartStyle| PartStyle {
            padding: physical_edges(part.padding, Direction::Rtl),
            ..part
        };
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
        ] {
            assert_eq!(
                rtl.menu.item(state),
                padded(ltr.menu.item(state)),
                "{scheme:?} {state:?}"
            );
        }
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::OPEN,
            WidgetState::DISABLED,
        ] {
            assert_eq!(
                rtl.combo_box.field(state),
                padded(ltr.combo_box.field(state)),
                "{scheme:?} {state:?}"
            );
        }
        assert_eq!(rtl.status_bar.bar, padded(ltr.status_bar.bar.clone()));
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::UNFOCUSED_VIEW,
        ] {
            let query = |orientation| StyleQuery::new(state).orientation(orientation);
            let vertical = ltr.scrollbar.track(query(Orientation::Vertical));
            assert_eq!(
                rtl.scrollbar.track(query(Orientation::Vertical)),
                PartStyle {
                    stroke: mirrored_stroke(vertical.stroke.clone()),
                    ..vertical
                },
                "{scheme:?} {state:?}"
            );
            assert_eq!(
                rtl.scrollbar.track(query(Orientation::Horizontal)),
                ltr.scrollbar.track(query(Orientation::Horizontal)),
                "{scheme:?} {state:?}"
            );
            for orientation in [Orientation::Horizontal, Orientation::Vertical] {
                assert_eq!(
                    rtl.scrollbar.thumb(query(orientation)),
                    ltr.scrollbar.thumb(query(orientation)),
                    "{scheme:?} {state:?} {orientation:?}"
                );
            }
        }
        // kde-more.md K167: the sidebar's one line on the edge towards the content.
        for state in [WidgetState::NONE, WidgetState::FOCUS_WITHIN] {
            let side = ltr.sidebar.container(state);
            assert_eq!(
                rtl.sidebar.container(state),
                PartStyle {
                    stroke: mirrored_stroke(side.stroke.clone()),
                    ..side
                },
                "{scheme:?} {state:?}"
            );
        }
        // kde-more.md K26: the first segment's rounded corners are the leading ones.
        let segment = |theme: &ResolvedTheme, position| {
            theme
                .segmented_control
                .segment(StyleQuery::new(WidgetState::NONE).position(position))
                .corners
        };
        for (position, mirror) in [
            (GroupPosition::First, GroupPosition::Last),
            (GroupPosition::Last, GroupPosition::First),
            (GroupPosition::Single, GroupPosition::Single),
            (GroupPosition::Middle, GroupPosition::Middle),
        ] {
            assert_eq!(
                segment(&rtl, position),
                segment(&ltr, mirror),
                "{scheme:?} {position:?}"
            );
        }
        // kde-more.md K183: the check box's and the radio button's room on the leading side.
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::CHECKED] {
            assert_eq!(
                rtl.checkbox.container(state),
                padded(ltr.checkbox.container(state)),
                "{scheme:?} {state:?}"
            );
            assert_eq!(
                rtl.radio.container(state),
                padded(ltr.radio.container(state)),
                "{scheme:?} {state:?}"
            );
        }
        assert_ne!(rtl.menu, ltr.menu, "{scheme:?}");
        assert_ne!(rtl.combo_box, ltr.combo_box, "{scheme:?}");
        assert_ne!(rtl.status_bar, ltr.status_bar, "{scheme:?}");
        assert_ne!(rtl.scrollbar, ltr.scrollbar, "{scheme:?}");
        assert_ne!(rtl.checkbox, ltr.checkbox, "{scheme:?}");
        assert_ne!(rtl.radio, ltr.radio, "{scheme:?}");
        // kde-more.md K742: the expander header's sides, the exact mirror.
        let header = |theme: &ResolvedTheme| theme.expander.header(WidgetState::NONE).padding;
        let (rtl_header, ltr_header) = (header(&rtl), header(&ltr));
        assert_eq!(
            (rtl_header.left, rtl_header.right),
            (ltr_header.right, ltr_header.left),
            "{scheme:?}"
        );
        assert_ne!(rtl.expander, ltr.expander, "{scheme:?}");
        // kde-more.md K814: a framed tab bar's first tab 1 in from the leading edge.
        for query in [
            TabQuery::new(WidgetState::NONE),
            TabQuery::new(WidgetState::NONE).variant(TabVariant::Document),
        ] {
            assert_eq!(rtl.tab.bar(query), padded(ltr.tab.bar(query)), "{scheme:?}");
        }
        assert_ne!(rtl.tab, ltr.tab, "{scheme:?}");
        // kde-more.md K341: a tab's close button keeps its room on the label's side.
        let close = |theme: &ResolvedTheme| theme.tab.close_button(WidgetState::NONE).margin;
        assert_ne!(close(&rtl), close(&ltr), "{scheme:?}");
        assert_eq!(close(&rtl), physical_edges(close(&ltr), Direction::Rtl));
        // kde-more.md K1283: an unselected end tab's round corner is at its bar's end: a tab's
        // upper left corner right to left is its upper right one left to right, alone in its bar
        // and selected too; nothing else of it differs.
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::SELECTED,
            WidgetState::DISABLED,
        ] {
            for position in [
                GroupPosition::Single,
                GroupPosition::First,
                GroupPosition::Middle,
                GroupPosition::Last,
            ] {
                let query = TabQuery::new(state).position(position);
                let tab = ltr.tab.tab(query);
                let radius = match tab.corners.radius {
                    CornerRadius::PerCorner {
                        top_left,
                        top_right,
                        bottom_right,
                        bottom_left,
                    } => CornerRadius::PerCorner {
                        top_left: top_right,
                        top_right: top_left,
                        bottom_right: bottom_left,
                        bottom_left: bottom_right,
                    },
                    even => even,
                };
                let mirrored = PartStyle {
                    corners: Corners {
                        radius,
                        ..tab.corners
                    },
                    ..tab
                };
                assert_eq!(
                    rtl.tab.tab(query),
                    mirrored,
                    "{scheme:?} {state:?} {position:?}"
                );
            }
        }
        // kde-more.md K972: the title bar lies in its own direction, which is the application's
        // where `decoration_direction` is none, so the icon's margin swaps as every per-side
        // value does.
        let icon = crate::window::CaptionButtonKind::WindowIcon;
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            let rtl_box = rtl.window.caption_button(icon, state);
            let ltr_box = ltr.window.caption_button(icon, state);
            let mut stated = ltr_box
                .stated
                .difference(PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT);
            if ltr_box.stated.contains(PartStated::MARGIN_LEFT) {
                stated |= PartStated::MARGIN_RIGHT;
            }
            if ltr_box.stated.contains(PartStated::MARGIN_RIGHT) {
                stated |= PartStated::MARGIN_LEFT;
            }
            assert_eq!(
                rtl_box,
                PartStyle {
                    margin: physical_edges(ltr_box.margin, Direction::Rtl),
                    stated,
                    ..ltr_box.clone()
                },
                "{scheme:?} {state:?}"
            );
        }
        assert_ne!(rtl.window, ltr.window, "{scheme:?}");
        // kde-more.md K822: a checkable row's box states its sides left to right alone.
        assert_ne!(rtl.list.item_check, ltr.list.item_check, "{scheme:?}");
        let mut rest = ltr.clone();
        rest.list.item_check = rtl.list.item_check.clone();
        rest.window.caption_button = rtl.window.caption_button.clone();
        rest.tab.bar = rtl.tab.bar.clone();
        rest.tab.tab = rtl.tab.tab.clone();
        rest.tab.close_button = rtl.tab.close_button.clone();
        rest.expander = rtl.expander.clone();
        rest.context = rtl.context.clone();
        rest.checkbox = rtl.checkbox.clone();
        rest.radio = rtl.radio.clone();
        rest.menu = rtl.menu.clone();
        rest.combo_box = rtl.combo_box.clone();
        rest.status_bar = rtl.status_bar.clone();
        rest.scrollbar = rtl.scrollbar.clone();
        rest.sidebar = rtl.sidebar.clone();
        rest.segmented_control = rtl.segmented_control.clone();
        assert_eq!(rest, rtl, "{scheme:?}");
    }
}

/// The text scale of the test below.
const TEXT_SCALE_TWO: f32 = 2.0;

/// The text scale is linear on KDE (spec §6, resolution step 2): at 2.0 every
/// font size is the size converted at the font DPI times 2, then rounded as
/// Qt rounds it, so the 10 pt body is 27 px (26.67 rounded), not twice the
/// rounded 13 px; every line height is Qt's text line at that whole-pixel
/// size (kde-more.md K173), Hack's for the monospace font; each
/// `defined_size` stays the unscaled size; nothing but the text changes.
#[test]
fn at_text_scale_2_every_font_size_is_doubled_before_qt_s_rounding() -> TestResult {
    use crate::window::WindowState;

    for scheme in [Scheme::Light, Scheme::Dark] {
        let ctx = ThemeContext::default().with_scheme(scheme);
        let base = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let double = Theme::preset(Preset::KdeBreeze).resolve(&ctx.with_text_scale(TEXT_SCALE_TWO));
        assert_eq!(base.typography.body.size_px, 13.0, "{scheme:?}");
        assert_eq!(double.typography.body.size_px, 27.0, "{scheme:?}");
        let slots = |t: &ResolvedTheme| -> Result<Vec<TextStyle>, String> {
            let entry = |slot: &Option<TextStyle>, name: &str| {
                slot.clone().ok_or_else(|| format!("no {name}"))
            };
            Ok(vec![
                t.typography.body.clone(),
                t.typography.monospace.clone(),
                entry(&t.typography.title1, "title1")?,
                entry(&t.typography.headline, "headline")?,
                entry(&t.typography.caption, "caption")?,
                t.button.label(ButtonQuery::new(WidgetState::NONE)),
                t.menu.item_label(WidgetState::NONE),
                t.window.title(WindowState::default()),
            ])
        };
        for (one, two) in slots(&base)?.into_iter().zip(slots(&double)?) {
            let size = one.defined_size.ok_or("no defined size")?;
            assert_eq!(two.defined_size, Some(size), "{scheme:?}");
            assert_eq!(
                two.size_px,
                qt_whole_px(size.to_logical_px(FONT_DPI) * TEXT_SCALE_TWO),
                "{scheme:?} {size:?}"
            );
            assert!(two.stated.contains(TextStated::LINE_HEIGHT), "{scheme:?}");
            let metrics = if &*two.family == MONO_FAMILY {
                MONO_FACE
            } else {
                FONT_FACE
            };
            assert_eq!(
                two.line_height,
                text_line_px(&face(&metrics), two.size_px),
                "{scheme:?} {size:?}"
            );
        }
        let rest = ButtonQuery::new(WidgetState::NONE);
        assert_eq!(double.button.label(rest).line_height, 37.0, "{scheme:?}");
        assert_eq!(
            double.button.body(rest),
            base.button.body(rest),
            "{scheme:?}"
        );
        let row = ListQuery::new(WidgetState::NONE);
        assert_eq!(double.list.row(row), base.list.row(row), "{scheme:?}");
        assert_eq!(double.layout, base.layout, "{scheme:?}");
        assert_eq!(double.icons, base.icons, "{scheme:?}");
    }
    Ok(())
}

/// Motion: `MotionPreference::None`, or the system's animation scale
/// (KDE's `AnimationDurationFactor`) at 0, sets the dialog's entrance to
/// `DialogEntranceStyle::None` (spec §6, resolution step 2); Kirigami's
/// `FadeRise` stays under full motion, under a scale above 0 and under
/// `MotionPreference::Reduced`, for which KDE states no policy. The two
/// motion tokens the preset states, `fast`, Breeze's 100 ms in 10 steps, and
/// `standard`, Kirigami's 200 ms, take 0 ms without motion and are scaled by
/// the animation scale.
#[test]
fn no_motion_or_an_animation_scale_of_0_removes_the_dialog_s_entrance() {
    let fast = |duration_ms: u32| MotionTokens {
        fast: Some(Transition {
            duration_ms,
            delay_ms: 0,
            timing: Timing::Steps(10),
        }),
        standard: Some(Transition {
            duration_ms: duration_ms * 2,
            delay_ms: 0,
            timing: Timing::QuadInOut,
        }),
        ..MotionTokens::default()
    };
    let resolve = |motion: MotionPreference, animation_scale: Option<f32>| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                animation_scale,
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light().with_motion(motion))
    };
    for (motion, scale) in [
        (MotionPreference::None, None),
        (MotionPreference::Full, Some(0.0)),
        (MotionPreference::Reduced, Some(0.0)),
    ] {
        let theme = resolve(motion, scale);
        assert_eq!(
            theme.dialog.entrance,
            Some(DialogEntranceStyle::None),
            "{motion:?} {scale:?}"
        );
        assert_eq!(theme.motion_tokens, fast(0), "{motion:?}");
    }
    for (motion, scale, ms) in [
        (MotionPreference::Full, None, 100),
        (MotionPreference::Full, Some(0.5), 50),
        (MotionPreference::Reduced, None, 100),
    ] {
        let theme = resolve(motion, scale);
        assert_eq!(
            theme.dialog.entrance,
            Some(DialogEntranceStyle::FadeRise),
            "{motion:?} {scale:?}"
        );
        assert_eq!(theme.motion_tokens, fast(ms), "{motion:?}");
    }
}

/// Full motion at the scale 1, Breeze's animations in their 100 ms.
const FULL_MOTION: KdeMotion = KdeMotion {
    motion: Motion::Scaled(1.0),
    breeze_ms: 100,
    breeze_steps: Timing::Steps(ANIMATION_STEPS),
};

/// The durations of a kde-breeze theme's animations under `overrides`: Breeze's own (`motion_tokens.fast`,
/// a push button's and a tab's fade, and a check box's per-flag fade), then Kirigami's dialog,
/// then the busy bar's period.
fn durations(overrides: SystemOverrides) -> ([u32; 4], u32, Option<u32>) {
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(overrides)
        .resolve(&ThemeContext::light());
    let transition = |style: PartStyle| style.transition.map_or(u32::MAX, |t| t.duration_ms);
    let flag = |style: PartStyle| {
        style
            .fades
            .as_deref()
            .and_then(|fades| fades.first())
            .map_or(u32::MAX, |fade| fade.transition.duration_ms)
    };
    (
        [
            theme.motion_tokens.fast.map_or(u32::MAX, |t| t.duration_ms),
            transition(theme.button.body(ButtonQuery::new(WidgetState::NONE))),
            transition(theme.tab.tab(WidgetState::NONE)),
            flag(theme.checkbox.indicator(WidgetState::NONE)),
        ],
        theme
            .dialog
            .entrance_transition
            .map_or(u32::MAX, |t| t.duration_ms),
        theme.progress_bar.indeterminate_period_ms,
    )
}

/// The timings of the animations [`durations`] reads, in its order, and their durations.
fn timings(overrides: SystemOverrides) -> [(Option<Timing>, u32); 4] {
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(overrides)
        .resolve(&ThemeContext::light());
    let of = |t: Option<Transition>| (t.map(|t| t.timing), t.map_or(u32::MAX, |t| t.duration_ms));
    [
        of(theme.motion_tokens.fast),
        of(theme
            .button
            .body(ButtonQuery::new(WidgetState::NONE))
            .transition),
        of(theme.tab.tab(WidgetState::NONE).transition),
        of(theme
            .checkbox
            .indicator(WidgetState::NONE)
            .fades
            .as_deref()
            .and_then(|fades| fades.first())
            .map(|fade| fade.transition)),
    ]
}

/// Probes Q7 and Q9 (K516, K524 to K527, measured on a check box's, a field's, a slider
/// handle's and a push button's fades): Breeze's digitized animations take `breezerc`'s
/// `AnimationSteps` (1, 5, 10, 20), their duration unchanged, at the factor 0.5 too, and are
/// linear where it is 0, as the reader reads 0 and below; a tab bar's two stay linear (K49).
/// Probe Q29 (K722, measured at 5 and 10 and absent): a scroll bar's handle, a header section,
/// a spin box's arrow and a tool button's leaving fade take them too.
#[test]
fn breeze_s_digitized_animations_take_breezerc_s_steps() {
    for (steps, scale, shown, ms) in [
        (None, None, Timing::Steps(10), 100),
        (Some(5), None, Timing::Steps(5), 100),
        (Some(20), None, Timing::Steps(20), 100),
        (Some(1), None, Timing::Steps(1), 100),
        (Some(0), None, Timing::Linear, 100),
        (Some(5), Some(0.5), Timing::Steps(5), 50),
    ] {
        let overrides = SystemOverrides {
            kde_style_animation_steps: steps,
            animation_scale: scale,
            ..SystemOverrides::default()
        };
        let stepped = (Some(shown), ms);
        assert_eq!(
            timings(overrides.clone()),
            [stepped, stepped, (Some(Timing::Linear), ms), stepped],
            "{steps:?} {scale:?}"
        );
        assert_eq!(
            probe_q29_timings(overrides),
            [stepped; 5],
            "{steps:?} {scale:?}"
        );
    }
}

/// The timings of the digitized animations probe Q29 read (K722): a scroll bar handle's and a
/// header section's transition, a tool button's two leaving fades and a spin box arrow's fade.
fn probe_q29_timings(overrides: SystemOverrides) -> [(Option<Timing>, u32); 5] {
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(overrides)
        .resolve(&ThemeContext::light());
    let of = |t: Option<Transition>| (t.map(|t| t.timing), t.map_or(u32::MAX, |t| t.duration_ms));
    let button = theme.toolbar.button(WidgetState::NONE);
    let fade = |n: usize| {
        button
            .fades
            .as_deref()
            .and_then(|fades| fades.get(n))
            .map(|fade| fade.transition)
    };
    [
        of(theme.scrollbar.thumb(WidgetState::NONE).transition),
        of(theme
            .list
            .header(ListQuery::new(WidgetState::NONE))
            .transition),
        of(fade(0)),
        of(fade(1)),
        of(theme
            .input
            .step_arrow(WidgetState::NONE)
            .fades
            .as_deref()
            .and_then(|fades| fades.first())
            .map(|fade| fade.transition)),
    ]
}

/// Probe Q3 (K481 to K483; K84, K85): a submenu opens where the session places it. Under
/// KWin Wayland, Plasma 6.8's only session and so the place without a reader, it overlaps its
/// menu by 4 px, its top edge level with the item's, from left to right and, by the virtual
/// KWin's run (K913), from right to left; on X11 by 5 px, its first item level with the item,
/// the panel 4 px higher, and from right to left by 4 px (probe Q35, K775), its first item level
/// with the item.
#[test]
fn a_submenu_opens_where_the_session_places_it() {
    for (x11, direction, offset) in [
        (None, Direction::Ltr, Some([-4.0, 0.0])),
        (Some(false), Direction::Ltr, Some([-4.0, 0.0])),
        (Some(true), Direction::Ltr, Some([-5.0, -4.0])),
        (None, Direction::Rtl, Some([-4.0, 0.0])),
        (Some(false), Direction::Rtl, Some([-4.0, 0.0])),
        (Some(true), Direction::Rtl, Some([-4.0, -4.0])),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(SystemOverrides {
                    kde_x11_session: x11,
                    ..SystemOverrides::default()
                })
                .resolve(&ctx.with_direction(direction));
            assert_eq!(theme.menu.submenu_offset, offset, "{x11:?} {direction:?}");
        }
    }
}

/// Probe M (K593 to K595): a mnemonic's line shows while Alt is held where the reader reads
/// no `MnemonicsMode` (breezerc absent) and as the reader reads it where it does; the other
/// presets state their own platform's.
#[test]
fn a_mnemonic_s_line_follows_breeze_s_mode() {
    for (read, shown) in [
        (None, MnemonicUnderline::WhileAltHeld),
        (
            Some(MnemonicUnderline::WhileAltHeld),
            MnemonicUnderline::WhileAltHeld,
        ),
        (Some(MnemonicUnderline::Always), MnemonicUnderline::Always),
        (Some(MnemonicUnderline::Never), MnemonicUnderline::Never),
    ] {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(SystemOverrides {
                    mnemonic_underline: read,
                    ..SystemOverrides::default()
                })
                .resolve(&ctx);
            assert_eq!(theme.typography.mnemonic_underline, Some(shown), "{read:?}");
        }
    }
    for &preset in Preset::ALL {
        let stated = Theme::preset(preset)
            .resolve(&ThemeContext::light())
            .typography
            .mnemonic_underline;
        let want = match preset {
            // gnome.md E26
            Preset::KdeBreeze | Preset::Adwaita => Some(MnemonicUnderline::WhileAltHeld),
            // windows.md E24
            Preset::Windows11 => Some(MnemonicUnderline::Never),
            // docs/todo_v0.8.4_desktops-spec.md §2.1: no mnemonics
            Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => {
                Some(MnemonicUnderline::NoMnemonics)
            }
            _ => None,
        };
        assert_eq!(stated, want, "{preset:?}");
    }
}

/// Probe Q5 (K497 to K499, measured on a tab's hover fade): Breeze's animations last
/// `breezerc`'s `AnimationsDuration` where kdeglobals states no factor (the reader then gives it),
/// and 100 ms times the factor where it does (the reader then does not); `AnimationsEnabled`
/// false ends them at once. Kirigami's animations follow the factor alone, and the busy bar's
/// period none of these (K494, K495). Overrides holding both a factor and a duration, as the
/// reader never gives them, take the factor (K499: 100 ms times 0.5, not 400 ms times it).
#[test]
fn breeze_s_animations_follow_breezerc_and_the_factor() {
    let with = |enabled, duration, scale| SystemOverrides {
        kde_style_animations_enabled: enabled,
        kde_style_animations_duration_ms: duration,
        animation_scale: scale,
        ..SystemOverrides::default()
    };
    for (overrides, breeze, kirigami) in [
        (with(None, None, None), 100, 200),
        (with(None, Some(400), None), 400, 200),
        (with(None, Some(50), None), 50, 200),
        (with(Some(true), Some(200), None), 200, 200),
        (with(None, None, Some(0.5)), 50, 100),
        (with(Some(false), None, None), 0, 200),
        (with(Some(false), Some(400), None), 0, 200),
        (with(Some(false), None, Some(0.5)), 0, 100),
        (with(None, Some(400), Some(0.5)), 50, 100),
        (with(None, Some(400), Some(1.0)), 100, 200),
        // A scale the motion does not take, below 0 or not a number, sets nothing aside.
        (with(None, Some(400), Some(-1.0)), 400, 200),
        (with(None, Some(400), Some(f32::NAN)), 400, 200),
    ] {
        let label = format!("{overrides:?}");
        assert_eq!(
            durations(overrides),
            ([breeze; 4], kirigami, Some(PROGRESS_BUSY_PERIOD_MS)),
            "{label}"
        );
    }
}

/// Probe Q5 (K490, K492, measured): a busy bar's stripes take `breezerc`'s
/// `ProgressBarBusyStepDuration` for one period and stand still, a period of 0, where its
/// `ProgressBarAnimated` is false; Breeze's animations keep their 100 ms.
#[test]
fn the_busy_bar_s_period_follows_breezerc() {
    let with = |animated, step| SystemOverrides {
        kde_progress_bar_animated: animated,
        kde_progress_bar_busy_step_ms: step,
        ..SystemOverrides::default()
    };
    for (overrides, period) in [
        (with(None, Some(400)), 400),
        (with(Some(true), Some(1600)), 1600),
        (with(Some(true), None), PROGRESS_BUSY_PERIOD_MS),
        (with(Some(false), None), 0),
        (with(Some(false), Some(400)), 0),
    ] {
        let label = format!("{overrides:?}");
        assert_eq!(
            durations(overrides),
            ([100; 4], 200, Some(period)),
            "{label}"
        );
    }
}

/// Probe Q9 (K532, measured on Qt Widgets' busy bar, its paints every 15 to 17 ms): Breeze
/// takes every step duration as written and moves the stripes 28 × 16 / d px a frame, which is
/// seen as the nearer pair's move, wrapped into (−14, 14] px. The seven readings: 2, 8 and 16 ms
/// still, 5 ms rightwards at about 80 ms a pair (seen 80 to 85), 15 ms rightwards (fitted 240.0),
/// 17 ms leftwards (fitted 272.2), 30 ms half a pair a frame, leftwards at 34 ms (fitted 34.3);
/// from 32 ms up the period is d, rightwards; 0 and 1 still (K515).
#[test]
fn a_short_busy_step_is_seen_folded_by_breeze_s_frames() {
    for (step, period, reversed) in [
        (2, 0, false),
        (5, 80, false),
        (8, 0, false),
        (15, 240, false),
        (16, 0, false),
        (17, 272, true),
        (30, 34, true),
        (0, 0, false),
        (1, 0, false),
        (32, 32, false),
        (33, 33, false),
        (250, 250, false),
        (800, 800, false),
        (u32::MAX, u32::MAX, false),
    ] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                kde_progress_bar_busy_step_ms: Some(step),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::dark());
        assert_eq!(
            (
                theme.progress_bar.indeterminate_period_ms,
                theme.progress_bar.indeterminate_reversed
            ),
            (Some(period), Some(reversed)),
            "{step}"
        );
    }
}

// ---------------------------------------------------------------------------
// The palette and the explicit accent (spec §8, *Palette*, *Explicit accent*)
// ---------------------------------------------------------------------------

/// The 8-bit opaque colour `0xRRGGBB`.
fn hex(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_srgb8(r, g, b, u8::MAX)
}

/// `c` at Blend_Value as Qt's raster lays it ([`raster_fill`]).
fn raster(c: Color) -> Color {
    raster_at(c, BLEND_VALUE)
}

/// `c` at `alpha` as Qt's raster lays it, as [`raster`].
fn raster_at(c: Color, alpha: f32) -> Color {
    raster_fill(rgba(c), alpha)
}

/// The 8-bit opaque pixel `0xRRGGBB` of `c`.
fn rgb8(c: Color) -> u32 {
    let [r, g, b, _] = c.to_srgb8();
    u32::from_be_bytes([0, r, g, b])
}

/// The 8-bit premultiplied source `[r, g, b, a]` of the stated paint `c`: a
/// paint stated as Qt's raster source ([`raster_fill`]) gives its own source
/// back.
fn source8(c: Color) -> [u8; 4] {
    let byte = |x: f32| (x * 255.0).round() as u8;
    [byte(c.r * c.a), byte(c.g * c.a), byte(c.b * c.a), byte(c.a)]
}

/// The 8-bit pixel `0xRRGGBB` of the opaque `ground` after the 8-bit
/// premultiplied `source` laid in `coverages` passes ([`raster_composite`]);
/// `None` for a coverage above 255 or a source no raster lays.
fn passes8(ground: u32, source: [u8; 4], coverages: &[u32]) -> Option<u32> {
    let coverages = coverages
        .iter()
        .map(|&c| u8::try_from(c).ok())
        .collect::<Option<Vec<u8>>>()?;
    let [_, r, g, b] = ground.to_be_bytes();
    let [r, g, b] = raster_composite([r, g, b], source, &coverages)?;
    Some(u32::from_be_bytes([0, r, g, b]))
}

/// The coverage of a pixel a paint covers half of, in 255ths: 128, the
/// brush's coverage probe H4 (a) read by a white mask on a list's straight
/// sides (K461), which gives the measured pixels of K219's, K275's and
/// C12.4's half-covered lines; a table's half pen on the bottom and right side
/// fits 127 (K275, K306), and a list's line there is a pen over 252, read the
/// same way ([`a_hovered_disabled_row_shows_k275_s_pixels`]).
const HALF: u32 = 128;

/// The 8-bit pixel `0xRRGGBB` of the stated `paint` laid source-over on the
/// opaque pixel `ground` over `coverage` of 255 of the pixel, as Qt's 8-bit
/// premultiplied raster lays a paint ([`raster_composite`]): its source
/// scaled by the coverage, each channel `s + bytemul(ground, 255 - sa)`, the
/// result in 8 bits; `None` where no raster lays it ([`passes8`]).
fn lay8(ground: u32, paint: Color, coverage: u32) -> Option<u32> {
    passes8(ground, source8(paint), &[coverage])
}

/// The 8-bit pixel `0xRRGGBB` of the stated `paint` composited source-over
/// in floating point on the opaque pixel `ground`, rounded once, as a
/// toolkit that blends the colour as stored lays it.
fn float8(ground: u32, paint: Color) -> u32 {
    rgb8(paint.composite_over(hex(ground)))
}

/// A pixel of `ground` at a part's edge in Qt's 8-bit raster: `fill` over
/// `fill_coverage` of it, then `line` over `line_coverage` of it, each
/// landing in 8 bits ([`lay8`]).
fn edge8(
    ground: u32,
    fill: Color,
    line: Color,
    fill_coverage: u32,
    line_coverage: u32,
) -> Option<u32> {
    lay8(lay8(ground, fill, fill_coverage)?, line, line_coverage)
}

/// A disabled message's fill: the status line Qt holds as `line` laid at the
/// painter opacity [`STATUS_FILL_ALPHA`] through Qt's raster over the
/// Disabled Window, `window` under the effects `fx` (`status_disabled_look`).
fn message_layer(line: [u16; 4], window: Color, fx: &KdeStateEffects) -> Option<Color> {
    let line = line.map(|channel| f32::from(channel) / f32::from(u16::MAX));
    let ground = disabled_q(window, window, KdeRoleKind::Background, fx);
    raster_over(ground, line, STATUS_FILL_ALPHA).map(eight_bit)
}

/// The coverage, in 255ths, of a pixel under a 1 px line that the part's fill
/// covers, by where the fill ends: whole inside, half on the centre line,
/// none outside.
fn fill_coverage(align: StrokeAlign) -> u32 {
    match align {
        StrokeAlign::Inside => 255,
        StrokeAlign::Center => HALF,
        StrokeAlign::Outside => 0,
    }
}

/// A light palette whose every slot has a colour of its own.
fn distinct_palette() -> Palette {
    Palette {
        name: Arc::from("distinct"),
        scheme: Scheme::Light,
        window_bg: hex(0xf0e0d0),
        view_bg: hex(0xfaf5f0),
        surface_bg: hex(0xe8f0e8),
        header_bg: hex(0xd8d0f0),
        sidebar_bg: hex(0xe0f0f8),
        tooltip_bg: hex(0xf8f0c0),
        foreground: hex(0x201810),
        foreground_muted: hex(0x605850),
        border: hex(0xa09080),
        divider: hex(0xb0a8a0),
        accent: hex(0x8020c0),
        accent_fg: hex(0xfff8e0),
        selection_bg: hex(0x40a060),
        selection_fg: hex(0x002010),
        link: hex(0x1040a0),
        caret: hex(0xc04010),
        error: hex(0xc00020),
        warning: hex(0xc08000),
        success: hex(0x208020),
        info: hex(0x2080c0),
    }
}

/// The colours of `scheme` with `palette` and `accent` laid over them.
fn layered(scheme: SchemeColors, palette: Option<&Palette>, accent: Option<Color>) -> SchemeColors {
    let mut c = scheme;
    lay_layer_3_over(&mut c, palette, accent);
    c
}

/// A colour of [`SchemeColors`] with its name.
type Field = (&'static str, fn(&SchemeColors) -> Color);

/// The colours no accent setting replaces; a palette replaces the Button set's, the alternate rows'
/// and the Disabled group's among them, and keeps `shadow`, `find_highlight` and
/// `scrollbar_track`.
const KEPT: &[Field] = &[
    ("button_background", |c| c.button_background),
    ("button_foreground", |c| c.button_foreground),
    ("button_checked", |c| c.button_checked),
    ("button_frame", |c| c.button_frame),
    ("switch_frame", |c| c.switch_frame),
    ("switch_off", |c| c.switch_off),
    ("toolbar_button_checked", |c| c.toolbar_button_checked),
    ("list_alternate_row", |c| c.list_alternate_row),
    ("list_alternate_row_disabled", |c| {
        c.list_alternate_row_disabled
    }),
    ("shadow", |c| c.shadow),
    ("button_disabled_background", |c| {
        c.button_disabled_background
    }),
    ("button_disabled_foreground", |c| {
        c.button_disabled_foreground
    }),
    ("button_disabled_frame", |c| c.button_disabled_frame),
    ("button_disabled_default", |c| c.button_disabled_default),
    ("button_disabled_default_frame", |c| {
        c.button_disabled_default_frame
    }),
    ("button_disabled_checked", |c| c.button_disabled_checked),
    ("disabled_highlight", |c| c.disabled_highlight),
    ("list_selected_disabled_hover", |c| {
        c.list_selected_disabled_hover
    }),
    ("list_grid_disabled", |c| c.list_grid_disabled),
    ("refused_day_hover", |c| c.refused_day_hover),
    ("scrollbar_thumb_disabled", |c| c.scrollbar_thumb_disabled),
    ("scrollbar_thumb_disabled_bar_hover", |c| {
        c.scrollbar_thumb_disabled_bar_hover
    }),
    ("tab_disabled", |c| c.tab_disabled),
    ("group_box_disabled", |c| c.group_box_disabled),
    ("placeholder_disabled", |c| c.placeholder_disabled),
    ("progress_fill_disabled", |c| c.progress_fill_disabled),
    ("progress_disabled_frame", |c| c.progress_disabled_frame),
    ("flat_default_disabled", |c| c.flat_default_disabled),
    ("flat_checked_disabled", |c| c.flat_checked_disabled),
    ("list_header_rest_disabled_line", |c| {
        c.list_header_rest_disabled_line
    }),
    ("tag_disabled_checked", |c| c.tag_disabled_checked),
    ("tag_disabled_checked_frame", |c| {
        c.tag_disabled_checked_frame
    }),
    ("card_border_disabled", |c| c.card_border_disabled),
    ("card_shade_disabled", |c| c.card_shade_disabled),
    ("checkbox_pressed", |c| c.checkbox_pressed),
    ("combo_arrow", |c| c.combo_arrow),
    ("combo_arrow_disabled", |c| c.combo_arrow_disabled),
    ("window_alternate", |c| c.window_alternate),
    ("segment_disabled_selected", |c| c.segment_disabled_selected),
    ("find_highlight", |c| c.find_highlight),
    ("switch_disabled_off", |c| c.switch_disabled_off),
    ("switch_disabled_frame", |c| c.switch_disabled_frame),
    ("scrollbar_track", |c| c.scrollbar_track),
];

/// Under the palette, a colour of S §3.2 derived from the slots that replace
/// its settings, by its function: each named with the function's colour on
/// the palette's settings.
fn s_3_2_under_the_palette(p: &Palette) -> Vec<(&'static str, Color)> {
    let fx = BREEZE_DISABLED_EFFECTS;
    let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
    let (window, text) = (p.window_bg, p.foreground);
    let disabled_window = disabled(window, window, background, &fx);
    let [r, g, b, _] = disabled_q(window, window, background, &fx);
    vec![
        ("disabled_text", disabled(text, window, foreground, &fx)),
        (
            "checkbox_disabled_foreground",
            disabled(text, window, foreground, &fx),
        ),
        (
            "checkbox_disabled_checked",
            eight_bit(kcu_overlay(
                disabled_q(p.surface_bg, p.surface_bg, background, &fx),
                [r, g, b, BLEND_VALUE],
            )),
        ),
        ("groove", overlay(window, text, GROOVE_ALPHA)),
        ("tab_background", darker(window, TAB_DARKER)),
        ("tab_selected_background", window),
        ("tab_text", text),
        ("link_pressed", darker(p.link, LINK_PRESSED_DARKER)),
        ("arrow", mix(text, window, ARROW_SHADE)),
        (
            "arrow_disabled",
            eight_bit(kde_disabled_mix(rgba(text), rgba(window), &fx, ARROW_SHADE)),
        ),
        ("disabled_highlight", disabled_window),
        (
            "group_box_disabled",
            eight_bit(kcu_mix_qreal(
                disabled_q(window, window, background, &fx),
                disabled_q(p.view_bg, p.view_bg, background, &fx),
                MENU_PANEL_MIX,
            )),
        ),
        (
            "segment_disabled_selected_frame",
            disabled(p.accent, window, KdeRoleKind::Decoration, &fx),
        ),
        (
            "segment_disabled_foreground",
            disabled(p.foreground_muted, window, foreground, &fx),
        ),
        ("sidebar_hover", raster(p.selection_bg)),
        (
            "sidebar_hover_frame",
            raster_at(p.selection_bg, LIST_HOVER_OUTLINE_ALPHA),
        ),
        (
            "view_disabled_background",
            disabled(p.view_bg, p.view_bg, background, &fx),
        ),
        (
            "view_disabled_foreground",
            disabled(text, p.view_bg, foreground, &fx),
        ),
        ("card_shade", card_shade_of(held(rgba(p.view_bg)))),
        (
            "checkbox_checked_pressed",
            overlay(
                darker(p.surface_bg, CHECK_PRESSED_DARKER),
                p.selection_bg,
                BLEND_VALUE,
            ),
        ),
    ]
}

/// The names of the [`KEPT`] colours of `got` that differ from `want`'s.
fn moved(got: &SchemeColors, want: &SchemeColors) -> Vec<&'static str> {
    KEPT.iter()
        .filter(|(_, field)| field(got) != field(want))
        .map(|(name, _)| *name)
        .collect()
}

/// Plasma's accent run (rc1 `docs/facts/kde/accent.toml`, run 41158393408,
/// tolerance 0): over Breeze's own scheme, the accent, then the selection's
/// background and foreground, the link and DecorationFocus, DecorationHover
/// and ForegroundActive Plasma wrote.
const MEASURED_ACCENT_RUN: [(Scheme, u32, u32, u32, u32, u32); 4] = [
    (
        Scheme::Light,
        0xe5a50a,
        0xecbf53,
        0x000000,
        0xa77807,
        0xe5a50a,
    ),
    (
        Scheme::Light,
        0x5e2ca5,
        0x8e6bbf,
        0x000000,
        0x5e2ca5,
        0x5e2ca5,
    ),
    (
        Scheme::Dark,
        0xe5a50a,
        0xa67a0e,
        0x000000,
        0xe5a50a,
        0xe5a50a,
    ),
    (
        Scheme::Dark,
        0x5e2ca5,
        0x47257a,
        0xffffff,
        0xc7b8ed,
        0x5e2ca5,
    ),
];

fn context(scheme: Scheme) -> ThemeContext {
    ThemeContext::default().with_scheme(scheme)
}

/// An explicit accent over Breeze gives Plasma's measured colours.
#[test]
fn an_explicit_accent_writes_plasma_s_measured_colours() {
    for (scheme, accent, selection, text, link, decoration) in MEASURED_ACCENT_RUN {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_accent(hex(accent))
            .resolve(&context(scheme));
        let colors = &theme.colors;
        let what = format!("{scheme:?} #{accent:06x}");
        assert_eq!(colors.selection.background, hex(selection), "{what}");
        assert_eq!(colors.selection.foreground, hex(text), "{what}");
        assert_eq!(colors.link, hex(link), "{what}");
        assert_eq!(colors.accent.fill, hex(decoration), "{what}");
        assert_eq!(colors.info.fill, hex(decoration), "{what}");
        assert_eq!(
            solid(&theme.menu_bar.item(WidgetState::HOVER).fill),
            Some(hex(decoration)),
            "{what}: DecorationHover"
        );
        // The accent's text is the selection's; the caret stays the View set's text (kde.md R4).
        assert_eq!(colors.accent.foreground, hex(text), "{what}");
        assert_eq!(Some(colors.caret), colors.view.foreground, "{what}");
        assert_eq!(colors.text_selection.background, hex(selection), "{what}");
        assert_eq!(colors.focus_ring, focus_ring_of(hex(selection)), "{what}");
        assert_eq!(colors.info.origin, RoleOrigin::Native, "{what}");
    }
}

/// A derived colour that reads an accent setting follows the accent; one that
/// reads none keeps Breeze's colour; `S3` and the focused `S4` are derived
/// from the accent's DecorationFocus over Breeze's window colour.
#[test]
fn an_explicit_accent_moves_only_what_reads_its_settings() {
    let (_, accent, selection, ..) = MEASURED_ACCENT_RUN[0];
    let (accent, selection) = (hex(accent), hex(selection));
    let c = layered(LIGHT, None, Some(accent));
    assert_eq!(c.menu_hover, raster(accent));
    assert_eq!(c.tab_hover, raster_at(accent, TAB_HOVER_ALPHA));
    assert_eq!(
        c.button_pressed,
        mix(LIGHT.button_background, selection, PRESSED_BUTTON_MIX)
    );
    assert_eq!(c.focus_ring, focus_ring_of(selection));
    assert_ne!(c.list_row_hover, LIGHT.list_row_hover);
    assert_eq!(c.list_grid, LIGHT.list_grid);
    assert_eq!(c.scrollbar_thumb, LIGHT.scrollbar_thumb);
    assert_eq!(c.checkbox_frame, LIGHT.checkbox_frame);
    assert_eq!(c.toolbar_border, LIGHT.toolbar_border);
    assert_eq!(c.title_bar_background, LIGHT.title_bar_background);
    assert_ne!(c.accent, LIGHT.accent);
    // Plasma writes the accent into every set's decorations; the colours that read them,
    // the link or the selection follow.
    for decoration in [
        c.window_decoration_focus,
        c.window_decoration_hover,
        c.button_decoration_hover,
    ] {
        assert_eq!(decoration, accent);
    }
    assert_eq!(c.link_pressed, darker(c.link, LINK_PRESSED_DARKER));
    assert_eq!(c.sidebar_hover, raster(selection));
    assert_eq!(
        c.sidebar_hover_frame,
        raster_at(selection, LIST_HOVER_OUTLINE_ALPHA)
    );
    assert_eq!(
        c.segment_disabled_selected_frame,
        disabled(
            accent,
            LIGHT.window_background,
            KdeRoleKind::Decoration,
            &BREEZE_DISABLED_EFFECTS
        )
    );
    assert_eq!(c.caret, None);
    // kde-more.md K317: the checked box's fills in a background window read the accent's
    // Inactive Highlight as Qt holds it, over Breeze's Button (the review of round 23, must 1)
    const { assert!(LIGHT.change_selection_color) };
    let highlight = inactive_selection_q(
        LIGHT.window_background,
        LIGHT.window_background,
        selection,
        KdeRoleKind::Background,
        true,
    );
    assert_eq!(
        c.checkbox_checked_inactive,
        checked_fill_q(rgba(LIGHT.button_background), highlight)
    );
    assert_ne!(c.checkbox_checked_inactive, LIGHT.checkbox_checked_inactive);
    assert_eq!(
        c.checkbox_checked_pressed_inactive,
        checked_fill_q(
            rgba(darker(LIGHT.button_background, CHECK_PRESSED_DARKER)),
            highlight
        )
    );
    // the same figures as the review of round 24 recomputed them apart from these kernels
    assert_eq!(c.checkbox_checked_inactive, hex(0xfaf2e2));
    assert_eq!(c.checkbox_checked_pressed_inactive, hex(0xeae2d2));
    assert_ne!(
        c.checkbox_checked_pressed_inactive,
        LIGHT.checkbox_checked_pressed_inactive
    );
    assert_eq!(
        c.scrollbar_thumb_focused,
        Some(overlay(
            LIGHT.window_background,
            c.accent,
            scrollbar_focused_handle_alpha()
        ))
    );
    assert_eq!(
        c.scrollbar_thumb_focused_bar_hover,
        Some(overlay(
            LIGHT.window_background,
            c.accent,
            SCROLLBAR_HANDLE_ALPHA
        ))
    );
    assert_eq!(moved(&c, &LIGHT), Vec::<&str>::new());
}

/// A layer that lays the Button alone moves the checked box's fills in a background window, which
/// read it (kde-more.md K317; the review of round 23, must 1): over the Button laid, from the
/// Inactive Highlight of the Window and the Highlight in force, where the selection changes
/// colour and where it does not.
#[test]
fn the_checked_fills_in_a_background_window_follow_a_laid_button() {
    let button = hex(0xd0d4d8);
    for change in [true, false] {
        let mut c = LIGHT;
        c.change_selection_color = change;
        let in_force = |value: Color| Laid {
            value: Some(value),
            laid: false,
        };
        let s = Settings {
            window_bg: in_force(c.window_background),
            highlight: in_force(c.selection_background),
            button_bg: Laid::stated(Some(button)),
            ..Settings::default()
        };
        derive_enabled(&mut c, &s, Recompute::WhereAnInputIsLaid);
        let (own, window) = if change {
            (LIGHT.window_background, LIGHT.window_background)
        } else {
            (LIGHT.selection_background, LIGHT.selection_background)
        };
        let highlight = inactive_selection_q(
            own,
            window,
            LIGHT.selection_background,
            KdeRoleKind::Background,
            change,
        );
        assert_eq!(
            c.checkbox_checked_inactive,
            checked_fill_q(rgba(button), highlight),
            "{change}"
        );
        assert_eq!(
            c.checkbox_checked_pressed_inactive,
            checked_fill_q(rgba(darker(button, CHECK_PRESSED_DARKER)), highlight),
            "{change}"
        );
        assert_ne!(
            c.checkbox_checked_inactive, LIGHT.checkbox_checked_inactive,
            "{change}"
        );
        assert_eq!(
            c.selection_unfocused_background, LIGHT.selection_unfocused_background,
            "{change}: the Highlight not laid"
        );
    }
}

/// Of the Disabled group, the hovered line of each set and the information colour follow an
/// explicit accent, each through the effects on its own set's background: the lines of a hovered
/// disabled switch, tag and breadcrumb, a disabled information message and badge.
#[test]
fn an_explicit_accent_moves_the_disabled_colours_that_read_it() {
    let accent = hex(MEASURED_ACCENT_RUN[0].1);
    let fx = &BREEZE_DISABLED_EFFECTS;
    let hover = WidgetState::DISABLED | WidgetState::HOVER;
    let information = StatusQuery::from(StatusKind::Information).state(WidgetState::DISABLED);
    for (scheme, c) in [(Scheme::Light, LIGHT), (Scheme::Dark, DARK)] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_accent(accent)
            .resolve(&context(scheme));
        let line = |set_bg: Color| Some(disabled(accent, set_bg, KdeRoleKind::Decoration, fx));
        for (name, part, set_bg) in [
            ("switch", theme.switch.thumb(hover), c.button_background),
            ("tag", theme.tag.container(hover), c.window_background),
            (
                "breadcrumb",
                theme.breadcrumb.container(hover),
                c.view_background,
            ),
        ] {
            assert_eq!(
                outline_color(&part.stroke),
                line(set_bg),
                "{scheme:?} {name}"
            );
        }
        let window = c.window_background;
        let status = disabled_q(accent, window, KdeRoleKind::Foreground, fx);
        let ground = tint_stored_wide(
            held(disabled_q(window, window, KdeRoleKind::Background, fx)),
            held(status),
            f64::from(STATUS_FILL_ALPHA),
        );
        let [r, g, b, a] = ground.map(to_8bit);
        for (part, fill) in [
            (
                theme.message.container(information),
                message_layer(held(status), window, fx),
            ),
            (
                theme.badge.container(information),
                Some(Color::from_srgb8(r, g, b, a)),
            ),
        ] {
            assert_eq!(outline_color(&part.stroke), Some(eight_bit(status)));
            assert_eq!(solid(&part.fill), fill);
        }
    }
}

/// A message's fill has corners of its own inside the container's 5 (kde-more.md K220).
#[test]
fn a_messages_fill_has_corners_of_3() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&context(scheme));
        assert_eq!(
            theme.message.fill_corners,
            Some(Corners::uniform(3.0)),
            "{scheme:?}"
        );
    }
}

/// `#00000000` is Plasma's "accent from the colour scheme": no accent.
#[test]
fn a_fully_transparent_accent_is_no_accent() {
    for scheme in [Scheme::Light, Scheme::Dark] {
        let plain = Theme::preset(Preset::KdeBreeze).resolve(&context(scheme));
        let zero = Theme::preset(Preset::KdeBreeze)
            .with_accent(Color::new(0.0, 0.0, 0.0, 0.0))
            .resolve(&context(scheme));
        assert!(zero == plain, "{scheme:?}");
    }
}

/// A palette replaces the settings table A names and the colours derived
/// from them, and nothing else.
#[test]
fn a_palette_replaces_the_settings_its_slots_name() {
    let p = distinct_palette();
    let c = layered(LIGHT, Some(&p), None);
    for (name, got, want) in [
        ("window background", c.window_background, p.window_bg),
        ("view background", c.view_background, p.view_bg),
        ("tooltip background", c.tooltip_background, p.tooltip_bg),
        ("header background", c.toolbar_background, p.header_bg),
        ("[WM] activeBackground", c.title_bar_background, p.header_bg),
        (
            "[WM] inactiveBackground",
            c.title_bar_inactive_background,
            p.header_bg,
        ),
        ("window text", c.window_foreground, p.foreground),
        ("view text", c.view_foreground, p.foreground),
        ("tooltip text", c.tooltip_foreground, p.foreground),
        (
            "[WM] inactiveForeground",
            c.title_bar_inactive_foreground,
            p.foreground,
        ),
        (
            "window muted",
            c.window_foreground_muted,
            p.foreground_muted,
        ),
        ("placeholder", c.placeholder, p.foreground_muted),
        ("selection", c.selection_background, p.selection_bg),
        ("selection text", c.selection_foreground, p.selection_fg),
        ("DecorationFocus", c.accent, p.accent),
        ("DecorationHover", c.decoration_hover, p.accent),
        ("link", c.link, p.link),
        ("negative", c.error, p.error),
        ("neutral", c.warning, p.warning),
        ("positive", c.success, p.success),
        ("active", c.info, p.info),
        ("border", c.window_border, p.border),
        ("tab frame", c.tab_frame, p.border),
        ("tooltip frame", c.tooltip_frame, p.border),
        ("title bar frame", c.title_bar_frame, p.border),
        (
            "inactive title bar frame",
            c.title_bar_inactive_frame,
            p.border,
        ),
        ("header text", c.header_foreground, p.foreground),
        (
            "Window DecorationFocus",
            c.window_decoration_focus,
            p.accent,
        ),
        (
            "Window DecorationHover",
            c.window_decoration_hover,
            p.accent,
        ),
        (
            "Button DecorationHover",
            c.button_decoration_hover,
            p.accent,
        ),
    ] {
        assert_eq!(got, want, "{name}");
    }
    let fields: Vec<Field> = vec![
        ("disabled_text", |c| c.disabled_text),
        ("checkbox_disabled_foreground", |c| {
            c.checkbox_disabled_foreground
        }),
        ("checkbox_disabled_checked", |c| c.checkbox_disabled_checked),
        ("groove", |c| c.groove),
        ("tab_background", |c| c.tab_background),
        ("tab_selected_background", |c| c.tab_selected_background),
        ("tab_text", |c| c.tab_text),
        ("link_pressed", |c| c.link_pressed),
        ("arrow", |c| c.arrow),
        ("arrow_disabled", |c| c.arrow_disabled),
        ("disabled_highlight", |c| c.disabled_highlight),
        ("group_box_disabled", |c| c.group_box_disabled),
        ("segment_disabled_selected_frame", |c| {
            c.segment_disabled_selected_frame
        }),
        ("segment_disabled_foreground", |c| {
            c.segment_disabled_foreground
        }),
        ("sidebar_hover", |c| c.sidebar_hover),
        ("sidebar_hover_frame", |c| c.sidebar_hover_frame),
        ("view_disabled_background", |c| c.view_disabled_background),
        ("view_disabled_foreground", |c| c.view_disabled_foreground),
        ("card_shade", |c| c.card_shade),
        ("checkbox_checked_pressed", |c| c.checkbox_checked_pressed),
    ];
    for ((name, want), (field_name, field)) in s_3_2_under_the_palette(&p).into_iter().zip(fields) {
        assert_eq!(name, field_name);
        assert_eq!(field(&c), want, "{name}");
        assert_ne!(field(&c), field(&LIGHT), "{name}");
    }
    assert_eq!(c.title_bar_foreground, Some(p.foreground));
    assert_eq!(c.view_foreground_muted, Some(p.foreground_muted));
    assert_eq!(c.caret, Some(p.caret));
    // Derived again from the settings in force.
    assert_eq!(
        c.scrollbar_thumb_focused,
        Some(overlay(
            p.window_bg,
            p.accent,
            scrollbar_focused_handle_alpha()
        ))
    );
    assert_eq!(
        c.scrollbar_thumb_focused_bar_hover,
        Some(overlay(p.window_bg, p.accent, SCROLLBAR_HANDLE_ALPHA))
    );
    assert_eq!(
        c.checkbox_frame,
        mix(p.window_bg, p.foreground, LIGHT.frame_contrast)
    );
    assert_eq!(
        c.menu_background,
        mix(p.window_bg, p.view_bg, MENU_PANEL_MIX)
    );
    assert_eq!(
        c.toolbar_border,
        mix(p.header_bg, p.foreground, LIGHT.frame_contrast)
    );
    assert_eq!(c.focus_ring, focus_ring_of(p.selection_bg));
    assert_eq!(
        c.button_default,
        mix(p.surface_bg, p.selection_bg, DEFAULT_BUTTON_MIX)
    );
    // The colours the 0.7.2 reader never replaces stay; the Button set and the alternate rows
    // move ([`a_palette_recolours_the_button_set_and_the_alternate_rows`]).
    let by_the_button_set: Vec<&str> = moved(&c, &LIGHT);
    assert!(
        by_the_button_set
            .iter()
            .all(|name| !["shadow", "find_highlight", "scrollbar_track"].contains(name)),
        "{by_the_button_set:?}"
    );
}

/// Under a palette the close button is lit from its `error`, in an active window and in another;
/// kept, Breeze's own #da4453 stood beside the palette's red.
#[test]
fn a_palette_s_error_lights_the_close_button() {
    let p = distinct_palette();
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    for (active, lit) in [(true, close_hover_active(p.error)), (false, Some(p.error))] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_palette(p.clone())
            .resolve(&ThemeContext::light().with_window_active(active));
        let close = CaptionButtonKind::Close;
        let fill = |state| solid(&theme.window.caption_button(close, state).fill);
        assert_eq!(fill(hover), lit, "active: {active}");
        assert_eq!(fill(pressed), close_pressed(p.error), "active: {active}");
    }
}

/// S §3.3, backlog 5727 c: a palette's Button set is `surface_bg` with `foreground`, and the View
/// and the Window set's alternate backgrounds are their background mixed 4 % towards
/// `foreground` (a rule of the palette mapping, set on Breeze's own alternates); every colour
/// derived from them follows.
#[test]
fn a_palette_recolours_the_button_set_and_the_alternate_rows() {
    let p = distinct_palette();
    let c = layered(LIGHT, Some(&p), None);
    let fx = BREEZE_DISABLED_EFFECTS;
    let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
    let (button, text) = (p.surface_bg, p.foreground);
    for (name, got, want) in [
        ("button background", c.button_background, button),
        ("button text", c.button_foreground, text),
        (
            "View alternate",
            c.list_alternate_row,
            mix(p.view_bg, text, PALETTE_ALTERNATE_MIX),
        ),
        (
            "Window alternate",
            c.window_alternate,
            mix(p.window_bg, text, PALETTE_ALTERNATE_MIX),
        ),
        (
            "checked button",
            c.button_checked,
            mix(button, text, CHECKED_BUTTON_MIX),
        ),
        (
            "button frame",
            c.button_frame,
            mix(button, text, LIGHT.frame_contrast),
        ),
        (
            "disabled button",
            c.button_disabled_background,
            disabled(button, button, background, &fx),
        ),
        (
            "disabled button text",
            c.button_disabled_foreground,
            disabled(text, button, foreground, &fx),
        ),
    ] {
        assert_eq!(got, want, "{name}");
    }
    let mut moved_fields = moved(&c, &LIGHT);
    moved_fields.sort_unstable();
    assert_eq!(
        moved_fields,
        [
            "button_background",
            "button_checked",
            "button_disabled_background",
            "button_disabled_checked",
            "button_disabled_default",
            "button_disabled_default_frame",
            "button_disabled_foreground",
            "button_disabled_frame",
            "button_foreground",
            "button_frame",
            "card_border_disabled",
            "card_shade_disabled",
            "checkbox_pressed",
            "combo_arrow",
            "combo_arrow_disabled",
            "disabled_highlight",
            "flat_checked_disabled",
            "flat_default_disabled",
            "group_box_disabled",
            "list_alternate_row",
            "list_alternate_row_disabled",
            "list_grid_disabled",
            "list_header_rest_disabled_line",
            "list_selected_disabled_hover",
            "placeholder_disabled",
            "progress_disabled_frame",
            "progress_fill_disabled",
            "refused_day_hover",
            "scrollbar_thumb_disabled",
            "scrollbar_thumb_disabled_bar_hover",
            "segment_disabled_selected",
            "switch_disabled_frame",
            "switch_disabled_off",
            "switch_frame",
            "switch_off",
            "tab_disabled",
            "tag_disabled_checked",
            "tag_disabled_checked_frame",
            "toolbar_button_checked",
            "window_alternate",
        ]
    );
    // An accent alone moves none of them.
    assert_eq!(
        moved(&layered(LIGHT, None, Some(hex(0x8020c0))), &LIGHT),
        Vec::<&str>::new()
    );
}

/// A palette states the roles its slots name (spec §7), and the widgets of
/// those names draw them; text on a fill is the fill's pair.
#[test]
fn a_palette_states_its_roles_and_their_widgets() {
    let p = distinct_palette();
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_palette(p.clone())
        .resolve(&ThemeContext::light());
    let colors = &theme.colors;
    for (name, surface, background) in [
        ("window", colors.window, p.window_bg),
        ("view", colors.view, p.view_bg),
        ("header", colors.header, p.header_bg),
        ("sidebar", colors.sidebar, p.sidebar_bg),
        ("card", colors.card, p.surface_bg),
        ("dialog", colors.dialog, p.surface_bg),
        ("popover", colors.popover, p.surface_bg),
        ("tooltip", colors.tooltip, p.tooltip_bg),
    ] {
        assert_eq!(surface.background, Some(background), "{name}");
        assert_eq!(surface.foreground, Some(p.foreground), "{name}");
    }
    assert_eq!(colors.window.foreground_muted, Some(p.foreground_muted));
    assert_eq!(colors.window.border, Some(p.border));
    assert_eq!(colors.window.divider, Some(p.divider));
    // kde.md R3: the Disabled group's text of the palette's window.
    assert_eq!(
        colors.disabled_text,
        disabled(
            p.foreground,
            p.window_bg,
            KdeRoleKind::Foreground,
            &BREEZE_DISABLED_EFFECTS
        )
    );
    assert_eq!(colors.accent.fill, p.accent);
    assert_eq!(colors.accent.foreground, p.accent_fg);
    assert_eq!(colors.selection.background, p.selection_bg);
    assert_eq!(colors.selection.foreground, p.selection_fg);
    assert_eq!(colors.text_selection.background, p.selection_bg);
    assert_eq!(colors.text_selection.foreground, p.selection_fg);
    assert_eq!(colors.focus_ring, focus_ring_of(p.selection_bg));
    assert_eq!(colors.link, p.link);
    assert_eq!(colors.link_visited, None);
    assert_eq!(
        theme.link.label(WidgetState::VISITED).color,
        p.link,
        "a visited link"
    );
    assert_eq!(theme.calendar.holiday, Some(p.error));
    assert_eq!(colors.caret, p.caret);
    for (kind, status, fill, text) in [
        (
            StatusKind::Error,
            colors.error,
            p.error,
            RequiredValue::DEFAULT_ERROR_FOREGROUND,
        ),
        (
            StatusKind::Warning,
            colors.warning,
            p.warning,
            RequiredValue::DEFAULT_WARNING_FOREGROUND,
        ),
        (
            StatusKind::Success,
            colors.success,
            p.success,
            RequiredValue::DEFAULT_SUCCESS_FOREGROUND,
        ),
        (
            StatusKind::Information,
            colors.info,
            p.info,
            RequiredValue::DEFAULT_INFORMATION_FOREGROUND,
        ),
    ] {
        assert_eq!(status.fill, fill);
        assert_eq!(status.foreground, p.text_on(fill, text), "{kind:?}");
        assert!(theme.states(RequiredValue::StatusForeground(kind)));
        assert_eq!(status.origin, RoleOrigin::Custom);
    }
    let text = |style: TextStyle| style.color;
    assert_eq!(solid(&theme.dialog.panel.fill), Some(p.surface_bg));
    assert_eq!(solid(&theme.popover.panel.fill), Some(p.surface_bg));
    assert_eq!(
        solid(&theme.card.container(WidgetState::NONE).fill),
        Some(p.surface_bg)
    );
    assert_eq!(
        solid(&theme.sidebar.container(WidgetState::NONE).fill),
        Some(p.sidebar_bg)
    );
    assert_eq!(theme.separator.color, p.border);
    assert_eq!(
        text(theme.menu.item_label(WidgetState::PRESSED)),
        p.accent_fg
    );
    assert_eq!(
        text(theme.menu_bar.item_label(WidgetState::OPEN)),
        p.accent_fg
    );
    // kde-more.md K30: the selected segment keeps the window's text.
    assert_eq!(
        text(theme.segmented_control.label(WidgetState::SELECTED)),
        p.foreground
    );
    assert_eq!(
        text(theme.button.label(ButtonQuery::primary())),
        p.accent_fg
    );
}

/// Under a palette the system's accent, focus ring and text selection are not
/// applied: the palette, the later layer, restates those roles.
#[test]
fn a_palette_stands_over_the_system_s_accent() {
    let palette = |system: SystemOverrides| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .with_palette(distinct_palette())
            .resolve(&ThemeContext::light())
    };
    let without = palette(system(None));
    for system in [
        system(Some(PORTAL_ACCENT)),
        system_with(|os| os.accent = Some(PORTAL_ACCENT)),
        system_with(|os| os.focus_ring = Some(PORTAL_ACCENT)),
        system_with(|os| {
            os.text_selection = Some(OsSelectionColors::new(
                Some(PORTAL_ACCENT),
                Some(PORTAL_ACCENT),
                None,
                None,
            ))
        }),
    ] {
        assert!(palette(system) == without);
    }
}

/// An explicit accent over a palette is written over the palette's view
/// background and replaces its selection, link and information colour; the
/// caret stays the palette's, and the accent's text is the selection's.
#[test]
fn an_explicit_accent_over_a_palette() {
    // Over Breeze Dark's view background, Plasma's measured colours for it.
    let (_, accent, selection, text, link, decoration) = MEASURED_ACCENT_RUN[2];
    let p = Palette {
        view_bg: DARK.view_background,
        ..distinct_palette()
    };
    let c = layered(LIGHT, Some(&p), Some(hex(accent)));
    assert_eq!(c.selection_background, hex(selection));
    assert_eq!(c.selection_foreground, hex(text));
    assert_eq!(c.link, hex(link));
    assert_eq!(c.info, hex(decoration));
    assert_eq!(c.accent, hex(decoration));
    assert_eq!(c.caret, Some(p.caret));
    assert_eq!(c.window_background, p.window_bg);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_palette(p.clone())
        .with_accent(hex(accent))
        .resolve(&ThemeContext::light());
    assert_eq!(theme.colors.accent.foreground, hex(text));
    assert_eq!(theme.colors.caret, p.caret);
    assert_eq!(theme.colors.info.origin, RoleOrigin::Custom);
}

/// Each derived colour computed again on Breeze's own settings, against the
/// preset's constant: the ones that do not reproduce it (spec §8, *Palette*,
/// *Derived values*: a derivation on Breeze's own settings need not give the
/// measured constant); S §3.2's colours among them, each by the function its
/// constant's citation states.
#[test]
fn derivations_on_breeze_s_own_settings() {
    const DERIVED: &[Field] = &[
        ("toolbar_border", |c| c.toolbar_border),
        ("window_border", |c| c.window_border),
        ("tab_frame", |c| c.tab_frame),
        ("tooltip_frame", |c| c.tooltip_frame),
        ("title_bar_frame", |c| c.title_bar_frame),
        ("title_bar_inactive_frame", |c| c.title_bar_inactive_frame),
        ("groove", |c| c.groove),
        ("groove_disabled", |c| c.groove_disabled),
        ("disabled_text", |c| c.disabled_text),
        ("checkbox_disabled_foreground", |c| {
            c.checkbox_disabled_foreground
        }),
        ("button_disabled_background", |c| {
            c.button_disabled_background
        }),
        ("button_disabled_foreground", |c| {
            c.button_disabled_foreground
        }),
        ("button_disabled_frame", |c| c.button_disabled_frame),
        ("switch_disabled_frame", |c| c.switch_disabled_frame),
        ("view_disabled_background", |c| c.view_disabled_background),
        ("view_disabled_foreground", |c| c.view_disabled_foreground),
        ("disabled_frame", |c| c.disabled_frame),
        ("checkbox_disabled_checked", |c| c.checkbox_disabled_checked),
        ("switch_disabled_off", |c| c.switch_disabled_off),
        ("switch_disabled_on", |c| c.switch_disabled_on),
        ("disabled_highlight", |c| c.disabled_highlight),
        ("toolbar_button_disabled_foreground", |c| {
            c.toolbar_button_disabled_foreground
        }),
        ("toolbar_separator_disabled", |c| {
            c.toolbar_separator_disabled
        }),
        ("tab_background", |c| c.tab_background),
        ("tab_selected_background", |c| c.tab_selected_background),
        ("tab_text", |c| c.tab_text),
        ("link_pressed", |c| c.link_pressed),
        ("arrow", |c| c.arrow),
        ("combo_arrow", |c| c.combo_arrow),
        ("arrow_disabled", |c| c.arrow_disabled),
        ("combo_arrow_disabled", |c| c.combo_arrow_disabled),
        ("spin_arrow", |c| c.spin_arrow),
        ("spin_arrow_disabled", |c| c.spin_arrow_disabled),
        ("tree_line", |c| c.tree_line),
        ("tree_line_disabled", |c| c.tree_line_disabled),
        ("list_alternate_row_disabled", |c| {
            c.list_alternate_row_disabled
        }),
        ("list_selected_disabled_hover", |c| {
            c.list_selected_disabled_hover
        }),
        ("list_grid_disabled", |c| c.list_grid_disabled),
        ("refused_day_hover", |c| c.refused_day_hover),
        ("scrollbar_thumb_disabled", |c| c.scrollbar_thumb_disabled),
        ("scrollbar_thumb_disabled_bar_hover", |c| {
            c.scrollbar_thumb_disabled_bar_hover
        }),
        ("tab_disabled", |c| c.tab_disabled),
        ("group_box_disabled", |c| c.group_box_disabled),
        ("button_disabled_default", |c| c.button_disabled_default),
        ("button_disabled_default_frame", |c| {
            c.button_disabled_default_frame
        }),
        ("button_disabled_checked", |c| c.button_disabled_checked),
        ("button_decoration_hover_disabled", |c| {
            c.button_decoration_hover_disabled
        }),
        ("window_decoration_hover_disabled", |c| {
            c.window_decoration_hover_disabled
        }),
        ("decoration_hover_disabled", |c| c.decoration_hover_disabled),
        ("placeholder_disabled", |c| c.placeholder_disabled),
        ("progress_fill_disabled", |c| c.progress_fill_disabled),
        ("progress_disabled_frame", |c| c.progress_disabled_frame),
        ("flat_default_disabled", |c| c.flat_default_disabled),
        ("flat_checked_disabled", |c| c.flat_checked_disabled),
        ("list_header_rest_disabled_line", |c| {
            c.list_header_rest_disabled_line
        }),
        ("tag_disabled_checked", |c| c.tag_disabled_checked),
        ("tag_disabled_checked_frame", |c| {
            c.tag_disabled_checked_frame
        }),
        ("card_border_disabled", |c| c.card_border_disabled),
        ("card_shade_disabled", |c| c.card_shade_disabled),
        ("segment_disabled_selected", |c| c.segment_disabled_selected),
        ("segment_disabled_frame", |c| c.segment_disabled_frame),
        ("segment_disabled_selected_frame", |c| {
            c.segment_disabled_selected_frame
        }),
        ("segment_disabled_foreground", |c| {
            c.segment_disabled_foreground
        }),
        ("sidebar_hover", |c| c.sidebar_hover),
        ("sidebar_hover_frame", |c| c.sidebar_hover_frame),
        ("card_shade", |c| c.card_shade),
        ("checkbox_pressed", |c| c.checkbox_pressed),
        ("checkbox_checked_pressed", |c| c.checkbox_checked_pressed),
        ("checkbox_checked_inactive", |c| c.checkbox_checked_inactive),
        ("checkbox_checked_pressed_inactive", |c| {
            c.checkbox_checked_pressed_inactive
        }),
        ("list_selected_unfocused_hover", |c| {
            c.list_selected_unfocused_hover
        }),
        ("focus_ring", |c| c.focus_ring),
        ("selection_unfocused_background", |c| {
            c.selection_unfocused_background
        }),
        ("selection_unfocused_foreground", |c| {
            c.selection_unfocused_foreground
        }),
        ("button_checked", |c| c.button_checked),
        ("button_pressed", |c| c.button_pressed),
        ("button_default", |c| c.button_default),
        ("button_default_frame", |c| c.button_default_frame),
        ("button_frame", |c| c.button_frame),
        ("checkbox_checked", |c| c.checkbox_checked),
        ("checkbox_frame", |c| c.checkbox_frame),
        ("list_grid", |c| c.list_grid),
        ("window_light", |c| c.window_light),
        ("window_dark", |c| c.window_dark),
        ("list_row_hover", |c| c.list_row_hover),
        ("list_row_hover_frame", |c| c.list_row_hover_frame),
        ("list_row_unfocused_hover", |c| c.list_row_unfocused_hover),
        ("list_row_unfocused_hover_frame", |c| {
            c.list_row_unfocused_hover_frame
        }),
        ("list_row_disabled_hover", |c| c.list_row_disabled_hover),
        ("list_row_disabled_hover_frame", |c| {
            c.list_row_disabled_hover_frame
        }),
        ("list_header_hover", |c| c.list_header_hover),
        ("list_header_pressed", |c| c.list_header_pressed),
        ("list_header_separator", |c| c.list_header_separator),
        ("scrollbar_thumb_hover", |c| c.scrollbar_thumb_hover),
        ("scrollbar_thumb_hover_bar_out", |c| {
            c.scrollbar_thumb_hover_bar_out
        }),
        ("scrollbar_thumb", |c| c.scrollbar_thumb),
        ("progress_fill", |c| c.progress_fill),
        ("tab_hover", |c| c.tab_hover),
        ("toolbar_button_pressed", |c| c.toolbar_button_pressed),
        ("toolbar_button_checked", |c| c.toolbar_button_checked),
        ("menu_background", |c| c.menu_background),
        ("menu_hover", |c| c.menu_hover),
        ("menu_hover_frame", |c| c.menu_hover_frame),
        ("popover_border", |c| c.popover_border),
        ("card_border", |c| c.card_border),
        ("switch_frame", |c| c.switch_frame),
        ("switch_off", |c| c.switch_off),
        ("switch_on", |c| c.switch_on),
    ];
    for (scheme, breeze, expected) in [
        (Scheme::Light, LIGHT, BREEZE_LIGHT_DIFFERENCES),
        (Scheme::Dark, DARK, BREEZE_DARK_DIFFERENCES),
    ] {
        // That each derivation runs, rather than keeping the constant, is
        // `a_scheme_unlike_breeze_moves_every_derived_colour`'s.
        let mut c = breeze;
        derive(
            &mut c,
            &Settings::in_force(&breeze),
            Recompute::WhereEveryInputIsLaid,
        );
        let differences: Vec<String> = DERIVED
            .iter()
            .filter(|(_, field)| field(&c) != field(&breeze))
            .map(|(name, field)| format!("{name} {} {}", field(&c), field(&breeze)))
            .collect();
        assert_eq!(differences, expected, "{scheme:?}");
    }
}

/// [`derivations_on_breeze_s_own_settings`]' differences on Breeze's light
/// colours: the derived colour, then the preset's constant. None: `list_grid`
/// reads Breeze's own contrast 4, at which `kde_shade` gives the constant.
const BREEZE_LIGHT_DIFFERENCES: &[&str] = &[];

/// [`derivations_on_breeze_s_own_settings`]' differences on Breeze Dark's
/// colours: the derived colour, then the preset's constant.
const BREEZE_DARK_DIFFERENCES: &[&str] = &[];

/// Under a palette whose surface colours are Breeze's own, `list_grid` is
/// derived again from them at the preset's contrast and gives the constant;
/// a system that does not state `[KDE] contrast` keeps KColorScheme's 7.
#[test]
fn list_grid_under_breeze_s_own_colours_is_the_constant() {
    for (scheme, breeze) in [(Scheme::Light, LIGHT), (Scheme::Dark, DARK)] {
        assert_eq!(breeze.contrast, BREEZE_CONTRAST, "{scheme:?}");
        let p = Palette {
            scheme,
            window_bg: breeze.window_background,
            view_bg: breeze.view_background,
            header_bg: breeze.toolbar_background,
            foreground: breeze.window_foreground,
            ..distinct_palette()
        };
        let c = layered(breeze, Some(&p), None);
        assert_eq!(c.list_grid, breeze.list_grid, "{scheme:?}");
    }
    let mut c = LIGHT;
    lay_system_over(&mut c, &OsColors::default());
    assert_eq!(c.contrast, CONTRAST_DEFAULT);
}

/// `menu.shortcut`: the menu's font in the item label's colour of each state
/// at [`MENU_SHORTCUT_ALPHA`] (breezestyle.cpp:6153-6166 at breeze f0b1d75;
/// measured, `docs/evidence/breeze-offscreen/2026-12-01/`), on Breeze's light
/// and dark colours, a system's, a palette and an explicit accent; the
/// disabled colour over the pressed one, as on the label. `translucent` stores
/// the alpha as 179, where Breeze's shortcut measures 178. No rule is dead.
#[test]
fn the_menu_shortcut_is_the_item_label_at_0_7() {
    let [light, dark] = both_schemes();
    let (_, accent, ..) = MEASURED_ACCENT_RUN[0];
    let themes = [
        light,
        dark,
        light_with(custom_system()),
        Theme::preset(Preset::KdeBreeze)
            .with_palette(distinct_palette())
            .resolve(&ThemeContext::light()),
        Theme::preset(Preset::KdeBreeze)
            .with_accent(hex(accent))
            .resolve(&ThemeContext::light()),
    ];
    for (index, theme) in themes.iter().enumerate() {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
            WidgetState::DISABLED.union(WidgetState::PRESSED),
        ] {
            let (shortcut, label) = (theme.menu.shortcut(state), theme.menu.item_label(state));
            assert_eq!(
                shortcut.color,
                translucent(label.color, MENU_SHORTCUT_ALPHA),
                "{index} {state:?}"
            );
            assert_eq!(shortcut.color.to_srgb8()[3], 179, "{index} {state:?}");
            // The whole style but its colour is the label's, the state bits
            // included: a shortcut rule missing for a state the label states
            // (HOVER, whose colour is the rest one) shows in `from_state`.
            let mut want = label;
            want.color = shortcut.color;
            assert_eq!(shortcut, want, "{index} {state:?}");
        }
        let dead: Vec<_> = theme
            .dead_rules()
            .into_iter()
            .filter(|(_, rules)| !rules.is_empty())
            .collect();
        assert!(dead.is_empty(), "{index} {dead:?}");
    }
}

// ---------------------------------------------------------------------------
// N3's review (kde-more.md K28, K32, K34, K42 to K44, K51, K130; kde.md B2, B3, D2, U79)
// ---------------------------------------------------------------------------

/// Breeze's `[ColorEffects:Disabled]`, the same in both schemes: ContrastEffect Fade 0.65,
/// IntensityEffect Darken 0.1, no ColorEffect (BreezeLight.colors, BreezeDark.colors at breeze
/// v6.8.4).
fn breeze_disabled_effects() -> KdeStateEffects {
    KdeStateEffects::new(
        true,
        KdeIntensityEffect::Darken,
        0.1,
        KdeColorEffect::None,
        0.0,
        Color::from_srgb8(56, 56, 56, u8::MAX),
        KdeContrastEffect::Fade,
        0.65,
    )
}

/// The Disabled group's colour of a role of `kind` of the Window set of `c`, held in 8 bits.
fn window_disabled(c: &SchemeColors, own: Color, kind: KdeRoleKind) -> Color {
    eight_bit(kde_effects(
        rgba(own),
        rgba(c.window_background),
        KdeGroup::Disabled,
        kind,
        &breeze_disabled_effects(),
    ))
}

/// The colours kept in Qt's 16 bits through the Disabled group's effects, each named, from its
/// function on the scheme's own colours, then the preset's constant (kde-more.md K32, K43, K44).
/// The Window set's DecorationFocus is the View set's, `accent`, in both Breeze schemes; the
/// builder reads the Window set's own (`window_decoration_focus`).
fn sixteen_bit_colours(c: &SchemeColors) -> Vec<(&'static str, Color, Color)> {
    let effects = breeze_disabled_effects();
    let window = |own, kind| {
        kde_effects(
            rgba(own),
            rgba(c.window_background),
            KdeGroup::Disabled,
            kind,
            &effects,
        )
    };
    let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
    let disabled_line = kirigami_lerp(
        window(c.window_background, background),
        window(c.window_foreground, foreground),
        c.frame_contrast,
    )
    .map_or(Color::TRANSPARENT, eight_bit);
    vec![
        (
            "combo_arrow",
            mix(c.button_foreground, c.button_background, ARROW_SHADE),
            c.combo_arrow,
        ),
        (
            "combo_arrow_disabled",
            eight_bit(kde_disabled_mix(
                rgba(c.button_foreground),
                rgba(c.button_background),
                &effects,
                ARROW_SHADE,
            )),
            c.combo_arrow_disabled,
        ),
        (
            "disabled_highlight",
            window_disabled(c, c.window_background, background),
            c.disabled_highlight,
        ),
        (
            "segment_disabled_selected",
            window_disabled(c, c.window_alternate, background),
            c.segment_disabled_selected,
        ),
        (
            "segment_disabled_frame",
            disabled_line,
            c.segment_disabled_frame,
        ),
        (
            "segment_disabled_selected_frame",
            window_disabled(c, c.accent, KdeRoleKind::Decoration),
            c.segment_disabled_selected_frame,
        ),
        (
            "segment_disabled_foreground",
            window_disabled(c, c.window_foreground_muted, foreground),
            c.segment_disabled_foreground,
        ),
        (
            "arrow_disabled",
            eight_bit(kde_disabled_mix(
                rgba(c.window_foreground),
                rgba(c.window_background),
                &effects,
                ARROW_SHADE,
            )),
            c.arrow_disabled,
        ),
    ]
}

/// The Disabled group's colours are computed in Qt's 16 bits, each constant equal to its
/// function on Breeze's own colours in both schemes (kde-more.md K32, K43, K44), and a disabled
/// submenu's arrow takes its own.
#[test]
fn the_disabled_colours_are_kept_in_qt_s_16_bits() {
    assert_eq!(BREEZE_DISABLED_EFFECTS, breeze_disabled_effects());
    for (scheme, c) in [(Scheme::Light, LIGHT), (Scheme::Dark, DARK)] {
        let differences: Vec<String> = sixteen_bit_colours(&c)
            .into_iter()
            .filter(|(_, got, want)| got != want)
            .map(|(name, got, want)| format!("{name} {got} {want}"))
            .collect();
        assert!(differences.is_empty(), "{scheme:?} {differences:?}");
    }
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        assert_eq!(
            theme.menu.submenu_arrow(WidgetState::DISABLED).color,
            c.arrow_disabled
        );
    }
}

/// A slider's mark leaves one free row towards the groove and none beyond it, 9 px long
/// (kde-more.md K130, settled; S §3.1), written for marks below or right of the groove.
#[test]
fn a_slider_tick_s_margin_faces_the_groove() {
    for theme in both_schemes() {
        let tick = |orientation| {
            theme
                .slider
                .tick(StyleQuery::new(WidgetState::NONE).orientation(orientation))
                .margin
        };
        assert_eq!(
            tick(Orientation::Horizontal),
            Edges::new(1.0, 0.0, 0.0, 0.0)
        );
        assert_eq!(tick(Orientation::Vertical), Edges::new(0.0, 0.0, 0.0, 1.0));
        assert_eq!(theme.slider.tick_length, 9.0);
    }
}

/// A slider's mark is a line 1 px wide in either orientation and every state (kde-more.md
/// K130), its width `slider.tick`'s least size along the slider's axis.
#[test]
fn a_slider_tick_is_1_px_wide() {
    for theme in both_schemes() {
        for (orientation, size) in [
            (Orientation::Horizontal, [Some(1.0), None]),
            (Orientation::Vertical, [None, Some(1.0)]),
        ] {
            for state in [
                WidgetState::NONE,
                WidgetState::CHECKED,
                WidgetState::DISABLED,
                WidgetState::DISABLED | WidgetState::CHECKED,
            ] {
                let tick = theme
                    .slider
                    .tick(StyleQuery::new(state).orientation(orientation));
                assert_eq!(tick.min_size, size, "{orientation:?} {state:?}");
            }
        }
    }
}

/// kde-more.md K130's measured row: the handle's space is 20 (an 18 px handle 1 inside it, U50),
/// so the slider is 20 across, 23 with marks on one side and 26 with both, its end marks 10 inside
/// it; with marks below, the groove's rows 7 to 12 and the marks' 14 to 22; with marks above
/// alone, 1 px nearer them and cut to 8 by the widget's edge (S §3.1), which
/// `tick_length_above_only` states.
#[test]
fn a_slider_is_20_across_and_3_more_per_marked_side() -> TestResult {
    for theme in both_schemes() {
        let query = StyleQuery::new(WidgetState::NONE).orientation(Orientation::Horizontal);
        let thumb = theme.slider.thumb(query);
        let diameter = thumb.min_size[1].ok_or("no handle height")?;
        assert_eq!(thumb.max_size[1], Some(diameter));
        let space = thumb.margin.top + diameter + thumb.margin.bottom;
        assert_eq!(thumb.margin, Edges::all(1.0));
        assert_eq!(space, 20.0);
        let groove = theme.slider.track(query).min_size[1].ok_or("no groove height")?;
        let tick = theme.slider.tick(query);
        let reach = groove / 2.0 + tick.margin.top + theme.slider.tick_length + tick.margin.bottom;
        let per_side = (reach - space / 2.0).max(0.0);
        assert_eq!(
            [space, space + per_side, space + 2.0 * per_side],
            [20.0, 23.0, 26.0]
        );
        assert_eq!(space / 2.0, 10.0, "the end marks under the handle's centre");
        let groove_top = (space - groove) / 2.0;
        let mark_top = groove_top + groove + tick.margin.top;
        assert_eq!(
            [
                groove_top,
                groove_top + groove - 1.0,
                mark_top,
                mark_top + theme.slider.tick_length - 1.0
            ],
            [7.0, 12.0, 14.0, 22.0]
        );
        let above_groove_top = per_side + groove_top - 1.0;
        let above_mark_rows = above_groove_top - tick.margin.top;
        assert_eq!([above_groove_top, above_mark_rows], [9.0, 8.0]);
        assert_eq!(theme.slider.tick_length_above_only, Some(above_mark_rows));
    }
    Ok(())
}

/// The least sizes KDE gives no number for are stated as none (kde.md U79, kde-more.md K28).
#[test]
fn the_least_sizes_kde_does_not_state_are_zero() {
    for theme in both_schemes() {
        assert_eq!(
            theme.combo_box.field(WidgetState::NONE).min_size[0],
            Some(0.0)
        );
        assert_eq!(
            theme.segmented_control.segment(WidgetState::NONE).min_size[1],
            Some(0.0)
        );
    }
}

/// A drop-down sized to its rows is the widest text and 38 wide, its frame the text and 36, an
/// editable one's frame the whole widget; the arrow's centre is 12 from the widget's trailing
/// edge in both (kde-more.md K250, measured: `QComboBox`, the text's width 0 here).
#[test]
fn a_drop_down_is_as_wide_as_breeze_s() -> TestResult {
    for theme in both_schemes() {
        let combo_box = &theme.combo_box;
        let room = combo_box.text_end_room.ok_or("no room after the text")?;
        let inset = combo_box.edit_arrow_inset.ok_or("no editable arrow")?;
        let area = combo_box.arrow_area_width.ok_or("no arrow area")?;
        let plain = combo_box.field(WidgetState::NONE);
        let editable = theme.input.field(WidgetState::NONE);
        let line = uniform_width(&plain.stroke).ok_or("the field's stroke is not uniform")?;
        let edit_line =
            uniform_width(&editable.stroke).ok_or("the text field's stroke is not uniform")?;
        let plain_widget =
            plain.margin.left + line + plain.padding.left + room + plain.margin.right;
        assert!(about(plain_widget, 38.0), "{plain_widget}");
        assert_eq!(edit_line + editable.padding.left + room, 38.0);
        // the arrow's area counted from the field's edge, Breeze's line of 1, not from the 1.001
        // pen's inner edge (K250: the arrow's centre 11 from the visible frame's trailing edge)
        let arrow_inset = combo_box.arrow_inset.ok_or("no plain arrow inset")?;
        assert_eq!(plain.margin.right + arrow_inset + area / 2.0, 12.0);
        assert_ne!(arrow_inset, line);
        // the column's leading edge 22 from the widget's trailing edge (K160: x 128 in 150), where
        // the label's room ends its padding before
        assert_eq!(plain.margin.right + arrow_inset + area, 22.0);
        assert_eq!(inset + area / 2.0, 12.0);
        // The text still runs to the arrow's area.
        assert_eq!(plain.padding.right, 0.0);
    }
    Ok(())
}

/// kde-more.md K256 (measured, both directions): a table's grid has its vertical line on each
/// column's far edge, the last one's too, and the rows' fills, the highlight and the grid end at
/// the last column where the columns are narrower than the view, in both schemes.
#[test]
fn a_table_s_rows_and_grid_end_at_the_last_column() {
    for theme in both_schemes() {
        assert_eq!(theme.list.grid_shown, Some(true));
        assert_eq!(theme.list.grid_line_after_last_column, Some(true));
        assert_eq!(theme.list.rows_end_at_last_column, Some(true));
    }
}

/// One black CSS layer of `offset_y`, `blur` and `alpha`.
fn black(offset_y: f32, blur: f32, alpha: f32) -> ShadowLayer {
    ShadowLayer {
        offset_x: 0.0,
        offset_y,
        blur,
        spread: 0.0,
        color: Color::new(0.0, 0.0, 0.0, alpha),
        inset: false,
    }
}

/// Kirigami's shadows are one CSS layer each, the blur `fit_shadows.py` fitted (kde-more.md
/// K11-K13), and a card's is in front of its fill's shade one row down, #e8e8e8 / #121416 at 0.6
/// (K14; kde-more.md K141).
#[test]
fn kirigami_s_shadows_are_one_fitted_layer_each() {
    const SHADES: [Color; 2] = [premultiplied8(0x8b8b_8b99), premultiplied8(0x0b0c_0d99)];
    for (theme, shade) in both_schemes().iter().zip(SHADES) {
        assert_eq!(
            theme.popover.panel.shadows.as_deref(),
            Some(&[black(4.0, 4.2, 0.3)][..])
        );
        assert_eq!(
            theme.dialog.panel.shadows.as_deref(),
            Some(&[black(1.0, 5.1, 0.3)][..])
        );
        let card = [
            black(2.0, 10.7, 0.05),
            ShadowLayer {
                offset_y: 1.0,
                blur: 0.0,
                color: shade,
                ..black(0.0, 0.0, 0.0)
            },
        ];
        assert_eq!(
            theme.card.container(WidgetState::NONE).shadows.as_deref(),
            Some(&card[..])
        );
    }
}

/// Every Breeze arrow is drawn with the `PenWidth::Frame` pen, 1.001 (kde-more.md K42).
#[test]
fn every_arrow_has_breeze_s_frame_pen() {
    for theme in both_schemes() {
        let none = WidgetState::NONE;
        assert_eq!(theme.menu.submenu_arrow(none).stroke_width, Some(1.001));
        assert_eq!(theme.combo_box.chevron(none).stroke_width, Some(1.001));
        assert_eq!(theme.expander.arrow(none).stroke_width, Some(1.001));
        assert_eq!(theme.combo_box.edit_chevron(none).stroke_width, Some(1.001));
    }
}

/// kde-more.md K160 (measured): an editable combo box's arrow is #424447 / #dbdbdc at rest and
/// with the focus, Highlight with the pointer on it, the Disabled group's Text unmixed where the
/// box is disabled, the pointer on it or not; 10 in size like the other box's. Pressed with the
/// pointer on it, as hovered (K313, measured: no pixel apart).
#[test]
fn an_editable_combo_box_s_arrow_is_breeze_s() {
    for (theme, rest, disabled) in both_schemes()
        .into_iter()
        .zip([(0x424447, 0xaaabac), (0xdbdbdc, 0x606263)])
        .map(|(theme, (rest, disabled))| (theme, rest, disabled))
    {
        let arrow = |state| theme.combo_box.edit_chevron(state);
        assert_eq!(arrow(WidgetState::NONE).color, hex(rest));
        assert_eq!(arrow(WidgetState::NONE).size, 10.0);
        assert_eq!(arrow(WidgetState::FOCUSED).color, hex(rest));
        let hover = WidgetState::HOVER;
        assert_eq!(arrow(hover).color, hex(0x3daee9));
        assert_eq!(
            arrow(hover.union(WidgetState::FOCUSED)).color,
            hex(0x3daee9)
        );
        assert_eq!(
            arrow(hover.union(WidgetState::PRESSED)),
            arrow(hover),
            "K313"
        );
        for state in [WidgetState::DISABLED, WidgetState::DISABLED.union(hover)] {
            assert_eq!(arrow(state).color, hex(disabled));
        }
    }
}

/// kde-more.md K46, K161 (measured): a spin box's arrows are #444749 / #d9dada at rest and with
/// the focus, #3daee9 with the pointer on one or pressed, the disabled #b5b6b7 / #555658 at the
/// bound and in a disabled spin box, the pointer on it or not; 10 in size with Breeze's 1.001 pen
/// (K42), in one column 20 wide and 20 high whose right edge is 2 from the field's. A text area has no
/// step buttons.
#[test]
fn a_spin_box_s_arrows_are_breeze_s() {
    for (theme, rest, disabled) in both_schemes()
        .into_iter()
        .zip([(0x444749, 0xb5b6b7), (0xd9dada, 0x555658)])
        .map(|(theme, (rest, disabled))| (theme, rest, disabled))
    {
        let arrow = |state| theme.input.step_arrow(state);
        assert_eq!(arrow(WidgetState::NONE).color, hex(rest));
        assert_eq!(arrow(WidgetState::NONE).size, 10.0);
        assert_eq!(arrow(WidgetState::NONE).stroke_width, Some(1.001));
        assert_eq!(arrow(WidgetState::FOCUSED).color, hex(rest));
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::HOVER.union(WidgetState::FOCUSED),
        ] {
            assert_eq!(arrow(state).color, hex(0x3daee9), "{state:?}");
        }
        for state in [
            WidgetState::DISABLED,
            WidgetState::DISABLED.union(WidgetState::HOVER),
        ] {
            assert_eq!(arrow(state).color, hex(disabled), "{state:?}");
        }
        assert_eq!(
            theme.input.step_buttons,
            Some(StepButtons::Column {
                inset: 2.0,
                width: 20.0,
                height: 20.0,
            })
        );
        assert_eq!(theme.text_area.step_buttons, None);
        assert!(
            theme
                .text_area
                .step_arrow(WidgetState::NONE)
                .stated
                .is_empty()
        );
    }
}

/// A disabled slider draws no value part (kde.md D2).
#[test]
fn a_disabled_slider_has_no_value_part() {
    for theme in both_schemes() {
        let part = theme.slider.active_track(WidgetState::DISABLED);
        assert_eq!(part.fill, Paint::None);
        assert_eq!(part.stroke, Stroke::None);
    }
}

/// The line round a filled groove is Highlight at the system's `frameContrast` (kde.md B2, B3),
/// and a disabled progress bar's the Disabled Highlight at it (K223), also where the system
/// states no Window colour (the strict review of core round 26).
#[test]
fn the_filled_groove_s_line_follows_frame_contrast() {
    let theme = light_with(system_with(|os| os.kde_frame_contrast = Some(0.4)));
    for part in [
        theme.slider.active_track(WidgetState::NONE),
        theme.progress_bar.fill(WidgetState::NONE),
        theme.progress_bar.fill(WidgetState::DISABLED),
    ] {
        let alpha = outline_color(&part.stroke).map(|color| color.to_srgb8()[3]);
        assert_eq!(alpha, Some(102));
    }
}

/// A segment fades towards a highlighted look and changes back at once (kde-more.md K34).
#[test]
fn a_segment_fades_only_towards_highlighted() {
    for theme in both_schemes() {
        let transition = |state| theme.segmented_control.segment(state).transition;
        assert_eq!(transition(WidgetState::NONE), Some(NO_TRANSITION));
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
            WidgetState::FOCUS_VISIBLE,
        ] {
            assert_eq!(transition(state), Some(SEGMENT_TRANSITION), "{state:?}");
        }
    }
}

/// A sidebar's row changes at once, as a list row (kde-more.md K51).
#[test]
fn sidebar_rows_change_at_once() {
    for theme in both_schemes() {
        assert_eq!(
            theme.sidebar.item(WidgetState::HOVER).transition,
            Some(NO_TRANSITION)
        );
    }
}

/// kde-breeze states neither the spinner's ring nor the status text: both hold the crate's
/// defaults, reported as unstated; its spinner is Breeze's icon, 32 in a room of 36 (KDE spec
/// §2.1; kde-more.md K69, K121, K134).
#[test]
fn kde_leaves_the_spinner_s_ring_and_the_status_text_unstated() {
    for theme in both_schemes() {
        for value in [
            RequiredValue::SpinnerStrokeWidth,
            RequiredValue::SpinnerMinDiameter,
            RequiredValue::StatusForeground(StatusKind::Error),
            RequiredValue::StatusForeground(StatusKind::Warning),
            RequiredValue::StatusForeground(StatusKind::Success),
            RequiredValue::StatusForeground(StatusKind::Information),
        ] {
            assert!(!theme.states(value), "{value:?}");
        }
        assert_eq!(theme.spinner.kind, Some(SpinnerKind::Icon));
        assert_eq!(theme.spinner.diameter, 32.0);
        assert_eq!(theme.spinner.room, Some(36.0));
    }
}

/// backlog 1005 (kde-more.md K121): a KDE status colour is a text and line colour, so each role's
/// `standalone`, the colour as text on the window and the view, is the role's colour itself, and
/// its `foreground`, text on the solid colour, is left unstated (above): #da4453, #f67400,
/// #27ae60 and #3daee9 in Breeze Light.
#[test]
fn a_kde_status_colour_is_its_own_text_colour() {
    for theme in both_schemes() {
        let roles = &theme.colors;
        for (name, role) in [
            ("error", &roles.error),
            ("warning", &roles.warning),
            ("success", &roles.success),
            ("info", &roles.info),
        ] {
            assert_eq!(role.standalone, Some(role.fill), "{name}");
        }
    }
    let [light, _] = both_schemes();
    let roles = &light.colors;
    assert_eq!(
        [&roles.error, &roles.warning, &roles.success, &roles.info].map(|r| rgb8(r.fill)),
        [0xda4453, 0xf67400, 0x27ae60, 0x3daee9]
    );
}

/// kde-more.md K244: a disabled spinner is the Window set's Disabled text in the grey of
/// Kirigami's shader, half opaque: 160.9 and 105.7, on the window #c8c8c9 and #444647 within a
/// step (the shader's grey and its blend are the GPU's, in 8 bits, where the test composites the
/// half-opaque grey in floats rounded once); a text with a hue of its own (200, 30, 60), whose Disabled colour is #de9ba9, 170.3.
#[test]
fn a_disabled_spinner_is_half_the_grey_of_the_disabled_text() {
    let grey = |theme: &ResolvedTheme| {
        let color = theme.spinner.disabled_color?;
        assert_eq!(color.a, 0.5);
        Some(color.with_alpha(1.0).to_srgb8())
    };
    let opaque = |v: u8| Some([v, v, v, 255]);
    let [light, dark] = both_schemes();
    assert_eq!((grey(&light), grey(&dark)), (opaque(161), opaque(106)));
    for (theme, c, seen) in [(&light, LIGHT, 0xc8c8_c9ff), (&dark, DARK, 0x4446_47ff)] {
        let drawn = theme
            .spinner
            .disabled_color
            .map(|color| color.composite_over(c.window_background).to_srgb8());
        let seen = srgb8(seen).to_srgb8();
        assert!(
            drawn.is_some_and(|drawn| drawn.iter().zip(seen).all(|(d, s)| d.abs_diff(s) <= 1)),
            "{drawn:?} against {seen:?}"
        );
    }
    let tinted = SystemOverrides {
        color_schemes: vec![(
            (Scheme::Light, Contrast::Normal),
            OsColors {
                surfaces: Some(OsSurfaceOverrides {
                    window: set(0xeff0f1, 0xc81e3c, None),
                    ..OsSurfaceOverrides::default()
                }),
                ..OsColors::default()
            },
        )],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    };
    let theme = light_with(tinted);
    assert_eq!(
        theme.menu.item_label(WidgetState::DISABLED).color,
        srgb8(0xde9b_a9ff)
    );
    assert_eq!(grey(&theme), opaque(170));
    let unstated = Theme::preset(Preset::Material3).resolve_current().spinner;
    assert_eq!(unstated.disabled_color, None);
}

/// kde-more.md K69: Kirigami draws a spinner's icon at its size rounded down to an icon size,
/// 16, 22, 32 or 48, the size itself below 16 and from 64 on: the room of 36 gives the icon of 32.
#[test]
fn a_spinner_s_icon_is_rounded_down_to_an_icon_size() {
    for theme in both_schemes() {
        let spinner = &theme.spinner;
        assert_eq!(
            spinner.room.map(|room| spinner.icon_size(room)),
            Some(spinner.diameter)
        );
        let drawn: Vec<f32> = [
            8.0, 15.9, 16.0, 21.0, 22.0, 31.5, 32.0, 36.0, 47.0, 48.0, 63.0, 64.0, 100.0,
        ]
        .into_iter()
        .map(|size| spinner.icon_size(size))
        .collect();
        assert_eq!(
            drawn,
            [
                8.0, 15.9, 16.0, 16.0, 22.0, 22.0, 32.0, 32.0, 32.0, 48.0, 48.0, 64.0, 100.0
            ]
        );
    }
    let unstated = Theme::preset(Preset::Material3).resolve_current().spinner;
    assert_eq!(unstated.icon_sizes, None);
    assert_eq!(unstated.icon_size(36.0), 36.0);
}

/// The keyboard focus rings a check box 5, a radio button 8 and a slider's handle 8.4995 round,
/// the handle's ring on its 1.001 pen's centre line, 0.5005 inside its edge (kde-more.md K139).
#[test]
fn the_focus_rings_the_indicator_and_the_handle() {
    for theme in both_schemes() {
        let state = WidgetState::FOCUS_VISIBLE;
        for (part, offset, radius) in [
            (theme.checkbox.indicator(state), 0.0, 5.0),
            (theme.radio.indicator(state), 0.0, 8.0),
            (theme.slider.thumb(state), -1.001 / 2.0, 9.0 - 1.001 / 2.0),
        ] {
            let ring = part.focus.as_deref().cloned();
            let mut want = FocusIndicator::new(
                FocusKind::Ring,
                Stroke::uniform(FOCUS_RING_WIDTH, theme.colors.focus_ring),
                Stroke::None,
                offset,
                Some(Corners::uniform(radius)),
                Some(FocusTrigger::KeyboardOnly),
            );
            want.returns_with_window = Some(false);
            want.kept_at_press = Some(true);
            assert_eq!(ring, Some(want), "{radius}");
        }
    }
}

/// Breeze's marks, and a menu's checkable items with the whole check box in a column of their
/// own, submenus over the menu's edge and bold section titles at 0.7 (kde-more.md K36, K37, K40,
/// K41, K42, K84, K85, K89).
#[test]
fn breeze_s_marks_and_menu_checks() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let lines = |shape: &Option<MarkShape>| match shape {
            Some(MarkShape::Lines { lines, round }) => {
                Some((lines.iter().map(|l| l.to_vec()).collect::<Vec<_>>(), *round))
            }
            _ => None,
        };
        assert_eq!(
            lines(&theme.marks.check),
            Some((vec![CHECK_MARK_LINE.to_vec()], false))
        );
        assert_eq!(
            lines(&theme.marks.arrow),
            Some((vec![ARROW_MARK_LINE.to_vec()], false))
        );
        assert!(matches!(
            &theme.marks.mixed,
            Some(MarkShape::Boxes { boxes, corner_radius })
                if boxes[..] == MIXED_MARK_BOXES[..] && *corner_radius == 0.0
        ));
        assert_eq!(theme.menu.check_style, Some(MenuCheckStyle::Indicator));
        assert_eq!(theme.menu.check_column, Some([6.0, 19.0]));
        assert_eq!(theme.menu.submenu_offset, Some([-4.0, 0.0]));
        assert_eq!(theme.menu.section_label.weight, 700);
        assert_eq!(
            theme.menu.section_label.color,
            translucent(c.window_foreground, 0.7)
        );
    }
}

/// kde-breeze resolved under `motion` and `animation_scale`.
fn under_motion(motion: MotionPreference, animation_scale: Option<f32>) -> ResolvedTheme {
    Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(SystemOverrides {
            animation_scale,
            ..SystemOverrides::default()
        })
        .resolve(&ThemeContext::light().with_motion(motion))
}

/// Kirigami's parts take its 200 ms in/out curve, the switch's handle 90 ms, a dialog rises 36
/// px; each scaled by the animation speed and none without motion (kde-more.md K54, K60, K62);
/// the tool tip's own times (K82, K98) do not scale.
#[test]
fn kirigami_s_parts_take_kirigami_s_durations() {
    let quad = |duration_ms| {
        Some(Transition {
            duration_ms,
            delay_ms: 0,
            timing: Timing::QuadInOut,
        })
    };
    for (motion, scale, factor) in [
        (MotionPreference::Full, None, 1.0),
        (MotionPreference::Full, Some(0.5), 0.5),
        (MotionPreference::None, None, 0.0),
    ] {
        let theme = under_motion(motion, scale);
        let ms = |base: f32| (base * factor) as u32;
        assert_eq!(
            theme.popover.panel.transition,
            quad(ms(200.0)),
            "{motion:?}"
        );
        assert_eq!(
            theme.dialog.entrance_transition,
            quad(ms(200.0)),
            "{motion:?}"
        );
        assert_eq!(theme.motion_tokens.standard, quad(ms(200.0)), "{motion:?}");
        assert_eq!(
            theme.switch.thumb(WidgetState::CHECKED).transition,
            quad(ms(90.0)),
            "{motion:?}"
        );
        assert_eq!(
            theme.switch.track(WidgetState::CHECKED).transition,
            Some(NO_TRANSITION),
            "{motion:?}"
        );
        assert_eq!(theme.dialog.entrance_distance, Some(36.0));
        assert_eq!(theme.timings.tooltip_reshow_delay_ms, Some(20));
        // kde-more.md K98, K931
        assert_eq!(
            theme.timings.tooltip_reshow_from,
            Some(TooltipReshowFrom::Shown)
        );
        assert_eq!(theme.timings.tooltip_linger_ms, Some(300));
        assert_eq!(theme.timings.tooltip_hide_ms, Some(10_000));
        assert_eq!(
            theme.timings.tooltip_hide_per_char,
            Some(TooltipCharTime::new(40, 100))
        );
    }
}

/// A movable tab bar's slide, 250 ms InOutQuad (kde-more.md K1178), runs under the motion
/// setting as the other transitions do: 0 ms without motion or at a scale of 0, 125 ms at 0.5.
#[test]
fn the_tab_slide_runs_under_the_motion_setting() {
    let quad = |duration_ms| {
        Some(Transition {
            duration_ms,
            delay_ms: 0,
            timing: Timing::QuadInOut,
        })
    };
    for (motion, scale, ms) in [
        (MotionPreference::Full, None, 250),
        (MotionPreference::Full, Some(0.5), 125),
        (MotionPreference::Full, Some(0.0), 0),
        (MotionPreference::None, None, 0),
    ] {
        assert_eq!(
            under_motion(motion, scale).timings.tab_slide,
            quad(ms),
            "{motion:?} {scale:?}"
        );
    }
}

/// K1228 (probe Q70): the focus line that comes back after a release slide fades in linearly
/// over 100 ms, the selected tab's focus fade (`tab.tab`'s fade on FOCUSED, K203): 100 ms,
/// linear, half that at an animation scale of 0.5, none without motion.
#[test]
fn the_focus_line_fades_in_after_a_release_slide_as_measured() {
    for (motion, scale, ms) in [
        (MotionPreference::Full, None, 100),
        (MotionPreference::Full, Some(0.5), 50),
        (MotionPreference::None, None, 0),
    ] {
        let theme = under_motion(motion, scale);
        let tab = theme.tab.tab(WidgetState::SELECTED);
        let focus = tab
            .fades
            .as_deref()
            .and_then(|fades| fades.iter().find(|f| f.flags == WidgetState::FOCUSED))
            .map(|fade| fade.transition);
        let want = Some(Transition {
            duration_ms: ms,
            delay_ms: 0,
            timing: Timing::Linear,
        });
        assert_eq!(focus, want, "{motion:?} {scale:?}");
    }
}

/// The dialog drawn in the window: header 8 with one more below for its line, footer 8, the
/// lines in the Window set's interpolation, centred, icons on its buttons and a close button
/// (kde-more.md K65, K67, K136, K142).
#[test]
fn kirigami_s_dialog_has_its_header_and_footer() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let dialog = &theme.dialog;
        assert_eq!(dialog.header_padding, Some(Edges::new(8.0, 8.0, 9.0, 8.0)));
        assert_eq!(dialog.footer_padding, Some(Edges::all(8.0)));
        assert_eq!(dialog.panel.padding, Edges::new(8.0, 8.0, 0.0, 8.0));
        assert_eq!(
            dialog.area_line,
            Some(Stroke::uniform(1.0, c.popover_border))
        );
        assert_eq!(
            dialog.area_line_placement,
            Some(DialogAreaLinePlacement::HeaderAndFooter)
        );
        assert_eq!(dialog.placement, Some(DialogPlacement::Centered));
        assert_eq!(dialog.button_icons, Some(true));
        assert_eq!(dialog.close_button, Some(true));
    }
}

/// kde-more.md K66: KDE's dialog buttons stand at the row's right end, never centred, OK left of
/// Cancel; in Kirigami's dialog every role in one block (K375, K378).
#[test]
fn a_dialog_s_buttons_stand_at_the_row_s_end() {
    use DialogButtonRole::{Accept, Action, Apply, Destructive, Help, No, Reject, Reset, Yes};
    for theme in both_schemes() {
        assert_eq!(theme.dialog.button_align, Some(DialogButtonAlign::End));
        assert_eq!(
            theme.dialog.button_order,
            Some(DialogButtonOrder::PrimaryLeft)
        );
        assert_eq!(
            theme.dialog.button_roles.as_deref(),
            Some(
                &[
                    Help,
                    Reset,
                    Yes,
                    No,
                    Accept,
                    Apply,
                    Destructive,
                    Reject,
                    Action
                ][..]
            )
        );
    }
}

/// K377: Kirigami's dialog has no default button: none is drawn apart or takes the focus as
/// the dialog opens, and Return and Enter press none.
#[test]
fn a_dialog_has_no_default_button() {
    for theme in both_schemes() {
        assert_eq!(theme.dialog.default_button, Some(DialogDefaultButton::None));
    }
}

/// The places of an application's buttons in kde-breeze's dialog row, `roles` in the
/// application's order, as indices into it.
fn kde_places(dialog: &DialogWidget, roles: &[DialogButtonRole]) -> Option<Vec<usize>> {
    dialog.button_places(roles).map(|places| places.main)
}

/// K375, K378: Kirigami's dialog, every button in one block in the order Help, Reset,
/// Yes, No, the accepting buttons, Apply, Discard, the rejecting buttons, then the application's
/// own actions. Each case as P20 measured it, given in another order than the row's: Ok+Cancel;
/// Ok+Cancel+Apply (OK, Apply, Cancel); Help+Ok+Cancel; Reset+Ok+Cancel+Apply; Yes+No+Cancel;
/// Save+Discard+Cancel; Ok+Cancel with an action (OK, Cancel, Action); Cancel+Apply+Ok+Help+Reset
/// (Help, Reset, OK, Apply, Cancel, no group apart). Inside one role the application's order, as
/// Qt Widgets' button box keeps the order of adding (K371: Save+Ok+Cancel and Ok+Save+Cancel
/// keep theirs); Kirigami's own order there is fixed (OK before Save, K375), not a role's.
#[test]
fn a_dialog_s_buttons_take_kirigami_s_places_by_role() {
    use DialogButtonRole::{Accept, Action, Apply, Destructive, Help, No, Reject, Reset, Yes};
    let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let dialog = &theme.dialog;
    for (roles, places) in [
        (&[Reject, Accept][..], &[1, 0][..]),
        (&[Reject, Apply, Accept], &[2, 1, 0]),
        (&[Reject, Accept, Help], &[2, 1, 0]),
        (&[Apply, Reject, Accept, Reset], &[3, 2, 0, 1]),
        (&[Reject, No, Yes], &[2, 1, 0]),
        (&[Reject, Destructive, Accept], &[2, 1, 0]),
        (&[Action, Reject, Accept], &[2, 1, 0]),
        (&[Reject, Apply, Accept, Help, Reset], &[3, 4, 2, 1, 0]),
        (&[Accept, Accept, Reject], &[0, 1, 2]),
        (&[Reject, Accept, Accept], &[1, 2, 0]),
        (
            &[
                Action,
                Reject,
                Destructive,
                Apply,
                Accept,
                No,
                Yes,
                Reset,
                Help,
            ],
            &[8, 7, 6, 5, 4, 3, 2, 1, 0],
        ),
        (&[], &[]),
    ] {
        assert_eq!(
            kde_places(dialog, roles).as_deref(),
            Some(places),
            "{roles:?}"
        );
    }
}

/// A 0.8.2 theme's `button_order = "primary_right"` over kde-breeze still puts Cancel before OK:
/// the accepting and the rejecting role change places in `button_roles`, the others stay (the
/// ruling's §1.3: Ok+Cancel gives Cancel, OK; Ok+Apply+Cancel gives Cancel, Apply, OK).
#[test]
fn a_patched_button_order_swaps_accept_and_reject_in_the_roles() {
    use crate::patch::{DialogPatch, ThemePatch, WidgetPatchMap};
    use DialogButtonRole::{Accept, Apply, Help, Reject};
    let patch = ThemePatch::new().widget_rules(
        WidgetPatchMap::new()
            .dialog(DialogPatch::new().button_order(DialogButtonOrder::PrimaryRight)),
    );
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_patch(patch)
        .resolve(&ThemeContext::light());
    let dialog = &theme.dialog;
    assert_eq!(
        kde_places(dialog, &[Accept, Reject]).as_deref(),
        Some(&[1, 0][..])
    );
    assert_eq!(
        kde_places(dialog, &[Accept, Apply, Reject]).as_deref(),
        Some(&[2, 1, 0][..])
    );
    assert_eq!(
        kde_places(dialog, &[Accept, Help, Reject]).as_deref(),
        Some(&[1, 2, 0][..])
    );
}

/// kde-more.md K255 (measured): the header's and the footer's paddings count from the panel's
/// outer edge, its 1 px line inside them: a header 51 high with its close button (a tool button
/// box of 34, K149), 8 above and 9 below it, the footer 50 high round its 34 high buttons, both
/// from the outer edges; the content's padding counts from the line.
#[test]
fn a_dialog_s_header_and_footer_count_from_the_panel_s_outer_edge() -> TestResult {
    for theme in both_schemes() {
        let dialog = &theme.dialog;
        assert_eq!(dialog.header_footer_from_outer_edge, Some(true));
        let Stroke::Uniform { width: line, .. } = dialog.panel.stroke else {
            return Err(format!("no uniform panel line: {:?}", dialog.panel.stroke).into());
        };
        assert_eq!(line, 1.0);
        let header = dialog.header_padding.ok_or("no header padding")?;
        let footer = dialog.footer_padding.ok_or("no footer padding")?;
        let from_outer = dialog
            .header_footer_from_outer_edge
            .ok_or("no edge stated")?;
        // From the panel's outer edge: where the paddings count from the line's inner edge, the
        // line comes on top of them.
        let outside = if from_outer { 0.0 } else { line };
        let button = 34.0;
        assert_eq!(outside + header.top + button + header.bottom, 51.0);
        assert_eq!(footer.top + button + footer.bottom + outside, 50.0);
        assert_eq!(
            (
                outside + header.top,
                outside + header.right,
                footer.right + outside,
                footer.bottom + outside
            ),
            (8.0, 8.0, 8.0, 8.0),
            "the button from the outer edges"
        );
    }
    Ok(())
}

/// kde-more.md K180, K262 (measured 2026-12-22 at 7 to 14 pt, scales 1 and 2): a push button's
/// box is its frame and a margin of 1 on every side: without an icon 30, 32, 34, 34, 36, 38, 38,
/// 42, 42 high at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt, the text line made even + 16, and
/// with one (K261) max(the even line, 16) + 16, 2 higher at 7 pt alone; at least 84 wide, the
/// frame at least 82. Flat or framed, the same box: the flat body states the framed one's margin,
/// padding and least size, and its frame is counted at the framed line's width, as a flat look
/// never changes a box's size (`a_state_s_outline_or_a_flat_look_never_changes_a_box_s_size`),
/// though at rest it draws no line.
#[test]
fn a_push_button_s_box_is_its_frame_and_a_margin_of_1() -> TestResult {
    let readings = [
        (7.0, 30.0, 32.0),
        (8.0, 32.0, 32.0),
        (9.0, 34.0, 34.0),
        (10.0, 34.0, 34.0),
        (10.5, 36.0, 36.0),
        (11.0, 38.0, 38.0),
        (12.0, 38.0, 38.0),
        (13.5, 42.0, 42.0),
        (14.0, 42.0, 42.0),
    ];
    for (points, text_only, with_icon) in readings {
        let theme = ui_at_points(points);
        let button = &theme.button;
        for query in [
            ButtonQuery::new(WidgetState::NONE),
            ButtonQuery::flat().state(WidgetState::NONE),
        ] {
            let body = button.body(query);
            assert_eq!(body.margin, Edges::all(1.0), "{points} pt: the margin");
            let framed = button.body(ButtonQuery::new(WidgetState::NONE));
            assert_eq!(
                (body.padding, body.min_size),
                (framed.padding, framed.min_size),
                "{points} pt: flat or framed"
            );
            let stroke =
                uniform_width(&framed.stroke).ok_or("the button's stroke is not uniform")?;
            let text = label_box(button, button.label(query).line_height, 1.0);
            let frame =
                |content: f32| content + body.padding.top + body.padding.bottom + 2.0 * stroke;
            let boxed = |content: f32| body.margin.top + frame(content) + body.margin.bottom;
            assert!(
                about(boxed(text), text_only),
                "{points} pt: the box, text only"
            );
            assert!(
                about(frame(text), text_only - 2.0),
                "{points} pt: the frame, text only"
            );
            let icon = button.icon(query).size;
            assert!(
                about(boxed(text.max(icon)), with_icon),
                "{points} pt: the box with an icon"
            );
            let least = body.min_size[0].ok_or("no least width")?;
            assert!(about(least, 82.0), "{points} pt: the frame's least width");
            assert!(about(body.margin.left + least + body.margin.right, 84.0));
        }
    }
    Ok(())
}

/// kde-more.md K261 (measured 2026-12-22 at scales 1, 1.25 and 2): a dialog's footer is its
/// buttons' box and its padding of 8, the box the push button's with an icon (K180, K67), its
/// frame 1 inside on every side (the button's margin): the boxes 32, 32, 34, 34, 36, 38, 38, 42, 42 and the footers 48,
/// 48, 50, 50, 52, 54, 54, 58, 58 at 7, 8, 9, 10, 10.5, 11, 12, 13.5 and 14 pt; the frames 9 from
/// the outer bottom and right edges and 8 apart.
#[test]
fn a_dialog_s_footer_is_its_buttons_boxes_and_its_padding() -> TestResult {
    let readings = [
        (7.0, 32.0, 48.0),
        (8.0, 32.0, 48.0),
        (9.0, 34.0, 50.0),
        (10.0, 34.0, 50.0),
        (10.5, 36.0, 52.0),
        (11.0, 38.0, 54.0),
        (12.0, 38.0, 54.0),
        (13.5, 42.0, 58.0),
        (14.0, 42.0, 58.0),
    ];
    let rest = ButtonQuery::new(WidgetState::NONE);
    for (points, measured_box, measured_footer) in readings {
        let theme = ui_at_points(points);
        let dialog = &theme.dialog;
        let padding = dialog.footer_padding.ok_or("no footer padding")?;
        assert_eq!(dialog.button_icons, Some(true));
        let button = &theme.button;
        let body = button.body(rest);
        let margin = body.margin;
        let stroke = uniform_width(&body.stroke).ok_or("the button's stroke is not uniform")?;
        let content =
            label_box(button, button.label(rest).line_height, 1.0).max(button.icon(rest).size);
        let frame = content + body.padding.top + body.padding.bottom + 2.0 * stroke;
        let boxed = margin.top + frame + margin.bottom;
        assert!(
            about(boxed, measured_box),
            "{points} pt: the button's box {boxed}"
        );
        let footer = padding.top + boxed + padding.bottom;
        assert!(
            about(footer, measured_footer),
            "{points} pt: the footer {footer}"
        );
        let (bottom, right) = (padding.bottom + margin.bottom, padding.right + margin.right);
        assert_eq!(
            (bottom, right),
            (9.0, 9.0),
            "{points} pt: the frame from the bottom and the right"
        );
        let apart = margin.right + dialog.button_gap + margin.left;
        assert_eq!(apart, 8.0, "{points} pt: the frames apart");
    }
    Ok(())
}

/// The open list of a combo box is the menu's panel without padding, its rows 30 with the text 3
/// from the side and 6 above and below, at most 10 (kde-more.md K131, K132).
#[test]
fn a_combo_box_s_list_is_the_menu_s_panel_without_padding() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let list = theme.combo_box.list(WidgetState::NONE);
        let menu = theme.menu.panel(WidgetState::NONE);
        assert_eq!(list.fill, Paint::Solid(c.menu_background));
        assert_eq!(list.stroke, menu.stroke);
        assert_eq!(list.corners, menu.corners);
        assert_eq!(list.shadows, menu.shadows);
        assert_eq!(list.padding, Edges::all(-1.0));
        assert_eq!(
            theme.combo_box.row_padding,
            Some(Edges::symmetric(6.0, 3.0))
        );
        // kde-more.md K982 (probe Q44): the first row 31 high, its extra pixel under its text
        assert_eq!(
            theme.combo_box.first_row_padding,
            Some(Edges::new(6.0, 3.0, 7.0, 3.0))
        );
        assert_eq!(theme.combo_box.max_rows, Some(10));
    }
}

/// The hovered row of a combo box's list and its current row, which the keyboard moves, are
/// Highlight at 0.3, as Qt's raster lays it ([`raster_fill`]), in an opaque 1 px line of
/// Highlight, corners 4.9995 (probe FP), pressed or not; at rest it
/// draws nothing (kde-more.md K132, K143: breezestyle.cpp `ComboBoxItemDelegate::paint` on
/// `State_Selected` at breeze v6.8.4).
#[test]
fn a_combo_box_s_hovered_row_has_an_opaque_highlight_line() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
        ] {
            let row = theme.combo_box.item(state);
            assert_eq!(
                row.fill,
                Paint::Solid(raster(c.selection_background)),
                "{state:?}"
            );
            assert_eq!(
                row.stroke,
                pen_line(1.0, c.selection_background),
                "{state:?}"
            );
            // probe FP: the path radius 4.4995, half the pen inside the row
            assert_eq!(row.corners, Corners::uniform(4.4995 + 0.5), "{state:?}");
        }
        let row = theme.combo_box.item(WidgetState::NONE);
        assert_eq!(row.fill, Paint::None);
        assert_eq!(row.stroke, Stroke::None);
    }
}

/// The pixels of a disabled row in a combo box's open list (kde-more.md K219, `out_m4_*`): the
/// panel, the text, the Disabled group's Highlight, and under the pointer a colour row's highlight
/// in it, its fill, its line's premultiplied source, its line at scale 1 and the line's outer and
/// inner device pixel at scale 2.
struct DisabledRow {
    panel: u32,
    text: u32,
    highlight: u32,
    fill: u32,
    line_source: [u8; 4],
    line: u32,
    outer: u32,
    inner: u32,
}

/// A disabled row of a combo box's list is lettered in the Disabled Text in every state; a plain
/// one draws no highlight in any, which it states, and a colour combo box's, a list's row, draws
/// under the pointer the hovered row's highlight in the Disabled group's Highlight, held the same,
/// in a view with or without the focus, both paints as Qt's raster lays them ([`raster_fill`]):
/// the fill at 0.3, its pixel the measured one exactly; the line at 0.8, the Disabled Highlight as
/// Qt holds it (16 bits), the source (182, 183, 185) / (24, 27, 29) at 204, its three pixels the
/// measured ones exactly, laid in Qt's 8-bit steps, the fill over half the line's pixel
/// ([`edge8`]) (kde-more.md K219).
#[test]
fn a_disabled_row_s_look_is_breeze_s() -> TestResult {
    let disabled = WidgetState::DISABLED;
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let rows = [
        DisabledRow {
            panel: 0xf4f5f5,
            text: 0xaaabac,
            highlight: 0xe3e5e7,
            fill: 0xeef0f0,
            line_source: [182, 183, 185, 204],
            line: 0xe6e8ea,
            outer: 0xe7e8ea,
            inner: 0xe6e7e9,
        },
        DisabledRow {
            panel: 0x1c1f22,
            text: 0x606263,
            highlight: 0x1f2124,
            fill: 0x1d2023,
            line_source: [24, 27, 29, 204],
            line: 0x1e2124,
            outer: 0x1e2124,
            inner: 0x1e2124,
        },
    ];
    for (theme, want) in both_schemes().iter().zip(rows) {
        let scheme = theme.context.scheme;
        let combo_box = &theme.combo_box;
        let text = hex(want.text);
        for state in [disabled, disabled | hover, disabled | hover | pressed] {
            assert_eq!(theme.list.item_label(state).color, text, "{state:?}");
            assert_eq!(theme.sidebar.item_label(state).color, text, "{state:?}");
        }
        for state in [
            disabled,
            disabled | hover,
            disabled | hover | pressed,
            disabled | WidgetState::SELECTED,
        ] {
            assert_eq!(combo_box.item_label(state).color, text, "{state:?}");
            let row = combo_box.item(state);
            assert_eq!(row.fill, Paint::None, "{scheme:?} {state:?}");
            assert_eq!(row.stroke, Stroke::None, "{scheme:?} {state:?}");
            assert_eq!(row.shadows, None, "{scheme:?} {state:?}");
            let nothing = PartStated::FILL | PartStated::STROKE | PartStated::SHADOWS;
            assert!(row.from_state.contains(nothing), "{scheme:?} {state:?}");
        }
        assert_eq!(theme.list.highlight(disabled).fill, Paint::None);
        assert_eq!(theme.list.highlight(disabled).stroke, Stroke::None);
        let row = theme.list.highlight(disabled | hover);
        let unfocused = WidgetState::UNFOCUSED_VIEW;
        for state in [
            disabled | pressed,
            disabled | hover | pressed,
            disabled | unfocused | hover,
        ] {
            let other = theme.list.highlight(state);
            assert_eq!(other.fill, row.fill, "{scheme:?} {state:?}");
            assert_eq!(other.stroke, row.stroke, "{scheme:?} {state:?}");
            assert_eq!(other.corners, row.corners, "{scheme:?} {state:?}");
        }
        let item = theme.sidebar.item(disabled | hover);
        assert_eq!((&item.fill, &item.stroke), (&row.fill, &row.stroke));
        let panel = combo_box.list(WidgetState::NONE).fill;
        assert_eq!(solid(&panel), Some(hex(want.panel)), "{scheme:?}");
        let fill = solid(&row.fill).ok_or("no solid fill")?;
        let line = outline_color(&row.stroke).ok_or("no uniform line")?;
        let align = uniform_align(&row.stroke).ok_or("no uniform line")?;
        assert_eq!(fill, raster(hex(want.highlight)), "{scheme:?}");
        assert_eq!(
            line.to_premultiplied_srgb8(),
            want.line_source,
            "{scheme:?}"
        );
        let panel = hex(want.panel);
        assert_eq!(
            fill.composite_over(panel).to_srgb8(),
            hex(want.fill).to_srgb8(),
            "{scheme:?} fill"
        );
        let edge = |coverage| edge8(want.panel, fill, line, coverage, 255).ok_or("no pixel");
        for (name, got, measured) in [
            ("line", edge(fill_coverage(align))?, want.line),
            ("outer", edge(0)?, want.outer),
            ("inner", edge(255)?, want.inner),
        ] {
            assert_eq!(
                got, measured,
                "{scheme:?} {name}: {got:06x}, measured {measured:06x}"
            );
        }
    }
    Ok(())
}

/// The one colour of the sides a per-side `stroke` draws.
fn side_color(stroke: &Stroke) -> Option<Color> {
    let Stroke::Complex(sides) = stroke else {
        return None;
    };
    let mut drawn = [&sides.top, &sides.right, &sides.bottom, &sides.left]
        .into_iter()
        .filter(|side| side.width > 0.0)
        .map(|side| solid(&side.paint));
    let first = drawn.next()?;
    drawn.all(|color| color == first).then_some(first)?
}

/// A disabled view, tab bar, menu bar and group box are drawn from the Disabled colour group, each
/// colour the measured one (kde-more.md K222: `out_m1_*`, `out_m2_*`, light then dark): the solid
/// fills, lines and texts exactly; a translucent line, as Qt's raster lays it ([`raster_fill`]),
/// over its ground exactly too, laid in Qt's 8-bit steps, a handle's fill over half of its line's
/// pixel ([`edge8`]).
#[test]
fn a_disabled_view_is_drawn_in_the_measured_colours() -> TestResult {
    let disabled = WidgetState::DISABLED;
    let (hover, selected) = (WidgetState::HOVER, WidgetState::SELECTED);
    let on_bar = disabled | WidgetState::HOVER_WITHIN;
    for (at, theme) in both_schemes().iter().enumerate() {
        let scheme = theme.context.scheme;
        let (list, sidebar, tab) = (&theme.list, &theme.sidebar, &theme.tab);
        let alternate = ListQuery::from(disabled).alternate(true);
        let vertical = |state| StyleQuery::from(state).orientation(Orientation::Vertical);
        let fill = |part: PartStyle| solid(&part.fill);
        let line = |part: PartStyle| outline_color(&part.stroke);
        let exact = [
            (
                "list.container",
                fill(list.container(disabled)),
                [0xf3f3f3, 0x131517],
            ),
            (
                "list.container line",
                line(list.container(disabled)),
                [0xd6d7d9, 0x2d3033],
            ),
            (
                "list.row alternate",
                fill(list.row(alternate)),
                [0xebebeb, 0x1c1e20],
            ),
            (
                "list.highlight",
                fill(list.highlight(disabled | selected)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "list.highlight line",
                line(list.highlight(disabled | selected)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "list.highlight hovered",
                fill(list.highlight(disabled | selected | hover)),
                [0xfafcfe, 0x222528],
            ),
            (
                "list.highlight hovered line",
                line(list.highlight(disabled | selected | hover)),
                [0xfafcfe, 0x222528],
            ),
            (
                "list.item_label",
                Some(list.item_label(disabled).color),
                [0xaaabac, 0x606263],
            ),
            (
                "list.item_label selected",
                Some(list.item_label(disabled | selected).color),
                [0xa0a1a3, 0x686a6c],
            ),
            (
                "sidebar.container",
                fill(sidebar.container(disabled)),
                [0xf3f3f3, 0x131517],
            ),
            (
                "sidebar.container line",
                side_color(&sidebar.container(disabled).stroke),
                [0xd6d7d9, 0x2d3033],
            ),
            (
                "sidebar.item",
                fill(sidebar.item(disabled | selected)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "sidebar.item hovered",
                fill(sidebar.item(disabled | selected | hover)),
                [0xfafcfe, 0x222528],
            ),
            (
                "sidebar.item_label",
                Some(sidebar.item_label(disabled).color),
                [0xaaabac, 0x606263],
            ),
            (
                "sidebar.item_label selected",
                Some(sidebar.item_label(disabled | selected).color),
                [0xa0a1a3, 0x686a6c],
            ),
            (
                "list.header",
                fill(list.header(disabled)),
                [0xf0f0f0, 0x272a2e],
            ),
            (
                "list.header_rest",
                fill(list.header_rest(disabled)),
                [0xf0f0f0, 0x272a2e],
            ),
            (
                "list.grid_color_disabled",
                list.grid_color_disabled,
                [0xbbc0c5, 0x1b1d20],
            ),
            (
                "list.header_label",
                Some(list.header_label(disabled).color),
                [0xa8a9aa, 0x6d6f72],
            ),
            (
                "list.sort_arrow",
                Some(list.sort_arrow(disabled).color),
                [0xb3b4b4, 0x636568],
            ),
            (
                "scrollbar.thumb",
                fill(theme.scrollbar.thumb(disabled)),
                [0xd7d9db, 0x2c2e31],
            ),
            (
                "scrollbar.thumb, the pointer on the bar",
                fill(theme.scrollbar.thumb(on_bar)),
                [0xd2d4d6, 0x313336],
            ),
            (
                "scrollbar.thumb, the pointer on it",
                fill(theme.scrollbar.thumb(on_bar | hover)),
                [0xd2d4d6, 0x313336],
            ),
            (
                "menu_bar.item_label",
                Some(theme.menu_bar.item_label(disabled).color),
                [0x95979a, 0x6d6f72],
            ),
            ("tab.tab", fill(tab.tab(disabled)), [0xbdbfc0, 0x191c1e]),
            (
                "tab.tab selected",
                fill(tab.tab(disabled | selected)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "tab.tab selected line",
                side_color(&tab.tab(disabled | selected).stroke),
                [0xd6d7d9, 0x2d3033],
            ),
            (
                "tab.label",
                Some(tab.label(disabled).color),
                [0xa0a1a3, 0x686a6c],
            ),
            (
                "tab.label selected",
                Some(tab.label(disabled | selected).color),
                [0xa0a1a3, 0x686a6c],
            ),
            (
                "tab.indicator",
                fill(tab.indicator(disabled | selected)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "group_box.container",
                fill(theme.group_box.container(disabled)),
                [0xe8e9ea, 0x1b1e20],
            ),
            (
                "group_box.container line",
                line(theme.group_box.container(disabled)),
                [0xd6d7d9, 0x2d3033],
            ),
            (
                "group_box.title",
                Some(theme.group_box.title(disabled).color),
                [0xaaabac, 0x606263],
            ),
        ];
        for (name, got, want) in exact {
            let want = want.get(at).copied().ok_or("a scheme without a value")?;
            assert_eq!(
                got.map(Color::to_srgb8),
                Some(hex(want).to_srgb8()),
                "{scheme:?} {name}: {want:06x}"
            );
        }
        let base = [0xf3f3f3, 0x131517][at];
        let button = [0xf0f0f0, 0x272a2e][at];
        let handle = |state, coverage: u32| {
            let thumb = theme.scrollbar.thumb(state);
            let fill = solid(&thumb.fill)?;
            edge8(base, fill, outline_color(&thumb.stroke)?, coverage, 255)
        };
        let centre = uniform_align(&theme.scrollbar.thumb(disabled).stroke)
            .map(fill_coverage)
            .ok_or("no uniform line")?;
        let drawn = [
            (
                "list.header line",
                side_color(&list.header(disabled).stroke).and_then(|c| lay8(button, c, 255)),
                [0xe0e0e1, 0x34373b],
            ),
            (
                "list.header_separator",
                fill(list.header_separator(disabled)).and_then(|c| lay8(button, c, 255)),
                [0xe0e0e1, 0x34373b],
            ),
            (
                "list.header_rest line",
                side_color(&list.header_rest(disabled).stroke).and_then(|c| lay8(button, c, 255)),
                [0xe9e9e9, 0x2e3134],
            ),
            (
                "scrollbar.track line",
                side_color(&theme.scrollbar.track(vertical(disabled)).stroke)
                    .and_then(|c| lay8(base, c, 255)),
                [0xe4e4e4, 0x222526],
            ),
            (
                "scrollbar.thumb line",
                handle(disabled, centre),
                [0xd7d8da, 0x2e2f33],
            ),
            (
                "scrollbar.thumb line, outer",
                handle(disabled, 0),
                [0xe2e2e3, 0x242628],
            ),
            (
                "scrollbar.thumb line, inner",
                handle(disabled, 255),
                [0xccced0, 0x383a3d],
            ),
            (
                "scrollbar.thumb line, the pointer on the bar",
                handle(on_bar, centre),
                [0xd5d6d7, 0x303234],
            ),
            (
                "scrollbar.thumb line, the pointer on the bar, inner",
                handle(on_bar, 255),
                [0xc8cacc, 0x3c3e41],
            ),
        ];
        for (name, got, want) in drawn {
            let got = got.ok_or(name)?;
            let want = want.get(at).copied().ok_or("a scheme without a value")?;
            assert_eq!(
                got, want,
                "{scheme:?} {name}: {got:06x}, measured {want:06x}"
            );
        }
        // Nothing is drawn behind a disabled menu title, and a disabled unselected tab has no line.
        for state in [disabled, disabled | hover, disabled | WidgetState::OPEN] {
            // Both stated, so a toolkit's own hover is not left in their place, as at a segment's
            // divider, which Breeze does not draw.
            for part in [
                theme.menu_bar.item(state),
                theme.segmented_control.separator(state),
            ] {
                assert_eq!((part.fill, part.stroke), (Paint::None, Stroke::None));
                let both = PartStated::FILL | PartStated::STROKE;
                assert!(part.stated.contains(both), "{state:?}");
            }
        }
        assert_eq!(tab.tab(disabled | hover).stroke, Stroke::None);
    }
    Ok(())
}

/// In a disabled view nothing but the pointer on a row or on the scroll bar changes a part's look:
/// not the pointer, a press or a selected cell on a header, a menu title or a tab, not the focus
/// the view lacks, not an inactive window, whatever its effects (kde-more.md K222).
#[test]
fn a_disabled_view_s_look_is_the_same_in_every_other_state() {
    let disabled = WidgetState::DISABLED;
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let (selected, unfocused) = (WidgetState::SELECTED, WidgetState::UNFOCUSED_VIEW);
    let within = WidgetState::HOVER_WITHIN;
    let [light, dark] = both_schemes();
    for theme in [light, dark, light_with(unlike_breeze_system())] {
        let scheme = theme.context.scheme;
        let list = &theme.list;
        for view in [disabled, disabled | selected] {
            for pointer in [WidgetState::NONE, hover, pressed, hover | pressed] {
                let state = view | pointer;
                assert_eq!(
                    list.highlight(state | unfocused),
                    list.highlight(state),
                    "{scheme:?} {state:?}"
                );
                assert_eq!(
                    theme.sidebar.item(state | unfocused),
                    theme.sidebar.item(state),
                    "{scheme:?} {state:?}"
                );
                for other in [state, state | unfocused] {
                    assert_eq!(list.item_label(other), list.item_label(view), "{other:?}");
                    assert_eq!(
                        theme.sidebar.item_label(other),
                        theme.sidebar.item_label(view),
                        "{other:?}"
                    );
                }
                let table = |state: WidgetState| {
                    list.highlight(ListQuery::from(ListVariant::Table).state(state))
                };
                assert_eq!(table(state | unfocused), table(state), "{state:?}");
            }
            for pointer in [pressed, hover | pressed] {
                assert_eq!(list.highlight(view | pointer), list.highlight(view | hover));
            }
            assert_eq!(theme.tab.label(view | hover), theme.tab.label(view));
            for pointer in [hover, pressed, hover | pressed] {
                assert_eq!(
                    theme.tab.tab(view | pointer).fill,
                    theme.tab.tab(view).fill,
                    "{scheme:?} {pointer:?}"
                );
            }
        }
        for state in [hover, pressed, selected, hover | selected, unfocused] {
            let state = disabled | state;
            assert_eq!(list.header(state), list.header(disabled), "{state:?}");
            assert_eq!(
                theme.menu_bar.item_label(state),
                theme.menu_bar.item_label(disabled)
            );
        }
        for state in [hover, pressed, hover | pressed, unfocused] {
            let state = disabled | state;
            let thumb = |state: WidgetState| theme.scrollbar.thumb(state);
            assert_eq!(thumb(state), thumb(disabled), "{state:?}");
            assert_eq!(thumb(state | within), thumb(disabled | within), "{state:?}");
            assert_eq!(
                theme.group_box.container(state),
                theme.group_box.container(disabled)
            );
        }
    }
    let fade = KdeStateEffects::new(
        true,
        KdeIntensityEffect::Shade,
        0.1,
        KdeColorEffect::Desaturate,
        0.5,
        hex(0x707070),
        KdeContrastEffect::Fade,
        0.2,
    );
    let mut os = unlike_breeze();
    os.kde_effects = os
        .kde_effects
        .map(|e| KdeColorEffects::new(Some(fade), e.disabled, e.change_selection_color));
    let preset = Theme::preset(Preset::KdeBreeze).with_system_overrides(SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    });
    let [active, inactive] =
        [true, false].map(|on| preset.resolve(&ThemeContext::light().with_window_active(on)));
    assert_ne!(
        active.list.container(WidgetState::NONE),
        inactive.list.container(WidgetState::NONE)
    );
    for state in [disabled, disabled | selected, disabled | hover] {
        let looks = |theme: &ResolvedTheme| {
            (
                [
                    theme.list.container(state),
                    theme.list.row(ListQuery::from(state).alternate(true)),
                    theme.list.highlight(state),
                    theme.list.header(state),
                    theme.list.header_rest(state),
                    theme.list.header_separator(state),
                    theme.sidebar.container(state),
                    theme.sidebar.item(state),
                    theme.scrollbar.track(state),
                    theme.scrollbar.thumb(state),
                    theme.menu_bar.item(state),
                    theme.tab.tab(state),
                    theme.tab.indicator(state),
                    theme.group_box.container(state),
                ]
                .map(|part| (part.fill, part.stroke)),
                [
                    theme.list.item_label(state).color,
                    theme.list.header_label(state).color,
                    theme.sidebar.item_label(state).color,
                    theme.menu_bar.item_label(state).color,
                    theme.tab.label(state).color,
                    theme.group_box.title(state).color,
                ],
                theme.list.sort_arrow(state).color,
            )
        };
        assert_eq!(looks(&active), looks(&inactive), "{state:?}");
    }
}

/// A disabled view's colours follow the system's scheme, through its own Disabled effects, and a
/// palette's (S §3.2, §3.3; kde-more.md K222).
#[test]
fn a_disabled_view_follows_the_scheme() {
    let disabled_state = WidgetState::DISABLED;
    let selected = disabled_state | WidgetState::SELECTED;
    let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
    let check = |theme: &ResolvedTheme,
                 [window, window_text]: [Color; 2],
                 [view, view_text, alternate]: [Color; 3],
                 [button, button_text]: [Color; 2],
                 sidebar: Color,
                 fx: &KdeStateEffects,
                 contrast: f64| {
        let d_window = disabled(window, window, background, fx);
        let d_window_text = disabled(window_text, window, foreground, fx);
        let handle = |alpha| {
            let [r, g, b, _] = disabled_q(window_text, window, foreground, fx);
            eight_bit(kcu_overlay(
                disabled_q(window, window, background, fx),
                [r, g, b, alpha],
            ))
        };
        let pen = |color: Color| raster_at(color, contrast as f32);
        for (name, got, want) in [
            (
                "list",
                solid(&theme.list.container(disabled_state).fill),
                disabled(view, view, background, fx),
            ),
            (
                "alternate row",
                solid(
                    &theme
                        .list
                        .row(ListQuery::from(disabled_state).alternate(true))
                        .fill,
                ),
                disabled(alternate, view, background, fx),
            ),
            (
                "selected row",
                solid(&theme.list.highlight(selected).fill),
                d_window,
            ),
            (
                "selected row hovered",
                solid(&theme.list.highlight(selected | WidgetState::HOVER).fill),
                {
                    let highlight = held(disabled_q(window, window, background, fx));
                    let [r, g, b, a] = qt_lighter_stored(highlight, LIST_SELECTED_HOVER_LIGHTER);
                    Color::from_srgb8(r, g, b, a)
                },
            ),
            (
                "selected text",
                Some(theme.list.item_label(selected).color),
                d_window_text,
            ),
            (
                "row text",
                Some(theme.sidebar.item_label(disabled_state).color),
                disabled(view_text, view, foreground, fx),
            ),
            (
                "side bar",
                solid(&theme.sidebar.container(disabled_state).fill),
                disabled(sidebar, sidebar, background, fx),
            ),
            (
                "header",
                solid(&theme.list.header(disabled_state).fill),
                disabled(button, button, background, fx),
            ),
            (
                "header text",
                Some(theme.list.header_label(disabled_state).color),
                disabled(button_text, button, foreground, fx),
            ),
            (
                "header line",
                solid(&theme.list.header_separator(disabled_state).fill),
                pen(d_window_text),
            ),
            (
                "handle",
                solid(&theme.scrollbar.thumb(disabled_state).fill),
                handle(SCROLLBAR_IDLE_HANDLE_ALPHA),
            ),
            (
                "handle, the pointer on the bar",
                solid(
                    &theme
                        .scrollbar
                        .thumb(disabled_state | WidgetState::HOVER_WITHIN)
                        .fill,
                ),
                handle(SCROLLBAR_BAR_HOVER_HANDLE_ALPHA),
            ),
            (
                "handle line",
                outline_color(&theme.scrollbar.thumb(disabled_state).stroke),
                pen(d_window_text),
            ),
            ("tab", solid(&theme.tab.tab(disabled_state).fill), {
                let held = held(disabled_q(window, window, background, fx));
                let [r, g, b, a] = qt_darker_stored(held, TAB_DARKER);
                Color::from_srgb8(r, g, b, a)
            }),
            (
                "selected tab",
                solid(&theme.tab.tab(selected).fill),
                d_window,
            ),
            (
                "tab text",
                Some(theme.tab.label(selected).color),
                d_window_text,
            ),
            (
                "group box",
                solid(&theme.group_box.container(disabled_state).fill),
                eight_bit(kcu_mix_qreal(
                    disabled_q(window, window, background, fx),
                    disabled_q(view, view, background, fx),
                    MENU_PANEL_MIX,
                )),
            ),
            (
                "enabled group box title",
                Some(theme.group_box.title(WidgetState::NONE).color),
                view_text,
            ),
            (
                "group box title",
                Some(theme.group_box.title(disabled_state).color),
                disabled(view_text, view, foreground, fx),
            ),
        ] {
            assert_eq!(got, Some(want), "{name}");
        }
    };
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    check(
        &light_with(unlike_breeze_system()),
        [hex(0xf0e0d0), hex(0x204060)],
        [hex(0xfaf0e6), hex(0x302010), hex(0xf0e8e0)],
        [hex(0xe8e0f0), hex(0x201030)],
        hex(0xfaf0e6),
        &c.disabled_effects,
        0.3,
    );
    let p = distinct_palette();
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_palette(p.clone())
        .resolve(&ThemeContext::light());
    check(
        &theme,
        [p.window_bg, p.foreground],
        [
            p.view_bg,
            p.foreground,
            mix(p.view_bg, p.foreground, PALETTE_ALTERNATE_MIX),
        ],
        [p.surface_bg, p.foreground],
        p.sidebar_bg,
        &BREEZE_DISABLED_EFFECTS,
        LIGHT.frame_contrast,
    );
}

/// Every icon of a disabled control is its picture in Qt's grey at half alpha: a one-colour one in
/// the grey of the enabled window text, a tool bar's of the bar's Disabled WindowText, a message's
/// in its kind's own greys, whatever else the state says (kde-more.md K224, measured).
#[test]
fn a_disabled_control_s_icon_is_its_grey_at_half_alpha() {
    let pointer = [WidgetState::NONE, WidgetState::HOVER];
    let gray8 = |level: u8| Color::from_srgb8(level, level, level, 255);
    for (theme, [text, bar]) in both_schemes()
        .iter()
        .zip([[gray8(37), gray8(150)], [gray8(252), gray8(110)]])
    {
        let scheme = theme.context.scheme;
        let look = |icon: &IconStyle| (icon.opacity, icon.rendering_mode, icon.color);
        for state in pointer.map(|state| state | WidgetState::DISABLED) {
            let selected = state | WidgetState::SELECTED;
            for variant in [
                ButtonVariant::Standard,
                ButtonVariant::Primary,
                ButtonVariant::Flat,
            ] {
                let query = ButtonQuery::new(state).variant(ButtonKind {
                    variant,
                    ..ButtonKind::default()
                });
                assert_eq!(
                    look(&theme.button.icon(query)),
                    (0.5, IconRenderingMode::Grayscale, text),
                    "{scheme:?} {variant:?}"
                );
            }
            for (name, icon, color) in [
                ("menu", theme.menu.icon(state), text),
                ("list", theme.list.item_icon(state), text),
                ("selected row", theme.list.item_icon(selected), text),
                ("sidebar", theme.sidebar.item_icon(state), text),
                ("selected item", theme.sidebar.item_icon(selected), text),
                ("toolbar", theme.toolbar.button_icon(state), bar),
            ] {
                assert_eq!(
                    look(&icon),
                    (0.5, IconRenderingMode::Grayscale, color),
                    "{scheme:?} {name}"
                );
            }
            for (kind, _) in kinds(&LIGHT) {
                let icon = theme.message.icon(StatusQuery::from(kind).state(state));
                assert_eq!(icon.opacity, 0.5, "{scheme:?} {kind:?}");
                assert_eq!(icon.rendering_mode, IconRenderingMode::Grayscale);
                assert!(!icon.stated.contains(IconStated::COLOR), "{kind:?}");
            }
        }
        for icon in [
            theme.list.item_icon(WidgetState::SELECTED),
            theme.menu.icon(WidgetState::HOVER),
        ] {
            let unstated = IconStated::COLOR | IconStated::OPACITY | IconStated::RENDERING_MODE;
            assert!(!icon.stated.intersects(unstated), "{scheme:?}");
        }
    }
}

/// The flat button's query in `state`.
fn flat(state: WidgetState) -> ButtonQuery {
    ButtonQuery::new(state).variant(ButtonKind {
        variant: ButtonVariant::Flat,
        ..ButtonKind::default()
    })
}

/// A disabled button, switch, field, progress bar, menu row, segment, expander, splitter, tag,
/// message, badge, card and breadcrumb are drawn from the Disabled colour group, each colour the
/// measured one (kde-more.md K223, light then dark): the solid ones exactly, a translucent one over
/// its ground exactly too, laid in Qt's 8-bit steps ([`lay8`]).
#[test]
fn a_disabled_part_is_drawn_in_the_measured_colours() -> TestResult {
    let disabled = WidgetState::DISABLED;
    let (hover, checked) = (WidgetState::HOVER, WidgetState::CHECKED);
    let (default, busy) = (WidgetState::DEFAULT, WidgetState::INDETERMINATE);
    for (at, theme) in both_schemes().iter().enumerate() {
        let scheme = theme.context.scheme;
        let fill = |part: PartStyle| solid(&part.fill);
        let line = |part: PartStyle| outline_color(&part.stroke);
        let push = |state: WidgetState| theme.button.body(ButtonQuery::new(disabled | state));
        let flat = |state: WidgetState| theme.button.body(flat(disabled | state));
        let tool = |state: WidgetState| theme.toolbar.button(disabled | state);
        let (switch, bar, tag) = (&theme.switch, &theme.progress_bar, &theme.tag);
        let (expander, crumbs) = (&theme.expander, &theme.breadcrumb);
        let mut exact = vec![
            ("default", fill(push(default)), [0xeeeeee, 0x25282c]),
            ("default line", line(push(default)), [0xe2e3e4, 0x2a2d30]),
            ("checked", fill(push(checked)), [0xe7e7e7, 0x303336]),
            ("checked line", line(push(checked)), [0xe2e2e2, 0x35383b]),
            (
                "checked default",
                fill(push(checked | default)),
                [0xe7e7e7, 0x303336],
            ),
            (
                "flat default hovered line",
                line(flat(default | hover)),
                [0xe2e3e4, 0x2a2d30],
            ),
            ("tool line", line(tool(checked)), [0xe2e2e2, 0x35383b]),
            (
                "tool hovered line",
                line(tool(checked | hover)),
                [0xe2e2e2, 0x35383b],
            ),
            (
                "switch hovered line",
                line(switch.track(disabled | hover)),
                [0xa2d8f3, 0x2e556b],
            ),
            (
                "handle hovered line",
                line(switch.thumb(disabled | hover)),
                [0xa2d8f3, 0x2e556b],
            ),
            (
                "checked switch hovered line",
                line(switch.track(disabled | checked | hover)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "input.placeholder",
                Some(theme.input.placeholder(disabled).color),
                [0xc2c8ce, 0x42464a],
            ),
            (
                "text_area.placeholder",
                Some(theme.text_area.placeholder(disabled).color),
                [0xc2c8ce, 0x42464a],
            ),
            ("groove", fill(bar.track(disabled)), [0xd9dcdd, 0x2a2b2e]),
            ("progress", fill(bar.fill(disabled)), [0xe3e4e6, 0x1e2124]),
            (
                "busy",
                fill(bar.fill(disabled | busy)),
                [0xe3e5e7, 0x1f2124],
            ),
            (
                "menu.separator",
                fill(theme.menu.separator(disabled)),
                [0xd6d7d9, 0x2d3033],
            ),
            (
                "segment hovered line",
                line(theme.segmented_control.segment(disabled | hover)),
                [0x9cd1eb, 0x285065],
            ),
            (
                "expander.header_label",
                Some(expander.header_label(disabled).color),
                [0xa0a1a3, 0x686a6c],
            ),
            (
                "expander.arrow",
                Some(expander.arrow(disabled).color),
                [0xaaacad, 0x5d5f61],
            ),
            (
                "expander.arrow hovered",
                Some(expander.arrow(disabled | hover).color),
                [0xaaacad, 0x5d5f61],
            ),
            (
                "splitter.handle",
                fill(theme.splitter.handle(disabled)),
                [0xd6d7d9, 0x2d3033],
            ),
            ("tag", fill(tag.container(disabled)), [0xe3e5e7, 0x1f2124]),
            (
                "tag line",
                line(tag.container(disabled)),
                [0xd6d7d9, 0x2c2f33],
            ),
            (
                "tag hovered line",
                line(tag.container(disabled | hover)),
                [0x9cd1eb, 0x285065],
            ),
            (
                "tag.label",
                Some(tag.label(disabled).color),
                [0xa0a1a3, 0x686a6c],
            ),
            (
                "card",
                fill(theme.card.container(disabled)),
                [0xf3f3f3, 0x131517],
            ),
            (
                "card line",
                line(theme.card.container(disabled)),
                [0xe4e5e5, 0x212326],
            ),
            (
                "breadcrumb",
                fill(crumbs.container(disabled)),
                [0xebebeb, 0x1c1e20],
            ),
            (
                "breadcrumb line",
                line(crumbs.container(disabled)),
                [0xd6d7d9, 0x2d3033],
            ),
            (
                "breadcrumb hovered line",
                line(crumbs.container(disabled | hover)),
                [0xa3daf5, 0x21485d],
            ),
        ];
        // The message lays the status colour over the window as a layer of its own through Qt's
        // raster, a step from the badge's blend in places: its measured fill exactly.
        for (kind, message, badge, edge, text) in [
            (
                StatusKind::Information,
                [0xd5e1e8, 0x212a31],
                [0xd5e1e8, 0x202b31],
                [0x9cd1eb, 0x285065],
                [0x272727, 0xcfd7dc],
            ),
            (
                StatusKind::Success,
                [0xd6e0dd, 0x202a28],
                [0xd6e0dd, 0x1f2b28],
                [0xa1cfb5, 0x215038],
                [0x262626, 0xd1dbd9],
            ),
            (
                StatusKind::Warning,
                [0xe6dcd3, 0x2d2622],
                [0xe6dcd3, 0x2d2722],
                [0xefb984, 0x663c18],
                [0x272726, 0xdbd6d2],
            ),
            (
                StatusKind::Error,
                [0xe4d9dc, 0x2b2327],
                [0xe3d9dc, 0x2b2427],
                [0xe5a8af, 0x5d2c33],
                [0x272626, 0xdbd5d8],
            ),
        ] {
            let query = StatusQuery::from(kind).state(disabled);
            let drawn = fill(theme.message.container(query)).ok_or("no message fill")?;
            let want = message.get(at).copied().ok_or("a scheme without a value")?;
            // The status line at the item's opacity 0.2, not at the colour's alpha 0.2: the dark
            // error's red, 23788 in 16 bits, is the source 18 at the opacity (alpha 13055 of
            // 65535) and 19 at the alpha (13107), over the Disabled Window's 31 18 + 25 = 43, as
            // measured, where the alpha gave 44 (probe H4 (b), K462).
            assert_eq!(rgb8(drawn), want, "{scheme:?} {kind:?}: {drawn:?}");
            exact.extend([
                ("message line", line(theme.message.container(query)), edge),
                (
                    "message.label",
                    Some(theme.message.label(query).color),
                    [0xa0a1a3, 0x686a6c],
                ),
                ("badge", fill(theme.badge.container(query)), badge),
                ("badge line", line(theme.badge.container(query)), edge),
                ("badge.label", Some(theme.badge.label(query).color), text),
            ]);
        }
        for (name, got, want) in exact {
            let want = want.get(at).copied().ok_or("a scheme without a value")?;
            assert_eq!(
                got.map(Color::to_srgb8),
                Some(hex(want).to_srgb8()),
                "{scheme:?} {name}: {want:06x}"
            );
        }
        let window = rgb8(theme.colors.window.background.ok_or("no window")?);
        // the tool bar paints no fill: its ground is the window's tools area (kde-more.md K950)
        let tools = rgb8(
            solid(
                &theme
                    .window
                    .tools_area(crate::window::WindowState::default())
                    .fill,
            )
            .ok_or("no tools area")?,
        );
        // A line on a bar's edge lies over the edge's pixel, the bar's opaque fill over half of
        // the pixel below it: the groove over the window, the progress over the groove's line.
        let groove = lay8(window, hex([0xd9dcdd, 0x2a2b2e][at]), HALF).ok_or("no groove")?;
        let progress = lay8(
            [0xd6d8da, 0x333438][at],
            hex([0xe3e4e6, 0x1e2124][at]),
            HALF,
        )
        .ok_or("no progress")?;
        let chip = tag.container(disabled | checked);
        let chip_fill = solid(&chip.fill).ok_or("no tag fill")?;
        for (name, got, ground, want) in [
            (
                "flat default hovered",
                fill(flat(default | hover)),
                window,
                [0xedeff0, 0x202326],
            ),
            (
                "tool checked",
                fill(tool(checked)),
                tools,
                [0xd7d9db, 0x323438],
            ),
            (
                "tool checked hovered",
                fill(tool(checked | hover)),
                tools,
                [0xd7d9db, 0x323438],
            ),
            ("tag checked", Some(chip_fill), window, [0xeceeef, 0x202325]),
            (
                "tag checked line",
                outline_color(&chip.stroke),
                window,
                [0xe3e6e8, 0x1e2125],
            ),
            (
                "groove line",
                line(bar.track(disabled)),
                groove,
                [0xd6d8da, 0x333438],
            ),
            (
                "progress line",
                line(bar.fill(disabled)),
                progress,
                [0xdee0e1, 0x26292c],
            ),
        ] {
            let got = lay8(ground, got.ok_or(name)?, 255).ok_or(name)?;
            let want = want.get(at).copied().ok_or("a scheme without a value")?;
            assert_eq!(
                got, want,
                "{scheme:?} {name}: {got:06x}, measured {want:06x}"
            );
        }
        // The card's second shadow, the row under the card.
        let card = theme.card.container(disabled).shadows.ok_or("no shadow")?;
        let under = card.last().ok_or("no second shadow")?.color;
        let want = [0xe5e5e5, 0x17191b][at];
        assert_eq!(lay8(window, under, 255), Some(want), "{under:?}");
        // Nothing is drawn under the pointer on a disabled tool button, menu row and path part.
        assert_eq!(tool(hover).fill, Paint::None);
        assert_eq!(line(tool(hover)).map(|c| c.a), Some(0.0));
        for part in [
            theme.menu.item(disabled | hover),
            theme.breadcrumb.item(disabled | hover),
            flat(WidgetState::NONE),
            flat(hover),
            flat(default),
        ] {
            assert_eq!((part.fill, part.stroke), (Paint::None, Stroke::None));
        }
    }
    Ok(())
}

/// What a disabled part's look is drawn from, in a scheme.
struct DisabledInputs {
    window: [Color; 2],
    view: [Color; 2],
    button: [Color; 2],
    muted: Color,
    /// DecorationHover of the Window, the View and the Button set.
    hover: [Color; 3],
    error: Color,
    effects: KdeStateEffects,
    contrast: f64,
}

/// A disabled part's colours follow the system's scheme, through its own Disabled effects, and a
/// palette's; an inactive window changes the default button's alone, which loses its tint as the
/// enabled one does (S §3.2, §3.3; kde-more.md K223).
#[test]
fn a_disabled_part_follows_the_scheme() {
    let state = WidgetState::DISABLED;
    let hover = state | WidgetState::HOVER;
    let push =
        |theme: &ResolvedTheme, on: WidgetState| theme.button.body(ButtonQuery::new(state | on));
    let check = |theme: &ResolvedTheme, i: &DisabledInputs| {
        let fx = &i.effects;
        let (background, foreground) = (KdeRoleKind::Background, KdeRoleKind::Foreground);
        let decoration = KdeRoleKind::Decoration;
        let group = |[bg, fg]: [Color; 2]| {
            [
                disabled_q(bg, bg, background, fx),
                disabled_q(fg, bg, foreground, fx),
            ]
        };
        let ([window, _], [view, view_text]) = (group(i.window), group(i.view));
        let [button, button_text] = group(i.button);
        let ([window_bg, window_fg], [view_bg, _]) = (i.window, i.view);
        let [window_hover, view_hover, button_hover] = i.hover;
        let fifth = tint_stored_wide(
            held(window),
            held(disabled_q(i.error, window_bg, foreground, fx)),
            f64::from(STATUS_FILL_ALPHA),
        );
        let error = StatusQuery::from(StatusKind::Error).state(state);
        let d_window_text = disabled(window_fg, window_bg, foreground, fx);
        for (name, got, want) in [
            (
                "default button",
                solid(&push(theme, WidgetState::DEFAULT).fill),
                Some(eight_bit(kcu_mix_qreal(button, window, DEFAULT_BUTTON_MIX))),
            ),
            (
                "default button's line",
                outline_color(&push(theme, WidgetState::DEFAULT).stroke),
                Some(eight_bit(kcu_mix_of_mix(
                    window,
                    button,
                    button_text,
                    i.contrast,
                    DEFAULT_BUTTON_FRAME_MIX,
                ))),
            ),
            (
                "checked button",
                solid(&push(theme, WidgetState::CHECKED).fill),
                Some(eight_bit(kcu_mix_qreal(
                    button,
                    button_text,
                    CHECKED_BUTTON_MIX,
                ))),
            ),
            (
                "switch",
                outline_color(&theme.switch.thumb(hover).stroke),
                Some(disabled(button_hover, i.button[0], decoration, fx)),
            ),
            (
                "tag",
                outline_color(&theme.tag.container(hover).stroke),
                Some(disabled(window_hover, window_bg, decoration, fx)),
            ),
            (
                "breadcrumb",
                outline_color(&theme.breadcrumb.container(hover).stroke),
                Some(disabled(view_hover, view_bg, decoration, fx)),
            ),
            (
                "placeholder",
                Some(theme.input.placeholder(state).color),
                Some(disabled(i.muted, view_bg, foreground, fx)),
            ),
            (
                "progress",
                solid(&theme.progress_bar.fill(state).fill),
                Some(eight_bit(kcu_overlay(
                    window,
                    [window[0], window[1], window[2], PROGRESS_FILL_ALPHA],
                ))),
            ),
            (
                "message's line",
                outline_color(&theme.message.container(error).stroke),
                Some(disabled(i.error, window_bg, foreground, fx)),
            ),
            (
                "message",
                solid(&theme.message.container(error).fill),
                message_layer(
                    held(disabled_q(i.error, window_bg, foreground, fx)),
                    window_bg,
                    fx,
                ),
            ),
            (
                "badge",
                solid(&theme.badge.container(error).fill),
                Some(eight_bit(
                    fifth.map(|channel| f32::from(channel) / f32::from(u16::MAX)),
                )),
            ),
            (
                "message's text",
                Some(theme.message.label(error).color),
                Some(d_window_text),
            ),
            (
                "badge's text",
                Some(theme.badge.label(error).color),
                badge_text_on(d_window_text, fifth),
            ),
            (
                "card's line",
                outline_color(&theme.card.container(state).stroke),
                kirigami_lerp(view, view_text, i.contrast).map(eight_bit),
            ),
        ] {
            assert!(want.is_some(), "{name}");
            assert_eq!(got, want, "{name}");
        }
    };
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    let system = DisabledInputs {
        window: [hex(0xf0e0d0), hex(0x204060)],
        view: [hex(0xfaf0e6), hex(0x302010)],
        button: [hex(0xe8e0f0), hex(0x201030)],
        muted: hex(0x907050),
        hover: [hex(0x20a050), hex(0x30a0a0), hex(0xa04020)],
        error: hex(0xc02040),
        effects: c.disabled_effects,
        contrast: 0.3,
    };
    check(&light_with(unlike_breeze_system()), &system);
    let p = distinct_palette();
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_palette(p.clone())
        .resolve(&ThemeContext::light());
    let palette = DisabledInputs {
        window: [p.window_bg, p.foreground],
        view: [p.view_bg, p.foreground],
        button: [p.surface_bg, p.foreground],
        muted: p.foreground_muted,
        hover: [p.accent; 3],
        error: p.error,
        effects: BREEZE_DISABLED_EFFECTS,
        contrast: LIGHT.frame_contrast,
    };
    check(&theme, &palette);

    for scheme in [ThemeContext::light(), ThemeContext::dark()] {
        let [active, inactive] = [true, false].map(|on| {
            Theme::preset(Preset::KdeBreeze).resolve(&scheme.clone().with_window_active(on))
        });
        let looks = |theme: &ResolvedTheme, on: WidgetState| {
            let status = StatusQuery::from(StatusKind::Warning).state(state);
            [
                push(theme, on),
                theme.toolbar.button(state | on),
                theme.switch.track(state | on),
                theme.progress_bar.fill(state),
                theme.segmented_control.segment(state | on),
                theme.tag.container(state | on),
                theme.message.container(status),
                theme.badge.container(status),
                theme.card.container(state),
                theme.breadcrumb.container(state | on),
            ]
            .map(|part| (part.fill, part.stroke))
        };
        for on in [WidgetState::NONE, WidgetState::CHECKED, WidgetState::HOVER] {
            assert_eq!(looks(&active, on), looks(&inactive, on), "{on:?}");
        }
        let rest = push(&active, WidgetState::NONE);
        assert_eq!(push(&inactive, WidgetState::DEFAULT).fill, rest.fill);
        assert_eq!(push(&inactive, WidgetState::DEFAULT).stroke, rest.stroke);
        assert_ne!(push(&active, WidgetState::DEFAULT).fill, rest.fill);
    }
}

/// Under a scheme that states its window but no status colours, a disabled message and badge stand
/// on that scheme's Disabled Window as the enabled ones stand on its window, in the preset's status
/// colours; in a background window under the Inactive effects they stay as they are, as the
/// Disabled group is built from the scheme as read (kde-more.md K223).
#[test]
fn a_disabled_message_follows_a_scheme_without_status_colours() {
    let mut os = unlike_breeze();
    os.status = None;
    os.kde_effects = os.kde_effects.map(|e| {
        KdeColorEffects::new(Some(INACTIVE_EFFECTS), e.disabled, e.change_selection_color)
    });
    let resolve = |window_active: bool| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                color_schemes: vec![((Scheme::Light, Contrast::Normal), os.clone())],
                scheme: Some(Scheme::Light),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light().with_window_active(window_active))
    };
    let mut c = LIGHT;
    lay_system_over(&mut c, &os);
    let (window, fx) = (hex(0xf0e0d0), c.disabled_effects);
    let [active, inactive] = [true, false].map(resolve);
    for (kind, own) in kinds(&LIGHT) {
        let enabled = active.message.container(StatusQuery::from(kind));
        let on_window = raster_over(rgba(window), rgba(own), STATUS_FILL_ALPHA).map(eight_bit);
        assert_eq!(solid(&enabled.fill), on_window, "{kind:?}");

        let query = StatusQuery::from(kind).state(WidgetState::DISABLED);
        let line = disabled_q(own, window, KdeRoleKind::Foreground, &fx);
        let ground = tint_stored_wide(
            held(disabled_q(window, window, KdeRoleKind::Background, &fx)),
            held(line),
            f64::from(STATUS_FILL_ALPHA),
        );
        let text = disabled(hex(0x204060), window, KdeRoleKind::Foreground, &fx);
        let layer = message_layer(held(line), window, &fx);
        for theme in [&active, &inactive] {
            let [r, g, b, a] = ground.map(to_8bit);
            for (part, fill) in [
                (theme.message.container(query), layer),
                (
                    theme.badge.container(query),
                    Some(Color::from_srgb8(r, g, b, a)),
                ),
            ] {
                assert_eq!(solid(&part.fill), fill);
                assert_eq!(outline_color(&part.stroke), Some(eight_bit(line)));
            }
            assert_eq!(
                Some(theme.badge.label(query).color),
                badge_text_on(text, ground),
                "{kind:?}"
            );
        }
    }
}

/// A menu's rows touch: QMenu lays each item right below the one before, and Breeze's room round
/// the text is the item's own padding, so the item states a margin of none in every state.
#[test]
fn a_menu_s_items_touch() {
    for theme in both_schemes() {
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::DISABLED,
        ] {
            let item = theme.menu.item(state);
            assert_eq!(item.margin, Edges::ZERO, "{state:?}");
            for side in [
                PartStated::MARGIN_TOP,
                PartStated::MARGIN_RIGHT,
                PartStated::MARGIN_BOTTOM,
                PartStated::MARGIN_LEFT,
            ] {
                assert!(item.stated.contains(side), "{state:?}");
            }
        }
    }
}

/// kde-more.md K89 (measured): a menu section is 28 high, its text 4 inside the item and centred
/// below the extra top 4, its line 6 after the text's advance; K43: the submenu arrow centred in a
/// column of 20 ending 4 from the item's end; K41: a menu without icons starts its text at 16, 35
/// with the check column.
#[test]
fn a_menu_s_section_arrow_column_and_label_inset_are_breeze_s() {
    for theme in both_schemes() {
        let menu = &theme.menu;
        assert_eq!(
            menu.section,
            Some(MenuSection::new(Edges::new(6.0, 4.0, 2.0, 4.0), 28.0, 6.0))
        );
        assert_eq!(menu.arrow_column, Some([4.0, 20.0]));
        assert_eq!(menu.label_inset, Some(16.0));
        assert_eq!(
            menu.label_inset
                .zip(menu.check_column)
                .map(|(inset, [_, room])| inset + room),
            Some(35.0)
        );
    }
}

/// kde-more.md K152 to K154: in the default framed view a row's icon stands 1 before a text-only
/// row's text and 7 before its own text, is the small icon size 16 and makes its row 2 higher; a
/// table's cell has the padding (2, 6) and rows of 30; a list's rows keep theirs.
#[test]
fn a_list_row_s_icon_and_a_table_s_cells_are_breeze_s() {
    for theme in both_schemes() {
        let list = &theme.list;
        assert_eq!(list.icon_inset, Some(5.0));
        assert_eq!(list.icon_text_gap, Some(7.0));
        assert_eq!(list.icon_size, Some(16.0));
        assert_eq!(list.icon_room, Some(2.0));
        let plain = list.row(ListQuery::default());
        assert_eq!(list.icon_inset.map(|i| i + 1.0), Some(plain.padding.left));
        let table = list.row(ListQuery::from(ListVariant::Table));
        assert_eq!(table.padding, Edges::symmetric(2.0, 6.0));
        assert_eq!(table.min_size, [None, Some(30.0)]);
        assert_ne!(plain.padding, table.padding);
        assert_ne!(plain.min_size, table.min_size);
    }
}

/// kde.md D42, kde-more.md K150, K152, K153, K162 (measured 2026-12-15, a framed `QListView` 200
/// wide and a framed `QTableView`): the line is the view's pixel 0 and pixel 1 is blank, so rows
/// count from the viewport at 2. A list's row 1 is x 2 to 197, y 26 to 49, its highlight x 3 to
/// 196, y 27 to 48, row 0's y 3 to 24; its text 6 inside the viewport, 7 from the line; a row's icon
/// 5 inside it. A table's highlight is the whole cell, its text 6 from the cell's side. A row is
/// `list.item_label`'s stated line height and the row's padding: rows 0 to 4 at the viewport's y 0,
/// 24, 48, 72 and 96 (kde-more.md K174, measured).
#[test]
fn a_framed_list_s_rows_stand_where_breeze_draws_them() {
    const VIEW_WIDTH: f32 = 200.0;
    for theme in both_schemes() {
        let list = &theme.list;
        let container = list.container(ListQuery::default());
        let line = line8(&container.stroke).map_or(f32::NAN, |(width, _)| width);
        assert_eq!(container.padding, Edges::all(1.0));
        let left = line + container.padding.left;
        let right = VIEW_WIDTH - 1.0 - line - container.padding.right;
        let top = line + container.padding.top;
        assert_eq!((left, right, top), (2.0, 197.0, 2.0));
        let row = list.row(ListQuery::default());
        let label = list.item_label(ListQuery::default());
        assert!(label.stated.contains(TextStated::LINE_HEIGHT));
        let height = label.line_height + row.padding.top + row.padding.bottom;
        assert_eq!(height, 24.0);
        let rows: Vec<(f32, f32)> = (0..5u8)
            .map(|k| {
                let y = top + f32::from(k) * height;
                (y, y + height - 1.0)
            })
            .collect();
        assert_eq!(
            rows,
            [
                (2.0, 25.0),
                (26.0, 49.0),
                (50.0, 73.0),
                (74.0, 97.0),
                (98.0, 121.0)
            ]
        );
        let row_1 = top + height;
        assert_eq!((row_1, row_1 + height - 1.0), (26.0, 49.0));
        let margin = list.highlight(ListQuery::new(WidgetState::SELECTED)).margin;
        assert_eq!(
            (
                left + margin.left,
                right - margin.right,
                row_1 + margin.top,
                row_1 + height - 1.0 - margin.bottom
            ),
            (3.0, 196.0, 27.0, 48.0)
        );
        assert_eq!(
            (top + margin.top, top + height - 1.0 - margin.bottom),
            (3.0, 24.0)
        );
        assert_eq!(row.padding.left, 6.0);
        assert_eq!(left + row.padding.left - line, 7.0);
        assert_eq!(list.icon_inset, Some(5.0));
        let table = ListQuery::new(WidgetState::SELECTED).variant(crate::query::ListKind {
            variant: ListVariant::Table,
            alternate: false,
        });
        assert_eq!(list.highlight(table).margin, Edges::ZERO);
        assert_eq!(list.row(table).padding.left, 6.0);
    }
}

/// kde-more.md K162 (measured 2026-12-15): a focused view draws no ring; its frame's line turns
/// DecorationFocus, #3daee9, in 100 ms as a text field's line does (K50), the line's colour at rest
/// the frame's; a side bar is such a view (kde.md U21) and draws no ring either. Hovered without
/// the focus the line turns #3daee9 too (`kde-measure/design-run-2/` m2), DecorationHover as a
/// text field's, the focus's colour winning (breezehelper.cpp `frameOutlineColor`).
#[test]
fn a_focused_list_s_line_turns_decoration_focus_and_no_ring_is_drawn() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        for state in [
            WidgetState::NONE,
            WidgetState::FOCUSED,
            WidgetState::FOCUS_VISIBLE,
        ] {
            let container = theme.list.container(ListQuery::new(state));
            assert_eq!(container.focus, None, "{state:?}");
            assert!(container.stated.contains(PartStated::FOCUS), "{state:?}");
            let sidebar = theme.sidebar.container(state);
            assert_eq!(sidebar.focus, None, "{state:?}");
            assert!(sidebar.stated.contains(PartStated::FOCUS), "{state:?}");
        }
        let rest = theme.list.container(ListQuery::default());
        assert_eq!(line8(&rest.stroke), Some((1.0, c.window_border.to_srgb8())));
        let focused = theme.list.container(ListQuery::new(WidgetState::FOCUSED));
        assert_eq!(
            line8(&focused.stroke),
            Some((1.0, srgb8(0x3dae_e9ff).to_srgb8()))
        );
        let field = theme.input.field(WidgetState::FOCUSED);
        assert_eq!(focused.stroke, field.stroke);
        assert_eq!(focused.transition, field.transition);
        assert_eq!(rest.transition, field.transition);
        let hovered = theme.list.container(ListQuery::new(WidgetState::HOVER));
        assert_eq!(
            line8(&hovered.stroke),
            Some((1.0, srgb8(0x3dae_e9ff).to_srgb8()))
        );
        assert_eq!(hovered.stroke, theme.input.field(WidgetState::HOVER).stroke);
    }
    let theme = light_with(unlike_breeze_system());
    let line =
        |state: WidgetState| outline_color(&theme.list.container(ListQuery::new(state)).stroke);
    assert_eq!(line(WidgetState::FOCUSED), Some(hex(0xc03080)));
    assert_eq!(line(WidgetState::HOVER), Some(hex(0x30a0a0)));
    assert_eq!(
        line(WidgetState::HOVER | WidgetState::FOCUSED),
        Some(hex(0xc03080))
    );
}

/// kde.md B14: a disabled view's line is the Disabled group's frame colour, a text field's
/// disabled line, under the pointer and with the focus too: `drawFramePrimitive` sets `mouseOver`
/// and `hasFocus` only on an enabled widget and takes `frameOutlineColor` from the widget's own
/// palette group (breezestyle.cpp `drawFramePrimitive` at breeze v6.8.4). No rule is dead.
#[test]
fn a_disabled_list_s_line_stays_the_disabled_frame() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let scheme = theme.context.scheme;
        for state in [
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::HOVER,
            WidgetState::DISABLED | WidgetState::FOCUSED,
            WidgetState::DISABLED | WidgetState::HOVER | WidgetState::FOCUSED,
        ] {
            let container = theme.list.container(ListQuery::new(state));
            assert_eq!(
                line8(&container.stroke),
                Some((1.0, c.disabled_frame.to_srgb8())),
                "{scheme:?} {state:?}"
            );
            assert_eq!(
                container.stroke,
                theme.input.field(WidgetState::DISABLED).stroke,
                "{scheme:?} {state:?}"
            );
        }
        let dead: Vec<_> = theme
            .dead_rules()
            .into_iter()
            .filter(|(_, rules)| !rules.is_empty())
            .collect();
        assert!(dead.is_empty(), "{scheme:?} {dead:?}");
    }
}

/// kde-more.md K163, K47 (measured 2026-12-15, a `QTableView`'s header): a sorted section's
/// centred title moves 7 left beside the 10 px arrow, `Header_ItemSpacing` 4 before it; the arrow
/// #444649 / #dcdddd, K44's colour at rest, hovered and pressed alike. A section over a selected cell is drawn pressed, #d6ecf8 / #2d4655 (`views_*.txt` section 3:
/// `QTableView` sets `highlightSections`, Breeze draws `State_On` sunken).
#[test]
fn a_column_header_draws_breeze_s_sort_arrow() {
    for ((theme, c), arrow) in both_schemes()
        .iter()
        .zip([LIGHT, DARK])
        .zip([0x4446_49ff, 0xdcdd_ddff])
    {
        let list = &theme.list;
        assert_eq!(list.sort_arrow_gap, Some(4.0));
        for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
            let sort_arrow = list.sort_arrow(ListQuery::new(state));
            assert_eq!(
                sort_arrow.color.to_srgb8(),
                srgb8(arrow).to_srgb8(),
                "{state:?}"
            );
            assert_eq!(sort_arrow.color, c.combo_arrow, "{state:?}");
        }
        let chevron = theme.combo_box.chevron(WidgetState::NONE).size;
        assert_eq!(
            (chevron + list.sort_arrow_gap.unwrap_or(f32::NAN)) / 2.0,
            7.0
        );
        let selected = list.header(ListQuery::new(WidgetState::SELECTED));
        assert_eq!(selected.fill, Paint::Solid(c.list_header_pressed));
        assert_eq!(
            selected.fill,
            list.header(ListQuery::new(WidgetState::PRESSED)).fill
        );
    }
    let theme = light_with(unlike_breeze_system());
    let [plain, _] = both_schemes();
    assert_ne!(
        theme.list.sort_arrow(ListQuery::default()).color,
        plain.list.sort_arrow(ListQuery::default()).color
    );
    assert_ne!(
        theme
            .list
            .header(ListQuery::new(WidgetState::SELECTED))
            .fill,
        plain
            .list
            .header(ListQuery::new(WidgetState::SELECTED))
            .fill
    );
}

/// The open list of a combo box lies 1 px wider than the box at each side, its top on the box's
/// lower edge (the measurement of 2026-12-15, `kde-measure/lists-tables/` `views_*.txt` section 6,
/// `combo_closed_light_x1.png`: the popup's x and width the widget's, the visible frame 1 inside
/// it), opened above, its bottom on the box's upper edge (kde-more.md K132); its rows' text is the view's text in every state, the current row's too (kde-more.md
/// K132).
#[test]
fn a_combo_box_s_list_reaches_past_the_box_and_its_rows_keep_the_view_s_text() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let list = theme.combo_box.list(WidgetState::NONE);
        assert_eq!((list.margin.left, list.margin.right), (-1.0, -1.0));
        assert_eq!((list.margin.top, list.margin.bottom), (0.0, 0.0));
        assert!(list.stated.contains(
            PartStated::MARGIN_LEFT
                | PartStated::MARGIN_RIGHT
                | PartStated::MARGIN_TOP
                | PartStated::MARGIN_BOTTOM
        ));
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::SELECTED,
        ] {
            let label = theme.combo_box.item_label(state);
            assert_eq!(label.color, c.view_foreground, "{state:?}");
            assert_eq!(label.size_px, theme.typography.body.size_px, "{state:?}");
        }
    }
    let theme = light_with(unlike_breeze_system());
    assert_eq!(
        theme.combo_box.item_label(WidgetState::SELECTED).color,
        hex(0x302010)
    );
}

/// kde-more.md K28: a segment is at least as wide as it is high (`Layout.minimumWidth: height`).
#[test]
fn a_segment_is_at_least_square() {
    for theme in both_schemes() {
        assert_eq!(theme.segmented_control.segment_at_least_square, Some(true));
    }
}

/// The header's row beyond its last section keeps the header's fill and has
/// a paler line of its own, ButtonText at 0.1 as Qt's raster lays it
/// ([`raster_fill`]), its pixel the measured one exactly (kde-more.md K227).
#[test]
fn the_header_s_rest_has_a_paler_line() -> TestResult {
    for (theme, [fill, line]) in both_schemes()
        .iter()
        .zip([[0xfcfcfc, 0xe6e6e6], [0x292c30, 0x3e4144]])
    {
        let scheme = theme.context.scheme;
        let rest = theme.list.header_rest(WidgetState::NONE);
        assert_eq!(rest.fill, theme.list.header(WidgetState::NONE).fill);
        assert_eq!(solid(&rest.fill), Some(hex(fill)), "{scheme:?}");
        let Stroke::Complex(sides) = &rest.stroke else {
            return Err("no line on one side".into());
        };
        assert_eq!(sides.bottom.width, 1.0);
        let drawn = side_color(&rest.stroke).ok_or("no line on one side")?;
        assert_eq!(lay8(fill, drawn, 255), Some(line), "{scheme:?}");
        assert_eq!(rgb8(drawn.composite_over(hex(fill))), line, "{scheme:?}");
    }
    Ok(())
}

/// The two kinds of disabled rows look the same: a row of a disabled view and
/// a disabled row of an enabled one are asked with the same flags, and the
/// pointer shows on both in the Disabled group's Highlight (kde-more.md K219,
/// K222).
#[test]
fn one_rule_draws_both_kinds_of_disabled_rows() {
    let hovered = WidgetState::DISABLED | WidgetState::HOVER;
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        for variant in [ListVariant::Plain, ListVariant::Table] {
            let look = |state: WidgetState| {
                let part = theme.list.highlight(ListQuery::from(variant).state(state));
                (part.fill, part.stroke)
            };
            let at_rest = look(WidgetState::DISABLED);
            assert_eq!(
                at_rest,
                look(WidgetState::DISABLED | WidgetState::UNFOCUSED_VIEW)
            );
            assert_eq!(at_rest.0, Paint::None, "{variant:?}");
            let shown = look(hovered);
            assert_eq!(shown, look(hovered | WidgetState::UNFOCUSED_VIEW));
            assert_eq!(
                solid(&shown.0),
                Some(c.list_row_disabled_hover),
                "{variant:?}"
            );
        }
    }
}

/// The pointer on a row of a list, focused or not, and on a disabled row of an
/// enabled view shows the measured pixels over the view's Base (kde-more.md
/// K275 (1)) and over a disabled alternate row (K306): the hovered row's fill,
/// laid as Qt's raster lays it ([`raster_fill`]), and its line, each paint as
/// Qt's raster lays it, laid in Qt's 8-bit steps ([`edge8`]). A list's 1 px
/// line on a straight side: the fill over 128 of 255 of the pixel and the pen
/// over 255 on the top and left side, over 252 on the bottom and right side,
/// and the pen over 3 on the pixel inside the bottom and right side, whose fill
/// is whole; a table's half pen: the half-covered layer at 128 on the top and
/// left side and at 127 on the bottom and right side. The list's coverages,
/// 128 and 255, 128 and 252, 255 and 3, are readings: probe H4 (a), K461,
/// recorded the brush's and the pen's coverage by a white mask and replays the
/// list's line to the pixel; they give the kept grabs
/// (`kde-measure/k266-k267/img/k275_list_hover_*`, `a2_m29_list_hover_*`),
/// which a few other pairs would give too (the strict review of core round
/// 27). The table's half pen is fitted to its grabs. K306's list readings
/// #e5e7e9 and #1d2124 are corner pixels (K461), which the connectors draw;
/// its straight sides read #e4e6e8 and #1e2124.
#[test]
fn a_hovered_disabled_row_shows_k275_s_pixels() -> TestResult {
    let (hover, disabled, unfocused) = (
        WidgetState::HOVER,
        WidgetState::DISABLED,
        WidgetState::UNFOCUSED_VIEW,
    );
    // a list's row: the fill, the top and left side, the bottom and right side, the pixel inside it
    type Lines = [(WidgetState, [u32; 4]); 4];
    // a table's half pen: (the reading, the coverage of the half-covered layer)
    type Halves = [(u32, u32); 2];
    // a disabled alternate row: its fill, a list's row over it, a table's half pen over it
    type Alternate = (u32, [u32; 4], Halves);
    let light: (Lines, Halves, Alternate) = (
        [
            (disabled | hover, [0xf6f7f7, 0xe8e9eb, 0xe8e9eb, 0xf6f7f7]),
            (
                disabled | hover | unfocused,
                [0xf6f7f7, 0xe8e9eb, 0xe8e9eb, 0xf6f7f7],
            ),
            (hover | unfocused, [0xecf5fb, 0xcce5f7, 0xcce5f7, 0xecf5fb]),
            (hover, [0xc4e6f8, 0x5ebbec, 0x5fbbec, 0xc3e6f8]),
        ],
        [(0xeff0f1, 128), (0xefeff0, 127)],
        (
            0xebebeb,
            [0xe8e9e9, 0xe5e6e8, 0xe4e6e8, 0xe8e9e9],
            [(0xe6e8e9, 128), (0xe6e7e8, 127)],
        ),
    );
    let dark: (Lines, Halves, Alternate) = (
        [
            (disabled | hover, [0x17191c, 0x1c2022, 0x1d2022, 0x17191c]),
            (
                disabled | hover | unfocused,
                [0x17191c, 0x1c2022, 0x1d2022, 0x17191c],
            ),
            (hover | unfocused, [0x16232b, 0x1a3a4b, 0x1a394a, 0x16242c]),
            (hover, [0x204357, 0x3694c5, 0x3592c3, 0x214458]),
        ],
        [(0x1a1d20, 128), (0x1a1c1f, 127)],
        (
            0x1c1e20,
            [0x1d1f21, 0x1e2124, 0x1e2124, 0x1d1f21],
            [(0x1d2123, 128), (0x1d2022, 127)],
        ),
    );
    let looks = |part: &PartStyle| -> Result<(Color, Color, StrokeAlign, f32), &'static str> {
        Ok((
            solid(&part.fill).ok_or("no solid fill")?,
            outline_color(&part.stroke).ok_or("no uniform line")?,
            uniform_align(&part.stroke).ok_or("no uniform line")?,
            uniform_width(&part.stroke).ok_or("no uniform line")?,
        ))
    };
    let list_pixels = |part: &PartStyle, ground: u32| -> Result<[u32; 4], &'static str> {
        let (fill, line, align, width) = looks(part)?;
        if fill_coverage(align) != HALF || width < 1.0 {
            return Err("not a whole pen on the fill's edge");
        }
        let none = "no pixel";
        Ok([
            lay8(ground, fill, 255).ok_or(none)?,
            edge8(ground, fill, line, HALF, 255).ok_or(none)?,
            edge8(ground, fill, line, HALF, 252).ok_or(none)?,
            edge8(ground, fill, line, 255, 3).ok_or(none)?,
        ])
    };
    let half_pen = |part: &PartStyle, ground: u32, half: u32| -> Result<u32, &'static str> {
        let (fill, line, align, width) = looks(part)?;
        let fill_part = match fill_coverage(align) {
            HALF => half,
            whole_or_none => whole_or_none,
        };
        // the band on the edge's pixel at scale 1, the part of it outside the box cut where the
        // part states its clip
        let inset = part.stroke_inset.unwrap_or(width / 2.0);
        let outer = inset - width / 2.0;
        let outer = if part.clip == Some(PartClip::DevicePixelBox) {
            outer.max(0.0)
        } else {
            outer
        };
        let inner = (inset + width / 2.0).min(1.0);
        let line_part = if inner - outer < 1.0 { half } else { 255 };
        edge8(ground, fill, line, fill_part, line_part).ok_or("no pixel")
    };
    let list = |state| ListQuery::from(ListVariant::Plain).state(state);
    let table = |state| ListQuery::from(ListVariant::Table).state(state);
    for (theme, (lines, halves, (row_px, row_lines, row_halves))) in
        both_schemes().iter().zip([light, dark])
    {
        let scheme = theme.context.scheme;
        let base = rgb8(theme.colors.view.background.ok_or("no view")?);
        for (state, measured) in lines {
            let pixels = list_pixels(&theme.list.highlight(list(state)), base)?;
            assert_eq!(pixels, measured, "{scheme:?} {state:?}: {pixels:06x?}");
        }
        for state in [disabled | hover, disabled | hover | unfocused] {
            let part = theme.list.highlight(table(state));
            let (fill, ..) = looks(&part)?;
            assert_eq!(
                lay8(base, fill, 255),
                Some(lines[0].1[0]),
                "{scheme:?} {state:?}"
            );
            for (measured, half) in halves {
                let pixel = half_pen(&part, base, half)?;
                assert_eq!(pixel, measured, "{scheme:?} {state:?} {half}: {pixel:06x}");
            }
        }
        let row = theme.list.row(ListQuery::new(disabled).alternate(true));
        let row = rgb8(solid(&row.fill).ok_or("no alternate row")?);
        assert_eq!(row, row_px, "{scheme:?}");
        let pixels = list_pixels(&theme.list.highlight(list(disabled | hover)), row)?;
        assert_eq!(pixels, row_lines, "{scheme:?} alternate: {pixels:06x?}");
        for (measured, half) in row_halves {
            let pixel = half_pen(&theme.list.highlight(table(disabled | hover)), row, half)?;
            assert_eq!(pixel, measured, "{scheme:?} alternate {half}: {pixel:06x}");
        }
    }
    Ok(())
}

/// A field's helper text is the window's inactive text, the Disabled group's
/// in a disabled field (kde-more.md K229, measured); a single-line field's is
/// the body font, Noto Sans 10 pt, 18 high, in every state, its baseline 5
/// below its box's centre, the body's 5.046875 rounded (K333, measured), with
/// no leading, as Qt Quick lays it (K324); a text area's is the same, pixel for
/// pixel (kde-more.md K353, measured).
#[test]
fn the_helper_text_is_the_window_s_inactive_text() {
    for (theme, [rest, disabled]) in both_schemes()
        .iter()
        .zip([[0x707d8a, 0xb8bfc5], [0xa1a9b1, 0x4a4e53]])
    {
        let scheme = theme.context.scheme;
        let body = &theme.typography.body;
        for (state, want) in [
            (WidgetState::NONE, rest),
            (WidgetState::FOCUSED, rest),
            (WidgetState::DISABLED, disabled),
            (WidgetState::DISABLED | WidgetState::HOVER, disabled),
        ] {
            let text = theme.input.helper_text(state);
            assert_eq!(text.color, hex(want), "{scheme:?} {state:?}");
            assert!(text.stated.contains(TextStated::SIZE_PX), "{state:?}");
            assert_eq!(
                (&*text.family, text.size_px, text.weight, text.line_height),
                ("Noto Sans", body.size_px, 400, 18.0),
                "{scheme:?} {state:?}"
            );
            assert_eq!(body.defined_size, Some(FontSize::Pt(10.0)));
            assert!(text.stated.contains(TextStated::LINE_HEIGHT));
            assert_eq!(
                (text.line_gap, text.centre_baseline),
                (Some(0.0), Some(5.046875))
            );
            assert_eq!(
                theme.text_area.helper_text(state),
                text,
                "K353 {scheme:?} {state:?}"
            );
        }
    }
}

/// KDE's answers to the model's small questions (kde-more.md K19, K47, K56, K75, K76, K80, K91,
/// K92, K94, K96, K97, K116, K127, K185, K225, K243; backlog 2214, K140; kde.md U30 to U33).
#[test]
fn the_small_fields_are_kde_s() {
    for (theme, stripe) in both_schemes().iter().zip([0xbadc_efff, 0x294d_61ff]) {
        assert_eq!(theme.toolbar.button_focus, Some(ToolbarButtonFocus::Never));
        assert_eq!(theme.timings.menu_hover_close_ms, Some(300));
        assert_eq!(theme.timings.drag_rule, Some(DragRule::Manhattan));
        assert_eq!(theme.combo_box.list_enter_reaches_parent, Some(true));
        assert_eq!(theme.list.grid_shown, Some(true));
        assert_eq!(theme.list.alternate_rows, Some(false));
        assert_eq!(theme.list.ascending_arrow_up, Some(true));
        assert_eq!(theme.tooltip.glides, Some(false));
        assert_eq!(theme.sidebar.width, Some(SidebarWidth::Fixed(300.0)));
        assert_eq!(theme.segmented_control.segment_gap, Some(-1.0));
        assert_eq!(
            theme.colors.spelling_error,
            Some(Color::new(1.0, 0.0, 0.0, 1.0))
        );
        assert_eq!(
            theme.typography.composition_underline,
            Some(TextDecoration {
                kind: DecorationKind::Underline,
                color: None,
                thickness: None,
            })
        );
        // `[widget, container, window, section]`: kde.md U30 to U33.
        let layout = &theme.layout;
        assert_eq!(
            [
                layout.widget_gap,
                layout.container_margin,
                layout.window_margin,
                layout.section_gap,
            ],
            [Some(6.0), Some(6.0), Some(10.0), Some(16.0)]
        );
        // kde-more.md K243: a spin box's arrow and wheel; a text area has no steps.
        assert_eq!(theme.timings.spin_repeat_delay_ms, Some(500));
        assert_eq!(theme.timings.spin_repeat_interval_ms, Some(150));
        assert_eq!(theme.input.wheel_steps, Some(true));
        assert_eq!(theme.text_area.wheel_steps, None);
        assert_eq!(theme.layout.scroll_edge_fade, Some(false));
        assert_eq!(theme.layout.scroll_chaining, Some(true));
        assert_eq!(theme.layout.overscroll, Some(false));
        // kde-more.md K558, K559: a popup at its global position rounded on the device grid.
        assert_eq!(
            theme.layout.popup_placement,
            Some(crate::layout::PopupPlacement::GlobalRounded)
        );
        // kde-more.md K705, K706: a press outside an open context menu closes it, used up.
        assert_eq!(
            theme.layout.context_menu_dismissal,
            Some(crate::layout::ContextMenuDismissal::OutsidePressConsumed)
        );
        // kde-more.md K412, K269 (3): Kirigami's dialog centred in its window's overlay on whole
        // logical pixels, the half up.
        assert_eq!(
            theme.layout.overlay_dialog_placement,
            Some(crate::layout::OverlayDialogPlacement::RoundedHalfUp)
        );
        // kde-more.md K215, K448, K389, K393 to K398, K252: Qt's raster paint engine.
        assert_eq!(
            theme.layout.raster_rule,
            Some(crate::layout::RasterRule::QtRaster)
        );
        // kde-more.md K251, K257, K258: QFontMetrics' widths.
        assert_eq!(
            theme.typography.text_metrics,
            Some(crate::typography::TextMetrics::QtFontMetrics)
        );
        // kde-more.md K667 to K673: Qt's mnemonic line.
        assert_eq!(
            theme.typography.mnemonic_line,
            Some(crate::typography::MnemonicLinePlacement::QtBand)
        );
        assert_eq!(theme.progress_bar.indeterminate_period_ms, Some(800));
        let stripes = theme.progress_bar.indeterminate_stripes;
        assert_eq!(stripes.map(|s| s.width), Some(14.0));
        assert_eq!(
            stripes.map(|s| s.color.to_srgb8()),
            Some(srgb8(stripe).to_srgb8())
        );
    }
}

/// A disabled busy bar is one colour over its length: the second stripes are
/// the disabled fill's (kde-more.md K223, measured), in Breeze's schemes and
/// in another.
#[test]
fn a_disabled_busy_bar_s_stripes_are_one_colour() {
    let [light, dark] = both_schemes();
    for (theme, want) in [
        (light, Some(hex(0xe3e5e7))),
        (dark, Some(hex(0x1f2124))),
        (light_with(unlike_breeze_system()), None),
    ] {
        let bar = &theme.progress_bar;
        let fill = solid(
            &bar.fill(WidgetState::DISABLED | WidgetState::INDETERMINATE)
                .fill,
        );
        assert!(fill.is_some());
        assert_eq!(
            bar.indeterminate_stripes.and_then(|s| s.disabled_color),
            fill
        );
        if want.is_some() {
            assert_eq!(fill, want);
        }
    }
}

/// A busy bar's fill, the first stripes, is Highlight itself, not the progress fill's colour, and
/// the stripes have no line (kde-more.md K56: breezestyle.cpp `drawProgressBarContentsControl`,
/// breezehelper.cpp `renderProgressBarBusyContents` at breeze v6.8.4).
#[test]
fn a_busy_bar_s_first_stripes_are_highlight_without_a_line() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        assert_eq!(
            c.selection_background.to_srgb8(),
            srgb8(0x3dae_e9ff).to_srgb8()
        );
        let busy = theme.progress_bar.fill(WidgetState::INDETERMINATE);
        assert_eq!(busy.fill, Paint::Solid(c.selection_background));
        assert_ne!(theme.progress_bar.fill(WidgetState::NONE).fill, busy.fill);
        assert_eq!(busy.stroke, Stroke::None);
        assert_ne!(
            theme.progress_bar.fill(WidgetState::NONE).stroke,
            Stroke::None
        );
    }
}

/// The main window's tools area is the window's own paint (kde-more.md K950, K951): a block in
/// the Header colour, #dee0e2 / #292c30 active and #eff0f1 / #202326 inactive (K950; kde.md B17),
/// with a 1 px line on its bottom edge alone, #b9bbbd / #535659 in both (K914, K951; B21), placed
/// as a `QMainWindow` places it. The tool bar and the menu bar state no line and no fill of
/// their own, so the block shows through them (K950, K968, K971; B21: `CE_ToolBar` is
/// `emptyControl`), and the tool bar keeps `ToolBar_ItemMargin` 6 on every side (B21).
#[test]
fn kde_breeze_states_the_tools_area_and_no_bar_line() {
    use crate::window::{ToolsAreaPlacement, WindowState};
    for (ctx, active_fill, inactive_fill, line) in [
        (ThemeContext::light(), 0xdee0e2, 0xeff0f1, 0xb9bbbd),
        (ThemeContext::dark(), 0x292c30, 0x202326, 0x535659),
    ] {
        for (active, block) in [(true, active_fill), (false, inactive_fill)] {
            let theme =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(active));
            let at = format!("{:?} {active}", ctx.scheme);
            assert_eq!(
                theme.window.tools_area_placement,
                Some(ToolsAreaPlacement::QtMainWindow),
                "{at}"
            );
            let area = theme.window.tools_area(WindowState::default());
            assert_eq!(solid(&area.fill), Some(hex(block)), "{at}");
            assert_eq!(area.stroke, bottom_line_of(hex(line)), "{at}");
            assert!(
                area.stated.contains(PartStated::FILL | PartStated::STROKE),
                "{at}"
            );
            let tool = theme.toolbar.bar(WidgetState::NONE);
            let menu = theme.menu_bar.bar(WidgetState::NONE);
            for (name, bar) in [("tool bar", &tool), ("menu bar", &menu)] {
                assert_eq!(bar.stroke, Stroke::None, "{name} {at}");
                assert_eq!(bar.fill, Paint::None, "{name} {at}");
                assert!(
                    bar.stated.contains(PartStated::STROKE | PartStated::FILL),
                    "{name} {at}"
                );
            }
            assert_eq!(tool.padding, Edges::all(6.0), "{at}");
        }
    }
}

/// Every preset but kde-breeze states no tools area and no window icon: no row states such a
/// window paint or a title bar's icon (`prep/datums-decision.md` §14.4, §14.7).
#[test]
fn only_kde_breeze_states_a_tools_area() {
    use crate::window::{CaptionButtonKind, WindowState};
    for preset in Preset::ALL {
        if *preset == Preset::KdeBreeze {
            continue;
        }
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(*preset).resolve(&ctx);
            assert_eq!(theme.window.tools_area_placement, None, "{preset:?}");
            assert!(
                theme
                    .window
                    .tools_area(WindowState::default())
                    .stated
                    .is_empty(),
                "{preset:?}"
            );
            assert_eq!(theme.window.window_icon_rule, None, "{preset:?}");
            let icon = CaptionButtonKind::WindowIcon;
            assert!(
                theme.window.caption_layout.as_ref().is_none_or(|layout| {
                    !layout.leading.contains(&icon) && !layout.trailing.contains(&icon)
                }),
                "{preset:?}"
            );
            assert!(
                theme
                    .window
                    .caption_button(icon, WidgetState::NONE)
                    .stated
                    .is_empty(),
                "{preset:?}"
            );
            assert!(
                theme
                    .window
                    .caption_icon(icon, WidgetState::NONE)
                    .stated
                    .is_empty(),
                "{preset:?}"
            );
        }
    }
}

/// The status bar states one side of a line, its top (kde.md B19), so a connector draws what is
/// stated and cuts nothing itself; the tool bar states none (its line is the window's tools
/// area's, kde-more.md K950). No row states the status bar's corners, so they are left unstated
/// (not `Corners::NONE`): one straight side has none to round.
#[test]
fn the_status_bar_states_one_side_and_no_corners() -> TestResult {
    for theme in both_schemes() {
        let Stroke::Complex(status) = &theme.status_bar.bar.stroke else {
            return Err("the status bar's line is not one side".into());
        };
        assert_eq!(status.top.width, 1.0, "the status bar's top");
        assert_eq!(
            [status.right.width, status.bottom.width, status.left.width],
            [0.0; 3],
            "the status bar's other sides"
        );
        let tool = theme.toolbar.bar(WidgetState::NONE);
        assert_eq!(tool.stroke, Stroke::None, "the tool bar's line");
        let unstated = PartStyle::default().corners;
        assert_eq!(
            theme.status_bar.bar.corners, unstated,
            "the status bar's corners"
        );
        assert!(
            !theme.status_bar.bar.stated.contains(PartStated::CORNERS),
            "the status bar's corners are stated"
        );
    }
    Ok(())
}

/// A column header has its line on its bottom edge alone and Breeze's margins of 6, the line in
/// the bottom one (kde.md B22).
#[test]
fn a_column_header_has_its_line_below_and_margins_of_6() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        let header = theme.list.header(ListQuery::default());
        assert_eq!(header.stroke, bottom_line_of(c.list_header_separator));
        assert_eq!(header.padding, Edges::new(6.0, 6.0, 5.0, 6.0));
    }
}

/// The four status kinds, each with its colour of `c`.
fn kinds(c: &SchemeColors) -> [(StatusKind, Color); 4] {
    [
        (StatusKind::Information, c.info),
        (StatusKind::Success, c.success),
        (StatusKind::Warning, c.warning),
        (StatusKind::Error, c.error),
    ]
}

/// A solid paint's colour in 8 bits; `None` for any other paint.
fn solid8(paint: &Paint) -> Option<[u8; 4]> {
    match paint {
        Paint::Solid(color) => Some(color.to_srgb8()),
        _ => None,
    }
}

/// A uniform stroke's width and colour in 8 bits; `None` for any other
/// stroke.
fn line8(stroke: &Stroke) -> Option<(f32, [u8; 4])> {
    match stroke {
        Stroke::Uniform { width, color, .. } => Some((*width, color.to_srgb8())),
        _ => None,
    }
}

/// QGroupBox in Breeze: the frame of Window mixed towards Base in the frame's line, corners 5
/// (5.0005 round a path of radius 4.5 0.5005 inside, probe FP), no shadow, the same in every enabled state; the title centred in the general font, normal
/// weight, the palette's Text; the title 5 below the line and 1 from its sides, the content 10 below the title and
/// 7 inside the line (kde-more.md K112 to K114: breezestyle.cpp `drawFrameGroupBoxPrimitive`,
/// `groupBoxSubControlRect`, breezehelper.cpp `frameBackgroundColor`, `frameOutlineColor` at breeze
/// v6.8.4).
#[test]
fn kde_s_group_box_is_qt_widgets_frame_with_a_centred_title() {
    let expected = [
        (0xf4f5_f5ff, 0xc6c8_c9ff, 0x2326_29ff),
        (0x1c1f_22ff, 0x4c4e_51ff, 0xfcfc_fcff),
    ];
    for ((theme, c), (fill, line, text)) in both_schemes().iter().zip([LIGHT, DARK]).zip(expected) {
        let group_box = &theme.group_box;
        assert!(group_box.is_native());
        let frame = group_box.container(WidgetState::NONE);
        assert_eq!(solid8(&frame.fill), Some(srgb8(fill).to_srgb8()));
        assert_eq!(frame.fill, Paint::Solid(c.menu_background));
        assert_eq!(line8(&frame.stroke), Some((1.0, srgb8(line).to_srgb8())));
        assert_eq!(frame.corners, Corners::uniform(4.5 + 0.5005));
        assert!(frame.stated.contains(PartStated::SHADOWS));
        assert_eq!(frame.shadows, None);
        assert_eq!(frame.padding, Edges::all(7.0));
        for state in [WidgetState::HOVER, WidgetState::FOCUS_VISIBLE] {
            assert_eq!(group_box.container(state), frame, "{state:?}");
        }
        let title = group_box.title(WidgetState::NONE);
        assert_eq!(title.color.to_srgb8(), srgb8(text).to_srgb8());
        assert_eq!(title.weight, 400);
        assert_eq!(title.family, theme.typography.body.family);
        assert_eq!(group_box.title_align, Some(TitleAlign::Center));
        assert_eq!(
            group_box.title_padding,
            Some(Edges::new(5.0, 1.0, 10.0, 1.0))
        );
    }
}

/// Kirigami's InlineMessage: a 1 px line in the status colour round the status colour at the
/// opacity 0.2 over the window, corners 5, padding 4 above and below and 8 at the sides, the text
/// WindowText, the icon 22 px in its own colours 8 from the text (kde-more.md K117, K118:
/// templates/InlineMessage.qml at kirigami v6.33.0). The fills are the eight K223's run read
/// (`disabled-sweep/out_m3_{light,dark}_x1.txt`), laid as Qt's raster lays a colour at a painter
/// opacity: light Error #eaced2, dark Information #263f4c and dark Success #223f31 among them, a
/// step from the status colour's alpha 0.2 over the window (#ebced1, #263f4d, #213f32).
#[test]
fn a_message_is_a_fifth_of_its_status_colour_inside_its_line() {
    let fills = [
        [0xcbe3_efff, 0xc7e3_d4ff, 0xf0d7_c1ff, 0xeace_d2ff],
        [0x263f_4cff, 0x223f_31ff, 0x4b33_1eff, 0x452a_2fff],
    ];
    for ((theme, c), fills) in both_schemes().iter().zip([LIGHT, DARK]).zip(fills) {
        let message = &theme.message;
        assert!(message.is_native());
        assert_eq!(message.icon_text_gap, Some(8.0));
        for ((kind, status), fill) in kinds(&c).into_iter().zip(fills) {
            let query = StatusQuery::from(kind);
            let container = message.container(query);
            assert_eq!(
                solid8(&container.fill),
                Some(srgb8(fill).to_srgb8()),
                "{kind:?}"
            );
            assert_eq!(
                line8(&container.stroke),
                Some((1.0, status.to_srgb8())),
                "{kind:?}"
            );
            assert_eq!(container.corners, Corners::uniform(5.0), "{kind:?}");
            assert_eq!(
                container.padding,
                Edges::new(4.0, 8.0, 4.0, 8.0),
                "{kind:?}"
            );
            assert_eq!(message.label(query).color, c.window_foreground, "{kind:?}");
            let icon = message.icon(query);
            assert_eq!(icon.size, 22.0, "{kind:?}");
            assert_eq!(
                icon.rendering_mode,
                IconRenderingMode::Multicolor,
                "{kind:?}"
            );
            assert!(!icon.stated.contains(IconStated::COLOR), "{kind:?}");
        }
    }
}

/// Kirigami's Chip as a tag: the window's fill in Kirigami's line, corners 5, padding 4 and 7;
/// hovered, the line DecorationHover; checked, Highlight at 0.2 in Highlight at 0.9; pressed, 0.3
/// in 0.7, whether checked or not; checked under the pointer, the checked line; the text WindowText
/// always (kde-more.md K122: controls/private/DefaultChipBackground.qml at kirigami v6.33.0). The
/// probes drew Qt Quick on its software scene graph, which paints through QPainter's raster: the
/// fill and the line, Highlight at the QML's alphas as Qt's raster lays it ([`raster_fill`]),
/// laid over the window in Qt's 8-bit steps ([`lay8`]), are the 8 pixels read
/// (`kde-measure/fill-extent/out_rect_probe.txt`, `disabled-sweep/out_m3_{light,dark}_x1.txt`;
/// the strict review of core round 26), not K122's computed comparison values.
#[test]
fn a_tag_s_states_are_kirigami_s_chip() -> TestResult {
    let measured = [
        (0xcbe3f0, 0x4eb5ea, 0xb9dcee, 0x72c2eb),
        (0x263f4d, 0x3aa0d6, 0x284c61, 0x3584ae),
    ];
    for ((theme, c), (checked, checked_line, pressed, pressed_line)) in
        both_schemes().iter().zip([LIGHT, DARK]).zip(measured)
    {
        let tag = &theme.tag;
        assert!(tag.is_native());
        let rest = tag.container(WidgetState::NONE);
        assert_eq!(rest.fill, Paint::Solid(c.window_background));
        let line = |color| Stroke::uniform_aligned(1.0, color, StrokeAlign::Outside);
        assert_eq!(rest.stroke, line(c.popover_border));
        assert_eq!(rest.corners, Corners::uniform(5.0));
        assert_eq!(rest.padding, Edges::new(4.0, 7.0, 4.0, 7.0));
        let hovered = tag.container(WidgetState::HOVER);
        assert_eq!(hovered.fill, rest.fill);
        assert_eq!(hovered.stroke, line(c.decoration_hover));
        let highlight = c.selection_background;
        let [checked_alpha, checked_line_alpha] = TAG_CHECKED_ALPHA;
        let [pressed_alpha, pressed_line_alpha] = TAG_PRESSED_ALPHA;
        let window = rgb8(c.window_background);
        for (state, paint, alpha, measured) in [
            (WidgetState::CHECKED, "fill", checked_alpha, checked),
            (
                WidgetState::CHECKED,
                "line",
                checked_line_alpha,
                checked_line,
            ),
            (WidgetState::PRESSED, "fill", pressed_alpha, pressed),
            (
                WidgetState::PRESSED,
                "line",
                pressed_line_alpha,
                pressed_line,
            ),
        ] {
            let part = tag.container(state);
            let drawn = match paint {
                "fill" => solid(&part.fill),
                _ => outline_color(&part.stroke),
            }
            .ok_or("no solid paint")?;
            assert_eq!(drawn, raster_at(highlight, alpha), "{state:?} {paint}");
            let pixel = lay8(window, drawn, 255).ok_or("no pixel")?;
            assert_eq!(pixel, measured, "{state:?} {paint}: {pixel:06x}");
            let pixel = float8(window, drawn);
            assert_eq!(pixel, measured, "{state:?} {paint} in floats: {pixel:06x}");
        }
        assert_eq!(
            tag.container(WidgetState::CHECKED | WidgetState::PRESSED),
            tag.container(WidgetState::PRESSED)
        );
        assert_eq!(
            tag.container(WidgetState::CHECKED | WidgetState::HOVER),
            tag.container(WidgetState::CHECKED)
        );
        assert_eq!(tag.container(WidgetState::FOCUS_VISIBLE), rest);
        for state in [
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::CHECKED,
            WidgetState::PRESSED,
        ] {
            assert_eq!(tag.label(state).color, c.window_foreground, "{state:?}");
        }
    }
    Ok(())
}

/// A tool button's pressed and checked fills, Highlight at Blend_Value and ButtonText at
/// `FLAT_CHECKED_ALPHA` as Qt's raster lays them ([`raster_fill`]), laid in Qt's 8-bit steps
/// ([`lay8`]) over the bar's ground, the Header set's #dee0e2 / #292c30 in an active window and its
/// Inactive #eff0f1 / #202326 in an inactive one, are the pixels measured (kde-more.md K268, K278,
/// K343); the focus ring of a check box and a radio button (K139) over Window is K196's pixel.
#[test]
fn the_see_through_fills_over_their_ground_are_breeze_s_pixels() -> TestResult {
    // the bar's grounds, active and inactive; the pressed and the checked fill over each; the ring
    type Measured = ([u32; 2], [[u32; 2]; 2], u32);
    let measured: [Measured; 2] = [
        (
            [0xdee0e2, 0xeff0f1],
            [[0xadd0e4, 0xc6c9cb], [0xb9dcee, 0xd5d7d8]],
            0xb9dcee,
        ),
        (
            [0x292c30, 0x202326],
            [[0x2f5368, 0x44464a], [0x284c61, 0x3c3f41]],
            0x284c61,
        ),
    ];
    for (theme, (grounds, fills, ring)) in both_schemes().iter().zip(measured) {
        let scheme = theme.context.scheme;
        let fill = |state| solid(&theme.toolbar.button(state).fill).ok_or("no solid fill");
        let paints = [fill(WidgetState::PRESSED)?, fill(WidgetState::CHECKED)?];
        for (ground, fills) in grounds.into_iter().zip(fills) {
            let pixels = paints.map(|paint| lay8(ground, paint, 255));
            assert_eq!(
                pixels,
                fills.map(Some),
                "{scheme:?} {ground:06x}: {pixels:06x?}"
            );
            let pixels = paints.map(|paint| float8(ground, paint));
            assert_eq!(
                pixels, fills,
                "{scheme:?} {ground:06x} in floats: {pixels:06x?}"
            );
        }
        let window = rgb8(theme.colors.window.background.ok_or("no window")?);
        let pixel = lay8(window, theme.colors.focus_ring, 255).ok_or("no pixel")?;
        assert_eq!(pixel, ring, "{scheme:?} focus ring: {pixel:06x}");
        let pixel = float8(window, theme.colors.focus_ring);
        assert_eq!(pixel, ring, "{scheme:?} focus ring in floats: {pixel:06x}");
    }
    Ok(())
}

/// A paint stated as Qt's raster source at an alpha above 1, a `frameContrast` outside its range
/// for instance, is the colour opaque, as [`translucent`] holds it.
#[test]
fn a_raster_paint_above_alpha_1_is_opaque() {
    let c = hex(0x3daee9);
    assert_eq!(raster_fill(rgba(c), 1.5), raster_fill(rgba(c), 1.0));
    assert_eq!(raster_fill(rgba(c), 1.5), translucent(c, 1.5));
}

/// The see-through paints the strict review of core round 26 moved to Qt's raster source
/// ([`raster_fill`]) whose pixels were measured, each over its ground in Qt's 8-bit steps
/// ([`lay8`]) and composited in floating point ([`float8`]): a hovered unselected tab's fill over
/// Window, #cbe3f0 / #263f4d (kde-more.md K249); a flat default button's fill (asked focused, as
/// the preset states it hovered or focused) over Window,
/// #d9e8f0 / #24353e (`disabled-sweep/out_m4_{light,dark}_x1.txt`); the value line of a slider
/// and a progress bar, Highlight at `frameContrast`, over the value's fill, #67beeb / #368dba
/// (`disabled-sweep/out_m1_light_x2.txt`,
/// `k266-k267/out_p21d_sw_more-controls_slider_dark_x2_enabled.txt`); the groove's WindowText line
/// over the groove, #afb1b2 / #646668, and over Window, dark #4c4e50 (the same files); a list
/// header's line and separator over Button, #d1d2d2 / #535558 (`out_h2_rec_*`,
/// `disabled-view/out_m1_dark_x1.txt`).
#[test]
fn the_moved_see_through_paints_over_their_ground_are_breeze_s_pixels() -> TestResult {
    let (none, hover, default) = (WidgetState::NONE, WidgetState::HOVER, WidgetState::DEFAULT);
    // Window, Button; the tab, the flat default button, the value line, the groove's line, the
    // header's line
    let measured = [
        (
            [0xeff0f1, 0xfcfcfc],
            [0xcbe3f0, 0xd9e8f0, 0x67beeb, 0xafb1b2, 0xd1d2d2],
        ),
        (
            [0x202326, 0x292c30],
            [0x263f4d, 0x24353e, 0x368dba, 0x646668, 0x535558],
        ),
    ];
    for (theme, ([window, button], [tab, flat_default, value, groove, header])) in
        both_schemes().iter().zip(measured)
    {
        let scheme = theme.context.scheme;
        assert_eq!(
            rgb8(theme.colors.window.background.ok_or("no window")?),
            window
        );
        let solid_of =
            |part: PartStyle| solid(&part.fill).ok_or(format!("no solid fill: {part:?}"));
        let line_of = |part: PartStyle| outline_color(&part.stroke).ok_or("no line");
        let (slider, bar, list) = (&theme.slider, &theme.progress_bar, &theme.list);
        let value_ground = rgb8(solid_of(slider.active_track(none))?);
        let groove_ground = rgb8(solid_of(slider.track(none))?);
        assert_eq!(rgb8(solid_of(bar.fill(none))?), value_ground);
        assert_eq!(rgb8(solid_of(bar.track(none))?), groove_ground);
        let header_line = side_color(&list.header(none).stroke).ok_or("no header line")?;
        let mut cases = vec![
            ("tab hovered", solid_of(theme.tab.tab(hover))?, window, tab),
            (
                "flat default",
                solid_of(
                    theme
                        .button
                        .body(flat(default | WidgetState::FOCUS_VISIBLE)),
                )?,
                window,
                flat_default,
            ),
            (
                "slider value line",
                line_of(slider.active_track(none))?,
                value_ground,
                value,
            ),
            (
                "progress value line",
                line_of(bar.fill(none))?,
                value_ground,
                value,
            ),
            (
                "slider groove line",
                line_of(slider.track(none))?,
                groove_ground,
                groove,
            ),
            (
                "progress groove line",
                line_of(bar.track(none))?,
                groove_ground,
                groove,
            ),
            ("list header line", header_line, button, header),
            (
                "list header separator",
                solid_of(list.header_separator(none))?,
                button,
                header,
            ),
        ];
        if scheme == Scheme::Dark {
            cases.push((
                "slider groove line over Window",
                line_of(slider.track(none))?,
                window,
                0x4c4e50,
            ));
        }
        for (name, paint, ground, want) in cases {
            let laid = lay8(ground, paint, 255).ok_or(name)?;
            assert_eq!(laid, want, "{scheme:?} {name}: {laid:06x}");
            let floats = float8(ground, paint);
            assert_eq!(floats, want, "{scheme:?} {name} in floats: {floats:06x}");
        }
    }
    Ok(())
}

/// Kirigami's Badge: a pill in the message's line and fill, padding 3 and 7 inside the line; the
/// smallest readable font, bold, its colour WindowText moved 0.17 towards the fill in HSV
/// (kde-more.md K123: controls/Badge.qml, templates/Badge.qml at kirigami v6.33.0; measured). The
/// fill is the status colour mixed a fifth into the window, the blend the disabled badge's measured
/// fill holds (K223), not the message's colour at a painter opacity, a step from it in three kinds:
/// kde-more.md K536, Badge.qml's plain `tintWithAlpha(background, S, 0.2)` with no opacity,
/// measured #cbe3ef, #c7e3d4, #f0d7c1, #ebced1 / #263f4d, #213f32, #4b331e, #452a2f.
#[test]
fn a_badge_is_a_pill_in_its_kind_s_colours() {
    let texts = [
        [0x4046_4bff, 0x3e45_49ff, 0x3f4b_4bff, 0x3f40_4aff],
        [0xcbd7_deff, 0xcadc_d4ff, 0xded2_c7ff, 0xddce_d1ff],
    ];
    let fills = [
        [0xcbe3_efff, 0xc7e3_d4ff, 0xf0d7_c1ff, 0xebce_d1ff],
        [0x263f_4dff, 0x213f_32ff, 0x4b33_1eff, 0x452a_2fff],
    ];
    for (((theme, c), texts), fills) in both_schemes()
        .iter()
        .zip([LIGHT, DARK])
        .zip(texts)
        .zip(fills)
    {
        let badge = &theme.badge;
        assert!(badge.is_native());
        for (((kind, status), text), measured) in kinds(&c).into_iter().zip(texts).zip(fills) {
            assert_eq!(
                solid8(&badge.container(StatusQuery::from(kind)).fill),
                Some(srgb8(measured).to_srgb8()),
                "{kind:?}: K536's measured fill"
            );
            let query = StatusQuery::from(kind);
            let container = badge.container(query);
            assert_eq!(container.corners, Corners::pill(), "{kind:?}");
            assert_eq!(
                container.padding,
                Edges::new(3.0, 7.0, 3.0, 7.0),
                "{kind:?}"
            );
            assert_eq!(
                line8(&container.stroke),
                Some((1.0, status.to_srgb8())),
                "{kind:?}"
            );
            assert_eq!(
                container.fill,
                Paint::Solid(over(
                    translucent(status, STATUS_FILL_ALPHA),
                    c.window_background
                )),
                "{kind:?}"
            );
            let label = badge.label(query);
            assert_eq!(label.color.to_srgb8(), srgb8(text).to_srgb8(), "{kind:?}");
            assert_eq!(label.weight, 700, "{kind:?}");
            assert_eq!(label.size_px, 11.0, "{kind:?}");
            assert_eq!(label.defined_size, Some(FontSize::Pt(8.0)), "{kind:?}");
        }
    }
    // The measured colours are the formula's: the lerp reads the fill in 16 bits, and the same
    // lerp of the 8-bit fill misses the light information badge by a step (#40454b).
    let fill = status_fill(&LIGHT, StatusKind::Information);
    assert_ne!(
        interpolate(LIGHT.window_foreground, fill, BADGE_TEXT_BALANCE).map(Color::to_srgb8),
        Some(srgb8(0x4046_4bff).to_srgb8())
    );
    // The fill Kirigami's `tintWithAlpha` stores, as Qt holds it (the emulation of
    // colorutils.cpp and qcolor.cpp, kde-more.md K123), is `tint_stored`'s.
    for (window, status, stored) in [
        (0xeff0_f1ff, 0x3dae_e9ff, [52274, 58288, 61526]),
        (0xeff0_f1ff, 0x27ae_60ff, [51143, 58288, 54484]),
        (0xeff0_f1ff, 0xf674_00ff, [61783, 55306, 49550]),
        (0xeff0_f1ff, 0xda44_53ff, [60344, 52839, 53816]),
        (0x2023_26ff, 0x3dae_e9ff, [9715, 16140, 19789]),
        (0x2023_26ff, 0x27ae_60ff, [8584, 16140, 12747]),
        (0x2023_26ff, 0xf674_00ff, [19224, 13158, 7813]),
        (0x2023_26ff, 0xda44_53ff, [17784, 10691, 12079]),
    ] {
        let [r, g, b, a] = tint_stored(
            srgb8(window).to_srgb8(),
            srgb8(status).to_srgb8(),
            f64::from(STATUS_FILL_ALPHA),
        );
        assert_eq!(([r, g, b], a), (stored, u16::MAX), "{window:x} {status:x}");
    }
}

/// Kirigami's readability override (controls/Badge.qml at kirigami v6.33.0; colorutils.cpp
/// `brightnessForColor`): where the fill and the theme's text are both light or both dark, the
/// badge's text starts from black on a light fill, white on a dark one, before it moves 0.17
/// towards the fill. A user scheme of light text on a light window.
#[test]
fn a_badge_on_a_fill_as_light_as_its_text_starts_from_black() {
    let window = hex(0xf0f0f0);
    let text = hex(0xd8d8d8);
    let theme = light_with(unlike_breeze_with(window, text));
    for kind in STATUS_KINDS {
        let query = StatusQuery::from(kind);
        let mut c = LIGHT;
        lay_system_over(&mut c, &unlike_breeze_colors(window, text));
        let fill = tint_stored(
            window.to_srgb8(),
            status_color(&c, kind).to_srgb8(),
            f64::from(STATUS_FILL_ALPHA),
        )
        .map(|channel| f32::from(channel) / f32::from(u16::MAX));
        let want = kirigami_lerp([0.0, 0.0, 0.0, 1.0], fill, BADGE_TEXT_BALANCE).map(eight_bit);
        assert_eq!(Some(theme.badge.label(query).color), want, "{kind:?}");
        assert_ne!(
            Some(theme.badge.label(query).color),
            kirigami_lerp(rgba(text), fill, BADGE_TEXT_BALANCE).map(eight_bit),
            "{kind:?}"
        );
    }
    // A dark text on the same window keeps the theme's text.
    let dark = hex(0x303030);
    let theme = light_with(unlike_breeze_with(window, dark));
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze_colors(window, dark));
    let kind = StatusKind::Information;
    let fill = tint_stored(
        window.to_srgb8(),
        status_color(&c, kind).to_srgb8(),
        f64::from(STATUS_FILL_ALPHA),
    )
    .map(|channel| f32::from(channel) / f32::from(u16::MAX));
    assert_eq!(
        Some(theme.badge.label(StatusQuery::from(kind)).color),
        kirigami_lerp(rgba(dark), fill, BADGE_TEXT_BALANCE).map(eight_bit)
    );
}

/// Backlog 5727 b (S §3.3): kdeglobals holds the scheme with the system's accent laid in, so an
/// explicit accent goes into the scheme's own file where it was found. Without a tint the six
/// settings it writes are those [`lay_accent_over`] writes over the same colours; with the file's
/// `TintFactor` every other colour is tinted too (kde-more.md K156, K157).
#[test]
fn an_explicit_accent_is_laid_into_the_scheme_s_own_file() {
    let accent = hex(0xe06030);
    let in_kdeglobals = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: set(0x102030, 0xe0e0e0, None),
            ..OsSurfaceOverrides::default()
        }),
        ..OsColors::default()
    };
    let file = KdeSchemeFile::new(unlike_breeze(), None, false);
    let system = |file: KdeSchemeFile| SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::Normal), in_kdeglobals.clone())],
        kde_scheme_files: vec![(Scheme::Light, file)],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    };
    let resolve = |file: KdeSchemeFile, accent: Option<Color>| {
        let theme = Theme::preset(Preset::KdeBreeze).with_system_overrides(system(file));
        match accent {
            Some(accent) => theme.with_accent(accent),
            None => theme,
        }
        .resolve(&ThemeContext::light())
    };
    assert_eq!(
        resolve(file.clone(), None).colors.window.background,
        Some(hex(0x102030))
    );
    assert_eq!(
        resolve(file.clone(), Some(accent)).colors.window.background,
        Some(hex(0xf0e0d0))
    );

    let mut by_kernel = LIGHT;
    lay_system_over(&mut by_kernel, &file.colors);
    lay_accent_over(&mut by_kernel, accent);
    let mut by_file = LIGHT;
    lay_system_over(&mut by_file, &kde_scheme_under_accent(&file, accent));
    for (name, got, want) in [
        ("accent", by_file.accent, by_kernel.accent),
        (
            "hover",
            by_file.decoration_hover,
            by_kernel.decoration_hover,
        ),
        ("info", by_file.info, by_kernel.info),
        ("link", by_file.link, by_kernel.link),
        (
            "selection",
            by_file.selection_background,
            by_kernel.selection_background,
        ),
        (
            "selected text",
            by_file.selection_foreground,
            by_kernel.selection_foreground,
        ),
        (
            "window focus",
            by_file.window_decoration_focus,
            by_kernel.window_decoration_focus,
        ),
        (
            "window hover",
            by_file.window_decoration_hover,
            by_kernel.window_decoration_hover,
        ),
        (
            "button hover",
            by_file.button_decoration_hover,
            by_kernel.button_decoration_hover,
        ),
        ("window", by_file.window_background, hex(0xf0e0d0)),
    ] {
        assert_eq!(got, want, "{name}");
    }

    let tinted = KdeSchemeFile::new(unlike_breeze(), Some(0.5), false);
    let under = kde_scheme_under_accent(&tinted, accent);
    let window = under
        .surfaces
        .and_then(|s| s.window)
        .and_then(|w| w.background);
    assert_ne!(window, Some(hex(0xf0e0d0)));
    assert_eq!(
        resolve(tinted, Some(accent)).colors.window.background,
        window
    );
}

/// An accent the scheme's file took is laid once, over the file's untinted View set
/// (colorsapplicator.h `accentBackground` over the file's View BackgroundNormal, kde-more.md K156):
/// with `TintFactor` 0.5, #e06030 at 0.7 over #faf0e6 is the selection, #e78b66 in the kernel's
/// 8 bits (231.8, 139.2, 102.6), not the accent laid again over the tinted View set.
#[test]
fn a_tinted_file_s_accent_is_laid_once_over_the_untinted_view() {
    let accent = hex(0xe06030);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(SystemOverrides {
            color_schemes: vec![((Scheme::Light, Contrast::Normal), unlike_breeze())],
            kde_scheme_files: vec![(
                Scheme::Light,
                KdeSchemeFile::new(unlike_breeze(), Some(0.5), false),
            )],
            scheme: Some(Scheme::Light),
            ..SystemOverrides::default()
        })
        .with_accent(accent)
        .resolve(&ThemeContext::light());
    let mut untinted = LIGHT;
    lay_system_over(&mut untinted, &unlike_breeze());
    lay_accent_over(&mut untinted, accent);
    assert_eq!(untinted.selection_background, hex(0xe78b66));
    assert_eq!(theme.colors.selection.background, hex(0xe78b66));
}

/// Under a palette an explicit accent is laid over the palette whether or not the scheme's own
/// file was found: the accent, the selection and the link are the same with the file and
/// without it, and they are the accent's, not the palette's.
#[test]
fn an_explicit_accent_lies_over_a_palette_with_the_scheme_s_file_too() {
    let accent = hex(0xe06030);
    let resolve = |files: Vec<(Scheme, KdeSchemeFile)>| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                color_schemes: vec![((Scheme::Light, Contrast::Normal), unlike_breeze())],
                kde_scheme_files: files,
                scheme: Some(Scheme::Light),
                ..SystemOverrides::default()
            })
            .with_palette(distinct_palette())
            .with_accent(accent)
            .resolve(&ThemeContext::light())
    };
    let with_file = resolve(vec![(
        Scheme::Light,
        KdeSchemeFile::new(unlike_breeze(), None, false),
    )]);
    let without_file = resolve(Vec::new());
    assert_eq!(with_file.colors.accent, without_file.colors.accent);
    assert_eq!(with_file.colors.selection, without_file.colors.selection);
    assert_eq!(with_file.colors.link, without_file.colors.link);
    assert_eq!(with_file.colors.accent.fill, accent);
    let palette_alone = Theme::preset(Preset::KdeBreeze)
        .with_palette(distinct_palette())
        .resolve(&ThemeContext::light());
    assert_ne!(
        with_file.colors.selection.background,
        palette_alone.colors.selection.background
    );
}

/// The scheme's own file stands for the system's colours only where they are read for the
/// context's contrast too: under a contrast the system states no colours for, an explicit accent
/// is laid over the preset as it is without a system.
#[test]
fn the_scheme_s_own_file_is_taken_for_the_contrast_the_colours_are_read_for() {
    let accent = hex(0xe06030);
    let resolve = |system: Option<SystemOverrides>| {
        let theme = Theme::preset(Preset::KdeBreeze);
        system
            .map_or(theme.clone(), |s| theme.with_system_overrides(s))
            .with_accent(accent)
            .resolve(&ThemeContext::light())
    };
    let system = SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::High), unlike_breeze())],
        kde_scheme_files: vec![(
            Scheme::Light,
            KdeSchemeFile::new(unlike_breeze(), Some(0.5), false),
        )],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    };
    assert_eq!(
        resolve(Some(system)).colors.window.background,
        resolve(None).colors.window.background
    );
}

/// kde-more.md K157: with `TintFactor` and a title bar that does not take the accent, Plasma tints
/// the file's own `[Colors:Header][Inactive]` (not the Window keys it copies there without one), as
/// it tints the active Header; without that subgroup the inactive title bar is the tinted active one.
#[test]
fn a_tinted_file_tints_its_own_inactive_title_bar() {
    let accent = hex(0xe06030);
    let own = hex(0xe0e8d0);
    let header = |background: u32| {
        let mut colors = unlike_breeze();
        if let Some(surfaces) = colors.surfaces.as_mut() {
            surfaces.header = set(background, 0x402030, None);
            surfaces.title_bar = set(background, 0x402030, None);
            surfaces.title_bar_inactive = set(0xe0e8d0, 0x402030, None);
        }
        colors
    };
    let title_bars = |colors: OsColors| {
        let surfaces =
            kde_scheme_under_accent(&KdeSchemeFile::new(colors, Some(0.5), false), accent)
                .surfaces
                .unwrap_or_default();
        (
            surfaces.title_bar.and_then(|t| t.background),
            surfaces.title_bar_inactive.and_then(|t| t.background),
        )
    };
    let (_, inactive) = title_bars(header(0xd0c0e0));
    let (tinted_own, _) = title_bars(header(0xe0e8d0));
    assert_ne!(inactive, Some(own));
    assert_eq!(inactive, tinted_own);
    // Without the subgroup the file's inactive title bar reads the active Header colours.
    let mut without = header(0xd0c0e0);
    if let Some(surfaces) = without.surfaces.as_mut() {
        surfaces.title_bar_inactive = surfaces.title_bar;
    }
    let (active, inactive) = title_bars(without);
    assert_eq!(inactive, active);
    assert_ne!(active, Some(hex(0xd0c0e0)));
}

/// kde.md B16: where KWin takes the title bars from `[WM]`, the decoration's outline mixes the
/// legacy palette's `ColorRole::Frame`, `[WM] frame` (else the Window colour) and `inactiveFrame`
/// (else the active frame), with the View set's text (breezedecoration.cpp `recalculateBorders` at
/// breeze v6.8.4; decorationpalette.cpp at kwin v6.8.4).
#[test]
fn a_wm_scheme_s_outline_mixes_its_wm_frame() {
    let mut os = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: set(0xf0e0d0, 0x204060, None),
            view: set(0xfaf0e6, 0x302010, None),
            title_bar: set(0xc0d0e0, 0x102040, None),
            title_bar_inactive: set(0xe0e8d0, 0x506040, None),
            ..OsSurfaceOverrides::default()
        }),
        kde_title_bars_from_wm: true,
        kde_wm_frame: Some(hex(0x8090a0)),
        ..OsColors::default()
    };
    let frames = |os: &OsColors| {
        let mut c = LIGHT;
        lay_system_over(&mut c, os);
        (
            c.title_bar_frame,
            c.title_bar_inactive_frame,
            c.frame_contrast,
        )
    };
    let text = hex(0x302010);
    let (active, inactive, contrast) = frames(&os);
    assert_eq!(active, mix(hex(0x8090a0), text, contrast));
    assert_eq!(inactive, active);
    os.kde_wm_inactive_frame = Some(hex(0x405060));
    assert_eq!(frames(&os).1, mix(hex(0x405060), text, contrast));
    os.kde_wm_frame = None;
    os.kde_wm_inactive_frame = None;
    let (active, inactive, _) = frames(&os);
    assert_eq!(active, mix(hex(0xf0e0d0), text, contrast));
    assert_eq!(inactive, active);
}

/// S §3.2 under an explicit accent: a background window takes the Inactive effects over the
/// colours the accent wrote, as KColorScheme builds the Inactive group from what Plasma wrote
/// into kdeglobals, so the effects are not undone by the accent.
#[test]
fn a_background_window_takes_the_effects_over_the_explicit_accent() {
    let accent = hex(0xe06030);
    let effects = KdeStateEffects::new(
        true,
        KdeIntensityEffect::Shade,
        0.1,
        KdeColorEffect::Desaturate,
        0.5,
        hex(0x707070),
        KdeContrastEffect::Fade,
        0.2,
    );
    let mut os = unlike_breeze();
    os.kde_effects = os
        .kde_effects
        .map(|e| KdeColorEffects::new(Some(effects), e.disabled, e.change_selection_color));
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(SystemOverrides {
            color_schemes: vec![((Scheme::Light, Contrast::Normal), os.clone())],
            scheme: Some(Scheme::Light),
            ..SystemOverrides::default()
        })
        .with_accent(accent)
        .resolve(&ThemeContext::light().with_window_active(false));
    let mut c = LIGHT;
    lay_system_over(&mut c, &os);
    lay_accent_over(&mut c, accent);
    let selection = c.selection_background;
    let effected = eight_bit(kde_effects(
        rgba(selection),
        rgba(selection),
        KdeGroup::Inactive,
        KdeRoleKind::Background,
        &effects,
    ));
    assert_ne!(effected, selection);
    assert_eq!(theme.colors.selection.background, effected);
}

/// kde-more.md K158: where KWin takes the title bars from `[WM]`, Plasma writes there, with the
/// file's `TintFactor`, the Window set's background tinted by it, the same colour the tint gives
/// the Window set; with an accent-coloured title bar, the accent over the Window set's background,
/// which the selection is over a View set of the same background.
#[test]
fn the_legacy_title_bars_take_the_accent_as_plasma_writes_them() {
    let accent = hex(0x3070e0);
    let colors = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: set(0xf0e0d0, 0x204060, None),
            view: set(0xf0e0d0, 0x302010, None),
            title_bar: set(0xc0d0e0, 0x102040, None),
            title_bar_inactive: set(0xe0e8d0, 0x506040, None),
            ..OsSurfaceOverrides::default()
        }),
        kde_title_bars_from_wm: true,
        ..OsColors::default()
    };
    let surfaces = |file: &KdeSchemeFile| {
        kde_scheme_under_accent(file, accent)
            .surfaces
            .unwrap_or_default()
    };
    let tinted = surfaces(&KdeSchemeFile::new(colors.clone(), Some(0.5), false));
    let window = tinted.window.and_then(|w| w.background);
    assert_ne!(window, Some(hex(0xf0e0d0)));
    for title in [tinted.title_bar, tinted.title_bar_inactive] {
        assert_eq!(title.and_then(|t| t.background), window);
    }
    let file = KdeSchemeFile::new(colors, None, true);
    let accented = kde_scheme_under_accent(&file, accent);
    let title = accented
        .surfaces
        .as_ref()
        .and_then(|s| s.title_bar)
        .and_then(|t| t.background);
    assert_eq!(title, accented.selection.and_then(|s| s.background));
    assert_eq!(
        accented
            .surfaces
            .and_then(|s| s.title_bar_inactive)
            .and_then(|t| t.background),
        Some(hex(0xe0e8d0))
    );
}

/// Backlog 1671 with L151 (kde-more.md K103): in the scheme the system was not read in, the icon
/// theme the other global theme names, with its sizes; the user's in the scheme read, and in both
/// where no other is named.
#[test]
fn the_other_scheme_takes_the_other_global_theme_s_icon_theme() {
    let sizes = IconSizes::new(Some(30.0), None, None, None, None);
    let system = |other: Option<&str>| SystemOverrides {
        scheme: Some(Scheme::Light),
        icon_theme: Some(Arc::from("breeze")),
        other_scheme_icon_theme: other.map(Arc::from),
        other_scheme_icon_sizes: other.map(|_| sizes),
        ..SystemOverrides::default()
    };
    let icons = |other: Option<&str>, ctx: ThemeContext| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system(other))
            .resolve(&ctx)
            .icons
    };
    let dark = icons(Some("breeze-dark"), ThemeContext::dark());
    assert_eq!(dark.theme.as_deref(), Some("breeze-dark"));
    assert_eq!(dark.sizes.toolbar, Some(30.0));
    let light = icons(Some("breeze-dark"), ThemeContext::light());
    assert_eq!(light.theme.as_deref(), Some("breeze"));
    assert_eq!(light.sizes.toolbar, Some(ICON_TOOLBAR));
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        assert_eq!(icons(None, ctx).theme.as_deref(), Some("breeze"));
    }
}

/// Probe Q29 (kde-more.md K548, K726, measured dark): where kdeglobals' `[Icons] Theme` is
/// written empty Qt draws its fallback breeze's icons in their files' own colours, in the dark
/// scheme too, where the preset lays breeze-dark; a named theme, or none written, is as before.
#[test]
fn an_empty_icon_theme_draws_breeze_s_icons_in_their_own_colours() {
    let icons = |empty: bool, theme: Option<&str>, ctx: ThemeContext| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                scheme: Some(ctx.scheme),
                icon_theme: theme.map(Arc::from),
                kde_icon_theme_empty: empty,
                ..SystemOverrides::default()
            })
            .resolve(&ctx)
            .icons
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let empty = icons(true, None, ctx.clone());
        assert_eq!(empty.theme.as_deref(), Some("breeze"));
        assert_eq!(empty.follows_scheme, Some(false));
        // K985 (probe Q44): under a named theme the KDE platform theme's engine colours them
        let named = icons(false, Some("breeze-dark"), ctx.clone());
        assert_eq!(named.theme.as_deref(), Some("breeze-dark"));
        assert_eq!(named.follows_scheme, Some(true));
    }
    let unwritten = icons(false, None, ThemeContext::dark());
    assert_eq!(unwritten.theme.as_deref(), Some("breeze-dark"));
    assert_eq!(unwritten.follows_scheme, Some(true));
}

/// [`unlike_breeze`] with the Window set's background `window` and text `text`.
fn unlike_breeze_colors(window: Color, text: Color) -> OsColors {
    let mut os = unlike_breeze();
    if let Some(surfaces) = os.surfaces.as_mut() {
        surfaces.window = Some(SurfaceColors::new(
            Some(window),
            Some(text),
            None,
            None,
            None,
        ));
    }
    os
}

/// [`unlike_breeze_colors`] as a light system's.
fn unlike_breeze_with(window: Color, text: Color) -> SystemOverrides {
    SystemOverrides {
        color_schemes: vec![(
            (Scheme::Light, Contrast::Normal),
            unlike_breeze_colors(window, text),
        )],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    }
}

/// KUrlNavigator: the text field's frame filled with AlternateBase, at least 100 wide and 32 high;
/// its parts 5 from their ends, nothing at rest, the flat button's hovered look under the pointer,
/// with the focus or the menu open; their text the Text role, the last part bold; the arrow's room
/// half the bar (kde-more.md K125, K126: kio kurlnavigator.cpp, kurlnavigatorbutton.cpp at kio
/// v6.33.0).
#[test]
fn the_breadcrumb_is_a_field_of_flat_parts() {
    for ((theme, c), alternate) in both_schemes()
        .iter()
        .zip([LIGHT, DARK])
        .zip([0xf7f7_f7ff, 0x1d1f_22ff])
    {
        let breadcrumb = &theme.breadcrumb;
        assert!(breadcrumb.is_native());
        let field = theme.input.field(WidgetState::NONE);
        let bar = breadcrumb.container(WidgetState::NONE);
        assert_eq!(solid8(&bar.fill), Some(srgb8(alternate).to_srgb8()));
        assert_eq!(bar.stroke, field.stroke);
        // the field's radius and inset the recorded line edit's (probe FP); KUrlNavigator's not
        // recorded, so the bar keeps the default radius 5 and half its pen
        assert_eq!(field.corners, Corners::uniform(4.5 + 0.5005));
        assert_eq!(bar.corners, Corners::uniform(5.0));
        assert_eq!((field.stroke_inset, bar.stroke_inset), (Some(0.5005), None));
        assert_eq!(bar.min_size, [Some(100.0), Some(32.0)]);
        for state in [WidgetState::HOVER, WidgetState::FOCUSED] {
            assert_eq!(
                breadcrumb.container(state).stroke,
                theme.input.field(state).stroke,
                "{state:?}"
            );
            assert_ne!(breadcrumb.container(state).stroke, bar.stroke, "{state:?}");
        }
        let item = breadcrumb.item(WidgetState::NONE);
        assert_eq!(item.fill, Paint::None);
        assert_eq!(item.stroke, Stroke::None);
        assert_eq!(item.padding, Edges::new(0.0, 5.0, 0.0, 5.0));
        let flat = theme
            .button
            .body(ButtonQuery::new(WidgetState::HOVER).variant(ButtonKind {
                variant: ButtonVariant::Flat,
                ..ButtonKind::default()
            }));
        for state in [
            WidgetState::HOVER,
            WidgetState::FOCUS_VISIBLE,
            WidgetState::OPEN,
        ] {
            // the flat button's fill and line colour; its pen and radius the default 1 and 5, as
            // probe FP did not record kio's part (`kde-measure/batch/frame-pen-rows.md`), where
            // the flat button's are the recorded 1.001 and 5.0015
            let hovered = breadcrumb.item(state);
            assert_eq!(hovered.fill, flat.fill, "{state:?}");
            assert_eq!(
                flat.stroke,
                pen_line(1.001, c.selection_background),
                "{state:?}"
            );
            assert_eq!(
                hovered.stroke,
                pen_line(1.0, c.selection_background),
                "{state:?}"
            );
            assert_eq!(hovered.corners, Corners::uniform(5.0), "{state:?}");
            assert_eq!(hovered.stroke_inset, None, "{state:?}");
        }
        let label = breadcrumb.item_label(WidgetState::NONE);
        assert_eq!(label.color, c.view_foreground);
        assert_eq!(label.weight, 400);
        assert_eq!(breadcrumb.item_label(WidgetState::SELECTED).weight, 700);
        assert_eq!(breadcrumb.arrow_room, Some(16.0));
    }
}

// ---------------------------------------------------------------------------
// N5: the colours follow the user's scheme (S §3.2; kde.md R3 to R9, D39; kde-more.md K21-K24)
// ---------------------------------------------------------------------------

/// A set of `background` and `foreground`, its muted text `muted` where given.
fn set(background: u32, foreground: u32, muted: Option<u32>) -> Option<SurfaceColors> {
    Some(SurfaceColors::new(
        Some(hex(background)),
        Some(hex(foreground)),
        muted.map(hex),
        None,
        None,
    ))
}

/// A light scheme whose every set, decoration, scalar and Disabled amount differs from
/// Breeze's (S §3.2, test 2).
fn unlike_breeze() -> OsColors {
    let mut os = OsColors {
        surfaces: Some(OsSurfaceOverrides {
            window: set(0xf0e0d0, 0x204060, Some(0x806040)),
            view: set(0xfaf0e6, 0x302010, Some(0x907050)),
            header: set(0xd0c0e0, 0x402030, None),
            tooltip: set(0xf8f0c0, 0x403000, None),
            title_bar: set(0xc0d0e0, 0x102040, None),
            title_bar_inactive: set(0xe0e8d0, 0x506040, None),
            button: set(0xe8e0f0, 0x201030, None),
            ..OsSurfaceOverrides::default()
        }),
        selection: Some(OsSelectionColors::new(
            Some(hex(0x40a060)),
            Some(hex(0xf0fff0)),
            None,
            None,
        )),
        link: Some(hex(0x1060c0)),
        link_visited: Some(hex(0x8040a0)),
        status: Some([
            Some(hex(0xc02040)),
            Some(hex(0xd08000)),
            Some(hex(0x208040)),
            Some(hex(0x2080c0)),
        ]),
        alternate_row_background: Some(hex(0xf0e8e0)),
        kde_decoration_focus: Some(hex(0xc03080)),
        kde_decoration_hover: Some(hex(0x30a0a0)),
        kde_frame_contrast: Some(0.3),
        kde_contrast: Some(5),
        kde_effects: Some(KdeColorEffects::new(
            None,
            Some(KdeStateEffects::new(
                true,
                KdeIntensityEffect::Shade,
                -0.2,
                KdeColorEffect::Desaturate,
                0.3,
                hex(0x383838),
                KdeContrastEffect::Tint,
                0.5,
            )),
            true,
        )),
        ..OsColors::default()
    };
    os.kde_button_decoration_hover = Some(hex(0xa04020));
    os.kde_window_alternate_background = Some(hex(0xe0d0c0));
    os.kde_window_decoration_focus = Some(hex(0x8030c0));
    os.kde_window_decoration_hover = Some(hex(0x20a050));
    os
}

/// [`unlike_breeze`] as a light system's.
fn unlike_breeze_system() -> SystemOverrides {
    SystemOverrides {
        color_schemes: vec![((Scheme::Light, Contrast::Normal), unlike_breeze())],
        scheme: Some(Scheme::Light),
        ..SystemOverrides::default()
    }
}

/// S §3.2, test 2: under a scheme unlike Breeze every colour the section derives moves from
/// the preset's constant, and so do the settings it reads.
#[test]
fn a_scheme_unlike_breeze_moves_every_derived_colour() {
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    let fields: &[Field] = &[
        ("window_border", |c| c.window_border),
        ("window_dark", |c| c.window_dark),
        ("tab_frame", |c| c.tab_frame),
        ("tooltip_frame", |c| c.tooltip_frame),
        ("title_bar_frame", |c| c.title_bar_frame),
        ("title_bar_inactive_frame", |c| c.title_bar_inactive_frame),
        ("toolbar_border", |c| c.toolbar_border),
        ("groove", |c| c.groove),
        ("groove_disabled", |c| c.groove_disabled),
        ("disabled_text", |c| c.disabled_text),
        ("checkbox_disabled_foreground", |c| {
            c.checkbox_disabled_foreground
        }),
        ("button_disabled_background", |c| {
            c.button_disabled_background
        }),
        ("button_disabled_foreground", |c| {
            c.button_disabled_foreground
        }),
        ("button_disabled_frame", |c| c.button_disabled_frame),
        ("switch_disabled_frame", |c| c.switch_disabled_frame),
        ("view_disabled_background", |c| c.view_disabled_background),
        ("view_disabled_foreground", |c| c.view_disabled_foreground),
        ("disabled_frame", |c| c.disabled_frame),
        ("checkbox_disabled_checked", |c| c.checkbox_disabled_checked),
        ("switch_disabled_off", |c| c.switch_disabled_off),
        ("switch_disabled_on", |c| c.switch_disabled_on),
        ("disabled_highlight", |c| c.disabled_highlight),
        ("toolbar_button_disabled_foreground", |c| {
            c.toolbar_button_disabled_foreground
        }),
        ("toolbar_separator_disabled", |c| {
            c.toolbar_separator_disabled
        }),
        ("tab_background", |c| c.tab_background),
        ("tab_selected_background", |c| c.tab_selected_background),
        ("tab_text", |c| c.tab_text),
        ("link_pressed", |c| c.link_pressed),
        ("arrow", |c| c.arrow),
        ("combo_arrow", |c| c.combo_arrow),
        ("arrow_disabled", |c| c.arrow_disabled),
        ("combo_arrow_disabled", |c| c.combo_arrow_disabled),
        ("spin_arrow", |c| c.spin_arrow),
        ("spin_arrow_disabled", |c| c.spin_arrow_disabled),
        ("tree_line", |c| c.tree_line),
        ("tree_line_disabled", |c| c.tree_line_disabled),
        ("list_alternate_row_disabled", |c| {
            c.list_alternate_row_disabled
        }),
        ("list_selected_disabled_hover", |c| {
            c.list_selected_disabled_hover
        }),
        ("list_grid_disabled", |c| c.list_grid_disabled),
        ("refused_day_hover", |c| c.refused_day_hover),
        ("scrollbar_thumb_disabled", |c| c.scrollbar_thumb_disabled),
        ("scrollbar_thumb_disabled_bar_hover", |c| {
            c.scrollbar_thumb_disabled_bar_hover
        }),
        ("tab_disabled", |c| c.tab_disabled),
        ("group_box_disabled", |c| c.group_box_disabled),
        ("button_disabled_default", |c| c.button_disabled_default),
        ("button_disabled_default_frame", |c| {
            c.button_disabled_default_frame
        }),
        ("button_disabled_checked", |c| c.button_disabled_checked),
        ("button_decoration_hover_disabled", |c| {
            c.button_decoration_hover_disabled
        }),
        ("window_decoration_hover_disabled", |c| {
            c.window_decoration_hover_disabled
        }),
        ("decoration_hover_disabled", |c| c.decoration_hover_disabled),
        ("placeholder_disabled", |c| c.placeholder_disabled),
        ("progress_fill_disabled", |c| c.progress_fill_disabled),
        ("progress_disabled_frame", |c| c.progress_disabled_frame),
        ("flat_default_disabled", |c| c.flat_default_disabled),
        ("flat_checked_disabled", |c| c.flat_checked_disabled),
        ("list_header_rest_disabled_line", |c| {
            c.list_header_rest_disabled_line
        }),
        ("tag_disabled_checked", |c| c.tag_disabled_checked),
        ("tag_disabled_checked_frame", |c| {
            c.tag_disabled_checked_frame
        }),
        ("card_border_disabled", |c| c.card_border_disabled),
        ("card_shade_disabled", |c| c.card_shade_disabled),
        ("segment_disabled_selected", |c| c.segment_disabled_selected),
        ("segment_disabled_frame", |c| c.segment_disabled_frame),
        ("segment_disabled_selected_frame", |c| {
            c.segment_disabled_selected_frame
        }),
        ("segment_disabled_foreground", |c| {
            c.segment_disabled_foreground
        }),
        ("sidebar_hover", |c| c.sidebar_hover),
        ("sidebar_hover_frame", |c| c.sidebar_hover_frame),
        ("card_shade", |c| c.card_shade),
        ("checkbox_pressed", |c| c.checkbox_pressed),
        ("checkbox_checked_pressed", |c| c.checkbox_checked_pressed),
        ("checkbox_checked_inactive", |c| c.checkbox_checked_inactive),
        ("checkbox_checked_pressed_inactive", |c| {
            c.checkbox_checked_pressed_inactive
        }),
        ("list_selected_unfocused_hover", |c| {
            c.list_selected_unfocused_hover
        }),
        ("list_row_unfocused_hover", |c| c.list_row_unfocused_hover),
        ("list_row_unfocused_hover_frame", |c| {
            c.list_row_unfocused_hover_frame
        }),
        ("list_row_disabled_hover", |c| c.list_row_disabled_hover),
        ("list_row_disabled_hover_frame", |c| {
            c.list_row_disabled_hover_frame
        }),
        ("window_alternate", |c| c.window_alternate),
        ("button_decoration_hover", |c| c.button_decoration_hover),
        ("window_decoration_focus", |c| c.window_decoration_focus),
        ("window_decoration_hover", |c| c.window_decoration_hover),
        ("header_foreground", |c| c.header_foreground),
    ];
    let kept: Vec<&str> = fields
        .iter()
        .filter(|(_, field)| field(&c) == field(&LIGHT))
        .map(|(name, _)| *name)
        .collect();
    assert_eq!(kept, Vec::<&str>::new());
    // Each by its function on the scheme: one of each kind.
    let fx = unlike_breeze().kde_effects.and_then(|e| e.disabled);
    assert_eq!(fx, Some(c.disabled_effects));
    assert_eq!(c.window_border, mix(hex(0xf0e0d0), hex(0x204060), 0.3));
    assert_eq!(
        c.disabled_text,
        disabled(
            hex(0x204060),
            hex(0xf0e0d0),
            KdeRoleKind::Foreground,
            &c.disabled_effects
        )
    );
    assert_eq!(c.tab_background, darker(hex(0xf0e0d0), TAB_DARKER));
    assert_eq!(
        c.checkbox_pressed,
        darker(hex(0xe8e0f0), CHECK_PRESSED_DARKER)
    );
    // KDE's own computation of the same scheme (KColorUtils and KColorScheme's effects on
    // QColor's 16 bits, the decoration's outline as breezedecoration.cpp mixes it), one colour
    // of each kind of derivation.
    for (name, got, want) in [
        ("window_border", c.window_border, 0xb2b0ae),
        ("title_bar_frame", c.title_bar_frame, 0x959ba2),
        (
            "title_bar_inactive_frame",
            c.title_bar_inactive_frame,
            0xabac96,
        ),
        ("disabled_text", c.disabled_text, 0x000000),
        (
            "button_disabled_background",
            c.button_disabled_background,
            0xcec2da,
        ),
        ("disabled_frame", c.disabled_frame, 0x998875),
        ("arrow_disabled", c.arrow_disabled, 0x211d19),
        ("switch_disabled_off", c.switch_disabled_off, 0xb9aec4),
    ] {
        assert_eq!(got, hex(want), "{name}");
    }
    // kde-more.md K165: the pressed checked fill as Qt paints it, `QColor::darker(110)` of the
    // Button set in 16 bits, then the Selection set's background at 0.3 by QPainter's integer
    // source-over (the arithmetic of kde-measure/pressed-checks/recompute_pressed.py, which gives
    // the measured #b2d4e6 / #2c5065 on Breeze's colours).
    assert_eq!(c.checkbox_checked_pressed, hex(0xa6beb5));
    // A background window under the Inactive effects of
    // `a_background_window_takes_the_inactive_effects`: the unfocused selection is the Window
    // set tinted by the Selection background, then taken through the effects, and the Disabled
    // group is the scheme's as read.
    let mut background = c;
    lay_inactive_effects_over(&mut background, &INACTIVE_EFFECTS, false, None);
    for (name, got, want) in [
        (
            "selection_unfocused_background",
            background.selection_unfocused_background,
            0xbce6c4,
        ),
        (
            "selection_unfocused_foreground",
            background.selection_unfocused_foreground,
            0x667f88,
        ),
        (
            "button_disabled_background",
            background.button_disabled_background,
            0xcec2da,
        ),
        ("title_bar_frame", background.title_bar_frame, 0x959ba2),
    ] {
        assert_eq!(got, hex(want), "background window: {name}");
    }
}

/// kde.md B16: the window's outline mixes the title bar with the View set's text, not the title
/// bar's own: a dark header over a light view takes the view's dark text (breezedecoration.cpp
/// `Decoration::recalculateBorders` at breeze v6.8.4; KColorUtils' mix at the default frame
/// contrast 0.2).
#[test]
fn the_window_outline_mixes_the_title_bar_with_the_view_s_text() {
    let mut c = LIGHT;
    lay_system_over(
        &mut c,
        &OsColors {
            surfaces: Some(OsSurfaceOverrides {
                view: set(0xffffff, 0x232629, None),
                title_bar: set(0x2a2e32, 0xfcfcfc, None),
                title_bar_inactive: set(0x2a2e32, 0xfcfcfc, None),
                ..OsSurfaceOverrides::default()
            }),
            ..OsColors::default()
        },
    );
    assert_eq!(c.title_bar_frame, hex(0x292c30));
    assert_eq!(c.title_bar_inactive_frame, hex(0x292c30));
}

/// kde.md R1: KWin takes `[WM]`'s legacy title bar colours through no inactive effect, the Header
/// and the Window set's through them (kwin decorationpalette.cpp `DecorationPalette::color`).
#[test]
fn the_legacy_title_bar_takes_no_inactive_effect() {
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    let [mut legacy, mut header] = [c, c];
    lay_inactive_effects_over(&mut legacy, &INACTIVE_EFFECTS, true, None);
    lay_inactive_effects_over(&mut header, &INACTIVE_EFFECTS, false, None);
    assert_eq!(
        legacy.title_bar_inactive_background,
        c.title_bar_inactive_background
    );
    assert_eq!(
        legacy.title_bar_inactive_foreground,
        c.title_bar_inactive_foreground
    );
    assert_ne!(
        header.title_bar_inactive_background,
        c.title_bar_inactive_background
    );
    assert_eq!(legacy.window_background, header.window_background);
}

/// A palette's border passes through a background window's effects as a decoration of the Window
/// set, against the palette's window colour, and is not derived again from the dimmed window
/// colours: the five lines it states are that one colour (S §3.2).
#[test]
fn a_palette_s_border_passes_through_a_background_window_s_effects() {
    let resolve = |window_active: bool| {
        let mut os = unlike_breeze();
        os.kde_effects = os.kde_effects.map(|e| {
            KdeColorEffects::new(Some(INACTIVE_EFFECTS), e.disabled, e.change_selection_color)
        });
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
                scheme: Some(Scheme::Light),
                ..SystemOverrides::default()
            })
            .with_palette(distinct_palette())
            .resolve(&ThemeContext::light().with_window_active(window_active))
    };
    let p = distinct_palette();
    assert_eq!(resolve(true).colors.window.border, Some(p.border));
    let effected = eight_bit(kde_effects(
        rgba(p.border),
        rgba(p.window_bg),
        KdeGroup::Inactive,
        KdeRoleKind::Decoration,
        &INACTIVE_EFFECTS,
    ));
    assert_ne!(effected, p.border);
    assert_eq!(resolve(false).colors.window.border, Some(effected));

    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    lay_layer_3_over(&mut c, Some(&p), None);
    lay_inactive_effects_over(&mut c, &INACTIVE_EFFECTS, false, Some(p.border));
    for (name, line) in [
        ("window_border", c.window_border),
        ("tab_frame", c.tab_frame),
        ("tooltip_frame", c.tooltip_frame),
        ("title_bar_frame", c.title_bar_frame),
        ("title_bar_inactive_frame", c.title_bar_inactive_frame),
    ] {
        assert_eq!(line, effected, "{name}");
    }
}

/// The legacy title bar takes no inactive effect under a palette either: its frames keep the
/// palette's border as laid, while the window's other lines take it through the effects (S §3.2;
/// kwin decorationpalette.cpp `DecorationPalette::color`).
#[test]
fn the_legacy_title_bar_s_frames_take_no_inactive_effect_under_a_palette() {
    let p = distinct_palette();
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    lay_layer_3_over(&mut c, Some(&p), None);
    let laid = c;
    lay_inactive_effects_over(&mut c, &INACTIVE_EFFECTS, true, Some(p.border));
    assert_eq!(c.title_bar_frame, laid.title_bar_frame);
    assert_eq!(c.title_bar_inactive_frame, laid.title_bar_inactive_frame);
    assert_eq!(laid.title_bar_frame, p.border);
    assert_eq!(laid.title_bar_inactive_frame, p.border);
    let effected = eight_bit(kde_effects(
        rgba(p.border),
        rgba(p.window_bg),
        KdeGroup::Inactive,
        KdeRoleKind::Decoration,
        &INACTIVE_EFFECTS,
    ));
    assert_ne!(effected, p.border);
    assert_eq!(c.window_border, effected);
}

/// kde-more.md K37 (measured): a disabled partial or checked box is filled #eceded / #24272b,
/// the Disabled Highlight at 0.3 painted on the Disabled Button through Qt's 8-bit premultiplied
/// raster, which the float blend misses by one step in dark (#25272b).
#[test]
fn a_disabled_partial_box_is_filled_as_qt_paints_it() {
    for (theme, want) in both_schemes().iter().zip([0xeceded, 0x24272b]) {
        for state in [WidgetState::INDETERMINATE, WidgetState::CHECKED] {
            assert_eq!(
                theme.checkbox.indicator(WidgetState::DISABLED | state).fill,
                Paint::Solid(hex(want)),
                "{:?} {state:?}",
                theme.context.scheme
            );
        }
    }
}

/// A checked box under a scheme unlike Breeze's: Button #e8e0f0 under Highlight #40a060 at 0.3,
/// painted as Qt's raster paints it (alpha 19661 of 65535, 77 in 8 bits; the Highlight
/// premultiplied in 16 bits, then each channel to 8 bits and the Button's times 178 / 255):
/// #b5ccc5, where the float blend gives #b5cdc5.
#[test]
fn a_derived_checked_box_is_filled_as_qt_paints_it() {
    let theme = light_with(unlike_breeze_system());
    assert_eq!(
        theme.checkbox.indicator(WidgetState::CHECKED).fill,
        Paint::Solid(hex(0xb5ccc5))
    );
}

/// kde-more.md K166 (measured): under a scheme whose Highlight #40a060, View DecorationFocus
/// #c03080 and DecorationHover #30a0a0 differ, a check box's and a radio button's frame is at rest
/// and focused without the pointer separatorColor unchecked and the Highlight checked or partial;
/// hovered or pressed, in any check state, DecorationFocus, never DecorationHover. Pressed, an
/// unchecked one is filled Button `darker(110)` (breezehelper.cpp `renderCheckBox`,
/// `renderRadioButton`, `renderCheckBoxBackground`, `renderRadioButtonBackground` at breeze
/// v6.8.4).
#[test]
fn a_derived_indicator_s_frame_follows_its_state_s_role() {
    let theme = light_with(unlike_breeze_system());
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    let (highlight, focus, hover) = (hex(0x40a060), hex(0xc03080), hex(0x30a0a0));
    let separator = c.checkbox_frame;
    assert_eq!(separator, mix(hex(0xf0e0d0), hex(0x204060), 0.3));
    for role in [highlight, focus, hover] {
        assert_ne!(separator, role);
    }
    // A key press (`PRESSED` without `HOVER`) keeps the resting line (kde-more.md K166, c7-open
    // Q10).
    let rest = [
        WidgetState::NONE,
        WidgetState::FOCUSED,
        WidgetState::FOCUS_VISIBLE,
        WidgetState::PRESSED,
        WidgetState::PRESSED | WidgetState::FOCUS_VISIBLE,
    ];
    let under_pointer = [
        WidgetState::HOVER,
        WidgetState::HOVER | WidgetState::FOCUS_VISIBLE,
        WidgetState::PRESSED | WidgetState::HOVER,
        WidgetState::PRESSED | WidgetState::HOVER | WidgetState::FOCUS_VISIBLE,
    ];
    for (name, on) in [
        (
            "checkbox",
            &[WidgetState::CHECKED, WidgetState::INDETERMINATE][..],
        ),
        ("radio", &[WidgetState::CHECKED][..]),
    ] {
        let indicator = |state: WidgetState| match name {
            "radio" => theme.radio.indicator(state),
            _ => theme.checkbox.indicator(state),
        };
        for check in [WidgetState::NONE].iter().chain(on) {
            let at_rest = if check.is_empty() {
                separator
            } else {
                highlight
            };
            for state in rest {
                let style = indicator(state | *check);
                assert_eq!(
                    outline_color(&style.stroke),
                    Some(at_rest),
                    "{name} {check:?} {state:?}"
                );
            }
            for state in under_pointer {
                let style = indicator(state | *check);
                assert_eq!(
                    outline_color(&style.stroke),
                    Some(focus),
                    "{name} {check:?} {state:?}"
                );
            }
        }
        assert_eq!(
            indicator(WidgetState::PRESSED).fill,
            Paint::Solid(c.checkbox_pressed),
            "{name}"
        );
    }
}

/// kde-more.md K317 (measured 2026-12-23, light and dark, scale 1), light / dark, each
/// exactly. In a background window the unchecked box and radio button are as in an
/// active window, and under the pointer a checked or partly checked one's line is
/// DecorationFocus, #3daee9. Disabled, active or not, under the pointer or not: unchecked filled
/// #f0f0f0 / #272a2e in a line #d6d7d9 / #2d3033, the radio button's ring the box's line (P20-b,
/// K379: a pixel the ring covers wholly, at scales 2 and 3, reads #d6d7d9 / #2d3033
/// disabled and #c6c8c9 / #4c4e51 at rest; K317's #d7d8da at scale 1 is the ring's partly covered
/// edge, `out_p20_radio_{light,dark}_x{1,2,3}.txt`); checked
/// and partly checked the Disabled Highlight's line #e3e5e7 / #1f2124 and fill #eceded / #24272b,
/// the mark Disabled Text, #aaabac / #606263. Checked or partly checked in a background window,
/// the Inactive Highlight's line #c2e0f5 / #1b4155 and its fill at 0.3 over Button #eaf3f9 /
/// #25333c, the fill under the pointer too (`out_a2a6_a5_{light,dark}_x1_m39_m41.txt`).
#[test]
fn an_indicator_in_a_background_window_and_disabled_is_as_measured() {
    let both = |active: bool| {
        [ThemeContext::light(), ThemeContext::dark()]
            .map(|ctx| Theme::preset(Preset::KdeBreeze).resolve(&ctx.with_window_active(active)))
    };
    let (active, inactive) = (both(true), both(false));
    let checks = [
        ("checkbox", WidgetState::CHECKED),
        ("checkbox", WidgetState::INDETERMINATE),
        ("radio", WidgetState::CHECKED),
    ];
    let indicator = |theme: &ResolvedTheme, name: &str, state: WidgetState| match name {
        "radio" => theme.radio.indicator(state),
        _ => theme.checkbox.indicator(state),
    };
    let mut misses = Vec::new();
    let mut check = |what: String, got: Option<Color>, want: u32| {
        if got != Some(hex(want)) {
            misses.push(format!(
                "{what}: {:?}, measured {want:06x}",
                got.map(Color::to_srgb8)
            ));
        }
    };
    let schemes = [
        (
            [0xf0f0f0, 0xd6d7d9],
            [0xe3e5e7, 0xeceded, 0xaaabac],
            [0xc2e0f5, 0xeaf3f9],
        ),
        (
            [0x272a2e, 0x2d3033],
            [0x1f2124, 0x24272b, 0x606263],
            [0x1b4155, 0x25333c],
        ),
    ];
    for (i, (unchecked, [d_line, d_fill, mark], [i_line, i_fill])) in
        schemes.into_iter().enumerate()
    {
        let (on, off) = (&active[i], &inactive[i]);
        for (name, checked) in checks {
            let at = |state| format!("{i} {name} {checked:?} {state:?}");
            let hovered = indicator(off, name, checked | WidgetState::HOVER);
            check(
                at("inactive hover"),
                outline_color(&hovered.stroke),
                0x3daee9,
            );
            check(at("inactive hover"), solid(&hovered.fill), i_fill);
            let rest = indicator(off, name, checked);
            check(at("inactive"), outline_color(&rest.stroke), i_line);
            check(at("inactive"), solid(&rest.fill), i_fill);
            for theme in [on, off] {
                for hover in [WidgetState::NONE, WidgetState::HOVER] {
                    let state = WidgetState::DISABLED | hover;
                    let style = indicator(theme, name, checked | state);
                    check(at("disabled"), outline_color(&style.stroke), d_line);
                    check(at("disabled"), solid(&style.fill), d_fill);
                    if name == "checkbox" {
                        let glyph = theme.checkbox.checkmark(checked | state);
                        check(at("disabled mark"), Some(glyph.color), mark);
                    }
                    let style = indicator(theme, name, state);
                    let line = outline_color(&style.stroke);
                    check(at("disabled unchecked"), line, unchecked[1]);
                    check(at("disabled unchecked"), solid(&style.fill), unchecked[0]);
                }
            }
            let plain = |theme: &ResolvedTheme| indicator(theme, name, WidgetState::NONE);
            assert_eq!(plain(on), plain(off), "{i} {name}: unchecked");
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
    // The fill in a background window exactly, from the Inactive Highlight as Qt holds it (16
    // bits): measured at rest, pressed computed by the same rule (not measured).
    for (theme, rest, pressed) in [
        (&inactive[0], 0xeaf3f9, 0xdae3e9),
        (&inactive[1], 0x25333c, 0x223039),
    ] {
        for (name, checked) in checks {
            for (state, want) in [
                (checked, rest),
                (checked | WidgetState::HOVER, rest),
                (checked | WidgetState::PRESSED | WidgetState::HOVER, pressed),
            ] {
                assert_eq!(
                    indicator(theme, name, state).fill,
                    Paint::Solid(hex(want)),
                    "{name} {state:?}"
                );
            }
        }
    }
}

/// kde-more.md K318 (measured 2026-12-23, light and dark, scales 1 and 2): unchecking, the
/// mark is gone in the first frame while the box's fill fades out, settled at 103 to 118 ms. The
/// box's transition, 100 ms in ten steps, runs both ways, checked and not; the mark states no fade
/// of its own (unstated: the theme says nothing of how it comes and goes, so this does not show
/// it gone at once).
#[test]
fn unchecking_drops_the_mark_at_once_and_fades_the_fill() {
    for theme in both_schemes() {
        let box_ = |state| theme.checkbox.indicator(state).transition;
        let want = Some(Transition {
            duration_ms: 100,
            delay_ms: 0,
            timing: Timing::Steps(10),
        });
        for state in [WidgetState::NONE, WidgetState::CHECKED] {
            assert_eq!(box_(state), want, "{state:?}");
        }
        for state in [
            WidgetState::NONE,
            WidgetState::CHECKED,
            WidgetState::INDETERMINATE,
        ] {
            let mark = theme.checkbox.checkmark(state);
            assert_eq!(mark.fades, None, "{state:?}");
            assert!(!mark.stated.contains(IconStated::FADES), "{state:?}");
        }
    }
}

/// A background window's effects change no disabled icon (kde-more.md K222, K224), whose grey is
/// that of the scheme's own window text, Breeze's or another's.
#[test]
fn a_background_window_changes_no_disabled_icon() {
    let with = |mut os: OsColors, window_active: bool| {
        os.kde_effects = Some(KdeColorEffects::new(Some(INACTIVE_EFFECTS), None, false));
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
                scheme: Some(Scheme::Light),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light().with_window_active(window_active))
    };
    let mut other = LIGHT;
    lay_system_over(&mut other, &unlike_breeze());
    assert_ne!(other.window_foreground, LIGHT.window_foreground);
    for (os, text) in [
        (OsColors::default(), LIGHT.window_foreground),
        (unlike_breeze(), other.window_foreground),
    ] {
        let (active, inactive) = (with(os.clone(), true), with(os, false));
        assert_ne!(active.list.container, inactive.list.container, "no effect");
        let state = WidgetState::DISABLED;
        for theme in [active, inactive] {
            for (name, icon) in [
                ("button", theme.button.icon(state)),
                ("menu", theme.menu.icon(state)),
                ("list", theme.list.item_icon(state)),
                ("sidebar", theme.sidebar.item_icon(state)),
            ] {
                assert_eq!(icon.color, gray(text), "{name}");
            }
        }
    }
}

/// The `[ColorEffects:Inactive]` of the background-window tests: Shade 0.1, Desaturate 0.5,
/// Fade 0.2.
const INACTIVE_EFFECTS: KdeStateEffects = KdeStateEffects {
    enabled: true,
    intensity: KdeIntensityEffect::Shade,
    intensity_amount: 0.1,
    color: KdeColorEffect::Desaturate,
    color_amount: 0.5,
    color_color: srgb8(0x7070_70ff),
    contrast: KdeContrastEffect::Fade,
    contrast_amount: 0.2,
};

/// kde.md R3: the disabled text role is the Disabled group's WindowText, from the system's
/// colours and its `[ColorEffects:Disabled]`.
#[test]
fn the_disabled_text_is_the_disabled_window_text() {
    for (theme, c) in both_schemes().iter().zip([LIGHT, DARK]) {
        assert_eq!(theme.colors.disabled_text, c.disabled_text);
    }
    let theme = light_with(unlike_breeze_system());
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    assert_eq!(theme.colors.disabled_text, c.disabled_text);
    assert_ne!(theme.colors.disabled_text, LIGHT.disabled_text);
}

/// kde.md R8: a menu item's icon is the icon theme's small size, 16 where it states none.
#[test]
fn the_menu_icon_is_the_icon_theme_s_small_size() {
    for theme in both_schemes() {
        assert_eq!(theme.menu.icon(WidgetState::NONE).size, MENU_ICON_SIZE);
    }
    let theme = light_with(SystemOverrides {
        scheme: Some(Scheme::Light),
        icon_theme: Some(Arc::from("Papirus")),
        icon_sizes: Some(IconSizes::new(None, Some(22.0), None, None, None)),
        ..SystemOverrides::default()
    });
    assert_eq!(theme.menu.icon(WidgetState::NONE).size, 22.0);
}

/// kde.md R9: where `kwinrc` turns the automatic border size off and names a size with sides,
/// the window's tools area takes the window's fill, active or not, and keeps its line; `None`
/// and `NoSides`, the automatic size, and no key at all keep the tools area. The tool bar and
/// the menu bar paint no fill in every case, so they show the tools area (kde-more.md K950,
/// K971).
#[test]
fn a_window_border_size_hides_the_tools_area() {
    use crate::window::WindowState;
    let with = |auto: Option<bool>, size: Option<&str>, window_active: bool| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                kde_decoration_border_size_auto: auto,
                kde_decoration_border_size: size.map(Arc::from),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light().with_window_active(window_active))
    };
    let fill = |theme: &ResolvedTheme| {
        for bar in [
            theme.toolbar.bar(WidgetState::NONE),
            theme.menu_bar.bar(WidgetState::NONE),
        ] {
            assert_eq!(bar.fill, Paint::None);
            assert!(bar.stated.contains(PartStated::FILL));
        }
        solid(&theme.window.tools_area(WindowState::default()).fill)
    };
    let window = Some(LIGHT.window_background);
    for active in [true, false] {
        for size in [None, Some("Normal"), Some("Large"), Some("Tiny")] {
            let theme = with(Some(false), size, active);
            assert_eq!(fill(&theme), window, "{size:?} {active}");
            let plain = with(None, None, active);
            assert_eq!(
                theme.window.tools_area(WindowState::default()).stroke,
                plain.window.tools_area(WindowState::default()).stroke,
                "{size:?} {active}"
            );
            assert_eq!(
                theme.window.tools_area(WindowState::default()).stroke,
                bottom_line_of(LIGHT.toolbar_border),
                "{size:?} {active}"
            );
        }
        let header = if active {
            LIGHT.toolbar_background
        } else {
            LIGHT.title_bar_inactive_background
        };
        for (auto, size) in [
            (Some(false), Some("None")),
            (Some(false), Some("NoSides")),
            (Some(true), Some("Large")),
            (None, Some("Large")),
            (None, None),
        ] {
            assert_eq!(
                fill(&with(auto, size, active)),
                Some(header),
                "{auto:?} {size:?} {active}"
            );
        }
    }
}

/// kde-breeze resolved from the light Breeze fixture with its `[Colors:Header][Inactive]`
/// BackgroundNormal marked #fac8c8, as probe Q43 marked it (kde-more.md K968, K971), in an active
/// or an inactive window.
#[cfg(all(target_os = "linux", feature = "kde"))]
fn marked_header_inactive(
    window_active: bool,
) -> Result<ResolvedTheme, Box<dyn std::error::Error>> {
    use crate::reader::kde::snapshot_from_kdeglobals;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/BreezeLight.colors");
    let file = std::fs::read_to_string(path)?;
    let breeze = "[Colors:Header][Inactive]\nBackgroundAlternate=227,229,231\nBackgroundNormal=239,240,241\n";
    let marked = "[Colors:Header][Inactive]\nBackgroundAlternate=227,229,231\nBackgroundNormal=250,200,200\n";
    if !file.contains(breeze) {
        return Err("the fixture's Header Inactive group is not Breeze's".into());
    }
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &file.replace(breeze, marked));
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    Ok(Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context.with_window_active(window_active)))
}

/// kde-more.md K971 (probe Q43): a tool bar at a `QMainWindow`'s bottom or left shows the Window
/// colour, #eff0f1 / #202326, active and inactive, with no line and no Header block: the tool bar
/// paints no fill (kde.md B21) and the window's frame fill is that colour in both states; with the
/// Header Inactive colour marked (#fac8c8) the frame's fill does not take the mark (K968, K971).
#[test]
fn a_bottom_or_side_tool_bar_shows_the_window_s_fill_as_k971_read() -> TestResult {
    use crate::window::WindowState;
    for (ctx, window) in [
        (ThemeContext::light(), 0xeff0f1),
        (ThemeContext::dark(), 0x202326),
    ] {
        for active in [true, false] {
            let theme =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(active));
            let at = format!("{:?} {active}", ctx.scheme);
            let tool = theme.toolbar.bar(WidgetState::NONE);
            assert_eq!(tool.fill, Paint::None, "{at}");
            assert!(tool.stated.contains(PartStated::FILL), "{at}");
            assert_eq!(tool.stroke, Stroke::None, "{at}");
            assert_eq!(
                solid(&theme.window.frame(WindowState::default()).fill),
                Some(hex(window)),
                "{at}"
            );
        }
    }
    #[cfg(all(target_os = "linux", feature = "kde"))]
    for active in [true, false] {
        let theme = marked_header_inactive(active)?;
        let frame = solid(&theme.window.frame(WindowState::default()).fill);
        assert_ne!(frame, Some(hex(0xfac8c8)), "{active}");
        assert_eq!(frame, Some(hex(0xeff0f1)), "{active}");
        assert_eq!(theme.toolbar.bar(WidgetState::NONE).fill, Paint::None);
    }
    Ok(())
}

/// kde-more.md K968 (probe Q43): in an inactive window the tools area's block takes the Header
/// set's Inactive background: with it marked (#fac8c8) the block reads the mark, and the tool bar
/// and the menu bar, which paint no fill, show it; the window's fill stays the Window set's
/// (#eff0f1) and the line stays.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_inactive_window_s_tools_area_takes_the_header_set_s_inactive_background() -> TestResult {
    use crate::window::WindowState;

    let theme = marked_header_inactive(false)?;
    let mark = Some(hex(0xfac8c8));
    let area = theme.window.tools_area(WindowState::default());
    assert_eq!(solid(&area.fill), mark, "the block");
    assert_eq!(theme.toolbar.bar(WidgetState::NONE).fill, Paint::None);
    assert_eq!(theme.menu_bar.bar(WidgetState::NONE).fill, Paint::None);
    assert_eq!(
        solid(&theme.window.frame(WindowState::default()).fill),
        Some(hex(0xeff0f1)),
        "the window's fill"
    );
    assert_eq!(area.stroke, bottom_line_of(hex(0xb9bbbd)), "the line");
    Ok(())
}

/// kde-more.md K970 (as corrected 2026-12-25, `cfg-lightmark`): a monochrome window icon's ink is
/// the Header set's ForegroundNormal, #2828fa marked, in an active window, and its Inactive
/// group's, #fafa28 marked, in an inactive one.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_monochrome_window_icon_takes_the_header_set_s_text_colour_as_k970_read() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::CaptionButtonKind;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/BreezeLight.colors");
    let file = std::fs::read_to_string(path)?;
    let mut marked = file.clone();
    for (group, mark) in [
        ("[Colors:Header]\n", "40,40,250"),
        ("[Colors:Header][Inactive]\n", "250,250,40"),
    ] {
        let start = marked.find(group).ok_or("no Header group")?;
        let key = "ForegroundNormal=35,38,41";
        let at = marked
            .get(start..)
            .and_then(|rest| rest.find(key))
            .map(|offset| start + offset)
            .ok_or("no Header ForegroundNormal")?;
        marked.replace_range(at..at + key.len(), &format!("ForegroundNormal={mark}"));
    }
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &marked);
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    for (active, ink) in [(true, 0x2828fa), (false, 0xfafa28)] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(active));
        let icon = theme
            .window
            .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        assert_eq!(icon.color, hex(ink), "{active}");
    }
    Ok(())
}

/// kde-more.md K1143, K1144 (probe Q58, a virtual KWin on K970's marked schemes): under a scheme with no
/// Header group a monochrome window icon's ink is `[WM] activeForeground`, #288cfa marked, in an
/// active window and `inactiveForeground`, #8cfa28 marked, in an inactive one; with no `[WM]`
/// either, the Window set's ForegroundNormal, #8c28fa marked, in both; its size K952's.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_monochrome_window_icon_without_a_header_group_takes_q58_s_colours() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::CaptionButtonKind;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/BreezeLight.colors");
    let mut file = std::fs::read_to_string(path)?;
    for (group, old, new) in [
        (
            "[Colors:Window]\n",
            "\nForegroundNormal=35,38,41\n",
            "\nForegroundNormal=140,40,250\n",
        ),
        (
            "[WM]\n",
            "\nactiveForeground=35,38,41\n",
            "\nactiveForeground=40,140,250\n",
        ),
        (
            "[WM]\n",
            "\ninactiveForeground=112,125,138\n",
            "\ninactiveForeground=140,250,40\n",
        ),
    ] {
        let start = file.find(group).ok_or("no group to mark")?;
        let at = file
            .get(start..)
            .and_then(|rest| rest.find(old))
            .map(|offset| start + offset)
            .ok_or("no line to mark")?;
        file.replace_range(at..at + old.len(), new);
    }
    for (without_wm, inks) in [(false, [0x288cfa, 0x8cfa28]), (true, [0x8c28fa, 0x8c28fa])] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &file);
        for group in ["Colors:Header", "Colors:Header][Inactive"] {
            ini.remove_section(group).ok_or("no Header group")?;
        }
        if without_wm {
            ini.remove_section("WM").ok_or("no [WM] group")?;
        }
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for (active, ink) in [(true, inks[0]), (false, inks[1])] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let icon = theme
                .window
                .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
            assert!(
                icon.stated.contains(IconStated::COLOR),
                "{without_wm} {active}"
            );
            assert_eq!(icon.color, hex(ink), "{without_wm} {active}");
            assert!(
                icon.stated.contains(IconStated::SIZE),
                "{without_wm} {active}"
            );
            assert_eq!(icon.size, WINDOW_ICON_BOX, "{without_wm} {active}");
        }
    }
    Ok(())
}

/// kde.md D39: the switch's hovered and focused lines are the Button set's DecorationHover, not
/// the View set's.
#[test]
fn the_switch_follows_the_button_set_s_hover_colour() {
    let hover = hex(0xa04020);
    let theme = light_with(system_with(|os| {
        os.kde_decoration_hover = Some(hex(0x30a0a0));
        os.kde_button_decoration_hover = Some(hover);
    }));
    for state in [WidgetState::HOVER, WidgetState::FOCUS_VISIBLE] {
        assert_eq!(
            outline_color(&theme.switch.track(state).stroke),
            Some(hover),
            "{state:?}"
        );
        assert_eq!(
            outline_color(&theme.switch.thumb(state).stroke),
            Some(hover),
            "{state:?}"
        );
    }
}

/// kde-more.md K24, K122: the segment's highlighted line is the Window set's DecorationFocus and
/// the tag's hovered line its DecorationHover, not the View set's.
#[test]
fn the_segment_and_the_tag_follow_the_window_set_s_decorations() {
    let theme = light_with(unlike_breeze_system());
    assert_eq!(
        outline_color(&theme.segmented_control.segment(WidgetState::HOVER).stroke),
        Some(hex(0x8030c0))
    );
    assert_eq!(
        outline_color(&theme.tag.container(WidgetState::HOVER).stroke),
        Some(hex(0x20a050))
    );
}

/// The widgets N10 added follow the user's scheme: the group box, the message, the tag, the
/// badge and the breadcrumb each move with the Window, View and Highlight colours.
#[test]
fn the_message_tag_badge_group_box_and_breadcrumb_follow_the_scheme() {
    let [plain, _] = both_schemes();
    let theme = light_with(unlike_breeze_system());
    let error = StatusQuery::from(StatusKind::Error);
    for (name, got, want) in [
        (
            "group_box",
            theme.group_box.container(WidgetState::NONE),
            plain.group_box.container(WidgetState::NONE),
        ),
        (
            "message",
            theme.message.container(error),
            plain.message.container(error),
        ),
        (
            "tag",
            theme.tag.container(WidgetState::CHECKED),
            plain.tag.container(WidgetState::CHECKED),
        ),
        (
            "badge",
            theme.badge.container(error),
            plain.badge.container(error),
        ),
        (
            "breadcrumb",
            theme.breadcrumb.container(WidgetState::NONE),
            plain.breadcrumb.container(WidgetState::NONE),
        ),
    ] {
        assert_ne!(got.fill, want.fill, "{name}");
    }
    assert_ne!(
        theme.badge.label(error).color,
        plain.badge.label(error).color
    );
    assert_ne!(
        theme.message.label(error).color,
        plain.message.label(error).color
    );
}

/// S §3.2, a background window: with the system's `[ColorEffects:Inactive]` on, an inactive
/// window's settings are KColorScheme's Inactive group's and every colour is derived again from
/// them; an active window, and Breeze's own group (`Enable=false`), change nothing.
#[test]
fn a_background_window_takes_the_inactive_effects() {
    let effects = KdeStateEffects::new(
        true,
        KdeIntensityEffect::Shade,
        0.1,
        KdeColorEffect::Desaturate,
        0.5,
        hex(0x707070),
        KdeContrastEffect::Fade,
        0.2,
    );
    let with = |effects: KdeStateEffects, window_active: bool| {
        let mut os = unlike_breeze();
        os.kde_effects = os
            .kde_effects
            .map(|e| KdeColorEffects::new(Some(effects), e.disabled, e.change_selection_color));
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                color_schemes: vec![((Scheme::Light, Contrast::Normal), os)],
                scheme: Some(Scheme::Light),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light().with_window_active(window_active))
    };
    let plain_active = light_with(unlike_breeze_system());
    let plain_inactive = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(unlike_breeze_system())
        .resolve(&ThemeContext::light().with_window_active(false));
    assert!(with(effects, true) == plain_active);
    let off = KdeStateEffects {
        enabled: false,
        ..effects
    };
    assert!(with(off, false) == plain_inactive);

    let inactive = with(effects, false);
    let mut c = LIGHT;
    lay_system_over(&mut c, &unlike_breeze());
    let window = c.window_background;
    let effected = |own: Color, kind| {
        eight_bit(kde_effects(
            rgba(own),
            rgba(window),
            KdeGroup::Inactive,
            kind,
            &effects,
        ))
    };
    let window_bg = effected(window, KdeRoleKind::Background);
    let window_fg = effected(c.window_foreground, KdeRoleKind::Foreground);
    assert_ne!(window_bg, window);
    assert_eq!(inactive.colors.window.background, Some(window_bg));
    assert_eq!(inactive.colors.window.foreground, Some(window_fg));
    assert_eq!(
        inactive.colors.window.border,
        Some(mix(window_bg, window_fg, c.frame_contrast))
    );
    let title = c.title_bar_inactive_background;
    assert_eq!(
        solid(
            &inactive
                .window
                .title_bar(crate::window::WindowState::default())
                .fill
        ),
        Some(eight_bit(kde_effects(
            rgba(title),
            rgba(title),
            KdeGroup::Inactive,
            KdeRoleKind::Background,
            &effects,
        )))
    );
    // Every other set too, each against its own background: View, Button, Selection,
    // Tooltip, Header, the View set's decoration and the Window set's status text.
    let set_effected = |own: Color, set_bg: Color, kind| {
        eight_bit(kde_effects(
            rgba(own),
            rgba(set_bg),
            KdeGroup::Inactive,
            kind,
            &effects,
        ))
    };
    let (bg, fg, deco) = (
        KdeRoleKind::Background,
        KdeRoleKind::Foreground,
        KdeRoleKind::Decoration,
    );
    let mut laid = c;
    lay_inactive_effects_over(&mut laid, &effects, false, None);
    for (name, got, own, set_bg, kind) in [
        (
            "view",
            laid.view_background,
            c.view_background,
            c.view_background,
            bg,
        ),
        (
            "view text",
            laid.view_foreground,
            c.view_foreground,
            c.view_background,
            fg,
        ),
        ("link", laid.link, c.link, c.view_background, fg),
        ("error", laid.error, c.error, window, fg),
        ("focus", laid.accent, c.accent, c.view_background, deco),
        (
            "button",
            laid.button_background,
            c.button_background,
            c.button_background,
            bg,
        ),
        (
            "button text",
            laid.button_foreground,
            c.button_foreground,
            c.button_background,
            fg,
        ),
        (
            "selection",
            laid.selection_background,
            c.selection_background,
            c.selection_background,
            bg,
        ),
        (
            "tooltip",
            laid.tooltip_background,
            c.tooltip_background,
            c.tooltip_background,
            bg,
        ),
        (
            "header",
            laid.toolbar_background,
            c.toolbar_background,
            c.toolbar_background,
            bg,
        ),
        (
            "header text",
            laid.header_foreground,
            c.header_foreground,
            c.toolbar_background,
            fg,
        ),
    ] {
        assert_eq!(got, set_effected(own, set_bg, kind), "{name}");
        assert_ne!(got, own, "{name}");
    }
    assert_eq!(inactive.colors.view.background, Some(laid.view_background));
    assert_eq!(
        inactive.colors.tooltip.background,
        Some(laid.tooltip_background)
    );
}

/// kde-more.md K59, K60, K62, K189: a menu, a tool tip and a combo box's list leave in KWin's 600
/// ms ease-out quart, the popover in Qt Quick's 200 ms ease-in-out quad and the dialog its
/// entrance backwards in Kirigami's; K68: the spinner fades in 100 ms ease-out cubic. Each scaled
/// by the animation speed and 0 without motion, as the entrances.
#[test]
fn panels_leave_and_the_spinner_fades_in_kde_s_times() {
    let curve = |duration_ms: u32, timing| {
        Some(Transition {
            duration_ms,
            delay_ms: 0,
            timing,
        })
    };
    let out_cubic = Timing::CubicBezier(1.0 / 3.0, 1.0, 2.0 / 3.0, 1.0);
    for (motion, scale, factor) in [
        (MotionPreference::Full, None, 1.0),
        (MotionPreference::Full, Some(0.5), 0.5),
        (MotionPreference::None, None, 0.0),
    ] {
        let theme = under_motion(motion, scale);
        let ms = |base: f32| (base * factor) as u32;
        let quart = curve(ms(600.0), Timing::QuartOut);
        assert_eq!(theme.menu.exit_transition, quart, "{motion:?}");
        assert_eq!(theme.tooltip.exit_transition, quart, "{motion:?}");
        assert_eq!(theme.combo_box.list_exit_transition, quart, "{motion:?}");
        let quad = curve(ms(200.0), Timing::QuadInOut);
        assert_eq!(theme.popover.exit_transition, quad, "{motion:?}");
        assert_eq!(theme.dialog.exit_transition, quad, "{motion:?}");
        assert_eq!(
            theme.dialog.exit_transition,
            theme.dialog.entrance_transition
        );
        assert_eq!(
            theme.spinner.fade,
            curve(ms(100.0), out_cubic),
            "{motion:?}"
        );
        // The turn does not follow the speed (K68).
        assert_eq!(theme.spinner.period_ms, Some(SPINNER_PERIOD_MS));
    }
}

/// kde-more.md K136, K189: Kirigami's dialog is as wide as its widest area and stays 8 from the
/// window's edges (`absoluteMaximumWidth`, `absoluteMaximumHeight`).
#[test]
fn the_dialog_follows_its_content_and_keeps_8_from_the_window_s_edge() {
    for theme in both_schemes() {
        assert_eq!(theme.dialog.window_margin, Some(8.0));
        assert_eq!(theme.dialog.width_from_content, Some(true));
    }
}

/// kde-more.md K133, K187 (measured, `kde-measure/design-run-6/` m2): `KDatePicker`'s month view:
/// the days of rest #800000 in both schemes, none under high contrast; the month and the year 11
/// pt at the default 10 pt, 15 px, laid at their text line 21 in the window's text; rows of 24,
/// cells 2 wider than the widest weekday name, the chosen day's fill 1 inside the cell's top, 2
/// inside its bottom and its left and 3 inside its right, its size made whole (K242, K265,
/// measured). A UI font of 13.5 pt gives a title of 15 pt (the whole points
/// + 1) and rows of round(ascent + descent + 6).
#[test]
fn the_calendar_is_kdatepicker_s() -> TestResult {
    let dark_red = Color::new(128.0 / 255.0, 0.0, 0.0, 1.0);
    for theme in both_schemes() {
        let calendar = &theme.calendar;
        assert!(calendar.is_native());
        assert_eq!(calendar.holiday, Some(dark_red));
        assert_eq!(calendar.title.size_px, 15.0);
        assert_eq!(calendar.title.defined_size, Some(FontSize::Pt(11.0)));
        assert_eq!(calendar.title.line_height, 21.0);
        assert_eq!(calendar.title.weight, theme.typography.body.weight);
        assert_eq!(
            Some(calendar.title.color),
            theme.colors.window.foreground,
            "the window's text"
        );
        assert_eq!(
            calendar.title.centre_baseline,
            Some(centre_baseline_px(&face(&FONT_FACE), 15.0))
        );
        assert_eq!(calendar.cell_min_height, Some(24.0));
        assert_eq!(calendar.cell_extra_width, Some(2.0));
        assert_eq!(
            calendar.highlight_margin,
            Some(Edges::new(1.0, 3.0, 2.0, 2.0))
        );
    }
    for contrast in [Contrast::Increased, Contrast::High] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .resolve(&ThemeContext::light().with_contrast(contrast));
        assert_eq!(theme.calendar.holiday, None, "{contrast:?}");
        // An application's own colours keep a day of rest's, the palette's red, an accent alone
        // does not (design run 15, Q5).
        let p = distinct_palette();
        let own = Theme::preset(Preset::KdeBreeze)
            .with_palette(p.clone())
            .resolve(&ThemeContext::light().with_contrast(contrast));
        assert_eq!(own.calendar.holiday, Some(p.error), "{contrast:?}");
        let accent = Theme::preset(Preset::KdeBreeze)
            .with_accent(hex(0x00e9_6432))
            .resolve(&ThemeContext::light().with_contrast(contrast));
        assert_eq!(accent.calendar.holiday, None, "{contrast:?}");
    }
    let theme = light_with(SystemOverrides {
        ui_font: Some(OsFont::new(
            Some(Arc::from(FONT_FAMILY)),
            Some(FontSize::Pt(13.5)),
            None,
            None,
            None,
        )),
        ..SystemOverrides::default()
    });
    let calendar = &theme.calendar;
    assert_eq!(calendar.title.defined_size, Some(FontSize::Pt(15.0)));
    assert_eq!(calendar.title.size_px, 20.0);
    // 18 px: ascent 19.234375, descent 5.265625 (K173's rule), + 6 = 30.5, rounded half up.
    assert_eq!(calendar.cell_min_height, Some(31.0));
    Ok(())
}

/// The year's entry is a bare field on the Base in a raised frame of 4 (kde-more.md K241,
/// measured): the palette's Light, Mid and Dark, derived again in another scheme; at Noto Sans 10
/// pt, 17 advances of 7 wide and the font height 18 high, the popup is 131 x 28.
#[test]
fn the_calendar_s_year_entry_is_a_raised_box() -> TestResult {
    const X_ADVANCE: f32 = 7.0;
    for (theme, [light, mid, dark]) in both_schemes().iter().zip([
        [0xffffff, 0xc4c8cc, 0x888e93],
        [0x393e43, 0x1c1f21, 0x131516],
    ]) {
        let calendar = &theme.calendar;
        let bevel = calendar.year_bevel.ok_or("no raised frame")?;
        assert_eq!(
            bevel,
            BevelFrame::new(hex(light), hex(mid), hex(dark), 1.0, 2.0)
        );
        assert_eq!(bevel.width(), 4.0);
        let popup = &calendar.year_popup;
        assert_eq!(
            popup.fill,
            theme.input.field(WidgetState::NONE).fill,
            "the view's background"
        );
        assert_eq!(popup.stroke, Stroke::None);
        assert_eq!(popup.corners, Corners::NONE);
        assert_eq!(popup.shadows, None);
        assert_eq!(popup.padding, Edges::new(5.0, 6.0, 5.0, 6.0));
        let chars = calendar.year_field_chars.ok_or("no width")?;
        let field = theme.input.text(WidgetState::NONE).line_height;
        assert_eq!(
            [
                chars * X_ADVANCE + popup.padding.left + popup.padding.right,
                field + popup.padding.top + popup.padding.bottom,
            ],
            [131.0, 28.0]
        );
    }
    let [breeze, _] = both_schemes();
    // Dark enough that its Light is not white, as a light window's is.
    let other = light_with(unlike_breeze_with(hex(0x405060), hex(0xf0e0d0)));
    let shades =
        |theme: &ResolvedTheme| theme.calendar.year_bevel.map(|b| [b.light, b.mid, b.dark]);
    let (Some(breeze), Some(shades)) = (shades(&breeze), shades(&other)) else {
        return Err("no raised frame".into());
    };
    for (breeze, other) in breeze.iter().zip(shades) {
        assert_ne!(*breeze, other);
    }
    assert_eq!(other.list.grid_color, shades[1]);
    Ok(())
}

/// A day outside the date range stands on the Disabled Base, lighter under
/// the pointer, with the measured colours in Breeze's schemes and derived in
/// another (kde-more.md K236, measured).
#[test]
fn a_refused_day_stands_on_the_disabled_base() {
    for (theme, [rest, hovered]) in both_schemes()
        .iter()
        .zip([[0xf3f3f3, 0xffffff], [0x131517, 0x151719]])
    {
        assert_eq!(theme.calendar.refused_day_fill, Some(hex(rest)));
        assert_eq!(theme.calendar.refused_day_hover_fill, Some(hex(hovered)));
    }
    let theme = light_with(unlike_breeze_system());
    let base = theme.calendar.refused_day_fill;
    assert_ne!(base, Some(hex(0xf3f3f3)));
    assert_eq!(
        base,
        solid(&theme.list.container(WidgetState::DISABLED).fill)
    );
    assert_ne!(theme.calendar.refused_day_hover_fill, base);
}

/// The tool bar's separator is a line of 1 in a room of 8, in the Header
/// set's separator colour, the Disabled group's in a disabled bar, derived in
/// another scheme (kde-more.md K239, measured).
#[test]
fn a_tool_bar_s_separator_is_the_header_set_s_line() {
    for (theme, [rest, disabled]) in both_schemes()
        .iter()
        .zip([[0xb9bbbd, 0xc7c9cc], [0x535659, 0x35383b]])
    {
        let line = theme.toolbar.separator(WidgetState::NONE);
        assert_eq!(solid(&line.fill), Some(hex(rest)));
        assert_eq!(line.min_size, [Some(1.0), None]);
        assert_eq!(line.margin.left + 1.0 + line.margin.right, 8.0);
        assert_eq!((line.margin.top, line.margin.bottom), (0.0, 0.0));
        let line = theme.toolbar.separator(WidgetState::DISABLED);
        assert_eq!(solid(&line.fill), Some(hex(disabled)));
    }
    let theme = light_with(unlike_breeze_system());
    let line = |state| solid(&theme.toolbar.separator(state).fill);
    assert_ne!(line(WidgetState::NONE), Some(hex(0xb9bbbd)));
    assert_ne!(line(WidgetState::DISABLED), Some(hex(0xc7c9cc)));
    assert_ne!(line(WidgetState::DISABLED), line(WidgetState::NONE));
}

/// The text beside a progress bar is the body text in the view's colour, the
/// Disabled group's in a disabled bar, 4 from the groove and 2 from the
/// bar's edge (kde-more.md K237, measured).
#[test]
fn a_progress_bar_s_value_is_body_text_beside_the_groove() {
    for (theme, [text, disabled]) in both_schemes()
        .iter()
        .zip([[0x232629, 0xaaabac], [0xfcfcfc, 0x606263]])
    {
        let bar = &theme.progress_bar;
        let label = bar.label(WidgetState::NONE);
        assert_eq!(label.color, hex(text));
        assert_eq!(label.size_px, theme.typography.body.size_px);
        assert_eq!(label.line_height, theme.typography.body.line_height);
        assert_eq!(bar.label(WidgetState::DISABLED).color, hex(disabled));
        assert_eq!((bar.label_gap, bar.label_end_inset), (Some(4.0), Some(2.0)));
    }
}

/// A focused field's line turns DecorationFocus (kde-more.md K162). A single-line field, the spin
/// box's field with it (`input`'s standard field), and a text area state the keyboard's ring K948
/// measured on a `QLineEdit` and K960 on a `QSpinBox`, a `QDoubleSpinBox` and a `QTextEdit`, the
/// same ring, which a widget's own grab does not hold (the `QFocusFrame` is its parent's child).
#[test]
fn a_focused_field_s_line_and_ring_stand_as_k162_and_k948_read() {
    for theme in both_schemes() {
        for (name, field) in [("input", &theme.input), ("text_area", &theme.text_area)] {
            for state in [WidgetState::NONE, WidgetState::FOCUSED] {
                let part = field.field(state);
                assert!(part.stated.contains(PartStated::FOCUS), "{name} {state:?}");
                let ring = part.focus.as_deref().map(|ring| ring.trigger);
                assert_eq!(
                    ring,
                    Some(Some(FocusTrigger::KeyboardOnly)),
                    "{name} {state:?}"
                );
                assert_eq!(
                    part.focus,
                    theme.input.field(state).focus,
                    "{name} {state:?}"
                );
            }
            assert_ne!(
                field.field(WidgetState::FOCUSED).stroke,
                field.field(WidgetState::NONE).stroke,
                "{name}"
            );
        }
        for state in [WidgetState::NONE, WidgetState::FOCUSED] {
            let spin_box = theme
                .input
                .field(StyleQuery::new(state).variant(InputVariant::Standard));
            assert_eq!(spin_box.focus, theme.input.field(state).focus, "{state:?}");
        }
    }
}

/// kde-more.md K193 to K200, K203 to K205 (spec §2.5, C7, C8): every part with Breeze's per-flag
/// fades states them at its base, in their order, each over 100 ms in 10 steps but the tab's two,
/// which are linear, in both schemes; the arrows state theirs on the icon; the combo box and the
/// breadcrumb's bar state none and 0 ms; no rule of the theme is dead.
#[test]
fn the_parts_breeze_fades_state_their_per_flag_fades() {
    use FadeDrawn::{Both, Entering, Leaving};
    const NONE: WidgetState = WidgetState::NONE;
    const FILL: PartStated = PartStated::FILL;
    const STROKE: PartStated = PartStated::STROKE;
    let fade = |flags, unless, properties: PartStated, drawn| {
        FlagFade::new(flags, unless, properties, drawn, CONTROL_TRANSITION)
    };
    let of = |part: PartStyle| {
        assert!(part.stated.contains(PartStated::FADES));
        part.fades.as_deref().map(<[FlagFade]>::to_vec)
    };
    let icon_of = |icon: IconStyle| {
        assert!(icon.stated.contains(IconStated::FADES));
        icon.fades.as_deref().map(<[FlagFade<IconStated>]>::to_vec)
    };
    let button = Some(vec![
        fade(WidgetState::PRESSED, NONE, FILL, Leaving),
        fade(
            WidgetState::HOVER | WidgetState::PRESSED | WidgetState::FOCUS_VISIBLE,
            NONE,
            STROKE,
            Leaving,
        ),
    ]);
    let field = Some(vec![
        fade(WidgetState::FOCUSED, NONE, STROKE, Both),
        fade(WidgetState::HOVER, WidgetState::FOCUSED, STROKE, Both),
    ]);
    let hover_line = Some(vec![fade(WidgetState::HOVER, NONE, STROKE, Entering)]);
    let label_line = Some(vec![fade(
        WidgetState::FOCUSED,
        NONE,
        PartStated::FOCUS,
        Both,
    )]);
    for theme in both_schemes() {
        assert_eq!(of(theme.button.body(ButtonQuery::new(NONE))), button);
        assert_eq!(
            of(theme.toolbar.button(NONE)),
            Some(vec![
                fade(WidgetState::PRESSED, NONE, FILL, Leaving),
                fade(
                    WidgetState::HOVER | WidgetState::PRESSED,
                    NONE,
                    STROKE,
                    Leaving
                ),
            ])
        );
        assert_eq!(of(theme.input.field(NONE)), field);
        assert_eq!(of(theme.text_area.field(NONE)), field);
        assert_eq!(of(theme.list.container(ListQuery::default())), field);
        assert_eq!(
            of(theme.slider.thumb(NONE)),
            Some(vec![
                fade(WidgetState::HOVER, NONE, STROKE, Both),
                fade(WidgetState::FOCUSED, NONE, STROKE, Both),
            ])
        );
        assert_eq!(
            of(theme.scrollbar.thumb(NONE)),
            Some(vec![
                fade(WidgetState::HOVER, NONE, FILL | STROKE, Both),
                fade(WidgetState::UNFOCUSED_VIEW, NONE, FILL | STROKE, Both),
                fade(WidgetState::HOVER_WITHIN, NONE, FILL, Both).layered(),
            ])
        );
        assert_eq!(
            of(theme.list.header(ListQuery::default())),
            Some(vec![
                fade(WidgetState::HOVER, NONE, FILL, Both).restarting()
            ])
        );
        assert_eq!(
            of(theme.tab.tab(NONE)),
            Some(vec![
                FlagFade::new(
                    WidgetState::HOVER,
                    WidgetState::SELECTED,
                    FILL,
                    Both,
                    TAB_BAR_TRANSITION
                )
                .restarting(),
                FlagFade::new(
                    WidgetState::FOCUSED,
                    NONE,
                    PartStated::FOCUS,
                    Both,
                    TAB_BAR_TRANSITION
                )
                .restarting(),
            ])
        );
        assert_eq!(of(theme.checkbox.indicator(NONE)), hover_line);
        assert_eq!(of(theme.radio.indicator(NONE)), hover_line);
        assert_eq!(of(theme.checkbox.container(NONE)), label_line);
        assert_eq!(of(theme.radio.container(NONE)), label_line);
        assert_eq!(
            icon_of(theme.input.step_arrow(NONE)),
            Some(vec![FlagFade::new(
                WidgetState::HOVER | WidgetState::PRESSED,
                WidgetState::DISABLED,
                IconStated::COLOR,
                Both,
                CONTROL_TRANSITION
            )])
        );
        assert_eq!(
            icon_of(theme.combo_box.edit_chevron(NONE)),
            Some(vec![FlagFade::new(
                WidgetState::HOVER,
                WidgetState::DISABLED,
                IconStated::COLOR,
                Both,
                CONTROL_TRANSITION
            )])
        );
        let combo = theme.combo_box.field(NONE);
        assert_eq!(of(combo.clone()), None);
        assert_eq!(combo.transition, Some(NO_TRANSITION));
        // kde-more.md K204: the breadcrumb's bar as the combo box.
        let bar = theme.breadcrumb.container(NONE);
        assert_eq!(of(bar.clone()), None);
        assert_eq!(bar.transition, Some(NO_TRANSITION));
        // Read at the base: a state changes none of them.
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::FOCUSED | WidgetState::HOVER,
        ] {
            assert_eq!(of(theme.button.body(ButtonQuery::new(state))), button);
            assert_eq!(of(theme.input.field(state)), field);
        }
        let dead: Vec<_> = theme
            .dead_rules()
            .into_iter()
            .filter(|(_, rules)| !rules.is_empty())
            .collect();
        assert!(dead.is_empty(), "{dead:?}");
    }
}

/// Spec §2.5, R13 (kde-more.md K194, K195): Tab into a field or a slider's handle turns its focus
/// fade on, and the fade mixes the unfocused look with the focused one, which differ; the raw state
/// `FOCUS_VISIBLE` alone does the same.
#[test]
fn a_tab_focus_fades_from_the_unfocused_look() -> TestResult {
    let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    for theme in both_schemes() {
        let parts: [(&str, &dyn Fn(WidgetState) -> PartStyle); 2] = [
            ("input.field", &|state| theme.input.field(state)),
            ("slider.thumb", &|state| theme.slider.thumb(state)),
        ];
        for (name, part) in parts {
            let fades = part(WidgetState::NONE)
                .stated_fades()
                .map(<[FlagFade]>::to_vec)
                .ok_or(name)?;
            let focus = fades
                .iter()
                .find(|fade| fade.flags == WidgetState::FOCUSED)
                .ok_or(name)?;
            for state in [tabbed, WidgetState::FOCUS_VISIBLE] {
                assert!(focus.is_on(state), "{name} {state:?}");
                let (a, b) = focus.ends(state);
                assert_ne!(a, b, "{name} {state:?}");
                assert_eq!(part(a).stroke, part(WidgetState::NONE).stroke, "{name}");
                assert_eq!(part(b).stroke, part(tabbed).stroke, "{name}");
                assert_ne!(part(a).stroke, part(b).stroke, "{name}");
            }
        }
    }
    Ok(())
}

/// K1115, K1116 (probe Q53): the slider's handle hovered changes its outline alone, to the look a
/// focused handle has at rest, its fill kept; the hover fades both ways over Breeze's 100 ms; the
/// interaction is `QSlider`'s, whose doc states the hover area (K1113, K1114).
#[test]
fn the_slider_s_hover_is_k1115_s_and_fades_as_k1116_reads() -> TestResult {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let thumb = &theme.slider;
        let rest = thumb.thumb(WidgetState::NONE);
        let hovered = thumb.thumb(WidgetState::HOVER);
        let focused = thumb.thumb(WidgetState::FOCUSED);
        assert_eq!(hovered.fill, rest.fill, "{scheme:?}");
        assert_ne!(hovered.stroke, rest.stroke, "{scheme:?}");
        assert_eq!(hovered.stroke, focused.stroke, "{scheme:?}");
        let fades = rest
            .stated_fades()
            .map(<[FlagFade]>::to_vec)
            .ok_or("slider.thumb")?;
        let hover = fades
            .iter()
            .find(|fade| fade.flags == WidgetState::HOVER)
            .ok_or("slider.thumb hover")?;
        assert_eq!(hover.drawn, FadeDrawn::Both, "{scheme:?}");
        assert_eq!(hover.transition.duration_ms, 100, "{scheme:?}");
        assert_eq!(
            theme.slider.interaction,
            Some(SliderInteraction::QSlider),
            "{scheme:?}"
        );
    }
    Ok(())
}

/// The focus indicator `part` shows at `state`: its `focus` where the trigger shows it there
/// (`FocusTrigger`'s doc).
fn shown_focus(part: &PartStyle, state: WidgetState) -> Option<FocusIndicator> {
    let focus = part.focus.as_deref()?;
    let shows = match focus.trigger {
        Some(FocusTrigger::KeyboardOnly) => state.contains(WidgetState::FOCUS_VISIBLE),
        Some(FocusTrigger::Always) => {
            state.intersects(WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE)
        }
        _ => false,
    };
    shows.then(|| focus.clone())
}

/// Design run 9, ruling 6 (kde-more.md K194): `fade_states` on `list.container` gives the view
/// frame's six measured time lines as states and weights: the focus fade alone is drawn while it
/// runs, between the hovered or resting look of that moment and the focused one.
#[test]
fn the_view_frame_s_fades_give_the_measured_lines() -> TestResult {
    const NONE: WidgetState = WidgetState::NONE;
    let hover = WidgetState::HOVER;
    let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let focused = WidgetState::FOCUSED;
    for theme in both_schemes() {
        let container = theme.list.container(ListQuery::default());
        let fades = container.stated_fades().ok_or("no fades")?;
        let states = |state, focus: Option<f32>, hover: Option<f32>| {
            drawn_states(fades, state, PartStated::STROKE, &[focus, hover])
        };
        // `vf_enter_tab50`: the hover fade has ended when Tab comes; the focus fade mixes the
        // hovered look, whole at first, with the focused one.
        assert_eq!(
            states(hover | tabbed, Some(0.0), Some(1.0)),
            vec![(hover, 1.0), (hover | tabbed, 0.0)]
        );
        // `vf_tab_enter50`: the pointer enters while the focus fade stands at 0.5: the look jumps
        // to the hovered one mixed with the focused one at 0.5.
        assert_eq!(
            states(hover | tabbed, Some(0.5), None),
            vec![(hover, 0.5), (hover | tabbed, 0.5)]
        );
        // `vf_leave_tab50`: Tab while the hover fade still runs out: the focus fade mixes from
        // the resting look.
        assert_eq!(
            states(tabbed, Some(0.3), Some(0.5)),
            vec![(NONE, 0.7), (tabbed, 0.3)]
        );
        // `vf_unfocus_leave50`: the focus lost under the pointer, its fade going out; at the leave
        // it mixes from the resting look.
        assert_eq!(
            states(hover, Some(0.5), Some(0.5)),
            vec![(hover, 0.5), (hover | focused, 0.5)]
        );
        assert_eq!(
            states(NONE, Some(0.3), Some(0.5)),
            vec![(NONE, 0.7), (focused, 0.3)]
        );
        // `vf_focus_hover_leave`: with the focus the hover fade is off and never runs: nothing.
        let hover_fade = fades.get(1).ok_or("no hover fade")?;
        assert!(!hover_fade.is_on(hover | focused));
        assert!(!hover_fade.runs(false, 0.0));
        assert_eq!(
            states(hover | focused, None, None),
            vec![(hover | focused, 1.0)]
        );
        // `vf_focus_hover_unfocus`: the focus lost under the pointer: from focused to hovered.
        assert_eq!(
            states(hover, Some(0.75), Some(0.25)),
            vec![(hover, 0.25), (hover | focused, 0.75)]
        );
    }
    Ok(())
}

/// Design run 9, ruling 1 (kde-more.md K199): with the handle's hover fade at `h` and the bar's
/// layered fade at `g`, `fade_states` gives the fill as the bilinear product of the four corners,
/// rest, bar, the hovered handle at the bar's factor 0.7 and the hovered one, which are Breeze's
/// (design run 9 `out_q1_*`); at `h = g = 0.3` the light handle is within 2 steps of the pixel
/// measured 43 ms after the pointer came onto the handle (`A_out_to_handle`). The line takes no
/// weight from the bar's fade.
#[test]
fn the_handle_s_fill_is_the_bilinear_product_of_its_corners() -> TestResult {
    const U: WidgetState = WidgetState::UNFOCUSED_VIEW;
    let (hover, bar) = (WidgetState::HOVER, WidgetState::HOVER_WITHIN);
    let rgb = |color: Color| {
        let [r, g, b, _] = color.to_srgb8();
        [f32::from(r), f32::from(g), f32::from(b)]
    };
    for (theme, corners) in both_schemes().into_iter().zip([
        [0xcbcdcd, 0xbcbebf, 0xb1d9ef, 0x96cfed],
        [0x46494b, 0x57595b, 0x2a546b, 0x2f6888],
    ]) {
        let fill = |state| {
            solid(&theme.scrollbar.thumb(state).fill)
                .map(rgb)
                .ok_or("no solid fill")
        };
        let [rest, on_bar, hovered_off, hovered] =
            [U, bar | U, hover | U, hover | bar | U].map(fill);
        let [rest, on_bar, hovered_off, hovered] = [rest?, on_bar?, hovered_off?, hovered?];
        assert_eq!(
            [rest, on_bar, hovered_off, hovered],
            corners.map(|corner| rgb(hex(corner)))
        );
        let thumb = theme.scrollbar.thumb(WidgetState::NONE);
        let fades = thumb.stated_fades().ok_or("no fades")?;
        let state = hover | bar | U;
        for h in [0.0, 0.3, 0.5, 1.0] {
            for g in [0.0, 0.3, 0.5, 1.0] {
                let drawn = [Some(h), None, Some(g)];
                let mut sum = [0.0_f32; 3];
                let states = drawn_states(fades, state, PartStated::FILL, &drawn);
                for (x, w) in states {
                    let look = fill(x)?;
                    for (s, l) in sum.iter_mut().zip(look) {
                        *s += w * l;
                    }
                }
                for channel in 0..3 {
                    let at = |corner: [f32; 3]| corner.get(channel).copied().unwrap_or(f32::NAN);
                    let product = at(rest) * (1.0 - h) * (1.0 - g)
                        + at(on_bar) * (1.0 - h) * g
                        + at(hovered_off) * h * (1.0 - g)
                        + at(hovered) * h * g;
                    let got = sum.get(channel).copied().unwrap_or(f32::NAN);
                    assert!((got - product).abs() < 1e-3, "{h} {g}: {got} {product}");
                }
                let stroke = drawn_states(fades, state, PartStated::STROKE, &drawn);
                assert_eq!(stroke.len(), 2, "{h} {g}: {stroke:?}");
                if (h, g) == (0.3, 0.3) && corners[0] == 0xcbcdcd {
                    let measured = rgb(hex(0xbecdd5));
                    assert!(
                        sum.iter().zip(measured).all(|(s, m)| (s - m).abs() <= 2.0),
                        "{sum:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

/// Core C9.5 (design run 10 M2, `kde-measure/run10/` `g9_pen.py`, `out_g9_pen_{light,dark}_x2.*`,
/// first repeat; kde-more.md K199): at scale 2 the handle's pen covers its edge pixel whole and
/// lies over the window there. With the fill's progress `o` solved on the inner pixel, the pen
/// summed by `scrollbar_thumb_line_states` at `idle_line_weight` (`Color::mix_weighted_srgb`) and
/// laid over the window gives every frame inside the fade within 2 steps: the pointer onto the
/// handle of a view without the focus (`A_out_to_handle`) and the view gaining the focus with the
/// pointer off the bar (`tab_in`), light and dark. The pens mixed by `o` alone (`fade_states`)
/// miss every frame with `0.2 < o < 0.8` by more.
#[test]
fn the_handle_s_line_fades_as_measured() -> TestResult {
    const U: WidgetState = WidgetState::UNFOCUSED_VIEW;
    let onto_handle = WidgetState::HOVER | WidgetState::HOVER_WITHIN | U;
    // (the window outside the handle; per line, (o, the edge pixel)).
    let measured = [
        (
            0xeff0f1,
            [
                (0.105, 0xc7cdd0),
                (0.309, 0xc8d4db),
                (0.498, 0xc9dae3),
                (0.591, 0xcadce6),
                (0.798, 0xcbe0eb),
            ],
            [
                (0.107, 0xc7cdd0),
                (0.277, 0xc8d4db),
                (0.500, 0xc9dae3),
                (0.616, 0xcadce6),
                (0.811, 0xcbe0eb),
            ],
        ),
        (
            0x202326,
            [
                (0.083, 0x454c50),
                (0.289, 0x3b474f),
                (0.489, 0x33444e),
                (0.680, 0x2d424d),
                (0.904, 0x28404d),
            ],
            [
                (0.100, 0x454c50),
                (0.291, 0x3b474f),
                (0.486, 0x33444e),
                (0.715, 0x2d424d),
                (0.900, 0x28404d),
            ],
        ),
    ];
    for (theme, (window, onto, tab_in)) in both_schemes().into_iter().zip(measured) {
        let thumb = theme.scrollbar.thumb(WidgetState::NONE);
        let fades = thumb.stated_fades().ok_or("no fades")?;
        let weight = theme.scrollbar.idle_line_weight;
        let pen = |states: &[(WidgetState, f32)]| -> Result<Color, &str> {
            let mut looks = Vec::new();
            for &(x, w) in states {
                looks.push((
                    outline_color(&theme.scrollbar.thumb(x).stroke).ok_or("no line")?,
                    w,
                ));
            }
            Ok(Color::mix_weighted_srgb(&looks).composite_over(hex(window)))
        };
        let lines = onto
            .map(|(o, pixel)| (onto_handle, [Some(o), None, None], o, pixel))
            .into_iter()
            .chain(
                tab_in.map(|(o, pixel)| (WidgetState::NONE, [None, Some(1.0 - o), None], o, pixel)),
            );
        for (state, drawn, o, pixel) in lines {
            let weighed = scrollbar_thumb_line_states(fades, state, &drawn, weight);
            assert!(
                within_two_steps(pen(&weighed)?, pixel),
                "{state:?} {o}: {pixel:06x}"
            );
            let linear = drawn_states(fades, state, PartStated::STROKE, &drawn);
            if o > 0.2 && o < 0.8 {
                assert!(
                    !within_two_steps(pen(&linear)?, pixel),
                    "{state:?} {o}: {pixel:06x}"
                );
            }
        }
    }
    Ok(())
}

/// Core C9.5 (design run 10, "Found outside the groups"; kde-more.md K199): kde-breeze states
/// `idle_line_weight` 0.5, the alpha of `scrollBarHandleColor`'s idle colour, in both schemes; no
/// other preset states one.
#[test]
fn only_kde_breeze_states_an_idle_line_weight() {
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(*preset).resolve(&ctx);
            let expected = (*preset == Preset::KdeBreeze).then_some(0.5);
            assert_eq!(theme.scrollbar.idle_line_weight, expected, "{preset:?}");
        }
    }
}

/// Core C8c S3 (run9 M1, `kde-measure/run9/out_q2b_light_x1.txt`, `hv_enter_leave30`, probe
/// `fill1`): an unchosen tab's hover fill, Highlight at 0.2, mixed with its opaque resting fill by
/// `Color::mix_weighted_srgb` over `fade_states` and laid on the bar's Window (#eff0f1, the line
/// probe's rest in the same file), gives the frames Breeze drew 26 ms after the pointer came onto
/// the tab (#c8cdd0) and 60 ms after it left (#c9d6dc), the fade restarted from its end, within 2
/// steps at a progress ruling 10 allows (a reading at `ms` explained at a whole `t` with
/// `ms - 34 <= t <= ms + 17`, amended by design run 10, G1, for Qt's timer, K207; 100 ms linear).
/// Channels mixed without the alpha miss the first.
#[test]
fn a_tab_s_hover_fill_mixes_premultiplied_as_measured() -> TestResult {
    let [theme, _] = both_schemes();
    let fades = theme
        .tab
        .tab(WidgetState::NONE)
        .stated_fades()
        .map(<[FlagFade]>::to_vec)
        .ok_or("no fades")?;
    let hover = fades.first().copied().ok_or("no hover fade")?;
    let window = hex(0xeff0f1);
    let fill = |state| solid(&theme.tab.tab(state).fill).ok_or("no solid fill");
    // (state now, whether the fade is on, the window of t ms after the event, the reading); the
    // fade restarts from its end at the event, whatever progress it stood at.
    let frames = [
        (WidgetState::HOVER, true, 0, 43, 0xc8cdd0),
        (WidgetState::NONE, false, 26, 77, 0xc9d6dc),
    ];
    for (state, on, from, to, measured) in frames {
        let start = hover.start(on, 0.5);
        let mut explained = false;
        let mut unpremultiplied = false;
        for t in from..=to {
            let step = t as f32 / 100.0;
            let o = if on { start + step } else { start - step };
            let states = drawn_states(&fades, state, PartStated::FILL, &[Some(o)]);
            let mut looks = Vec::new();
            for (x, w) in states {
                looks.push((fill(x)?, w));
            }
            let mixed = Color::mix_weighted_srgb(&looks).composite_over(window);
            explained |= within_two_steps(mixed, measured);
            let (rest, hovered) = (fill(WidgetState::NONE)?, fill(WidgetState::HOVER)?);
            let lerp = |a: f32, b: f32| a + (b - a) * o;
            let straight = Color::new(
                lerp(rest.r, hovered.r),
                lerp(rest.g, hovered.g),
                lerp(rest.b, hovered.b),
                lerp(rest.a, hovered.a),
            );
            unpremultiplied |= within_two_steps(straight.composite_over(window), measured);
        }
        assert!(explained, "{measured:06x}");
        if on {
            assert!(!unpremultiplied, "{measured:06x}");
        }
    }
    Ok(())
}

/// Core C8c, extras item 7 (kde-more.md K166; c7-open Q10: Space held on a focused `QCheckBox`
/// darkens the fill alone): a check box's or radio button's indicator pressed without the pointer
/// keeps its resting line, the pressed fill its own; pressed under the pointer it has the hover
/// line, as renderCheckBox and renderRadioButton draw the pen on `mouseOver` alone. Under K166's
/// test scheme every resting line differs from the hover line; under Breeze's own schemes the
/// checked one equals it (Highlight and DecorationFocus both #3daee9).
#[test]
fn a_key_press_draws_no_hover_line_on_an_indicator() -> TestResult {
    const NONE: WidgetState = WidgetState::NONE;
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    let [light, dark] = both_schemes();
    for (own_scheme, theme) in [
        (false, light_with(hover_roles_system())),
        (true, light),
        (true, dark),
    ] {
        let parts: [(&str, &dyn Fn(WidgetState) -> PartStyle); 2] = [
            ("checkbox", &|state| theme.checkbox.indicator(state)),
            ("radio", &|state| theme.radio.indicator(state)),
        ];
        for (name, part) in parts {
            for checked in [NONE, WidgetState::CHECKED] {
                let line = |state| outline_color(&part(checked | state).stroke).ok_or(name);
                let (rest, hovered) = (line(NONE)?, line(hover)?);
                assert!(
                    rest != hovered || (own_scheme && checked == WidgetState::CHECKED),
                    "{name} {checked:?}"
                );
                for keys in [pressed, pressed | tabbed] {
                    assert_eq!(line(keys)?, rest, "{name} {checked:?} {keys:?}");
                }
                assert_eq!(line(pressed | hover)?, hovered, "{name} {checked:?}");
                assert_ne!(
                    part(checked | pressed).fill,
                    part(checked).fill,
                    "{name} {checked:?}"
                );
            }
        }
    }
    Ok(())
}

/// Core C8c S1 (S §2.5, R13; breezetabbarengine.h keeps `_hoverData` and `_focusData` apart, each
/// with one outgoing tab): a tab's hover fill and its focus line are two separate restarting
/// entries of its fade list, so one outgoing part per restarting fade leaves each its own. With
/// the progresses that rule sets by hand (tab 1's focus line going off 50 ms ago, tab 2's hover
/// fill going off now), `fade_states` draws tab 1's focus line half-way and tab 2's fill from the
/// hovered end. The bookkeeping itself, which part each restarting fade drops, is each
/// connector's fade engine's, and its tests are the lanes'.
#[test]
fn a_tab_s_hover_and_focus_fades_are_separate_restarting_entries() -> TestResult {
    let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    for theme in both_schemes() {
        let fades = theme
            .tab
            .tab(WidgetState::NONE)
            .stated_fades()
            .map(<[FlagFade]>::to_vec)
            .ok_or("no fades")?;
        let index = |property| {
            fades
                .iter()
                .position(|fade| fade.properties == property)
                .ok_or("no fade")
        };
        let (hover, focus) = (index(PartStated::FILL)?, index(PartStated::FOCUS)?);
        assert_ne!(hover, focus);
        let (tab1, tab2) = (WidgetState::SELECTED, WidgetState::NONE);
        let mut progress = [vec![0.0_f32; fades.len()], vec![0.0_f32; fades.len()]];
        let fade = |i: usize| fades.get(i).copied().ok_or("no fade");
        assert!(fade(hover)?.restarts && fade(focus)?.restarts);
        // Tab 1's focus line went off 50 ms ago: from 1, half its 100 ms run.
        if let Some(o) = progress[0].get_mut(focus) {
            *o = fade(focus)?.start(false, 1.0) - 0.5;
        }
        // Tab 2's hover fill goes off now: from 1; the same fade of every other tab that is off
        // drops to 0; no other fade is touched.
        if let Some(o) = progress[1].get_mut(hover) {
            *o = fade(hover)?.start(false, 1.0);
        }
        if !fade(hover)?.is_on(tab1)
            && let Some(o) = progress[0].get_mut(hover)
        {
            *o = 0.0;
        }
        let drawn = |state: WidgetState, progress: &[f32]| -> Vec<Option<f32>> {
            fades
                .iter()
                .zip(progress)
                .map(|(fade, &o)| fade.runs(fade.is_on(state), o).then_some(o))
                .collect()
        };
        assert_eq!(
            drawn_states(&fades, tab1, PartStated::FOCUS, &drawn(tab1, &progress[0])),
            vec![(tab1, 0.5), (tab1 | WidgetState::FOCUSED, 0.5)]
        );
        assert_ne!(
            shown_focus(&theme.tab.tab(tab1 | tabbed), tab1 | tabbed),
            None
        );
        assert_eq!(
            drawn_states(&fades, tab2, PartStated::FILL, &drawn(tab2, &progress[1])),
            vec![(tab2, 0.0), (WidgetState::HOVER, 1.0)]
        );
    }
    Ok(())
}

/// Core C8b (kde-measure/c8b, `cfg-sets`: DecorationHover #00ff00 in the View set, #ff00ff in the
/// Button set, #ffa000 in the Window set): the spin box's arrows, the editable combo box's arrow
/// and the scroll bar's handle hover in the View set's DecorationHover, Breeze's hoverColor():
/// the arrows #00ff00, the hovered handle #77f878 exactly. At the bar's factor 0.7 the handle is
/// the View set's colour laid as the focused handle at that factor ([`scrollbar_focused_handle_alpha`],
/// measured on Breeze's colours and a scheme of its own), #9cf59d: the probe's #9bf59d is not a
/// pixel but the corner its fit of the fade's readings computed, #00ff00 at 0.35 over #eff0f1 in
/// floating point (239 · 0.65 = 155.35), which explains 549 of 551 readings within its tolerance
/// (`kde-measure/c8b/out_m3_sets.txt`); Qt lays 0.7 and the half in two 16-bit steps, the source
/// alpha 89, so the red is bytemul(239, 166) = 156. No steady reading of that pixel exists (the
/// run's steady readings are #cbcdcd, #bcbebf and #77f878): #9cf59d is the model's own value, its
/// arithmetic checked, not a measurement.
#[test]
fn the_arrows_and_the_handle_hover_in_the_view_set_s_colour() -> TestResult {
    let mut system = hover_roles_system();
    for (_, os) in &mut system.color_schemes {
        os.kde_button_decoration_hover = Some(hex(0xff00ff));
        os.kde_window_decoration_hover = Some(hex(0xffa000));
    }
    let theme = light_with(system);
    let view_hover = hex(0x00ff00);
    assert_eq!(theme.input.step_arrow(WidgetState::HOVER).color, view_hover);
    assert_eq!(
        theme.combo_box.edit_chevron(WidgetState::HOVER).color,
        view_hover
    );
    let u = WidgetState::UNFOCUSED_VIEW;
    for (state, pixel) in [
        (WidgetState::HOVER | WidgetState::HOVER_WITHIN | u, 0x77f878),
        (WidgetState::HOVER | u, 0x9cf59d),
    ] {
        let fill = solid(&theme.scrollbar.thumb(state).fill).ok_or("no fill")?;
        assert_eq!(rgb8(fill), pixel, "{state:?} {fill:?}");
    }
    Ok(())
}

/// Design run 9, ruling 2 (kde-more.md K203): a spin box's arrow at the bound under the pointer
/// has its fade off and the Disabled colour at both ends; the bound left under the pointer, the
/// fade turns on between the resting and the hovered colour.
#[test]
fn a_step_arrow_s_fade_is_off_at_the_bound() -> TestResult {
    for theme in both_schemes() {
        let arrow = |state| theme.input.step_arrow(state);
        let fade = *arrow(WidgetState::NONE)
            .stated_fades()
            .and_then(<[_]>::first)
            .ok_or("no fade")?;
        let bound = WidgetState::HOVER | WidgetState::DISABLED;
        assert!(!fade.is_on(bound));
        let (a, b) = fade.ends(bound);
        let disabled = arrow(WidgetState::DISABLED).color;
        assert_eq!((arrow(a).color, arrow(b).color), (disabled, disabled));
        assert!(fade.is_on(WidgetState::HOVER));
        let (a, b) = fade.ends(WidgetState::HOVER);
        assert_eq!(
            (arrow(a).color, arrow(b).color),
            (
                arrow(WidgetState::NONE).color,
                arrow(WidgetState::HOVER).color
            )
        );
        assert_ne!(arrow(a).color, arrow(b).color);
    }
    Ok(())
}

/// Design run 9, ruling 2 (kde-more.md K164, K203): a tab shows its focus line only where it is
/// selected and enabled; a selected tab's focus fade mixes no line with the line.
#[test]
fn only_an_enabled_selected_tab_shows_the_focus_line() -> TestResult {
    let tabbed = WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE;
    for theme in both_schemes() {
        for state in [
            tabbed,
            tabbed | WidgetState::HOVER,
            tabbed | WidgetState::SELECTED | WidgetState::DISABLED,
            WidgetState::SELECTED | WidgetState::DISABLED | WidgetState::FOCUS_VISIBLE,
        ] {
            assert_eq!(shown_focus(&theme.tab.tab(state), state), None, "{state:?}");
        }
        let selected = WidgetState::SELECTED | WidgetState::FOCUSED;
        let line = shown_focus(&theme.tab.tab(selected), selected).ok_or("no line")?;
        assert_eq!(line.kind, FocusKind::Underline);
        let fade = theme
            .tab
            .tab(WidgetState::NONE)
            .stated_fades()
            .and_then(|fades| {
                fades
                    .iter()
                    .find(|fade| fade.properties == PartStated::FOCUS)
                    .copied()
            })
            .ok_or("no focus fade")?;
        let (a, b) = fade.ends(selected);
        assert_eq!(shown_focus(&theme.tab.tab(a), a), None);
        assert_eq!(shown_focus(&theme.tab.tab(b), b), Some(line));
    }
    Ok(())
}

/// Design run 9, ruling 4 (kde-more.md K205): a check box's and a radio button's container shows
/// the line under its label at any focus, a click's too, and none without the focus.
#[test]
fn a_focused_check_box_underlines_its_label() -> TestResult {
    for theme in both_schemes() {
        let parts: [(&str, &dyn Fn(WidgetState) -> PartStyle); 2] = [
            ("checkbox", &|state| theme.checkbox.container(state)),
            ("radio", &|state| theme.radio.container(state)),
        ];
        for (name, container) in parts {
            assert_eq!(
                shown_focus(&container(WidgetState::NONE), WidgetState::NONE),
                None,
                "{name}"
            );
            for state in [WidgetState::FOCUSED, WidgetState::FOCUS_VISIBLE] {
                let line = shown_focus(&container(state), state).ok_or(name)?;
                assert_eq!(line.kind, FocusKind::Underline, "{name}");
                assert_eq!(
                    line.stroke,
                    Stroke::uniform(CHECK_FOCUS_LINE_WIDTH, theme.colors.accent.fill),
                    "{name}"
                );
                assert_eq!(line.offset, CHECK_FOCUS_LINE_OFFSET, "{name}");
            }
        }
    }
    Ok(())
}

/// kde-more.md K201: the expander header is 22 high with the default font's title (kde.md D24:
/// its line 18 and 2 above and below, at least the check box's 20), the height the connectors'
/// row rule lays at a text scale of 1; the padding is the 2.
#[test]
fn an_expander_header_is_22_high_at_the_default_font() {
    for theme in both_schemes() {
        let header = theme.expander.header(WidgetState::NONE);
        assert_eq!(header.min_size, [None, Some(22.0)]);
        assert_eq!((header.padding.top, header.padding.bottom), (2.0, 2.0));
    }
}

/// Probe Q31 (kde-more.md K739 to K742, exceptions 951): the expander header's arrow stands
/// centred in a 20 px box at the header's leading edge, so 5 before the 10 px arrow (U88's 9 to
/// the title, whose origin is at 24), and no padding follows the title (at the least width the
/// title is cut at the edge); right to left the exact mirror.
#[test]
fn an_expander_header_s_sides_are_breeze_s() -> TestResult {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        for (direction, [left, right]) in
            [(Direction::Ltr, [5.0, 0.0]), (Direction::Rtl, [0.0, 5.0])]
        {
            let theme =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_direction(direction));
            let header = theme.expander.header(WidgetState::NONE);
            assert_eq!(
                (header.padding.left, header.padding.right),
                (left, right),
                "{direction:?}"
            );
            assert!(
                header
                    .stated
                    .contains(PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT),
                "{direction:?}"
            );
            let gap = theme.expander.arrow_gap.ok_or("no arrow gap")?;
            let arrow = theme.expander.arrow(WidgetState::NONE).size;
            assert_eq!(arrow, 10.0);
            assert_eq!(left.max(right) + arrow + gap, 24.0);
        }
    }
    Ok(())
}

/// kde-more.md K192, K743 to K746 (measured, probe Q31; backlog 5481): rich text in a
/// `QTextBrowser`: inline code in the fixed font (Hack) in Text, no fill and no frame; a bullet a
/// 6 px filled disc in Text, 3 before the item's text; numbers in the body font, aligned at their
/// column's end; the items' text and a quote's 40 in, the quote 40 from the right too, no line, no
/// fill, its text the body's in Text, regular and upright.
#[test]
fn rich_text_is_qt_s_markdown_view() {
    for (theme, text) in both_schemes().into_iter().zip([0x2326_29ff, 0xfcfc_fcff]) {
        let text = srgb8(text);
        let r = &theme.rich_text;
        assert!(r.is_native());
        assert_eq!(r.code.fill, Paint::None);
        assert_eq!(r.code.stroke, Stroke::None);
        assert!(
            r.code
                .stated
                .contains(PartStated::FILL | PartStated::STROKE)
        );
        assert_eq!((r.code.padding.left, r.code.padding.right), (0.0, 0.0));
        assert!(
            r.code
                .stated
                .contains(PartStated::PADDING_LEFT | PartStated::PADDING_RIGHT)
        );
        assert!(!r.code.stated.contains(PartStated::PADDING_TOP));
        assert_eq!(&*r.code_label.family, "Hack");
        assert_eq!(r.code_label.size_px, theme.typography.monospace.size_px);
        assert_eq!(r.code_label.color, text);
        assert_eq!(r.bullet.fill, Paint::Solid(text));
        assert_eq!(r.bullet.min_size, [Some(6.0), Some(6.0)]);
        assert_eq!(r.bullet.corners, Corners::pill());
        assert_eq!(r.bullet_gap, Some(3.0));
        assert_eq!(r.list_indent, Some(40.0));
        assert_eq!(r.number_align, Some(TitleAlign::End));
        assert_eq!(r.number.family, theme.typography.body.family);
        assert_eq!(r.number.color, text);
        assert_eq!(r.quote.fill, Paint::None);
        assert_eq!(r.quote.stroke, Stroke::None);
        assert_eq!((r.quote.margin.left, r.quote.margin.right), (40.0, 40.0));
        assert!(
            r.quote
                .stated
                .contains(PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT)
        );
        assert!(!r.quote.stated.contains(PartStated::MARGIN_TOP));
        // K745: the text at 44, the margin 40 and the document's 4: no padding
        assert_eq!(r.quote.padding, Edges::ZERO);
        assert!(r.quote.stated.contains(
            PartStated::PADDING_TOP
                | PartStated::PADDING_RIGHT
                | PartStated::PADDING_BOTTOM
                | PartStated::PADDING_LEFT
        ));
        assert_eq!(r.quote_label.family, theme.typography.body.family);
        assert_eq!(r.quote_label.weight, 400);
        assert_eq!(r.quote_label.style, FontStyle::Normal);
        assert_eq!(r.quote_label.color, text);
    }
}

/// kde-more.md K743: the bullet is a disc, so a corner scale leaves it a disc rather than turning
/// it into a rounded square.
#[test]
fn a_rich_text_bullet_stays_a_disc_under_a_corner_scale() {
    use crate::patch::ThemePatch;
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_patch(ThemePatch::new().corner_scale(0.5))
        .resolve(&ThemeContext::light());
    assert_eq!(theme.rich_text.bullet.corners, Corners::pill());
    assert_eq!(theme.rich_text.bullet.min_size, [Some(6.0), Some(6.0)]);
}

/// Probe Q35 (kde-more.md K792 to K795): kde-breeze states `QTextDocument`'s layout, and its
/// rules give the measured places: a number right-aligned one space before its item's text at
/// logical 44 (K792, Qt's whole advances), a bullet a third of the font height (K173) ending
/// there (K793), a right-to-left number one space after the line's end, its start rounded
/// halves up (K795); the stated bullet is the rule's at Noto Sans 10.
#[test]
fn rich_text_s_markers_follow_q35_s_rules() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        assert_eq!(theme.rich_text.layout, Some(RichTextLayout::QTextDocument));
    }
    let layout = RichTextLayout::QTextDocument;
    // (space, the number's whole advance, its measured x0): Noto Sans 8, 10 and 13 pt
    for (space, advance, x0) in [
        (3.0, 9.0, 32.0),
        (3.0, 16.0, 25.0),
        (3.0, 22.0, 19.0),
        (3.0, 11.0, 30.0),
        (3.0, 18.0, 23.0),
        (3.0, 26.0, 15.0),
        (4.0, 14.0, 26.0),
        (4.0, 34.0, 6.0),
    ] {
        assert_eq!(layout.number_start(44.0, space, advance), x0, "{advance}");
    }
    // (the font height, the disc's side, the space): Cantarell 8, Noto Sans 8 to 24 pt
    for (height, side, space) in [
        (13.0, 4.0, 2.0),
        (15.0, 5.0, 3.0),
        (18.0, 6.0, 3.0),
        (23.0, 7.0, 4.0),
        (26.0, 8.0, 5.0),
        (28.0, 9.0, 5.0),
        (37.0, 12.0, 7.0),
        (38.0, 12.0, 7.0),
        (43.0, 14.0, 8.0),
    ] {
        assert_eq!(layout.bullet_size(height), side, "{height}");
        assert_eq!(layout.marker_end(44.0, space), 44.0 - space);
    }
    // (the line's start as laid, its natural width, the number's measured x0), space 3
    for (start, width, x0) in [
        (343.3125, 8.6875, 354.6875),
        (282.5, 69.5, 355.5),
        (317.25, 34.75, 354.75),
    ] {
        assert_eq!(layout.right_to_left_number_start(start, width, 3.0), x0);
    }
    // K1017 (probe Q46): Noto Sans 16 pt at 1.5, the glyphs' left end 250.671875, the natural
    // width 101.328125, a space 5: the edge 535.992188, its first ink column 536, which the 1/128
    // reaches
    assert_eq!(
        layout.right_to_left_bullet_column(250.0 + 43.0 / 64.0, 101.0 + 21.0 / 64.0, 5.0, 1.5),
        536.0
    );
    let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert_eq!(
        theme.rich_text.bullet.min_size,
        [Some(layout.bullet_size(18.0)); 2]
    );
    assert_eq!(theme.rich_text.bullet_gap, Some(3.0));
}

/// Probe Q36 (kde-more.md K797, K798): one block margin, floor(pixel size / 2), stands between
/// two blocks: 5, 6, 8, 9, 10, 13 and 16 at Noto Sans 8, 10, 13, 14, 16, 20 and 24 pt (pixel size
/// pt × 96 / 72, and Qt's whole pixel sizes 11, 13, 17, 19, 21, 27, 32 alike); kde-breeze states
/// the body font's, 6 at the preset's 13 px and 9 at a read UI font of 19 px (14 pt's), and no
/// preset states a list's look (the bullet, the number, the indent, the gap, the layout) without
/// the spacing.
#[test]
fn rich_text_s_blocks_stand_one_margin_apart() {
    let layout = RichTextLayout::QTextDocument;
    for (points, whole, margin) in [
        (8.0, 11.0, 5.0),
        (10.0, 13.0, 6.0),
        (13.0, 17.0, 8.0),
        (14.0, 19.0, 9.0),
        (16.0, 21.0, 10.0),
        (20.0, 27.0, 13.0),
        (24.0, 32.0, 16.0),
    ] {
        let pixels: f32 = points * 96.0 / 72.0;
        assert_eq!(layout.block_spacing(pixels), margin, "{points} pt");
        assert_eq!(layout.block_spacing(whole), margin, "{whole} px");
    }
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        assert_eq!(theme.rich_text.block_spacing, Some(6.0));
    }
    let read = light_with(SystemOverrides {
        ui_font: Some(OsFont::new(
            Some(Arc::from("Noto Sans")),
            Some(FontSize::Px(19.0)),
            None,
            None,
            None,
        )),
        ..SystemOverrides::default()
    });
    assert_eq!(read.typography.body.size_px, 19.0);
    assert_eq!(read.rich_text.block_spacing, Some(9.0));
    for &preset in Preset::ALL {
        let r = Theme::preset(preset).resolve_current().rich_text;
        let look = r.bullet.stated != Default::default()
            || r.bullet.min_size != [None, None]
            || r.number.stated != Default::default()
            || r.list_indent.is_some()
            || r.bullet_gap.is_some()
            || r.number_align.is_some()
            || r.layout.is_some();
        assert!(!look || r.block_spacing.is_some(), "{preset:?}");
        assert_eq!(
            look,
            preset == Preset::KdeBreeze,
            "{preset:?} states a list's look"
        );
    }
}

/// Probe Q36 (kde-more.md K803, K806 to K808): kde-breeze states that a read-only field draws no
/// caret, that a line of both directions marks the caret with Qt's flag, that a text field keeps
/// its caret solid while typed in and a text area shows it at each press; of the other presets
/// adwaita states two of them and macOS' the first, their own.
#[test]
fn the_caret_beyond_its_blink_is_qt_s() {
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        assert_eq!(theme.caret.shown_in_read_only, Some(false));
        assert_eq!(theme.caret.direction_mark, Some(CaretDirectionMark::QtFlag));
        assert_eq!(
            theme.input.caret_typing,
            Some(CaretTyping::SolidUntilRelease)
        );
        assert_eq!(
            theme.text_area.caret_typing,
            Some(CaretTyping::ShownAtPress)
        );
    }
    for &preset in Preset::ALL {
        if preset != Preset::KdeBreeze {
            let theme = Theme::preset(preset).resolve_current();
            // GNOME's: gnome-rows.md GN-34, GN-74
            let gnome = preset == Preset::Adwaita;
            let shown = match preset {
                Preset::Adwaita => Some(true),
                // macos-rows.md MAC-60.11
                Preset::MacosMonterey | Preset::MacosTahoe | Preset::MacosGoldenGate => Some(false),
                _ => None,
            };
            assert_eq!(theme.caret.shown_in_read_only, shown, "{preset:?}");
            assert_eq!(theme.caret.direction_mark, None, "{preset:?}");
            assert_eq!(
                theme.input.caret_typing,
                gnome.then_some(CaretTyping::Unaffected),
                "{preset:?}"
            );
            assert_eq!(
                theme.text_area.caret_typing,
                gnome.then_some(CaretTyping::RestartsAtKey),
                "{preset:?}"
            );
        }
    }
}

/// Probe Q32 (kde-more.md K747 to K752, #197): the device row a selected alternate row's edge
/// cuts, where it goes to that row, reads one tint per scale, edge and cover, light and dark,
/// with the view's focus and without it (K747's tables, the pixels of
/// `out_q32_rows_{single,scroll}[_focus]_{light,dark}_x*.txt`), at 1.25 too (K751); a cover the
/// device row's centre leaves in the neighbour, a top edge's cover of 1/2, 0.7's ties (K752),
/// 1.25's cover of 1/2 and every edge at 1.5 (the plain fill, K751) state none, and so do a
/// selected plain row, a list, a hovered, pressed, disabled or dragged row, one showing the
/// keyboard focus or a drop target, a scale no probe read, and colours no probe read; a cover a
/// connector computes from a row's place matches the entry it means. Probe Q35 read the
/// same at 0.95, 0.85, 0.65, 0.55, 1.1, 1.2, 1.75 and 2.25 (K766's tables), probe Q38 (K849
/// to K851) at 0.45, 0.4, 0.35, 0.3, 0.25, 1.3, 1.4, 1.6, 1.8 and 2.5 (K849's and K850's
/// tables), probe Q44 (K998) at 0.5, 1.05 to 1.95 and 2.05 to 2.95 (`rows44/analysis/an_B.txt`).
#[test]
fn a_selected_alternate_row_s_edge_reads_q32_s_tints() -> TestResult {
    use crate::RowEdge::{self, Bottom, Top};
    use crate::query::ListKind;
    let table = |alternate| ListKind {
        variant: ListVariant::Table,
        alternate,
    };
    let selected = WidgetState::SELECTED;
    let unfocused = WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW;
    // K747's tables: light focused, light not focused, dark focused, dark not focused
    let measured: [(f32, RowEdge, f32, [u32; 4]); 245] = [
        (0.9, Top, 0.6, [0x46b1e9, 0xc4e1f5, 0x3ca7df, 0x1b3f53]),
        (0.9, Top, 0.7, [0x48b2ea, 0xc5e1f5, 0x3ba6dd, 0x1b3f52]),
        (0.9, Top, 0.8, [0x49b3e9, 0xc5e2f5, 0x3ba5dc, 0x1c3f52]),
        (0.9, Top, 0.9, [0x45b1e9, 0xc4e0f5, 0x3ca8e0, 0x1b4052]),
        (0.9, Bottom, 0.5, [0x42b0e9, 0xc3e0f5, 0x3caae4, 0x1b4053]),
        (0.9, Bottom, 0.6, [0x46b1e9, 0xc4e1f5, 0x3ca7e0, 0x1b4053]),
        (0.9, Bottom, 0.7, [0x47b2ea, 0xc5e2f5, 0x3ba6dd, 0x1b3f52]),
        (0.9, Bottom, 0.8, [0x48b2ea, 0xc5e2f5, 0x3ba5dd, 0x1b3f52]),
        (0.9, Bottom, 0.9, [0x44b1e9, 0xc5e1f5, 0x3ba8e1, 0x1b3f52]),
        (0.8, Top, 0.6, [0x4ab3e9, 0xc6e1f5, 0x3aa5db, 0x1b3f51]),
        (0.8, Top, 0.8, [0x4ab4ea, 0xc6e2f5, 0x3aa4db, 0x1c3f52]),
        (0.8, Bottom, 0.6, [0x49b3ea, 0xc6e2f5, 0x3ba5dc, 0x1b3f51]),
        (0.8, Bottom, 0.8, [0x4bb3ea, 0xc6e2f5, 0x3ba4db, 0x1b3f51]),
        (0.75, Top, 0.75, [0x4cb3eb, 0xc7e1f5, 0x3aa2d9, 0x1b3f51]),
        (0.75, Bottom, 0.5, [0x49b2ea, 0xc5e2f5, 0x3ba5dd, 0x1b3f52]),
        (0.75, Bottom, 0.75, [0x4cb4eb, 0xc7e2f5, 0x3aa3d9, 0x1b3e51]),
        (0.7, Top, 0.6, [0x4eb4ea, 0xc7e2f5, 0x3aa1d7, 0x1b3e50]),
        (0.7, Top, 0.7, [0x4eb5eb, 0xc7e2f5, 0x3aa1d7, 0x1b3e50]),
        (0.7, Top, 0.8, [0x4cb4ea, 0xc7e2f5, 0x3aa2d8, 0x1b3e51]),
        (0.7, Top, 0.9, [0x47b1ea, 0xc5e1f5, 0x3ba6df, 0x1b3f52]),
        (0.7, Bottom, 0.6, [0x4eb5ea, 0xc6e2f5, 0x3ba2d7, 0x1b3e51]),
        (0.7, Bottom, 0.7, [0x4eb4eb, 0xc7e1f5, 0x3aa1d7, 0x1b3e50]),
        (0.7, Bottom, 0.8, [0x4db4ea, 0xc6e2f5, 0x3ba2d8, 0x1b3f51]),
        (0.7, Bottom, 0.9, [0x47b2ea, 0xc5e1f5, 0x3ba7df, 0x1b4052]),
        (0.6, Top, 0.6, [0x52b6ea, 0xc7e2f5, 0x3a9ed2, 0x1b3e4f]),
        (0.6, Top, 0.8, [0x4fb5ea, 0xc7e2f5, 0x3aa1d6, 0x1b3e50]),
        (0.6, Bottom, 0.6, [0x51b6ea, 0xc8e3f5, 0x399ed3, 0x1b3d4f]),
        (0.6, Bottom, 0.8, [0x4fb5ea, 0xc7e2f5, 0x3aa0d6, 0x1b3e50]),
        (1.25, Top, 0.75, [0x42b0ea, 0xc3e1f5, 0x3dabe5, 0x1b4054]),
        (1.25, Bottom, 0.75, [0x42b0ea, 0xc3e1f5, 0x3dabe5, 0x1b4054]),
        // K766's tables, the same order
        (0.95, Top, 0.55, [0x42b0e9, 0xc4e0f5, 0x3caae3, 0x1b4054]),
        (0.95, Top, 0.6, [0x44b0e9, 0xc4e1f5, 0x3ca8e1, 0x1b4053]),
        (0.95, Top, 0.65, [0x45b1e9, 0xc4e1f5, 0x3ba8e0, 0x1b3f52]),
        (0.95, Top, 0.7, [0x46b2e9, 0xc5e1f5, 0x3ba7de, 0x1b3f52]),
        (0.95, Top, 0.8, [0x47b2ea, 0xc5e2f5, 0x3ba6de, 0x1c4053]),
        (0.95, Top, 0.85, [0x46b2ea, 0xc5e1f5, 0x3ba7df, 0x1b4053]),
        (0.95, Top, 0.9, [0x44b0ea, 0xc5e0f5, 0x3ba8e2, 0x1b4053]),
        (0.95, Top, 0.95, [0x42afea, 0xc3e1f6, 0x3dabe5, 0x1b4154]),
        (0.95, Bottom, 0.55, [0x41b0e9, 0xc3e1f5, 0x3cabe4, 0x1b4154]),
        (0.95, Bottom, 0.6, [0x43b0e9, 0xc4e0f5, 0x3ba9e2, 0x1b4053]),
        (0.95, Bottom, 0.65, [0x45b1e9, 0xc4e1f5, 0x3ca8e0, 0x1b4053]),
        (0.95, Bottom, 0.7, [0x46b2ea, 0xc4e1f5, 0x3ba7df, 0x1b3f52]),
        (0.95, Bottom, 0.8, [0x47b2e9, 0xc5e1f5, 0x3ba6dd, 0x1b3f52]),
        (0.95, Bottom, 0.85, [0x46b2e9, 0xc4e1f6, 0x3ca7df, 0x1b3f53]),
        (0.95, Bottom, 0.9, [0x44b0e9, 0xc4e1f5, 0x3ca8e1, 0x1b3f53]),
        (0.95, Bottom, 0.95, [0x41afe9, 0xc3e1f6, 0x3cabe4, 0x1b4054]),
        (0.85, Top, 0.55, [0x47b2e9, 0xc4e1f5, 0x3ca7df, 0x1b4053]),
        (0.85, Top, 0.6, [0x48b2e9, 0xc5e2f5, 0x3ba6dd, 0x1b3f52]),
        (0.85, Top, 0.65, [0x49b3ea, 0xc5e2f5, 0x3ba5dc, 0x1b3f52]),
        (0.85, Top, 0.7, [0x4ab3ea, 0xc6e1f5, 0x3ba4db, 0x1b3f51]),
        (0.85, Top, 0.75, [0x4ab3ea, 0xc5e1f6, 0x3ba5db, 0x1b3f52]),
        (0.85, Top, 0.8, [0x4ab3ea, 0xc5e2f5, 0x3ba5dc, 0x1c3f52]),
        (0.85, Top, 0.85, [0x48b2e9, 0xc5e1f6, 0x3ba6dd, 0x1b3f51]),
        (0.85, Top, 0.9, [0x46b1ea, 0xc4e1f5, 0x3ca7e0, 0x1b4053]),
        (0.85, Top, 0.95, [0x42b0ea, 0xc3e1f5, 0x3cabe4, 0x1b4054]),
        (0.85, Bottom, 0.5, [0x44b0e9, 0xc4e1f5, 0x3ca8e1, 0x1b4053]),
        (0.85, Bottom, 0.55, [0x46b2e9, 0xc5e1f5, 0x3ba7df, 0x1b3f52]),
        (0.85, Bottom, 0.6, [0x48b2ea, 0xc5e1f5, 0x3ba6de, 0x1b3f52]),
        (0.85, Bottom, 0.65, [0x48b2ea, 0xc6e2f6, 0x3ba5dd, 0x1b3f52]),
        (0.85, Bottom, 0.7, [0x49b2ea, 0xc5e2f5, 0x3ba4dc, 0x1b3f51]),
        (0.85, Bottom, 0.75, [0x4ab3ea, 0xc5e1f6, 0x3ba4db, 0x1b3f52]),
        (0.85, Bottom, 0.8, [0x4ab3ea, 0xc5e2f5, 0x3ba5dc, 0x1b3e51]),
        (0.85, Bottom, 0.85, [0x48b2ea, 0xc5e1f5, 0x3ba5de, 0x1b3f52]),
        (0.85, Bottom, 0.9, [0x45b1ea, 0xc5e1f5, 0x3ba7e1, 0x1b3f53]),
        (0.85, Bottom, 0.95, [0x42b0ea, 0xc3e0f5, 0x3dabe4, 0x1b4154]),
        (0.65, Top, 0.55, [0x4fb6eb, 0xc8e2f5, 0x3aa1d6, 0x1b3e51]),
        (0.65, Top, 0.6, [0x50b5ea, 0xc7e2f5, 0x399fd4, 0x1b3d50]),
        (0.65, Top, 0.65, [0x4fb6ea, 0xc8e2f6, 0x39a0d5, 0x1b3e50]),
        (0.65, Top, 0.7, [0x50b5eb, 0xc7e2f5, 0x3a9fd5, 0x1b3e50]),
        (0.65, Top, 0.75, [0x4fb5ea, 0xc7e2f5, 0x3aa1d6, 0x1b3e50]),
        (0.65, Top, 0.8, [0x4db5ea, 0xc7e2f5, 0x3aa1d7, 0x1b3e51]),
        (0.65, Top, 0.85, [0x4bb3ea, 0xc6e2f6, 0x3aa3da, 0x1b3f51]),
        (0.65, Top, 0.9, [0x47b2ea, 0xc6e1f5, 0x3ba6de, 0x1b3f52]),
        (0.65, Top, 0.95, [0x43b0e9, 0xc3e1f5, 0x3da9e2, 0x1b4054]),
        (0.65, Bottom, 0.5, [0x4db5ea, 0xc7e2f5, 0x3aa2d8, 0x1b3e50]),
        (0.65, Bottom, 0.55, [0x4fb5ea, 0xc7e2f6, 0x3aa0d6, 0x1c3e50]),
        (0.65, Bottom, 0.6, [0x50b6ea, 0xc7e3f5, 0x3aa0d5, 0x1b3e50]),
        (0.65, Bottom, 0.65, [0x50b6eb, 0xc7e2f5, 0x39a0d5, 0x1b3d4f]),
        (0.65, Bottom, 0.7, [0x4fb5ea, 0xc7e2f5, 0x3a9fd5, 0x1b3e50]),
        (0.65, Bottom, 0.75, [0x4fb5ea, 0xc8e2f5, 0x39a0d5, 0x1b3e50]),
        (0.65, Bottom, 0.8, [0x4eb4ea, 0xc6e2f5, 0x3ba1d7, 0x1b3f51]),
        (0.65, Bottom, 0.85, [0x4bb3ea, 0xc6e2f6, 0x3ba3da, 0x1b3f51]),
        (0.65, Bottom, 0.9, [0x47b1e9, 0xc5e1f5, 0x3ba6de, 0x1b3f52]),
        (0.65, Bottom, 0.95, [0x43b0ea, 0xc3e1f5, 0x3caae3, 0x1b4054]),
        (0.55, Top, 0.55, [0x53b7eb, 0xc9e3f6, 0x399dd1, 0x1c3d4f]),
        (0.55, Top, 0.6, [0x54b7ea, 0xc8e3f5, 0x399dd0, 0x1b3d4f]),
        (0.55, Top, 0.65, [0x53b8eb, 0xc9e3f5, 0x389dd1, 0x1b3d4e]),
        (0.55, Top, 0.7, [0x53b7ea, 0xc8e3f5, 0x399dd1, 0x1b3d4f]),
        (0.55, Top, 0.75, [0x51b6eb, 0xc8e2f6, 0x399ed3, 0x1b3e50]),
        (0.55, Top, 0.8, [0x50b6eb, 0xc7e2f5, 0x3aa0d5, 0x1b3d50]),
        (0.55, Top, 0.85, [0x4cb4e9, 0xc7e2f6, 0x3aa2d8, 0x1b3f51]),
        (0.55, Top, 0.9, [0x49b2ea, 0xc5e1f5, 0x3ba6dd, 0x1b3f52]),
        (0.55, Top, 0.95, [0x43b0e9, 0xc4e1f6, 0x3ca9e2, 0x1b4053]),
        (0.55, Bottom, 0.5, [0x52b6ea, 0xc8e3f5, 0x399ed2, 0x1b3c4f]),
        (0.55, Bottom, 0.55, [0x54b7eb, 0xc8e3f6, 0x3a9dd2, 0x1c3d4f]),
        (0.55, Bottom, 0.6, [0x53b7ea, 0xc9e3f5, 0x399dd1, 0x1b3d4f]),
        (0.55, Bottom, 0.65, [0x53b7eb, 0xc9e3f5, 0x389dd1, 0x1b3c4f]),
        (0.55, Bottom, 0.7, [0x53b6ea, 0xc8e2f5, 0x399dd1, 0x1b3d4f]),
        (0.55, Bottom, 0.75, [0x52b6eb, 0xc8e2f6, 0x3a9ed3, 0x1b3e50]),
        (0.55, Bottom, 0.8, [0x50b5eb, 0xc7e2f5, 0x3aa0d5, 0x1b3e50]),
        (0.55, Bottom, 0.85, [0x4db4e9, 0xc6e2f5, 0x3ba2d8, 0x1b3e50]),
        (0.55, Bottom, 0.9, [0x48b2ea, 0xc5e2f5, 0x3ba5dd, 0x1b3f52]),
        (0.55, Bottom, 0.95, [0x44b0e9, 0xc3e1f6, 0x3da9e2, 0x1b4054]),
        (1.1, Top, 0.6, [0x3faee9, 0xc3e0f5, 0x3cace7, 0x1b4054]),
        (1.1, Top, 0.7, [0x43b0e9, 0xc3e1f5, 0x3ca9e2, 0x1b4053]),
        (1.1, Top, 0.8, [0x44b1e9, 0xc4e1f5, 0x3ca8e1, 0x1b4053]),
        (1.1, Top, 0.9, [0x43b0ea, 0xc4e1f5, 0x3caae3, 0x1b4053]),
        (1.1, Bottom, 0.6, [0x3faee9, 0xc3e0f5, 0x3cace7, 0x1b4054]),
        (1.1, Bottom, 0.7, [0x43b0e9, 0xc3e1f5, 0x3ca9e2, 0x1b4053]),
        (1.1, Bottom, 0.8, [0x45b1e9, 0xc4e1f5, 0x3ca8e0, 0x1b4053]),
        (1.1, Bottom, 0.9, [0x43b0ea, 0xc4e1f5, 0x3caae3, 0x1b4053]),
        (1.2, Top, 0.8, [0x43b0e9, 0xc3e1f5, 0x3ca9e2, 0x1c4053]),
        (1.2, Bottom, 0.8, [0x43b0e9, 0xc3e1f5, 0x3ca9e2, 0x1b4053]),
        // K849's and K850's tables, the same order
        (0.45, Top, 0.55, [0x58b9ec, 0xcae3f6, 0x399acd, 0x1b3c4e]),
        (0.45, Top, 0.6, [0x58b9eb, 0xcae3f5, 0x389acc, 0x1b3c4e]),
        (0.45, Top, 0.65, [0x57b8eb, 0xcae3f5, 0x389acd, 0x1b3c4d]),
        (0.45, Top, 0.7, [0x56b8eb, 0xc9e3f5, 0x399bce, 0x1b3c4e]),
        (0.45, Top, 0.75, [0x55b7eb, 0xc8e3f6, 0x399cd1, 0x1b3d4f]),
        (0.45, Top, 0.8, [0x52b6ea, 0xc7e2f5, 0x3a9ed3, 0x1b3d4f]),
        (0.45, Top, 0.85, [0x4eb5ea, 0xc7e2f6, 0x3aa1d7, 0x1b3f50]),
        (0.45, Top, 0.9, [0x49b2ea, 0xc6e2f5, 0x3ba4dc, 0x1b3e52]),
        (0.45, Top, 0.95, [0x44b0ea, 0xc3e0f6, 0x3ca8e2, 0x1b4054]),
        (0.45, Bottom, 0.5, [0x56b8ea, 0xc9e3f5, 0x389acd, 0x1b3c4e]),
        (0.45, Bottom, 0.55, [0x57b9ec, 0xcae4f6, 0x389acd, 0x1c3d4e]),
        (0.45, Bottom, 0.6, [0x58b8eb, 0xc9e3f5, 0x3999cc, 0x1b3c4e]),
        (0.45, Bottom, 0.65, [0x56b9eb, 0xcae3f5, 0x389ace, 0x1b3c4e]),
        (0.45, Bottom, 0.7, [0x56b8eb, 0xc9e3f5, 0x399bce, 0x1b3c4e]),
        (0.45, Bottom, 0.75, [0x54b7eb, 0xc9e3f6, 0x399cd1, 0x1b3d4f]),
        (0.45, Bottom, 0.8, [0x52b7ea, 0xc8e2f5, 0x399fd2, 0x1b3d50]),
        (0.45, Bottom, 0.85, [0x4eb4ea, 0xc7e2f6, 0x3aa0d7, 0x1b3e50]),
        (0.45, Bottom, 0.9, [0x4ab2ea, 0xc5e2f5, 0x3ba4dc, 0x1b3f51]),
        (0.45, Bottom, 0.95, [0x43b1e9, 0xc4e1f5, 0x3ca9e1, 0x1b4053]),
        (0.4, Top, 0.6, [0x5bb9eb, 0xc9e3f5, 0x3898ca, 0x1b3c4d]),
        (0.4, Top, 0.8, [0x53b7ea, 0xc8e2f5, 0x3a9ed2, 0x1b3e4f]),
        (0.4, Bottom, 0.6, [0x59baeb, 0xcae4f5, 0x3898ca, 0x1b3b4e]),
        (0.4, Bottom, 0.8, [0x53b6eb, 0xc8e3f5, 0x399dd1, 0x1b3d50]),
        (0.35, Top, 0.55, [0x5cbbec, 0xcbe4f6, 0x3897c8, 0x1c3b4d]),
        (0.35, Top, 0.6, [0x5cbaeb, 0xcae3f5, 0x3897c8, 0x1b3b4c]),
        (0.35, Top, 0.65, [0x5bbaec, 0xcae4f6, 0x3797ca, 0x1b3b4d]),
        (0.35, Top, 0.7, [0x5ab9eb, 0xcae2f5, 0x3898cb, 0x1b3c4d]),
        (0.35, Top, 0.8, [0x54b8eb, 0xc8e3f5, 0x3a9dd1, 0x1b3e4f]),
        (0.35, Top, 0.85, [0x50b5ea, 0xc7e2f6, 0x3a9fd5, 0x1b3e50]),
        (0.35, Top, 0.9, [0x4ab2ea, 0xc6e2f5, 0x3aa3db, 0x1b3e51]),
        (0.35, Top, 0.95, [0x44b1ea, 0xc4e1f6, 0x3ca9e1, 0x1b4053]),
        (0.35, Bottom, 0.55, [0x5cbaec, 0xcbe4f6, 0x3896c8, 0x1c3b4d]),
        (0.35, Bottom, 0.6, [0x5bbbeb, 0xcbe4f5, 0x3797c8, 0x1b3b4d]),
        (0.35, Bottom, 0.65, [0x5abaeb, 0xcbe4f6, 0x3798c9, 0x1b3b4c]),
        (0.35, Bottom, 0.7, [0x59b8eb, 0xcae3f5, 0x3898cb, 0x1b3c4d]),
        (0.35, Bottom, 0.8, [0x55b7eb, 0xc8e3f5, 0x399cd0, 0x1b3d4f]),
        (0.35, Bottom, 0.85, [0x50b5ea, 0xc7e2f6, 0x3aa0d5, 0x1b3e4f]),
        (0.35, Bottom, 0.9, [0x4bb3e9, 0xc6e2f5, 0x3ba4da, 0x1b3f51]),
        (0.35, Bottom, 0.95, [0x45b0ea, 0xc3e1f6, 0x3ca8e1, 0x1b4053]),
        (0.3, Top, 0.6, [0x5ebbeb, 0xcbe4f5, 0x3795c5, 0x1b3b4c]),
        (0.3, Top, 0.7, [0x5abaeb, 0xcbe3f5, 0x3797c9, 0x1b3b4d]),
        (0.3, Top, 0.8, [0x54b7eb, 0xc9e4f5, 0x399bd0, 0x1c3d4e]),
        (0.3, Top, 0.9, [0x4bb3ea, 0xc6e2f5, 0x3ba4da, 0x1b3e51]),
        (0.3, Bottom, 0.5, [0x5ebbec, 0xcbe4f5, 0x3794c6, 0x1b3b4c]),
        (0.3, Bottom, 0.6, [0x5dbbeb, 0xcce5f5, 0x3795c6, 0x1b3b4d]),
        (0.3, Bottom, 0.7, [0x5bbaec, 0xcae3f5, 0x3898c9, 0x1b3c4c]),
        (0.3, Bottom, 0.8, [0x56b7ea, 0xc8e4f5, 0x399cce, 0x1b3e4f]),
        (0.3, Bottom, 0.9, [0x4bb3ea, 0xc6e1f5, 0x3ba3da, 0x1b3f51]),
        (0.25, Top, 0.75, [0x59b9ec, 0xcbe3f6, 0x3898cb, 0x1b3c4e]),
        (0.25, Bottom, 0.5, [0x60bcec, 0xcce4f5, 0x3793c4, 0x1b3a4b]),
        (0.25, Bottom, 0.75, [0x59b9eb, 0xcae3f6, 0x3898cb, 0x1b3c4e]),
        (1.3, Top, 0.7, [0x3eaee9, 0xc3e0f5, 0x3cace7, 0x1b4154]),
        (1.3, Top, 0.8, [0x42afe9, 0xc3e1f5, 0x3daae4, 0x1b4054]),
        (1.3, Top, 0.9, [0x41afe9, 0xc3e1f5, 0x3cabe4, 0x1b4054]),
        (1.3, Bottom, 0.7, [0x3eaee9, 0xc3e0f5, 0x3cace7, 0x1b4154]),
        (1.3, Bottom, 0.8, [0x42afe9, 0xc3e1f5, 0x3daae4, 0x1b4054]),
        (1.3, Bottom, 0.9, [0x41afe9, 0xc3e1f5, 0x3cabe4, 0x1b4054]),
        (1.4, Top, 0.8, [0x3fafe9, 0xc2e1f5, 0x3cace6, 0x1c4054]),
        (1.4, Bottom, 0.8, [0x3fafe9, 0xc2e1f5, 0x3cace6, 0x1b4054]),
        // K998 (probe Q44): the scales no probe had read
        (0.5, Bottom, 0.5, [0x54b7ea, 0xc9e3f5, 0x399cd0, 0x1b3c4e]),
        (1.05, Top, 0.55, [0x3eaeea, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.05, Top, 0.6, [0x40afea, 0xc3e0f5, 0x3cabe6, 0x1b4054]),
        (1.05, Top, 0.65, [0x43b0ea, 0xc3e1f5, 0x3caae4, 0x1b4054]),
        (1.05, Top, 0.7, [0x44b1ea, 0xc4e0f5, 0x3ca9e2, 0x1b4053]),
        (1.05, Top, 0.75, [0x45b0ea, 0xc4e1f5, 0x3ca8e1, 0x1b4053]),
        (1.05, Top, 0.8, [0x45b2e9, 0xc4e1f5, 0x3ca8e0, 0x1b4052]),
        (1.05, Top, 0.85, [0x45b1e9, 0xc4e1f5, 0x3ca7e0, 0x1b4052]),
        (1.05, Top, 0.9, [0x43b0e9, 0xc4e1f5, 0x3ca9e2, 0x1b4053]),
        (1.05, Top, 0.95, [0x40afe9, 0xc3e0f5, 0x3cabe5, 0x1b4154]),
        (1.05, Bottom, 0.55, [0x3eaeea, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.05, Bottom, 0.6, [0x40afea, 0xc3e0f5, 0x3cabe6, 0x1b4054]),
        (1.05, Bottom, 0.65, [0x43b0ea, 0xc3e1f5, 0x3caae4, 0x1b4054]),
        (1.05, Bottom, 0.7, [0x44b1ea, 0xc4e0f5, 0x3ca9e2, 0x1b4053]),
        (1.05, Bottom, 0.75, [0x45b0ea, 0xc4e1f5, 0x3ca8e1, 0x1b4053]),
        (1.05, Bottom, 0.8, [0x46b2e9, 0xc4e1f5, 0x3ca8e0, 0x1b4052]),
        (1.05, Bottom, 0.85, [0x45b1e9, 0xc4e1f5, 0x3ca7e0, 0x1b4052]),
        (1.05, Bottom, 0.9, [0x43b0e9, 0xc4e1f5, 0x3ca9e2, 0x1b4053]),
        (1.05, Bottom, 0.95, [0x40afe9, 0xc3e0f5, 0x3cabe5, 0x1b4154]),
        (1.15, Top, 0.6, [0x3eaee9, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.15, Top, 0.65, [0x40afea, 0xc3e0f5, 0x3cace6, 0x1b4054]),
        (1.15, Top, 0.7, [0x42b0ea, 0xc3e1f5, 0x3dabe4, 0x1b4054]),
        (1.15, Top, 0.75, [0x43b1ea, 0xc3e0f5, 0x3caae3, 0x1b4054]),
        (1.15, Top, 0.8, [0x44b0ea, 0xc4e1f5, 0x3ca9e2, 0x1b4054]),
        (1.15, Top, 0.85, [0x44b1e9, 0xc4e1f5, 0x3ca9e2, 0x1b4053]),
        (1.15, Top, 0.9, [0x42b0e9, 0xc4e1f5, 0x3ca9e3, 0x1b4053]),
        (1.15, Top, 0.95, [0x40afe9, 0xc3e1f6, 0x3cabe5, 0x1b4154]),
        (1.15, Bottom, 0.6, [0x3eaee9, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.15, Bottom, 0.65, [0x40afea, 0xc3e0f5, 0x3cace6, 0x1b4054]),
        (1.15, Bottom, 0.7, [0x42b0ea, 0xc3e1f5, 0x3dabe4, 0x1b4054]),
        (1.15, Bottom, 0.75, [0x43b1ea, 0xc3e0f5, 0x3caae3, 0x1b4054]),
        (1.15, Bottom, 0.8, [0x44b0ea, 0xc4e1f5, 0x3ca9e2, 0x1b4054]),
        (1.15, Bottom, 0.85, [0x44b1e9, 0xc4e1f5, 0x3ca9e2, 0x1b4053]),
        (1.15, Bottom, 0.9, [0x42b0e9, 0xc4e1f5, 0x3ca9e3, 0x1b4053]),
        (1.15, Bottom, 0.95, [0x40afe9, 0xc3e1f6, 0x3cabe5, 0x1b4154]),
        (1.35, Top, 0.7, [0x3eaee9, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.35, Top, 0.75, [0x3fafea, 0xc3e0f5, 0x3cace7, 0x1b4055]),
        (1.35, Top, 0.8, [0x41b0ea, 0xc3e1f5, 0x3dabe5, 0x1b4054]),
        (1.35, Top, 0.85, [0x41b0e9, 0xc3e0f5, 0x3dabe5, 0x1b4054]),
        (1.35, Top, 0.9, [0x41afe9, 0xc3e1f5, 0x3dabe5, 0x1b4054]),
        (1.35, Top, 0.95, [0x3fafe9, 0xc3e1f5, 0x3dace6, 0x1b4154]),
        (1.35, Bottom, 0.7, [0x3eaee9, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.35, Bottom, 0.75, [0x3fafea, 0xc3e0f5, 0x3cace7, 0x1b4055]),
        (1.35, Bottom, 0.8, [0x41b0ea, 0xc3e1f5, 0x3dabe5, 0x1b4054]),
        (1.35, Bottom, 0.85, [0x41b0e9, 0xc3e0f5, 0x3dabe5, 0x1b4054]),
        (1.35, Bottom, 0.9, [0x41afe9, 0xc3e1f5, 0x3dabe5, 0x1b4054]),
        (1.35, Bottom, 0.95, [0x3fafe9, 0xc3e1f5, 0x3dace6, 0x1b4154]),
        (1.45, Top, 0.75, [0x3eaee9, 0xc3e0f5, 0x3dade8, 0x1b4155]),
        (1.45, Top, 0.8, [0x3fafea, 0xc3e0f5, 0x3cace7, 0x1b4055]),
        (1.45, Top, 0.85, [0x40afe9, 0xc2e1f5, 0x3dace6, 0x1b4054]),
        (1.45, Top, 0.9, [0x40afe9, 0xc3e0f5, 0x3dace6, 0x1b4054]),
        (1.45, Top, 0.95, [0x3faee9, 0xc2e1f5, 0x3dace7, 0x1b4155]),
        (1.45, Bottom, 0.75, [0x3eaee9, 0xc3e0f5, 0x3dade8, 0x1b4155]),
        (1.45, Bottom, 0.8, [0x3fafea, 0xc3e0f5, 0x3cace7, 0x1b4055]),
        (1.45, Bottom, 0.85, [0x40afe9, 0xc2e1f5, 0x3dace6, 0x1b4054]),
        (1.45, Bottom, 0.9, [0x40afe9, 0xc3e0f5, 0x3dace6, 0x1b4054]),
        (1.45, Bottom, 0.95, [0x3faee9, 0xc2e1f5, 0x3dace7, 0x1b4155]),
        (1.55, Top, 0.8, [0x3daee9, 0xc3e0f5, 0x3dade9, 0x1b4155]),
        (1.55, Top, 0.85, [0x3eafe9, 0xc3e0f5, 0x3cade7, 0x1b4155]),
        (1.55, Top, 0.9, [0x3fafe9, 0xc2e0f5, 0x3dade7, 0x1b4155]),
        (1.55, Top, 0.95, [0x3fafe9, 0xc2e0f5, 0x3dade8, 0x1b4155]),
        (1.55, Bottom, 0.8, [0x3eaee9, 0xc3e0f5, 0x3dade8, 0x1b4155]),
        (1.55, Bottom, 0.85, [0x3eafe9, 0xc3e0f5, 0x3cade7, 0x1b4155]),
        (1.55, Bottom, 0.9, [0x3fafe9, 0xc2e0f5, 0x3dade7, 0x1b4155]),
        (1.55, Bottom, 0.95, [0x3fafe9, 0xc2e0f5, 0x3dade8, 0x1b4155]),
        (1.65, Top, 0.85, [0x3daee9, 0xc3e0f5, 0x3dade9, 0x1b4155]),
        (1.65, Top, 0.9, [0x3eaee9, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.65, Top, 0.95, [0x3fafe9, 0xc2e0f5, 0x3dade8, 0x1b4155]),
        (1.65, Bottom, 0.85, [0x3daee9, 0xc3e0f5, 0x3dade9, 0x1b4155]),
        (1.65, Bottom, 0.9, [0x3eaee9, 0xc3e0f5, 0x3cade8, 0x1b4155]),
        (1.65, Bottom, 0.95, [0x3fafe9, 0xc2e0f5, 0x3dade8, 0x1b4155]),
        (1.7, Top, 0.9, [0x3daee9, 0xc3e0f5, 0x3dade8, 0x1b4154]),
        (1.7, Bottom, 0.9, [0x3daee9, 0xc3e0f5, 0x3dade8, 0x1b4154]),
    ];
    // neighbour's below 1/2 and at a top edge's 1/2, either row at 0.7's and 0.95's 1/2, the
    // plain fill at 1.25's and 1.5's 1/2; covers no scale's rows give at 0.9; 0.95's cover 0.75
    // (two colours, K766); the plain fill at 1.2's cover 0.6 and at every cover of 1.75 and 2.25
    // (K766); 0.35's cover 0.75 (two colours) and 1/2 (either row), 0.3's top 1/2 (a blend in 2 of
    // 11), the plain fill at 1.3's cover 0.6 and 1/2, 1.4's cover 0.6, every cover of 1.6 and 1.8
    // and 2.5's 1/2 (K849 to K851); either row at 1.15's and 1.9's 1/2, the plain fill at every
    // cover from 1.85 on (K998); scales no probe read
    let unstated: [(f32, RowEdge, f32); 34] = [
        (0.9, Bottom, 0.4),
        (0.9, Top, 0.4),
        (0.9, Top, 0.5),
        (0.75, Top, 0.5),
        (0.75, Bottom, 0.25),
        (0.7, Top, 0.5),
        (0.7, Bottom, 0.5),
        (0.95, Bottom, 0.5),
        (1.25, Bottom, 0.5),
        (1.5, Bottom, 0.5),
        (0.9, Bottom, 0.65),
        (0.9, Top, 0.95),
        (0.95, Top, 0.75),
        (0.95, Bottom, 0.75),
        (1.2, Top, 0.6),
        (1.75, Top, 0.75),
        (2.25, Bottom, 0.5),
        (0.85, Top, 0.5),
        (1.15, Top, 0.5),
        (1.9, Bottom, 0.5),
        (1.85, Top, 0.75),
        (2.4, Bottom, 0.6),
        (2.0, Top, 0.75),
        (0.35, Top, 0.75),
        (0.35, Bottom, 0.75),
        (0.35, Bottom, 0.5),
        (0.3, Top, 0.5),
        (1.3, Top, 0.6),
        (1.3, Bottom, 0.5),
        (1.4, Bottom, 0.6),
        (1.6, Top, 0.8),
        (1.8, Bottom, 0.6),
        (2.5, Bottom, 0.5),
        (0.2, Bottom, 0.75),
    ];
    for (index, theme) in both_schemes().iter().enumerate() {
        let list = &theme.list;
        let scheme = theme.context.scheme;
        let at = |state: WidgetState, kind, scale, edge, cover| {
            list.selected_edge_fill(ListQuery::new(state).variant(kind), scale, edge, cover)
                .map(|color| color.to_srgb8())
        };
        for (scale, edge, cover, colours) in measured {
            let place = format!("{scheme:?} {scale} {edge:?} {cover}");
            let [focused, inactive] = [colours[2 * index], colours[2 * index + 1]];
            assert_eq!(
                at(selected, table(true), scale, edge, cover),
                Some(hex(focused).to_srgb8()),
                "{place}"
            );
            assert_eq!(
                at(unfocused, table(true), scale, edge, cover),
                Some(hex(inactive).to_srgb8()),
                "{place}"
            );
            assert_eq!(
                at(selected, table(false), scale, edge, cover),
                None,
                "{place}"
            );
            assert_eq!(
                at(WidgetState::NONE, table(true), scale, edge, cover),
                None,
                "{place}"
            );
            for unread in [
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::DISABLED,
                WidgetState::FOCUS_VISIBLE,
                WidgetState::DRAGGED,
                WidgetState::DROP_TARGET,
            ] {
                assert_eq!(
                    at(selected | unread, table(true), scale, edge, cover),
                    None,
                    "{place} {unread:?}"
                );
            }
            let plain = ListKind {
                variant: ListVariant::Plain,
                alternate: true,
            };
            assert_eq!(at(selected, plain, scale, edge, cover), None, "{place}");
        }
        for (scale, edge, cover) in unstated {
            assert_eq!(
                at(selected, table(true), scale, edge, cover),
                None,
                "{scheme:?} {scale} {edge:?} {cover}"
            );
        }
        // a row ending at logical y 31 at 0.9: its bottom edge at device y 27.9
        let computed = (0.9_f32 * 31.0).fract();
        assert_eq!(
            at(selected, table(true), 0.9, Bottom, computed),
            at(selected, table(true), 0.9, Bottom, 0.9),
            "{scheme:?} {computed}"
        );
        assert!(at(selected, table(true), 0.9, Bottom, computed).is_some());
    }
    let accented = with_system(None);
    let shared = accented.list.selected_edge_fills.ok_or("no edge fills")?;
    assert_eq!(shared.len(), 80);
    for theme in both_schemes() {
        let fills = theme.list.selected_edge_fills.ok_or("no edge fills")?;
        assert_eq!(fills.len(), measured.len());
    }
    Ok(())
}

/// kde-more.md K408, K410 (`out_p21f_popups.txt`): a popup asked `L` is laid `r(s L)` device
/// pixels and `r(r(s L) / s)` logical: a combo box's list asked 150 x 151 and a `KColorCombo`'s
/// asked 150 x 312 at 1, 0.9, 0.8, 0.75, 0.7, 0.6 and 0.5, as measured; the tie at 0.8 (312.5)
/// up; K1096, K1097: a half-pixel product rounded half up as `f64` holds it, so 0.7 × 165 gives
/// 115 and 0.75 × 42 gives 32; no size at a scale that is not a positive finite number, nor above
/// 1, where none was measured.
#[test]
fn a_popup_s_size_takes_the_device_grid_s_rounding() -> TestResult {
    let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let placement = theme.layout.popup_placement.ok_or("no popup placement")?;
    for (scale, laid) in [
        (1.0, [150.0, 151.0, 312.0]),
        (0.9, [150.0, 151.0, 312.0]),
        (0.8, [150.0, 151.0, 313.0]),
        (0.75, [151.0, 151.0, 312.0]),
        (0.7, [150.0, 151.0, 311.0]),
        (0.6, [150.0, 152.0, 312.0]),
        (0.5, [150.0, 152.0, 312.0]),
    ] {
        let got = [150.0, 151.0, 312.0].map(|asked| placement.laid_size(scale, asked));
        assert_eq!(got, laid.map(Some), "{scale}");
    }
    assert_eq!(placement.device_size(0.75, 150.0), Some(113.0));
    assert_eq!(placement.device_size(0.8, 312.0), Some(250.0));
    // K1096: at 0.7 the half-pixel products whose f64 product falls below the half round down,
    // the others up; K1097: at 0.75 a half in f64 too, up
    for (asked, device) in [
        (45.0, 31.0),
        (85.0, 59.0),
        (165.0, 115.0),
        (175.0, 122.0),
        (325.0, 227.0),
        (335.0, 234.0),
        (345.0, 241.0),
        (355.0, 248.0),
        (365.0, 255.0),
        (55.0, 39.0),
        (115.0, 81.0),
        (515.0, 361.0),
    ] {
        assert_eq!(placement.device_size(0.7, asked), Some(device), "{asked}");
    }
    assert_eq!(placement.device_size(0.75, 42.0), Some(32.0));
    for scale in [0.0, -1.0, f32::NAN, f32::INFINITY, 1.000_001, 1.25, 2.0] {
        assert_eq!(placement.laid_size(scale, 150.0), None, "{scale}");
        assert_eq!(placement.device_size(scale, 150.0), None, "{scale}");
    }
    assert_eq!(placement.laid_size(0.75, f32::NAN), None);
    Ok(())
}

/// Probe Q47 (kde-more.md K1069): under colours no probe read, the device row a selected
/// alternate row's edge cuts is the selection's fill plus a share of the alternate row's colour
/// less the fill, the share set by the scale and the cover: the pure palette's readings (Highlight
/// #ff0000, AlternateBase #0000ff, `an_tint.txt`) at a cover of 1/2, a bottom edge only; both
/// edges above 1/2; a cell read with two shares, a cell not read and a translucent colour state
/// none; and under Breeze's own palettes the shares give the read colours within 1 per channel.
#[test]
fn a_selected_alternate_row_s_edge_takes_q47_s_shares() -> TestResult {
    use crate::RowEdge::{Bottom, Top};
    let red = Color::from_srgb8(0xff, 0, 0, 0xff);
    let blue = Color::from_srgb8(0, 0, 0xff, 0xff);
    let pure = selected_edge_fills_by_share(red, red, blue).ok_or("no shares")?;
    assert_eq!(pure.len(), 80);
    let at = |fills: &[SelectedEdgeFill], scale: f32, edge, cover: f32| {
        fills
            .iter()
            .find(|fill| fill.scale == scale && fill.edge == edge && fill.cover == cover)
            .map(|fill| (fill.focused.to_srgb8(), fill.unfocused.to_srgb8()))
    };
    for (scale, colour) in [
        (0.5, 0xdf_0020),
        (0.55, 0xe2_001d),
        (0.65, 0xe8_0017),
        (0.75, 0xef_0010),
        (0.85, 0xf5_000a),
        (0.9, 0xf8_0007),
    ] {
        let read = Some((hex(colour).to_srgb8(), hex(colour).to_srgb8()));
        assert_eq!(at(&pure, scale, Bottom, 0.5), read, "{scale}");
        assert_eq!(at(&pure, scale, Top, 0.5), None, "{scale}");
    }
    let both = Some(([0xe8, 0, 0x17, 0xff], [0xe8, 0, 0x17, 0xff]));
    assert_eq!(at(&pure, 0.7, Top, 0.6), both);
    assert_eq!(at(&pure, 0.7, Bottom, 0.6), both);
    for (scale, cover) in [
        (0.7, 0.5),
        (0.8, 0.6),
        (0.85, 0.55),
        (0.45, 0.6),
        (1.25, 0.75),
    ] {
        assert_eq!(at(&pure, scale, Bottom, cover), None, "{scale} {cover}");
        assert_eq!(at(&pure, scale, Top, cover), None, "{scale} {cover}");
    }
    let translucent = Color::from_srgb8(0xff, 0, 0, 0x80);
    assert_eq!(selected_edge_fills_by_share(translucent, red, blue), None);
    assert_eq!(selected_edge_fills_by_share(red, red, translucent), None);
    let mut compared = 0;
    for ([_, alternate, focused_fill, unfocused_fill], readings) in &SELECTED_EDGE_FILLS {
        let read: Vec<SelectedEdgeFill> = readings
            .iter()
            .map(|&(scale, edge, cover, focused, unfocused)| {
                SelectedEdgeFill::new(scale, edge, cover, srgb8(focused), srgb8(unfocused))
            })
            .collect();
        let shared = selected_edge_fills_by_share(
            srgb8(*focused_fill),
            srgb8(*unfocused_fill),
            srgb8(*alternate),
        )
        .ok_or("no shares")?;
        for fill in shared.iter() {
            let Some((focused, unfocused)) = at(&read, fill.scale, fill.edge, fill.cover) else {
                continue;
            };
            for (got, want) in [
                (fill.focused.to_srgb8(), focused),
                (fill.unfocused.to_srgb8(), unfocused),
            ] {
                for (a, b) in got.iter().zip(want) {
                    assert!(a.abs_diff(b) <= 1, "{fill:?} {got:?} {want:?}");
                }
            }
            compared += 1;
        }
    }
    assert_eq!(compared, 156);
    Ok(())
}

/// kde.md D24: the expander header follows the UI font, the title's line and 2 above and below,
/// at least the check box's 20: 20 at a 7 pt body (line 13), 26 at a 12 pt one (16 px, line 22).
#[test]
fn an_expander_header_follows_the_ui_font() {
    for (pt, line, height) in [(7.0, 13.0, 20.0), (12.0, 22.0, 26.0)] {
        let theme = light_with(SystemOverrides {
            ui_font: Some(OsFont::new(
                Some(Arc::from(FONT_FAMILY)),
                Some(FontSize::Pt(pt)),
                None,
                None,
                None,
            )),
            ..SystemOverrides::default()
        });
        assert_eq!(theme.typography.body.line_height, line, "{pt} pt");
        let header = theme.expander.header(WidgetState::NONE);
        assert_eq!(header.min_size, [None, Some(height)], "{pt} pt");
    }
}

/// kde-more.md K201: a key-focused expander header draws a 1 px line in DecorationFocus under its
/// title, 2 below the title's box, for the keyboard's focus alone, and no ring; the same in every
/// state of the header.
#[test]
fn a_focused_expander_header_draws_a_line_under_its_title() -> TestResult {
    for theme in both_schemes() {
        for state in [
            WidgetState::NONE,
            WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
            WidgetState::HOVER | WidgetState::FOCUSED | WidgetState::FOCUS_VISIBLE,
        ] {
            let header = theme.expander.parts(state).header;
            assert!(header.stated.contains(PartStated::FOCUS), "{state:?}");
            let focus = header.focus.ok_or("no focus on the expander's header")?;
            assert_eq!(focus.kind, FocusKind::Underline);
            assert_eq!(focus.stroke, Stroke::uniform(1.0, srgb8(0x3dae_e9ff)));
            assert_eq!(focus.inner_stroke, Stroke::None);
            assert_eq!(focus.corners, None);
            assert_eq!(focus.offset, 2.0);
            assert_eq!(focus.trigger, Some(FocusTrigger::KeyboardOnly));
        }
    }
    Ok(())
}

/// Spec §6, resolution step 2: without motion, or at an animation scale of 0, every fade of
/// kde-breeze lasts 0 ms; at a scale of 0.5, 50 ms.
#[test]
fn no_motion_leaves_every_fade_without_a_duration() {
    let resolve = |motion: MotionPreference, animation_scale: Option<f32>| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                animation_scale,
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light().with_motion(motion))
    };
    let durations = |theme: &ResolvedTheme| {
        [
            theme.button.body(ButtonQuery::new(WidgetState::NONE)),
            theme.toolbar.button(WidgetState::NONE),
            theme.input.field(WidgetState::NONE),
            theme.list.container(ListQuery::default()),
            theme.list.header(ListQuery::default()),
            theme.slider.thumb(WidgetState::NONE),
            theme.scrollbar.thumb(WidgetState::NONE),
            theme.tab.tab(WidgetState::NONE),
            theme.checkbox.indicator(WidgetState::NONE),
            theme.radio.indicator(WidgetState::NONE),
            theme.checkbox.container(WidgetState::NONE),
            theme.radio.container(WidgetState::NONE),
        ]
        .iter()
        .flat_map(|part| part.fades.as_deref().unwrap_or_default().to_vec())
        .map(|fade| (fade.transition.duration_ms, fade.transition.delay_ms))
        .chain(
            [
                theme.input.step_arrow(WidgetState::NONE),
                theme.combo_box.edit_chevron(WidgetState::NONE),
            ]
            .iter()
            .flat_map(|icon| icon.fades.as_deref().unwrap_or_default().to_vec())
            .map(|fade| (fade.transition.duration_ms, fade.transition.delay_ms)),
        )
        .collect::<Vec<_>>()
    };
    for (motion, scale, ms) in [
        (MotionPreference::None, None, 0),
        (MotionPreference::Full, Some(0.0), 0),
        (MotionPreference::Full, Some(0.5), 50),
        (MotionPreference::Full, None, 100),
    ] {
        let all = durations(&resolve(motion, scale));
        assert_eq!(all.len(), 22, "{motion:?}");
        assert!(
            all.iter().all(|&d| d == (ms, 0)),
            "{motion:?} {scale:?}: {all:?}"
        );
    }
}

/// A 1 px line in `color` on a part's bottom edge alone, inside it.
fn bottom_line_of(color: Color) -> Stroke {
    Stroke::sides(
        StrokeSide::default(),
        StrokeSide::default(),
        StrokeSide {
            width: 1.0,
            paint: Paint::Solid(color),
        },
        StrokeSide::default(),
        StrokeAlign::Inside,
    )
}

/// Whether each channel of `got` is within two 8-bit steps of the measured pixel `measured`,
/// `0xRRGGBB` (the criterion's bar).
fn within_two_steps(got: Color, measured: u32) -> bool {
    let [_, r, g, b] = measured.to_be_bytes();
    let [got_r, got_g, got_b, _] = got.to_srgb8();
    [(r, got_r), (g, got_g), (b, got_b)]
        .iter()
        .all(|(m, g)| m.abs_diff(*g) <= 2)
}

/// The states `fade_states` weighs to draw `property` of a part with `fades` at `state`; on `None`
/// the part's look at `state` at weight 1, as a connector draws it (`fade_states`' doc).
fn drawn_states(
    fades: &[FlagFade],
    state: WidgetState,
    property: PartStated,
    drawn: &[Option<f32>],
) -> Vec<(WidgetState, f32)> {
    fade_states(fades, state, property, drawn).unwrap_or_else(|| vec![(state, 1.0)])
}

/// A part's style at a state.
type PartAt<'a> = &'a dyn Fn(WidgetState) -> PartStyle;

/// The sum of the stroke looks of `part` at `states`, each by its weight.
fn line_sum(part: PartAt<'_>, states: &[(WidgetState, f32)]) -> Result<Color, &'static str> {
    let looks = states
        .iter()
        .map(|&(state, weight)| {
            outline_color(&part(state).stroke)
                .map(|color| (color, weight))
                .ok_or("no uniform line")
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Color::mix_weighted_srgb(&looks))
}

/// The sum of the solid fills of `part` at `states`, each by its weight.
fn fill_sum(part: PartAt<'_>, states: &[(WidgetState, f32)]) -> Result<Color, &'static str> {
    let looks = states
        .iter()
        .map(|&(state, weight)| {
            solid(&part(state).fill)
                .map(|color| (color, weight))
                .ok_or("no solid fill")
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Color::mix_weighted_srgb(&looks))
}

/// Core C10b (kde-more.md K211; breezehelper.cpp `renderCheckBoxBackground`,
/// `renderRadioButtonBackground` at breeze v6.8.4, the brush and the pen on one path): the line of
/// a check box's and a radio button's indicator is centred on the edge of its fill in every state,
/// light, dark and under a scheme whose every role is stated.
#[test]
fn an_indicator_s_fill_ends_at_its_line_s_centre_line() -> TestResult {
    let [light, dark] = both_schemes();
    for theme in [light, dark, light_with(unlike_breeze_system())] {
        let check: PartAt<'_> = &|state| theme.checkbox.indicator(state);
        let radio: PartAt<'_> = &|state| theme.radio.indicator(state);
        for part in [check, radio] {
            for on in [
                WidgetState::NONE,
                WidgetState::CHECKED,
                WidgetState::INDETERMINATE,
            ] {
                for with in [
                    WidgetState::NONE,
                    WidgetState::HOVER,
                    WidgetState::PRESSED,
                    WidgetState::HOVER | WidgetState::PRESSED,
                    WidgetState::FOCUSED,
                    WidgetState::DISABLED,
                    WidgetState::DISABLED | WidgetState::HOVER,
                ] {
                    let align = uniform_align(&part(on | with).stroke);
                    assert_eq!(align, Some(StrokeAlign::Center), "{:?}", on | with);
                }
            }
        }
    }
    Ok(())
}

/// How far the fill runs under a uniform `stroke`; `None` of any other.
fn uniform_align(stroke: &Stroke) -> Option<StrokeAlign> {
    match stroke {
        Stroke::Uniform { align, .. } => Some(*align),
        _ => None,
    }
}

/// The alignment of a `stroke` that is drawn, uniform or per side.
#[cfg(feature = "serde")]
fn stroke_align(stroke: &Stroke) -> Option<StrokeAlign> {
    match stroke {
        Stroke::None => None,
        Stroke::Uniform { align, .. } => Some(*align),
        Stroke::Complex(sides) => Some(sides.align),
    }
}

/// The alignment of every stroke `rules` states, the base's first, but of the rules whose matcher
/// `skipped` names.
#[cfg(feature = "serde")]
fn rule_aligns<M>(
    rules: &RuleSet<PartStyle, PartProp, M>,
    skipped: impl Fn(&M) -> bool,
) -> Vec<StrokeAlign> {
    let stated = rules
        .entries()
        .filter(|(selector, _)| !skipped(&selector.matcher))
        .flat_map(|(_, props)| props)
        .filter_map(|prop| match prop {
            PartProp::Stroke(stroke) => Some(stroke),
            _ => None,
        });
    std::iter::once(&rules.base().stroke)
        .chain(stated)
        .filter_map(stroke_align)
        .collect()
}

/// Core C12.2 (design run 13, Q1, Q2; kde-more.md K215, K216, K218): where each part's fill ends
/// under its line, by the painter that draws the part: `Center` for every frame Breeze paints as
/// one path with a brush and a pen, `Outside` for Qt Quick's rectangles, Kirigami's
/// `ShadowedRectangle` and KWin's outline, `Inside` for a line on one edge of a filled bar. Every
/// stroke a part's base and rules state, light, dark and under a scheme whose every role is stated;
/// a table's cell apart ([`a_table_cell_s_hover_line_is_half_the_pen`]).
#[cfg(feature = "serde")]
#[test]
fn every_fill_ends_where_its_painter_ends_it() {
    fn all<M>(rules: &RuleSet<PartStyle, PartProp, M>) -> Vec<StrokeAlign> {
        rule_aligns(rules, |_| false)
    }
    let one = |style: &PartStyle| stroke_align(&style.stroke).into_iter().collect::<Vec<_>>();
    let [light, dark] = both_schemes();
    for theme in [light, dark, light_with(unlike_breeze_system())] {
        let t = &theme;
        let center = [
            ("button.body", all(&t.button.body)),
            ("toolbar.button", all(&t.toolbar.button)),
            ("combo_box.field", all(&t.combo_box.field)),
            ("input.field", all(&t.input.field)),
            ("text_area.field", all(&t.text_area.field)),
            ("list.container", all(&t.list.container)),
            ("group_box.container", all(&t.group_box.container)),
            (
                "list.highlight",
                rule_aligns(&t.list.highlight, |matcher| {
                    matcher.variant == Some(ListVariant::Table)
                }),
            ),
            ("sidebar.item", all(&t.sidebar.item)),
            ("scrollbar.thumb", all(&t.scrollbar.thumb)),
            ("slider.track", all(&t.slider.track)),
            ("slider.active_track", all(&t.slider.active_track)),
            ("slider.thumb", all(&t.slider.thumb)),
            ("progress_bar.track", all(&t.progress_bar.track)),
            ("progress_bar.fill", all(&t.progress_bar.fill)),
            ("menu.panel", all(&t.menu.panel)),
            ("menu.item", all(&t.menu.item)),
            ("tooltip.panel", one(&t.tooltip.panel)),
            ("combo_box.list", all(&t.combo_box.list)),
            ("combo_box.item", all(&t.combo_box.item)),
            ("checkbox.indicator", all(&t.checkbox.indicator)),
            ("radio.indicator", all(&t.radio.indicator)),
            ("breadcrumb.container", all(&t.breadcrumb.container)),
            ("breadcrumb.item", all(&t.breadcrumb.item)),
            ("tab.tab", all(&t.tab.tab)),
        ];
        let outside = [
            ("tag.container", all(&t.tag.container)),
            ("badge.container", all(&t.badge.container)),
            ("switch.track", all(&t.switch.track)),
            ("switch.thumb", all(&t.switch.thumb)),
            (
                "segmented_control.segment",
                all(&t.segmented_control.segment),
            ),
            ("card.container", all(&t.card.container)),
            ("popover.panel", one(&t.popover.panel)),
            ("dialog.panel", one(&t.dialog.panel)),
            ("message.container", all(&t.message.container)),
            (
                "window.frame",
                one(&t.window.frame(crate::WindowState::default())),
            ),
        ];
        let inside = [
            ("scrollbar.track", all(&t.scrollbar.track)),
            ("list.header", all(&t.list.header)),
            ("sidebar.container", all(&t.sidebar.container)),
            (
                "window.tools_area",
                one(&t.window.tools_area(crate::WindowState::default())),
            ),
            ("status_bar.bar", one(&t.status_bar.bar)),
        ];
        let wrong: Vec<_> = center
            .iter()
            .map(|part| (StrokeAlign::Center, part))
            .chain(outside.iter().map(|part| (StrokeAlign::Outside, part)))
            .chain(inside.iter().map(|part| (StrokeAlign::Inside, part)))
            .filter(|(align, (_, stated))| {
                stated.is_empty() || stated.iter().any(|stated| stated != align)
            })
            .collect();
        assert!(wrong.is_empty(), "{:?}: {wrong:?}", t.context.scheme);
    }
}

/// Core C12.3 (design run 13, Q3; kde-more.md K217, K449; round 49): Breeze centres a table
/// cell's pen of 1 on the cell's edge and the view clips it to the cell, so a hovered, unselected
/// cell shows half the pen over a fill that covers the whole cell, in a row's colours; a selected
/// cell shows the same half of the row's line, the colour of its fill (probe FP2). The part
/// states the pen, at the inset 0, and the clip. No rule is dead.
#[test]
fn a_table_cell_s_hover_line_is_half_the_pen() {
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let (unfocused, selected) = (WidgetState::UNFOCUSED_VIEW, WidgetState::SELECTED);
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let cell = |state| {
            theme
                .list
                .highlight(ListQuery::from(ListVariant::Table).state(state))
        };
        let row = |state| theme.list.highlight(ListQuery::new(state));
        for state in [
            hover,
            pressed,
            unfocused | hover,
            unfocused | pressed,
            WidgetState::DISABLED | hover,
            WidgetState::DISABLED | unfocused | pressed,
        ] {
            assert_eq!(
                Some(cell(state).stroke),
                outline_color(&row(state).stroke).map(|line| Stroke::uniform_aligned(
                    1.0,
                    line,
                    StrokeAlign::Inside
                )),
                "{scheme:?} {state:?}"
            );
        }
        for state in [
            selected,
            selected | hover,
            selected | pressed,
            selected | unfocused,
            selected | unfocused | hover,
        ] {
            assert_eq!(
                Some(cell(state).stroke),
                outline_color(&row(state).stroke).map(|line| Stroke::uniform_aligned(
                    1.0,
                    line,
                    StrokeAlign::Inside
                )),
                "{scheme:?} {state:?}"
            );
        }
        for state in [hover, pressed, unfocused | hover, selected | hover] {
            assert_eq!(cell(state).corners, Corners::NONE, "{scheme:?} {state:?}");
            assert_eq!(cell(state).margin, Edges::ZERO, "{scheme:?} {state:?}");
            assert_eq!(cell(state).stroke_inset, Some(0.0), "{scheme:?} {state:?}");
            assert_eq!(
                cell(state).clip,
                Some(PartClip::DevicePixelBox),
                "{scheme:?} {state:?}"
            );
        }
        let dead: Vec<_> = theme
            .dead_rules()
            .into_iter()
            .filter(|(_, rules)| !rules.is_empty())
            .collect();
        assert!(dead.is_empty(), "{dead:?}");
    }
}
/// Core C12.4 (design run 13; kde-more.md K167, K172, K217): a translucent line over its fill, the
/// fill ending where the part's alignment says, gives the measured edge pixels exactly, each paint
/// as Qt's raster lays it ([`raster_fill`]) laid in Qt's 8-bit steps, a paint over half a pixel
/// at a coverage of 128 of 255 ([`edge8`], [`HALF`]): the scroll bar's handle at rest in a view
/// without the focus, its 1 px line at scale 1 and the outer and the inner device pixel of it at
/// scale 2; a hovered side bar row with and without the focus; a hovered table cell, half the pen
/// at scale 1 and the whole pen at scale 2 over the whole fill.
#[test]
fn translucent_lines_show_the_measured_edge_pixels() -> TestResult {
    let unfocused = WidgetState::UNFOCUSED_VIEW;
    let looks = |part: &PartStyle| -> Result<(Color, Color, StrokeAlign), &'static str> {
        Ok((
            solid(&part.fill).ok_or("no solid fill")?,
            outline_color(&part.stroke).ok_or("no uniform line")?,
            uniform_align(&part.stroke).ok_or("no uniform line")?,
        ))
    };
    for (theme, handle, focused, not_focused) in both_schemes()
        .into_iter()
        .zip([
            ([0xb8baba, 0xc6c8c9, 0xa9acac], 0x5ebbec, 0xcce5f7),
            ([0x5b5d60, 0x4c4e50, 0x6a6c6e], 0x3694c5, 0x1a3a4b),
        ])
        .map(|(theme, (handle, focused, not_focused))| (theme, handle, focused, not_focused))
    {
        let scheme = theme.context.scheme;
        let window = rgb8(theme.colors.window.background.ok_or("no window")?);
        let (fill, line, align) = looks(&theme.scrollbar.thumb(unfocused))?;
        for (coverage, measured) in [fill_coverage(align), 0, 255].into_iter().zip(handle) {
            let pixel = edge8(window, fill, line, coverage, 255).ok_or("no pixel")?;
            assert_eq!(pixel, measured, "{scheme:?} {coverage}: {pixel:06x}");
        }
        let base = rgb8(theme.colors.view.background.ok_or("no view")?);
        for (state, measured) in [
            (WidgetState::HOVER, focused),
            (WidgetState::HOVER | unfocused, not_focused),
        ] {
            let (fill, line, align) = looks(&theme.sidebar.item(state))?;
            let pixel = edge8(base, fill, line, fill_coverage(align), 255).ok_or("no pixel")?;
            assert_eq!(pixel, measured, "{scheme:?} {state:?}: {pixel:06x}");
        }
    }
    let [light, _] = both_schemes();
    let base = rgb8(light.colors.view.background.ok_or("no view")?);
    let cell = light
        .list
        .highlight(ListQuery::from(ListVariant::Table).state(WidgetState::HOVER));
    let (fill, line, align) = looks(&cell)?;
    let width = uniform_width(&cell.stroke).ok_or("no uniform line")?;
    let inset = cell.stroke_inset.ok_or("no inset")?;
    assert_eq!(cell.clip, Some(PartClip::DevicePixelBox));
    // the stated band at an edge on a whole device pixel, cut by the clip at the edge, the share
    // of the edge's pixel it covers at each scale: K217's pixels at 1 and 2, its scale row's at
    // 0.75 and 0.5 (s / 2)
    for (scale, measured) in [
        (1.0, 0x8fd0f2),
        (2.0, 0x58b9ec),
        (0.75, 0x9bd5f3),
        (0.5, 0xa9dbf5),
    ] {
        let band = [scale * (inset - width / 2.0), scale * (inset + width / 2.0)];
        let share = (band[1].min(1.0) - band[0].max(0.0)).max(0.0);
        let covered = (share * 255.0).round() as u32;
        let pixel = edge8(base, fill, line, fill_coverage(align), covered).ok_or("no pixel")?;
        assert_eq!(pixel, measured, "{scale}: {covered} {pixel:06x}");
    }
    Ok(())
}

/// Core round 49 (egui review AE, S2; kde-more.md K217, K449): a hovered table cell laid as Qt's
/// raster lays the stated part, the brush and then the pen of the stated width on the path the
/// stated inset gives, both under the clip [`PartClip::DevicePixelBox`] of the cell's box
/// ([`qt_clip_rect`]), gives K217's edge pixel at scales 1 and 2 and its scale row's at 0.75 and
/// 0.5, the thin drawer's at 1 and below and the wide pen's at 2. The pixel outside the edge keeps
/// the view's base: the pen's outer passes are cut. At 0.75 the cell's top falls on device row
/// 22.5 and row 22 shows no pen and no fill (K217's scale row: #ffffff). Core round 50 (probe
/// Q30, K734 to K738): at 1.25 and 1.5 the edges at every fraction those scales give, the near
/// and the far edge at a half among them.
#[test]
fn a_table_cell_laid_under_its_clip_shows_the_measured_edge_pixels() -> TestResult {
    let [light, _] = both_schemes();
    let base = rgb8(light.colors.view.background.ok_or("no view")?);
    assert_eq!(base, 0xffffff);
    let cell = light
        .list
        .highlight(ListQuery::from(ListVariant::Table).state(WidgetState::HOVER));
    assert_eq!(cell.clip, Some(PartClip::DevicePixelBox));
    let fill = solid(&cell.fill).ok_or("no solid fill")?;
    let line = outline_color(&cell.stroke).ok_or("no uniform line")?;
    let width = f64::from(uniform_width(&cell.stroke).ok_or("no uniform line")?);
    let inset = f64::from(cell.stroke_inset.ok_or("no inset")?);
    let [fill8, line8] = [fill, line].map(|c| crate::qt_raster_source8(c, 1.0));
    let (fill8, line8) = (
        fill8.ok_or("no fill source")?,
        line8.ok_or("no line source")?,
    );
    let cell_box = [4.0, 30.0, 100.0, 30.0];
    let [x, y, w, h] = cell_box;
    let mut outline = crate::QtPath::default();
    outline.add_rect(cell_box);
    let mut pen_path = crate::QtPath::default();
    pen_path.add_rect([x + inset, y + inset, w - 2.0 * inset, h - 2.0 * inset]);
    let device = crate::DevicePixels::new(0, 0, 299, 199);
    let [r, g, b] = [16, 8, 0].map(|shift| ((base >> shift) & 0xff) as u8);
    for (scale, measured) in [
        (1.0, 0x8fd0f2),
        (2.0, 0x58b9ec),
        (0.75, 0x9bd5f3),
        (0.5, 0xa9dbf5),
    ] {
        let clip = crate::qt_clip_rect(&outline, scale, [0.0; 2], device).ok_or("no clip")?;
        let brush =
            crate::qt_fill_path(&outline, crate::QtFillRule::OddEven, scale, [0.0; 2], clip)
                .ok_or("no brush")?;
        let pen = crate::qt_pen_path(
            &pen_path,
            scale,
            [0.0; 2],
            width,
            crate::QtPenJoin::default(),
            device,
            clip,
        )
        .ok_or("no pen")?;
        let pixel = |column: i64, row: i64| -> Result<u32, &'static str> {
            let filled = crate::qt_raster_composite([r, g, b], fill8, brush.passes_at(column, row))
                .ok_or("no fill pixel")?;
            let [r, g, b] = pen
                .composite(filled, line8, column, row)
                .ok_or("no pen pixel")?;
            Ok(u32::from_be_bytes([0, r, g, b]))
        };
        let edge = (scale * x) as i64;
        let row = (scale * (y + h / 2.0)) as i64;
        assert_eq!(pixel(edge, row)?, measured, "{scale}: the left edge");
        assert_eq!(
            pixel(edge - 1, row)?,
            base,
            "{scale}: outside the left edge"
        );
        if scale == 0.75 {
            let column = (scale * (x + w / 2.0)) as i64;
            assert_eq!(
                pixel(column, 22)?,
                0xffffff,
                "0.75: the row the top crosses"
            );
        }
    }
    // Probe Q30 (K734, K735, K738): G8's cell with its left edge at 120 to 123 and its right
    // edge at 220 to 223 at 1.25 and 1.5, every fraction those scales give, light, grid off:
    // device column, measured pixel; `base` where the pixel lies outside the clip, which must be
    // untouched exactly. Inside, each channel within one 8-bit step (Q30: Qt's own replay of the
    // recorded paint meets its grab within two; 19 of the 24 pixels here exact, 5 one step off in
    // one channel). The near edge at a half, 152.5 (122 at 1.25), tells the clip's rounding
    // halves up from halves to even: pixel 152 outside, 153 inside. The far edges at a half,
    // 277.5 at 1.25 and 331.5 at 1.5, round to 278 and 332 either way: pixel 277 inside, 278
    // outside.
    let q30 = [
        (1.25, [120.0, 220.0], [(149, base), (150, 0x81caf1)]),
        (1.25, [121.0, 220.0], [(150, base), (151, 0x6ac0ed)]),
        (1.25, [122.0, 220.0], [(152, base), (153, 0xb6e0f6)]),
        (1.25, [123.0, 220.0], [(153, base), (154, 0x9bd5f3)]),
        (1.25, [120.0, 220.0], [(274, 0x81caf1), (275, base)]),
        (1.25, [120.0, 221.0], [(275, 0x9bd5f3), (276, base)]),
        (1.25, [120.0, 222.0], [(277, 0x5ebcec), (278, base)]),
        (1.25, [120.0, 222.0], [(276, 0xb6e0f6), (277, 0x5ebcec)]),
        (1.25, [120.0, 223.0], [(278, 0x6ac0ed), (279, base)]),
        (1.5, [120.0, 220.0], [(179, base), (180, 0x73c4ee)]),
        (1.5, [121.0, 221.0], [(181, base), (182, 0xa9dbf5)]),
        (1.5, [121.0, 221.0], [(330, 0xa9dbf5), (331, 0x5ebcec)]),
    ];
    let mut misses = Vec::new();
    for (scale, [left, right], pixels) in q30 {
        let laid = [left, 30.0, right - left, 30.0];
        let [x, y, w, h] = laid;
        let mut outline = crate::QtPath::default();
        outline.add_rect(laid);
        let mut pen_path = crate::QtPath::default();
        pen_path.add_rect([x + inset, y + inset, w - 2.0 * inset, h - 2.0 * inset]);
        let device = crate::DevicePixels::new(0, 0, 599, 299);
        let clip = crate::qt_clip_rect(&outline, scale, [0.0; 2], device).ok_or("no clip")?;
        let brush =
            crate::qt_fill_path(&outline, crate::QtFillRule::OddEven, scale, [0.0; 2], clip)
                .ok_or("no brush")?;
        let pen = crate::qt_pen_path(
            &pen_path,
            scale,
            [0.0; 2],
            width,
            crate::QtPenJoin::default(),
            device,
            clip,
        )
        .ok_or("no pen")?;
        let row = (scale * (y + h / 2.0)) as i64;
        for (column, measured) in pixels {
            let filled = crate::qt_raster_composite([r, g, b], fill8, brush.passes_at(column, row))
                .ok_or("no fill pixel")?;
            let [pr, pg, pb] = pen
                .composite(filled, line8, column, row)
                .ok_or("no pen pixel")?;
            let laid = u32::from_be_bytes([0, pr, pg, pb]);
            let [_, mr, mg, mb] = measured.to_be_bytes();
            let off = [(pr, mr), (pg, mg), (pb, mb)]
                .iter()
                .any(|(laid, measured)| laid.abs_diff(*measured) > 1);
            let outside = measured == base && laid != base;
            if off || outside {
                misses.push(format!(
                    "{scale} {left} {right} {column}: {laid:06x} {measured:06x}"
                ));
            }
        }
    }
    assert_eq!(misses, Vec::<String>::new());
    Ok(())
}

/// A pixel of `window` after `passes`, its share covered by the indicator's shape `shape`, the
/// share covered by the line `line`: each pass's fill and then its line over what is there.
fn passes_pixel(
    part: PartAt<'_>,
    passes: &[IndicatorPass],
    window: Color,
    [shape, line]: [f32; 2],
) -> Result<Color, &'static str> {
    let lay = |color: Color, alpha: f32, under: Color| {
        color.with_alpha(color.a * alpha).composite_over(under)
    };
    let mut pixel = window;
    for pass in passes {
        pixel = match &pass.fill {
            None => pixel,
            Some(IndicatorFill::Looks(states)) => {
                lay(fill_sum(part, states)?, pass.opacity * shape, pixel)
            }
            Some(IndicatorFill::LineColor { states, alpha }) => {
                lay(line_sum(part, states)?, alpha * pass.opacity * shape, pixel)
            }
        };
        pixel = lay(line_sum(part, &pass.line)?, pass.opacity * line, pixel);
    }
    Ok(pixel)
}

/// The 8-bit pixel `0xRRGGBB` of `paint`, as Qt holds it, laid over
/// `coverage` of 255 of the opaque pixel `ground` at the painter opacity
/// `opacity`, as Qt's raster lays it ([`raster_source8`], [`passes8`]): at
/// 0.5 an opaque paint over the whole pixel is `bytemul(s, 127) + bytemul(d,
/// 128)` per channel, as probe H4 (c) measured on 1,681 of 1,681 grey pairs
/// (K463).
fn at_opacity8(ground: u32, paint: Color, opacity: f32, coverage: u32) -> Option<u32> {
    passes8(ground, raster_source8(rgba(paint), opacity)?, &[coverage])
}

/// A pixel of `window` after `passes` as Qt's raster lays them, each pass
/// landing in 8 bits one after the other (probe H4 (c), K463): each pass's
/// fill over `fill_coverage` of 255 of the pixel at its alpha, then its line
/// over the whole pixel; at opacity 1 each as stated ([`lay8`]), at another
/// opacity each colour as Qt holds it at the pass's opacity
/// ([`at_opacity8`]). A see-through colour under an opacity below 1 is not
/// stated as Qt holds it: an error.
fn passes_pixel8(
    part: PartAt<'_>,
    passes: &[IndicatorPass],
    window: u32,
    fill_coverage: u32,
) -> Result<u32, &'static str> {
    passes_pixel8_at(part, passes, window, [fill_coverage, 255])
}

/// [`passes_pixel8`] on a pixel each pass's fill covers `fill` of 255 of and
/// its line `line` (`[fill, line]`): a radio button's ring on G2's column
/// (probe Q7, K509: 115 and 243 at scale 1).
fn passes_pixel8_at(
    part: PartAt<'_>,
    passes: &[IndicatorPass],
    window: u32,
    [fill_coverage, line_coverage]: [u32; 2],
) -> Result<u32, &'static str> {
    let mut pixel = window;
    for pass in passes {
        let fill = match &pass.fill {
            None => None,
            Some(IndicatorFill::Looks(states)) => Some((fill_sum(part, states)?, 1.0)),
            Some(IndicatorFill::LineColor { states, alpha }) => {
                Some((line_sum(part, states)?, *alpha))
            }
        };
        let line = line_sum(part, &pass.line)?;
        let lay = |pixel: u32, paint: Color, alpha: f32, coverage: u32| {
            if pass.opacity == 1.0 {
                lay8(pixel, paint.with_alpha(paint.a * alpha), coverage)
            } else if paint.a == 1.0 {
                at_opacity8(pixel, paint.with_alpha(alpha), pass.opacity, coverage)
            } else {
                None
            }
        };
        if let Some((color, alpha)) = fill {
            pixel = lay(pixel, color, alpha, fill_coverage)
                .ok_or("a see-through fill under an opacity")?;
        }
        pixel =
            lay(pixel, line, 1.0, line_coverage).ok_or("a see-through line under an opacity")?;
    }
    Ok(pixel)
}

/// Core C9.2 test 1 (design run 10, G3; kde-more.md K186, K208; `kde-measure/run10-pre/`
/// `out_g3_cb_test_x1.txt`, the test scheme: separator #c6c8c9, Highlight #0000ff,
/// DecorationFocus #ff0000, scale 1): a check box checked by a click shows on its 1 px line,
/// half of it over the fill, the hover line at the check's progress over the unchecked line and
/// the checked layer; a hover fade still running keeps its own weight; after the check ends the
/// hover fade goes on over the checked line. Each frame within 2 steps.
#[test]
fn an_indicator_s_line_while_checked_under_the_pointer_is_breeze_s() -> TestResult {
    let theme = light_with(hover_roles_system());
    let part = |state| theme.checkbox.indicator(state);
    let alpha = theme.checkbox.checked_fill_alpha;
    let over = theme.checkbox.hover_line_over;
    let window = theme.colors.window.background.ok_or("no window")?;
    let fades = part(WidgetState::NONE)
        .stated_fades()
        .map(<[FlagFade]>::to_vec)
        .ok_or("no fades")?;
    let hover_fade = fades
        .iter()
        .position(|fade| fade.flags == WidgetState::HOVER)
        .ok_or("no hover fade")?;
    let hover_at = |o: f32| -> Vec<Option<f32>> {
        (0..fades.len())
            .map(|i| (i == hover_fade).then_some(o))
            .collect()
    };
    let (checked, hover) = (WidgetState::CHECKED, WidgetState::HOVER);
    for (state, drawn, c, measured) in [
        (checked | hover, vec![], 0.3, 0xd3878e),
        (checked | hover, vec![], 0.6, 0xe54e52),
        (checked | hover, vec![], 0.5, 0xdf6166),
        (hover, vec![], 0.3, 0xd3878e),
        (checked | hover, hover_at(0.3), 0.8, 0xd3898e),
    ] {
        let passes = indicator_passes(&fades, state, Some((checked, c)), &drawn, alpha, over);
        let pixel = passes_pixel(&part, &passes, window, [0.5, 1.0])?;
        assert!(
            within_two_steps(pixel, measured),
            "{state:?} {c}: {:?} against {measured:06x}",
            pixel.to_srgb8()
        );
    }
    let passes = indicator_passes(&fades, checked | hover, None, &hover_at(0.5), alpha, over);
    let pixel = passes_pixel(&part, &passes, window, [0.5, 1.0])?;
    assert!(within_two_steps(pixel, 0x7f0080), "{:?}", pixel.to_srgb8());
    Ok(())
}

/// Core C10.2 (design run 11b; kde-more.md K208, K211; `kde-measure/run10-pre/`
/// `out_g2_summary.txt`): on a pixel the line covers whole, while the check fades without the
/// pointer, the passes give the unchecked line `P` mixed towards the checked line `H` by
/// `(1 - c) c 0.3` times the layer's share of the pixel: `P` on the line's outer half, the whole
/// tint on its inner half, their mean on a 1 px line at scale 1, within 1 step at every tenth of
/// `c`. At `c` 0.5 the passes laid as Qt's raster lays them ([`passes_pixel8`]: each pass landing
/// in 8 bits, a fill over half the pixel at 128 of 255, the fill and the line at opacity 0.5 by
/// [`at_opacity8`]; probe H4 (c), K463, whose recorded frame replays to the dark 1 px line's
/// #4c5257) give every measured pixel exactly, light and dark; in real arithmetic the mean of the
/// halves gave the dark line's red 75, and [`lay8`] for the line at 0.5 gave 75 too. The radio
/// button has the check box's lines and passes (probe Q7, K509, K510: the same four layers);
/// its ring covers G2's column otherwise, the fill 115 and the pen 243 of 255 at scale 1, and at
/// scale 2 0 and 243 at x0, 243 and 255 at x0 + 1 (white masks), and the passes at those
/// coverages give G2's radio readings exactly: #c3c9cb / #4a5155 at scale 1, #c7c9ca / #4b4d50
/// and #bdc7cb / #4b555c at scale 2.
#[test]
fn an_indicator_s_whole_line_pixels_while_the_check_fades_are_breeze_s() -> TestResult {
    let (checked, partial) = (WidgetState::CHECKED, WidgetState::INDETERMINATE);
    // at `c` 0.5: the outer half, the inner half, the 1 px line at scale 1
    let measured = [
        [0xc6c8c9, 0xbcc6cb, 0xc1c7ca],
        [0x4c4e51, 0x4b555c, 0x4c5257],
    ];
    // the radio at `c` 0.5, K509: [fill, pen] coverages and the light and dark pixels
    let radio_measured: [([u32; 2], [u32; 2]); 3] = [
        ([115, 243], [0xc3c9cb, 0x4a5155]),
        ([0, 243], [0xc7c9ca, 0x4b4d50]),
        ([243, 255], [0xbdc7cb, 0x4b555c]),
    ];
    for (scheme, theme) in both_schemes().into_iter().enumerate() {
        let measured = measured.get(scheme).ok_or("no readings")?;
        let check: PartAt<'_> = &|state| theme.checkbox.indicator(state);
        let radio: PartAt<'_> = &|state| theme.radio.indicator(state);
        let window = theme.colors.window.background.ok_or("no window")?;
        let check_facts = (
            theme.checkbox.checked_fill_alpha,
            theme.checkbox.hover_line_over,
        );
        let radio_facts = (theme.radio.checked_fill_alpha, theme.radio.hover_line_over);
        for (part, (alpha, over), flag, is_radio) in [
            (check, check_facts, checked, false),
            (check, check_facts, partial, false),
            (radio, radio_facts, checked, true),
        ] {
            let rest = part(WidgetState::NONE);
            let fades = rest.stated_fades().ok_or("no fades")?;
            let line = outline_color(&rest.stroke).ok_or("no uniform line")?;
            let on = outline_color(&part(flag).stroke).ok_or("no uniform line")?;
            for state in [flag, WidgetState::NONE] {
                for tenth in 0..=10_u8 {
                    let c = f32::from(tenth) / 10.0;
                    let passes = indicator_passes(fades, state, Some((flag, c)), &[], alpha, over);
                    if is_radio && tenth == 5 {
                        for (coverages, pixels) in radio_measured {
                            let laid = passes_pixel8_at(part, &passes, rgb8(window), coverages)?;
                            let want = *pixels.get(scheme).ok_or("no reading")?;
                            assert_eq!(
                                laid, want,
                                "radio {state:?} {coverages:?}: {laid:06x} against {want:06x}"
                            );
                        }
                    }
                    for ((share, coverage), measured) in [(0.0, 0), (1.0, 255), (0.5, HALF)]
                        .into_iter()
                        .zip(*measured)
                    {
                        let pixel = passes_pixel(part, &passes, window, [share, 1.0])?;
                        let want = line.mix_srgb(on, (1.0 - c) * c * 0.3 * share);
                        assert!(
                            steps_apart(pixel, want) <= 1,
                            "{state:?} {c} {share}: {:?} against {:?}",
                            pixel.to_srgb8(),
                            want.to_srgb8()
                        );
                        if tenth == 5 {
                            let laid = passes_pixel8(part, &passes, rgb8(window), coverage)?;
                            assert_eq!(
                                laid, measured,
                                "{state:?} {share}: {laid:06x} against {measured:06x}"
                            );
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

/// The state whose flags the cell `cell` of `breeze_indicator.tsv` joins by `+`; `none`, none.
fn indicator_state(cell: &str) -> Result<WidgetState, String> {
    cell.split('+').try_fold(WidgetState::NONE, |state, flag| {
        Ok(state
            | match flag {
                "none" => WidgetState::NONE,
                "checked" => WidgetState::CHECKED,
                "partial" => WidgetState::INDETERMINATE,
                "hover" => WidgetState::HOVER,
                "disabled" => WidgetState::DISABLED,
                _ => return Err(format!("no flag `{flag}`")),
            })
    })
}

/// Core C10.2 and C10.3 (design run 11b; kde-more.md K211): `tests/vectors/breeze_indicator.tsv`,
/// pixels Breeze's indicator covers partly, at rest, under the pointer, disabled and while the
/// check fades, both ways and under the pointer too: the passes are within 2 steps of each. An
/// indicator that is not disabled is over 2 steps off by the first pass alone.
#[test]
fn an_indicator_s_partly_covered_pixels_are_breeze_s() -> TestResult {
    let [light, dark] = both_schemes();
    let table = include_str!("../../../tests/vectors/breeze_indicator.tsv");
    for row in vectors::rows(table)? {
        let cell =
            |column| vectors::color(row.get(column)?).map(|[r, g, b, a]| Color::new(r, g, b, a));
        let theme = match row.get("scheme")? {
            "light" => &light,
            "dark" => &dark,
            other => return Err(format!("no scheme `{other}`").into()),
        };
        let check: PartAt<'_> = &|state| theme.checkbox.indicator(state);
        let radio: PartAt<'_> = &|state| theme.radio.indicator(state);
        let (part, alpha, over) = match row.get("control")? {
            "check" => (
                check,
                theme.checkbox.checked_fill_alpha,
                theme.checkbox.hover_line_over,
            ),
            "radio" => (
                radio,
                theme.radio.checked_fill_alpha,
                theme.radio.hover_line_over,
            ),
            other => return Err(format!("no control `{other}`").into()),
        };
        let state = indicator_state(row.get("state")?)?;
        let fading = match row.get("c")? {
            "none" => None,
            c => Some((indicator_state(row.get("check")?)?, vectors::number(c)?)),
        };
        let (window, measured) = (cell("window")?, cell("result")?);
        // `s` is the fill's share up to the line's centre line
        let shape = match uniform_align(&part(state).stroke) {
            Some(StrokeAlign::Center) => vectors::number(row.get("s")?)?,
            other => return Err(format!("no share of a fill with its line {other:?}").into()),
        };
        let shares = [shape, vectors::number(row.get("k")?)?];
        let rest = part(WidgetState::NONE);
        let fades = rest.stated_fades().ok_or("no fades")?;
        let passes = indicator_passes(fades, state, fading, &[], alpha, over);
        let pixel = passes_pixel(part, &passes, window, shares)?;
        assert!(
            steps_apart(pixel, measured) <= 2,
            "{:?}: {row:?}",
            pixel.to_srgb8()
        );
        let first = passes.get(..1).ok_or("no pass")?;
        let once = passes_pixel(part, first, window, shares)?;
        assert!(
            state.contains(WidgetState::DISABLED) || steps_apart(once, measured) > 2,
            "{:?}: {row:?}",
            once.to_srgb8()
        );
    }
    Ok(())
}

/// The greatest difference of a channel of `a` and `b`, in 8-bit steps.
fn steps_apart(a: Color, b: Color) -> u8 {
    let ([a_r, a_g, a_b, _], [b_r, b_g, b_b, _]) = (a.to_srgb8(), b.to_srgb8());
    [(a_r, b_r), (a_g, b_g), (a_b, b_b)]
        .iter()
        .map(|(a, b)| a.abs_diff(*b))
        .max()
        .unwrap_or_default()
}

/// Core C10 (design run 11b, ruling Qa; kde-more.md K211): `checked_fill_alpha` is stated where
/// that layer gives the stated checked fill: the line's colour without `HOVER`, at 0.3 over the
/// fill of the state without `CHECKED` and `INDETERMINATE`, laid through Qt's 8-bit
/// premultiplied raster as Breeze lays it (`kcu_overlay`), is the state's own fill exactly (the
/// review of round 23, should 2: a float composite was within a step of it), in every state the indicator's rules name, light, dark, with an application's accent and
/// under a scheme whose every role is stated, as the reader states it.
#[test]
fn the_checked_layer_over_the_unchecked_fill_is_the_stated_checked_fill() -> TestResult {
    let (checked, partial) = (WidgetState::CHECKED, WidgetState::INDETERMINATE);
    let [light, dark] = both_schemes();
    let accented = Theme::preset(Preset::KdeBreeze)
        .with_accent(PORTAL_ACCENT)
        .resolve(&ThemeContext::light());
    for theme in [light, dark, accented, light_with(unlike_breeze_system())] {
        let check: PartAt<'_> = &|state| theme.checkbox.indicator(state);
        let radio: PartAt<'_> = &|state| theme.radio.indicator(state);
        for (part, alpha, flag) in [
            (check, theme.checkbox.checked_fill_alpha, checked),
            (check, theme.checkbox.checked_fill_alpha, partial),
            (radio, theme.radio.checked_fill_alpha, checked),
        ] {
            let alpha = alpha.ok_or("no alpha")?;
            for with in [
                WidgetState::NONE,
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::HOVER | WidgetState::PRESSED,
                WidgetState::FOCUSED,
                WidgetState::DISABLED,
            ] {
                let state = flag | with;
                let fill = |state| solid(&part(state).fill).ok_or("no solid fill");
                let line = outline_color(&part(state.difference(WidgetState::HOVER)).stroke)
                    .ok_or("no uniform line")?;
                let paint = line.with_alpha(line.a * alpha);
                let layered = eight_bit(kcu_overlay(rgba(fill(with)?), rgba(paint)));
                assert_eq!(layered, fill(state)?, "{state:?}");
            }
        }
    }
    Ok(())
}

/// Core C9.1 (design run 10, G2; kde-more.md K208): kde-breeze states `checked_fill_alpha` 0.3,
/// `highlightBackgroundAlpha`, on the check box and the radio button in both schemes; no other
/// preset states one.
#[test]
fn only_kde_breeze_states_a_checked_fill_alpha() {
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(*preset).resolve(&ctx);
            let expected = (*preset == Preset::KdeBreeze).then_some(0.3);
            assert_eq!(theme.checkbox.checked_fill_alpha, expected, "{preset:?}");
            assert_eq!(theme.radio.checked_fill_alpha, expected, "{preset:?}");
        }
    }
}

/// Core C10.3 (design run 11b; kde-more.md K211): kde-breeze states that the hover line lies over
/// the indicator's line, on the check box and the radio button in both schemes; no other preset
/// states it.
#[test]
fn only_kde_breeze_states_a_hover_line_over_the_line() {
    for preset in Preset::ALL {
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(*preset).resolve(&ctx);
            let expected = (*preset == Preset::KdeBreeze).then_some(true);
            assert_eq!(theme.checkbox.hover_line_over, expected, "{preset:?}");
            assert_eq!(theme.radio.hover_line_over, expected, "{preset:?}");
        }
    }
}

/// Core C9.3 (design run 10, G8; kde-more.md K199): the focused handle's alpha, and the hovered
/// handle's off the bar, set as Breeze sets it, 0.7 (45875 of 65535) and then halved: 22938, where
/// 0.35 at once is 22937; the three other handle alphas are Breeze's 11469, 16384 and 32768 as
/// they are. The paint (250, 30, 110) over black at that alpha is (88, 11, 39), at 0.35 at once
/// (87, 10, 38) (computed from `kcu_overlay`'s formulas, design run 10).
#[test]
fn the_focused_handle_s_alpha_is_set_in_breeze_s_two_steps() {
    let stored = |alpha: f32| (f64::from(alpha) * 65535.0).round();
    assert_eq!(stored(scrollbar_focused_handle_alpha()), 22938.0);
    assert_eq!(stored(0.35), 22937.0);
    assert_eq!(
        [
            SCROLLBAR_IDLE_HANDLE_ALPHA,
            SCROLLBAR_BAR_HOVER_HANDLE_ALPHA,
            SCROLLBAR_HANDLE_ALPHA
        ]
        .map(stored),
        [11469.0, 16384.0, 32768.0]
    );
    let (black, paint) = (hex(0x000000), Color::from_srgb8(250, 30, 110, u8::MAX));
    assert_eq!(
        overlay(black, paint, scrollbar_focused_handle_alpha()),
        Color::from_srgb8(88, 11, 39, u8::MAX)
    );
    assert_eq!(
        overlay(black, paint, 0.35),
        Color::from_srgb8(87, 10, 38, u8::MAX)
    );
    // Breeze Light and Dark unchanged: the four handle colours derived again from their own
    // settings.
    for (breeze, colours) in [
        (LIGHT, [0xb1d9ef, 0xcbcdcd, 0xbcbebf, 0x96cfed]),
        (DARK, [0x2a546b, 0x46494b, 0x57595b, 0x2f6888]),
    ] {
        let mut c = breeze;
        derive(
            &mut c,
            &Settings::in_force(&breeze),
            Recompute::WhereEveryInputIsLaid,
        );
        let [focused, idle, bar_hover, focused_bar_hover] = colours.map(hex);
        assert_eq!(c.scrollbar_thumb_focused, Some(focused));
        assert_eq!(c.scrollbar_thumb_hover_bar_out, focused);
        assert_eq!(c.scrollbar_thumb, idle);
        assert_eq!(c.scrollbar_thumb_bar_hover, Some(bar_hover));
        assert_eq!(c.scrollbar_thumb_focused_bar_hover, Some(focused_bar_hover));
    }
}

/// Core C9.4 (design run 10, G7; kde-measure/run10-pre G7, `g7_m2.py`, `out_m2_g7_{light,dark}_x1_r{1,2,3}`):
/// a checkable push button checked under the pointer is filled #e1e1e2 / #43464a in the
/// Highlight line #3daee9, no shadow; checked and pressed, #c3e5f6 / #2f5368 in the same line
/// (kde-more.md K210).
#[test]
fn a_checked_button_under_the_pointer_and_pressed_is_breeze_s() -> TestResult {
    let (checked, hover, pressed) = (
        WidgetState::CHECKED,
        WidgetState::HOVER,
        WidgetState::PRESSED,
    );
    for (theme, c, hovered, held) in both_schemes()
        .into_iter()
        .zip([(LIGHT, 0xe1e1e2, 0xc3e5f6), (DARK, 0x43464a, 0x2f5368)])
        .map(|(theme, (c, hovered, held))| (theme, c, hovered, held))
    {
        let body = theme.button.body(ButtonQuery::new(checked | hover));
        assert_eq!(solid(&body.fill), Some(hex(hovered)));
        assert_eq!(outline_color(&body.stroke), Some(c.selection_background));
        assert_eq!(c.selection_background, hex(0x3daee9));
        assert!(body.shadows.as_deref().is_none_or(<[_]>::is_empty));
        let body = theme.button.body(ButtonQuery::new(checked | pressed));
        assert_eq!(solid(&body.fill).ok_or("no solid fill")?, hex(held));
        assert_eq!(outline_color(&body.stroke), Some(hex(0x3daee9)));
        assert!(body.shadows.as_deref().is_none_or(<[_]>::is_empty));
    }
    Ok(())
}

/// The current item's focus rectangle (kde-more.md K267, measured): in a
/// focused view, on an unselected current item alone, a 1 px line in
/// Window.lighter(110), #23262a in dark, its corners rounded, the same in a
/// list and a table; with `SELECTED` or without the focus, none.
#[test]
fn the_current_item_s_focus_rectangle_is_breeze_s() {
    let [light, dark] = both_schemes();
    for variant in [ListVariant::Plain, ListVariant::Table] {
        let item_focus = |theme: &ResolvedTheme, state| {
            theme.list.item_focus(ListQuery::from(variant).state(state))
        };
        let part = item_focus(&dark, WidgetState::FOCUSED);
        assert_eq!(part.stroke, pen_line(1.0, hex(0x23262a)), "{variant:?}");
        assert_eq!(part.fill, Paint::None);
        assert!(part.stated.contains(PartStated::FILL));
        assert_eq!(part.margin, Edges::new(1.0, 2.0, 1.0, 2.0));
        assert_eq!(part.corners, Corners::uniform(5.0));
        for state in [
            WidgetState::FOCUS_VISIBLE,
            WidgetState::FOCUSED | WidgetState::HOVER,
        ] {
            assert_eq!(item_focus(&dark, state), part, "{variant:?} {state:?}");
        }
        for theme in [&light, &dark] {
            for state in [
                WidgetState::FOCUSED | WidgetState::SELECTED,
                WidgetState::NONE,
            ] {
                let none = item_focus(theme, state);
                assert_eq!(none.stroke, Stroke::None, "{variant:?} {state:?}");
                assert!(none.stated.contains(PartStated::STROKE));
            }
        }
        // In light the line is the view's Base, so nothing shows.
        let line = outline_color(&item_focus(&light, WidgetState::FOCUSED).stroke);
        assert_eq!(line, solid(&light.list.container(variant).fill));
        assert_eq!(line, Some(hex(0xffffff)));
    }
}

/// The focus rectangle on a disabled current item (kde-more.md K275 (1), (5), measured): in a
/// focused view, on an unselected disabled item, K267's line in the Disabled group's
/// Window.lighter(110), #222528 in dark and #fafcfe in light, in a list and a table alike; with
/// `SELECTED`, or without the focus, none; an enabled item's line unchanged.
#[test]
fn a_disabled_current_item_s_focus_rectangle_is_breeze_s() {
    // The line is the held `list_selected_disabled_hover`, lightened by the hover's factor.
    assert_eq!(LIST_ITEM_FOCUS_LIGHTER, LIST_SELECTED_HOVER_LIGHTER);
    let disabled = WidgetState::DISABLED;
    for (theme, [enabled, measured]) in both_schemes()
        .iter()
        .zip([[0xffffff, 0xfafcfe], [0x23262a, 0x222528]])
    {
        let scheme = theme.context.scheme;
        for variant in [ListVariant::Plain, ListVariant::Table] {
            let item_focus = |state| theme.list.item_focus(ListQuery::from(variant).state(state));
            let shown = item_focus(WidgetState::FOCUSED);
            assert_eq!(shown.stroke, pen_line(1.0, hex(enabled)), "{scheme:?}");
            let part = item_focus(WidgetState::FOCUSED | disabled);
            let line = pen_line(1.0, hex(measured));
            assert_eq!(part.stroke, line, "{scheme:?} {variant:?}");
            assert_eq!(
                part,
                PartStyle {
                    stroke: line,
                    ..shown
                },
                "{scheme:?} {variant:?}"
            );
            for state in [
                WidgetState::FOCUS_VISIBLE | disabled,
                WidgetState::FOCUSED | disabled | WidgetState::HOVER,
            ] {
                assert_eq!(item_focus(state), part, "{scheme:?} {variant:?} {state:?}");
            }
            for state in [
                WidgetState::FOCUSED | disabled | WidgetState::SELECTED,
                disabled,
            ] {
                let none = item_focus(state);
                assert_eq!(
                    none.stroke,
                    Stroke::None,
                    "{scheme:?} {variant:?} {state:?}"
                );
                assert!(none.stated.contains(PartStated::STROKE));
            }
        }
    }
}

/// K267's cells, `[left, top, right, bottom]` inclusive, and the rectangle
/// measured in each: a framed list's row 1, an unframed list's row 0, a
/// tree's cell (1, 0) and a table's cell (1, 1).
#[test]
fn the_current_item_s_focus_rectangle_lies_where_k267_measured_it() {
    let [_, dark] = both_schemes();
    for (variant, cell, measured) in [
        (ListVariant::Plain, [2, 26, 197, 49], [4, 27, 195, 48]),
        (ListVariant::Plain, [0, 0, 199, 24], [2, 1, 197, 23]),
        (ListVariant::Plain, [22, 56, 101, 79], [24, 57, 99, 78]),
        (ListVariant::Table, [123, 62, 221, 90], [125, 63, 219, 89]),
    ] {
        let query = ListQuery::from(variant).state(WidgetState::FOCUSED);
        let Edges {
            top,
            right,
            bottom,
            left,
        } = dark.list.item_focus(query).margin;
        let [x0, y0, x1, y1] = cell.map(|v: i16| f32::from(v));
        let got = [x0 + left, y0 + top, x1 - right, y1 - bottom];
        assert_eq!(got, measured.map(|v: i16| f32::from(v)), "{cell:?}");
    }
}

/// The sidebar's focus rectangle (kde-more.md K278, measured; K267, K275): KPageView's page list,
/// a list view, draws K267's rectangle on its current, unselected item while it holds the focus,
/// 1 px in #23262a in dark and Base #ffffff in light, where nothing shows; none on a selected item
/// or without the focus; on a disabled current item K275's line, #222528 in dark and #fafcfe in
/// light, measured on a list (the sidebar's not measured). The part is the list's.
#[test]
fn the_sidebar_s_current_item_s_focus_rectangle_is_breeze_s() {
    let disabled = WidgetState::DISABLED;
    for (theme, [enabled, measured]) in both_schemes()
        .iter()
        .zip([[0xffffff, 0xfafcfe], [0x23262a, 0x222528]])
    {
        let scheme = theme.context.scheme;
        let item_focus = |state| theme.sidebar.item_focus(state);
        let part = item_focus(WidgetState::FOCUSED);
        assert_eq!(part.stroke, pen_line(1.0, hex(enabled)), "{scheme:?}");
        for state in [
            WidgetState::FOCUSED,
            WidgetState::FOCUSED | disabled,
            WidgetState::FOCUSED | WidgetState::SELECTED,
        ] {
            assert_eq!(
                item_focus(state),
                theme.list.item_focus(ListQuery::new(state)),
                "{scheme:?} {state:?}"
            );
        }
        for state in [
            WidgetState::FOCUS_VISIBLE,
            WidgetState::FOCUSED | WidgetState::HOVER,
        ] {
            assert_eq!(item_focus(state), part, "{scheme:?} {state:?}");
        }
        let line = pen_line(1.0, hex(measured));
        for state in [
            WidgetState::FOCUSED | disabled,
            WidgetState::FOCUS_VISIBLE | disabled,
            WidgetState::FOCUSED | disabled | WidgetState::HOVER,
        ] {
            assert_eq!(
                item_focus(state),
                PartStyle {
                    stroke: line.clone(),
                    ..part.clone()
                },
                "{scheme:?} {state:?}"
            );
        }
        for state in [
            WidgetState::FOCUSED | WidgetState::SELECTED,
            WidgetState::FOCUS_VISIBLE | WidgetState::SELECTED | WidgetState::HOVER,
            WidgetState::FOCUSED | disabled | WidgetState::SELECTED,
            WidgetState::NONE,
            WidgetState::HOVER,
            WidgetState::UNFOCUSED_VIEW,
            disabled,
        ] {
            let none = item_focus(state);
            assert_eq!(none.stroke, Stroke::None, "{scheme:?} {state:?}");
            assert!(none.stated.contains(PartStated::STROKE));
        }
    }
}

/// K278's cells, `[left, top, right, bottom]` inclusive, and the rectangle measured in each, in
/// dark: the `FlatList` face's row 0 (x 0 to 298, y 0 to 25), whose item's box begins the item's
/// leading margin and padding before the text, past the 16 px icon, so the rectangle's leading
/// line stands at the cell + 24; the `List` face's row 0 (x 0 to 115, y 0 to 59), its icon above
/// the text, the rectangle 2 inside both sides.
#[test]
fn the_sidebar_s_focus_rectangle_lies_where_k278_measured_it() -> TestResult {
    let [_, dark] = both_schemes();
    let sidebar = &dark.sidebar;
    let Edges {
        top,
        right,
        bottom,
        left,
    } = sidebar.item_focus(WidgetState::FOCUSED).margin;
    let item = sidebar.item(WidgetState::NONE);
    let icon = sidebar.item_icon(WidgetState::NONE).size;
    let inset = sidebar.icon_inset.ok_or("no icon inset")?;
    let gap = sidebar.icon_text_gap.ok_or("no icon text gap")?;
    let [x0, y0, x1, y1] = [0.0, 0.0, 298.0, 25.0];
    let text = x0 + item.margin.left + inset + icon + gap;
    let start = text - item.margin.left - item.padding.left;
    assert_eq!(
        [start + left, y0 + top, x1 - right, y1 - bottom],
        [24.0, 1.0, 296.0, 24.0]
    );
    let [x0, y0, x1, y1] = [0.0, 0.0, 115.0, 59.0];
    assert_eq!(
        [x0 + left, y0 + top, x1 - right, y1 - bottom],
        [2.0, 1.0, 113.0, 58.0]
    );
    Ok(())
}

/// Every other preset leaves the current item's focus rectangle unstated.
#[test]
fn only_kde_breeze_states_the_current_item_s_focus_rectangle() {
    for preset in Preset::ALL {
        if *preset == Preset::KdeBreeze {
            continue;
        }
        for ctx in [ThemeContext::light(), ThemeContext::dark()] {
            let theme = Theme::preset(*preset).resolve(&ctx);
            for state in [
                WidgetState::NONE,
                WidgetState::FOCUSED,
                WidgetState::FOCUS_VISIBLE | WidgetState::HOVER,
                WidgetState::FOCUSED | WidgetState::SELECTED,
            ] {
                for variant in [ListVariant::Plain, ListVariant::Table] {
                    let query = ListQuery::from(variant).state(state);
                    assert_eq!(
                        theme.list.item_focus(query),
                        PartStyle::default(),
                        "{preset:?} {state:?} {variant:?}"
                    );
                }
                assert_eq!(
                    theme.sidebar.item_focus(state),
                    PartStyle::default(),
                    "{preset:?} {state:?}"
                );
            }
        }
    }
}

/// A hovered or pressed auto-raised tool button draws its icon in the KDE
/// icon engine's Active mode, its checked one too, the label's #232629 as
/// #595d61 in light and #fcfcfc as #fdfdfd in dark (kde-more.md K268,
/// measured); disabled, the disabled icon wins; a push button, flat or not,
/// keeps its icon under the pointer.
#[test]
fn a_hovered_tool_button_s_icon_is_lightened() {
    for (theme, c, active) in both_schemes()
        .iter()
        .zip([(LIGHT, 0x595d61), (DARK, 0xfdfdfd)])
        .map(|(theme, (c, active))| (theme, c, active))
    {
        let scheme = theme.context.scheme;
        assert_eq!(lightened(c.window_foreground), hex(active));
        for state in [
            WidgetState::HOVER,
            WidgetState::PRESSED,
            WidgetState::HOVER | WidgetState::PRESSED,
            WidgetState::CHECKED | WidgetState::HOVER,
            WidgetState::CHECKED | WidgetState::PRESSED,
        ] {
            let icon = theme.toolbar.button_icon(state);
            assert_eq!(icon.color, hex(active), "{scheme:?} {state:?}");
            assert_eq!(icon.rendering_mode, IconRenderingMode::Lightened);
            assert!(
                icon.from_state
                    .contains(IconStated::COLOR | IconStated::RENDERING_MODE)
            );
            let disabled = WidgetState::DISABLED;
            assert_eq!(
                theme.toolbar.button_icon(disabled | state),
                theme.toolbar.button_icon(disabled),
                "{scheme:?} {state:?}"
            );
        }
        for state in [WidgetState::NONE, WidgetState::CHECKED] {
            let icon = theme.toolbar.button_icon(state);
            assert_eq!(icon.rendering_mode, IconRenderingMode::Monochrome);
            assert!(!icon.stated.contains(IconStated::COLOR), "{state:?}");
        }
        for query in [ButtonQuery::new, flat] {
            assert_eq!(
                theme.button.icon(query(WidgetState::HOVER)),
                theme.button.icon(query(WidgetState::NONE)),
                "{scheme:?}"
            );
        }
    }
}

/// One frame probe FP recorded (`kde-measure/batch/frame-pen-rows.md`): the part as resolved, the
/// box's offset inside the row's reference rectangle (a check box's or a radio button's 16 px box
/// 2 inside its 20 px cell, else 0), the inset of the pen's path in that rectangle, the pen, and
/// the path's radius where the part states its corners (`None` for the grooves' 3.0 x 2.5 arcs,
/// which a circular radius cannot state, and for the round radio and handle, whose circle is not
/// the corners').
struct RecordedFrame {
    name: &'static str,
    part: PartStyle,
    box_offset: f32,
    inset: f32,
    pen: f32,
    path_radius: Option<f32>,
}

/// Every K215 part probe FP recorded lies where Breeze strokes it: its margin and the stroke's
/// centre line (`stroke_inset`, half the width where unstated) sum to the recorded path's inset
/// on every side, exactly in f32; the pen is the recorded one; the corner radius less the inset
/// is the recorded path radius (`reviews/design-pen-inset.md` §6, test 1). Light and dark lay the
/// same frames.
#[test]
fn k215_paths_are_the_recorded_ones() {
    use crate::{QtPath, QtPathElement};
    let mut misses = Vec::new();
    for context in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&context);
        let frame = |name, part, box_offset, inset, pen, path_radius| RecordedFrame {
            name,
            part,
            box_offset,
            inset,
            pen,
            path_radius,
        };
        let none = WidgetState::NONE;
        let frames = [
            frame(
                "button.body",
                theme.button.body(ButtonQuery::new(none)),
                0.0,
                1.5015,
                1.001,
                Some(4.5),
            ),
            frame(
                "toolbar.button hovered",
                theme.toolbar.button(WidgetState::HOVER),
                0.0,
                1.5015,
                1.001,
                Some(4.5),
            ),
            frame(
                "combo_box.field",
                theme.combo_box.field(none),
                0.0,
                1.5015,
                1.001,
                Some(4.5),
            ),
            frame(
                "combo_box.list",
                theme.combo_box.list(none),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "combo_box.item hovered",
                theme.combo_box.item(WidgetState::HOVER),
                0.0,
                0.5,
                1.0,
                Some(4.4995),
            ),
            frame(
                "input.field",
                theme.input.field(none),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "text_area.field",
                theme.text_area.field(none),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "list.container",
                theme
                    .list
                    .container(ListQuery::new(WidgetState::UNFOCUSED_VIEW)),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "list.container focused",
                theme.list.container(ListQuery::new(WidgetState::FOCUSED)),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "list.highlight selected",
                theme.list.highlight(ListQuery::new(WidgetState::SELECTED)),
                0.0,
                1.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "list.highlight hovered",
                theme.list.highlight(ListQuery::new(
                    WidgetState::HOVER | WidgetState::UNFOCUSED_VIEW,
                )),
                0.0,
                1.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "sidebar.item selected",
                theme
                    .sidebar
                    .item(WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW),
                0.0,
                1.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "sidebar.item hovered",
                theme.sidebar.item(WidgetState::HOVER),
                0.0,
                1.5005,
                1.0,
                Some(4.5),
            ),
            // probe FP2 (kde-measure/batch/frame-pen2-rows.md): a table's and a tree's frame as the
            // list's, a tree's rows as the list's, the focused side bar's selected row, the combo
            // box's current row in every state it is drawn
            frame(
                "list.container table",
                theme.list.container(
                    ListQuery::from(ListVariant::Table).state(WidgetState::UNFOCUSED_VIEW),
                ),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "list.container table focused",
                theme
                    .list
                    .container(ListQuery::from(ListVariant::Table).state(WidgetState::FOCUSED)),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "list.highlight selected, unfocused view",
                theme.list.highlight(ListQuery::new(
                    WidgetState::SELECTED | WidgetState::UNFOCUSED_VIEW,
                )),
                0.0,
                1.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "sidebar.item selected, focused view",
                theme.sidebar.item(WidgetState::SELECTED),
                0.0,
                1.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "combo_box.item selected",
                theme.combo_box.item(WidgetState::SELECTED),
                0.0,
                0.5,
                1.0,
                Some(4.4995),
            ),
            frame(
                "group_box.container",
                theme.group_box.container(none),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "menu.panel",
                theme.menu.panel(none),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "menu.item active",
                theme.menu.item(WidgetState::HOVER),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "tooltip.panel",
                theme.tooltip.panel.clone(),
                0.0,
                0.5005,
                1.0,
                Some(4.5),
            ),
            frame(
                "checkbox.indicator",
                theme.checkbox.indicator(none),
                2.0,
                2.5005,
                1.001,
                Some(4.0),
            ),
            frame(
                "radio.indicator",
                theme.radio.indicator(none),
                2.0,
                2.5,
                1.001,
                // its corners unstated: the circle is not the corners' (7.5 = 16 / 2 − 0.5)
                None,
            ),
            frame(
                "slider.thumb",
                theme.slider.thumb(none),
                0.0,
                1.5005,
                1.001,
                // the round handle's: 18 / 2 − 0.5005
                Some(8.4995),
            ),
            frame(
                "slider.track",
                theme.slider.track(none),
                0.0,
                0.5,
                1.001,
                None,
            ),
            frame(
                "slider.active_track",
                theme.slider.active_track(none),
                0.0,
                0.5,
                1.001,
                None,
            ),
            frame(
                "progress_bar.track",
                theme.progress_bar.track(none),
                0.0,
                0.5,
                1.001,
                None,
            ),
            frame(
                "progress_bar.fill",
                theme.progress_bar.fill(none),
                0.0,
                0.5,
                1.001,
                None,
            ),
        ];
        for RecordedFrame {
            name,
            part,
            box_offset,
            inset,
            pen,
            path_radius,
        } in frames
        {
            let Stroke::Uniform { width, .. } = part.stroke else {
                misses.push(format!("{name}: not a uniform stroke: {:?}", part.stroke));
                continue;
            };
            if width != pen {
                misses.push(format!("{name}: pen {width}, recorded {pen}"));
            }
            let centre = part.stroke_inset.unwrap_or(width / 2.0);
            let margin = part.margin;
            for (side, m) in [
                ("top", margin.top),
                ("right", margin.right),
                ("bottom", margin.bottom),
                ("left", margin.left),
            ] {
                // the active track's right end is the handle's, not a frame's
                let skipped = name == "slider.active_track" && side == "right";
                // the combo box's list: its box is the field's visible box, 1 inside the popup at
                // either side (`COMBO_LIST_SIDE_MARGIN`)
                let sideways = matches!(side, "left" | "right");
                let box_offset = if name == "combo_box.list" && sideways {
                    1.0
                } else {
                    box_offset
                };
                if !skipped && box_offset + m + centre != inset {
                    misses.push(format!(
                        "{name} {side}: margin {m} and centre {centre}, recorded {inset}"
                    ));
                }
            }
            if let Some(path_radius) = path_radius {
                let CornerRadius::Uniform(outline) = part.corners.radius else {
                    misses.push(format!("{name}: corners {:?}", part.corners.radius));
                    continue;
                };
                if outline - centre != path_radius {
                    misses.push(format!(
                        "{name}: radius {outline} less {centre}, recorded {path_radius}"
                    ));
                }
            }
        }
        // the round parts, the radio's corners unstated: half the box's side less the inset is the
        // recorded circle's radius (FP: the radio 7.5, the slider's handle 8.4995)
        for (name, part, path_radius) in [
            ("radio.indicator", theme.radio.indicator(none), 7.5),
            ("slider.thumb", theme.slider.thumb(none), 8.4995),
        ] {
            let width = match part.stroke {
                Stroke::Uniform { width, .. } => width,
                _ => f32::NAN,
            };
            let centre = part.stroke_inset.unwrap_or(width / 2.0);
            let side = part.min_size[0].filter(|_| part.min_size == part.max_size);
            if side.map(|side| side / 2.0 - centre) != Some(path_radius) {
                misses.push(format!(
                    "{name}: side {side:?} and centre {centre}, recorded {path_radius}"
                ));
            }
        }
        // the selected tab (G1, kde-more.md K440): the 1.001 pen on a path 0.5005 inside its
        // sides and top, its upper corners of radius 4.5
        let tab = theme.tab.tab(WidgetState::SELECTED);
        let top = match tab.corners.radius {
            CornerRadius::PerCorner {
                top_left,
                top_right,
                ..
            } if top_left == top_right => Some(top_left),
            _ => None,
        };
        let tab_pen = match &tab.stroke {
            Stroke::Complex(sides) => sides.top.width,
            _ => f32::NAN,
        };
        let tab_centre = tab.stroke_inset.unwrap_or(tab_pen / 2.0);
        if (tab_pen, tab_centre, top.map(|r| r - tab_centre)) != (1.001, 0.5005, Some(4.5)) {
            misses.push(format!(
                "tab.tab selected: pen {tab_pen}, centre {tab_centre}, corners {:?}",
                tab.corners.radius
            ));
        }
        // the scroll bar's thumb, at rest and hovered: the 1.001 pen 0.5005 inside the slider's
        // rectangle along it; across it the path 7.5005 and 6.5005 inside the 21 px bar, so the
        // thumb as wide as the bar less those and twice the centre
        for state in [WidgetState::NONE, WidgetState::HOVER] {
            let query = StyleQuery::new(state).orientation(Orientation::Vertical);
            let thumb = theme.scrollbar.thumb(query);
            let width = match thumb.stroke {
                Stroke::Uniform { width, .. } => width,
                _ => f32::NAN,
            };
            let centre = thumb.stroke_inset.unwrap_or(width / 2.0);
            let across = thumb.min_size[0].filter(|_| thumb.min_size == thumb.max_size);
            let along = thumb.margin.top + centre;
            let recorded = 21.0 - 7.5005 - 6.5005 + 2.0 * centre;
            if width != 1.001 || along != 0.5005 || !across.is_some_and(|w| about(w, recorded)) {
                misses.push(format!(
                    "scrollbar.thumb {state:?}: pen {width}, along {along}, across {across:?}"
                ));
            }
            // its corners: the path's radius, the corners less the inset, cut on each axis to half
            // that side of the path's box as `drawRoundedRect` cuts it: FP2's quarter ellipses,
            // 3.4995 across and 4.0 along, in FP2's 32 px handle
            let radius = match thumb.corners.radius {
                CornerRadius::Uniform(r) => f64::from(r - centre),
                _ => f64::NAN,
            };
            let side = f64::from(across.unwrap_or(f32::NAN) - 2.0 * centre);
            let length = 32.0 - 2.0 * f64::from(centre);
            let at = f64::from(centre);
            let arcs: Vec<[f64; 2]> =
                QtPath::rounded_rect([at, at, side, length], [radius, radius])
                    .map(|path| {
                        let mut from = [0.0; 2];
                        let mut arcs = Vec::new();
                        for element in path.elements() {
                            match *element {
                                QtPathElement::MoveTo(to) | QtPathElement::LineTo(to) => from = to,
                                QtPathElement::CubicTo(_, _, to) => {
                                    arcs.push([(to[0] - from[0]).abs(), (to[1] - from[1]).abs()]);
                                    from = to;
                                }
                            }
                        }
                        arcs
                    })
                    .unwrap_or_default();
            let recorded_arc =
                |arc: &[f64; 2]| (arc[0] - 3.4995).abs() < 1e-6 && (arc[1] - 4.0).abs() < 1e-6;
            if arcs.len() != 4 || !arcs.iter().all(recorded_arc) {
                misses.push(format!("scrollbar.thumb {state:?}: arcs {arcs:?}"));
            }
        }
        // the shadows under the push button and the combo box's field, the parts that state one
        // (FP's shadow rows, the tool button that is not auto-raised the same): the frame's pen
        // one 1.001 lower, 0.5005 from the widget's bottom
        for (name, part) in [
            ("button.body", theme.button.body(ButtonQuery::new(none))),
            ("combo_box.field", theme.combo_box.field(none)),
        ] {
            let offsets: Vec<f32> = part
                .shadows
                .iter()
                .flat_map(|layers| layers.iter())
                .map(|layer| layer.offset_y)
                .collect();
            if offsets != [1.001] {
                misses.push(format!("{name} shadow offsets {offsets:?}"));
            }
        }
        // a table's cells (probe FP2): Breeze's pen of 1 centred on the cell's edge, clipped to
        // the cell, hovered and selected, so the band drawn 0 to 0.5 inside the cell (K217)
        let pointed = WidgetState::HOVER;
        let selected = WidgetState::SELECTED;
        for state in [
            pointed,
            pointed | WidgetState::UNFOCUSED_VIEW,
            selected,
            selected | WidgetState::UNFOCUSED_VIEW,
            selected | pointed,
            selected | pointed | WidgetState::UNFOCUSED_VIEW,
            selected | WidgetState::DISABLED,
        ] {
            let cell = theme
                .list
                .highlight(ListQuery::from(ListVariant::Table).state(state));
            let band = match (&cell.stroke, cell.stroke_inset, cell.clip) {
                (Stroke::Uniform { width, .. }, Some(inset), Some(PartClip::DevicePixelBox)) => {
                    Some([(inset - width / 2.0).max(0.0), inset + width / 2.0])
                }
                _ => None,
            };
            if band != Some([0.0, 0.5]) {
                misses.push(format!(
                    "list.highlight table {state:?}: stroke {:?}, inset {:?}",
                    cell.stroke, cell.stroke_inset
                ));
            }
        }
    }
    assert!(misses.is_empty(), "{misses:#?}");
}

/// `RasterRule::QtRaster`'s aliased pen at scale 1 and above, as its doc states it, the device
/// pixels whose centre lies in the half-open box `(s (a − 1/2), s (b + 1/2)]` on each axis, gives
/// kde-more.md K252's tab underline at 10 pt at scale 1 (row 26, columns 114 to 141) and K164's at
/// scale 2 (device rows 51 and 52, columns 227 to 282); the closed box would paint two rows at 1.
/// The box is the doc's arithmetic, checked against the rows in this test; no crate code computes
/// it, so the test holds the doc to the rows and the preset to the variant, nothing more.
#[test]
fn the_raster_rule_s_aliased_pen_paints_k252_s_and_k164_s_pixels() {
    assert_eq!(
        Theme::preset(Preset::KdeBreeze)
            .resolve_current()
            .layout
            .raster_rule,
        Some(crate::RasterRule::QtRaster)
    );
    let painted = |s: f64, a: f64, b: f64, closed: bool| -> Vec<i64> {
        (0..2000_i64)
            .filter(|&j| {
                let centre = j as f64 + 0.5;
                let (low, high) = (s * (a - 0.5), s * (b + 0.5));
                if closed {
                    low <= centre && centre <= high
                } else {
                    low < centre && centre <= high
                }
            })
            .collect()
    };
    let ends = |v: Vec<i64>| (v.first().copied(), v.last().copied(), v.len());
    assert_eq!(
        ends(painted(1.0, 26.0, 26.0, false)),
        (Some(26), Some(26), 1)
    );
    assert_eq!(
        ends(painted(1.0, 114.0, 141.0, false)),
        (Some(114), Some(141), 28)
    );
    assert_eq!(
        ends(painted(2.0, 26.0, 26.0, false)),
        (Some(51), Some(52), 2)
    );
    assert_eq!(
        ends(painted(2.0, 114.0, 141.0, false)),
        (Some(227), Some(282), 56)
    );
    assert_eq!(
        ends(painted(1.0, 26.0, 26.0, true)),
        (Some(25), Some(26), 2)
    );
}

/// `tag.remove_gap`, measured from the text's box, the advance rounded up to a whole logical
/// pixel with the text centred in it, gives kde-more.md K756's gaps from the advance's end, 4.28
/// ("Tag"), 4.26 ("Wolf"), 4.19 ("Hello world") and 4.30 ("fff"), from their advances. The
/// rounding is the doc's arithmetic, checked against the row in this test; no crate code computes
/// it, so the test holds the doc to the row and the preset to the value, nothing more.
#[test]
fn a_tag_s_remove_gap_stands_as_k756_read() {
    let gap = Theme::preset(Preset::KdeBreeze)
        .resolve_current()
        .tag
        .remove_gap
        .map(f64::from);
    assert_eq!(gap, Some(4.0));
    for (advance, from_advance) in [
        (21.4375, 4.28),
        (29.484375, 4.26),
        (69.625, 4.19),
        (15.40625, 4.30),
    ] {
        let read = gap.map(|gap| gap + (f64::ceil(advance) - advance) / 2.0);
        assert_eq!(
            read.map(|read| (read * 100.0).round() / 100.0),
            Some(from_advance),
            "advance {advance}"
        );
    }
}

/// `message.icon_centred_up_to` and the centred place its doc states give kde-more.md K757's and
/// K758's icon rows: y 10, 11, 11, 12, 12, 13 beside texts 32 to 37 high (an odd spare's half
/// pixel down, the content's top 5), y 10 beside a shorter text (the content 32 high), and y 9
/// (the top + 4) from 38 up. The place is the doc's arithmetic, checked against the rows in this
/// test; no crate code computes it, so the test holds the doc to the rows and the preset to the
/// value, nothing more.
#[test]
fn a_message_s_icon_stands_as_k757_and_k758_read() {
    let up_to = Theme::preset(Preset::KdeBreeze)
        .resolve_current()
        .message
        .icon_centred_up_to;
    assert_eq!(up_to, Some(37.0));
    let icon_y = |text: f32| -> Option<f32> {
        up_to.map(|up_to| {
            if text <= up_to {
                5.0 + ((text.max(32.0) - 22.0) / 2.0).ceil()
            } else {
                9.0
            }
        })
    };
    for (text, y) in [
        (18.0, 10.0),
        (32.0, 10.0),
        (33.0, 11.0),
        (34.0, 11.0),
        (35.0, 12.0),
        (36.0, 12.0),
        (37.0, 13.0),
        (38.0, 9.0),
        (39.0, 9.0),
        (484.0, 9.0),
    ] {
        assert_eq!(icon_y(text), Some(y), "text {text}");
    }
}

/// `ProgressLabelLayout::QProgressBar`'s percent, cut and not rounded as its doc states, gives
/// kde-more.md K761's texts; rounded, it would not at 335, 336, 665 to 667 and 995 to 999 of
/// 1000. The cut is the doc's arithmetic, checked against the row in this test; no crate code
/// computes it, so the test holds the doc to the row and the preset to the variant, nothing more.
#[test]
fn the_progress_percent_is_cut_as_k761_read() {
    assert_eq!(
        Theme::preset(Preset::KdeBreeze)
            .resolve_current()
            .progress_bar
            .label_layout,
        Some(crate::ProgressLabelLayout::QProgressBar)
    );
    let cut = |value: f64, min: f64, max: f64| ((value - min) * 100.0 / (max - min)).floor();
    for (value, min, max, shown) in [
        (335.0, 0.0, 1000.0, 33.0),
        (336.0, 0.0, 1000.0, 33.0),
        (665.0, 0.0, 1000.0, 66.0),
        (667.0, 0.0, 1000.0, 66.0),
        (995.0, 0.0, 1000.0, 99.0),
        (999.0, 0.0, 1000.0, 99.0),
        (1000.0, 0.0, 1000.0, 100.0),
        (5.0, 0.0, 1000.0, 0.0),
        (10.0, 0.0, 1000.0, 1.0),
        (1.0, 0.0, 3.0, 33.0),
        (2.0, 0.0, 3.0, 66.0),
        (199.0, 0.0, 200.0, 99.0),
        (0.0, -500.0, 500.0, 50.0),
        (5.0, -500.0, 500.0, 50.0),
    ] {
        assert_eq!(cut(value, min, max), shown, "{value} of {min} to {max}");
    }
    assert_eq!((335.0_f64 * 100.0 / 1000.0).round(), 34.0);
}

/// A plain list's highlight states the device-pixel clip, its box the row less its margin of 1:
/// kde-more.md K765's clip (1, 73, 194, 22) from row 3's (0, 72, 196, 24), the clip K764's
/// recomputation took. K451 and K764 read the hovered row of an unfocused view alone; the hovered
/// row of a focused view and the selected row asserted here are the preset's extension of that
/// reading, which the clip on the highlight's base makes.
#[test]
fn a_list_row_s_highlight_is_clipped_as_k764_and_k765_read() {
    let theme = Theme::preset(Preset::KdeBreeze).resolve_current();
    for state in [
        WidgetState::HOVER,
        WidgetState::HOVER | WidgetState::UNFOCUSED_VIEW,
        WidgetState::SELECTED,
    ] {
        let part = theme
            .list
            .highlight(ListQuery::from(ListVariant::Plain).state(state));
        assert_eq!(part.clip, Some(PartClip::DevicePixelBox), "{state:?}");
        let m = part.margin;
        assert_eq!(
            (
                m.left,
                72.0 + m.top,
                196.0 - m.left - m.right,
                24.0 - m.top - m.bottom
            ),
            (1.0, 73.0, 194.0, 22.0),
            "{state:?}"
        );
    }
}

/// An editable combo box's open list stands as kde-more.md K909 read it: the popup of a plain
/// and of an editable box at the widget's x and width, its top 1 above the widget's bottom. The
/// list's margin counts from where the plain field stands, 1 inside the widget, so round the
/// editable field, the whole widget, it is 0 at the sides and 1 over the lower edge.
#[test]
fn an_editable_combo_box_s_list_stands_as_k909_read() {
    let theme = Theme::preset(Preset::KdeBreeze).resolve_current();
    let combo_box = &theme.combo_box;
    assert_eq!(combo_box.edit_list_as_plain, Some(true));
    let field = combo_box.field(WidgetState::NONE).margin;
    let list = combo_box.list(WidgetState::NONE).margin;
    assert_eq!(list.left + field.left, 0.0, "the leading side");
    assert_eq!(list.right + field.right, 0.0, "the trailing side");
    assert_eq!(list.top - field.bottom, -1.0, "below the widget's bottom");
}

/// The virtual KWin's run (kde-more.md K914 to K916): the title bar draws no line, active or
/// inactive; its caption layout is the icon, the caption, then minimise, maximise and close;
/// in an inactive window the Header set's background is its inactive one, #eff0f1 / #202326,
/// the text as in an active window, the active one #dee0e2 / #292c30.
#[test]
fn the_virtual_kwin_s_chrome_and_header_stand_as_read() {
    use crate::window::{CaptionButtonKind, WindowState};
    let maximized = WindowState {
        maximized: true,
        ..WindowState::default()
    };
    let trailing = [
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
        CaptionButtonKind::Close,
    ];
    for (ctx, active_bg, inactive_bg, text) in [
        (ThemeContext::light(), 0xdee0e2, 0xeff0f1, 0x232629),
        (ThemeContext::dark(), 0x292c30, 0x202326, 0xfcfcfc),
    ] {
        for (on, background) in [(true, active_bg), (false, inactive_bg)] {
            let theme =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(on));
            let header = theme.colors.header;
            assert_eq!(header.background, Some(hex(background)), "{on}");
            assert_eq!(header.foreground, Some(hex(text)), "{on}");
            for state in [WindowState::default(), maximized] {
                let bar = theme.window.title_bar(state);
                assert_eq!(bar.stroke, Stroke::None, "{on}");
                assert!(bar.stated.contains(PartStated::STROKE), "{on} {state:?}");
            }
            let layout = theme.window.caption_layout.as_ref();
            assert_eq!(
                layout.map(|l| &l.leading[..]),
                Some(&[CaptionButtonKind::WindowIcon][..]),
                "{on}"
            );
            assert_eq!(layout.map(|l| &l.trailing[..]), Some(&trailing[..]), "{on}");
        }
    }
}

/// The title bar's icon (kde-more.md K952, K953 as corrected 2026-12-25): a 20 x 20 box at
/// (4, 4) of the title bar, the icon drawn at 20, fitted by KWin's decoration, active and
/// inactive alike; a monochrome one in the Header set's text colour, its Inactive one in an
/// inactive window (K970 as corrected: #232629 light, #fcfcfc dark); the other caption buttons
/// at rest state no look but their box, margins, no fade and no transition, their glyphs a colour
/// and no fade (their box and margins K1109's, tested by
/// `the_caption_buttons_are_k1109_s_in_the_title_bar_s_direction`; their looks K1124 to K1127's,
/// by `the_caption_buttons_hover_and_press_as_q55_read`).
#[test]
fn the_title_bar_s_icon_stands_as_k952_read() {
    use crate::window::{CaptionButtonKind, WindowIconRule};
    for (ctx, ink) in [
        (ThemeContext::light(), 0x232629),
        (ThemeContext::dark(), 0xfcfcfc),
    ] {
        for on in [true, false] {
            let theme =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(on));
            let window = &theme.window;
            assert_eq!(
                window.window_icon_rule,
                Some(WindowIconRule::KWinDecoration),
                "{on}"
            );
            for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
                let icon_box = window.caption_button(CaptionButtonKind::WindowIcon, state);
                assert_eq!(
                    icon_box.min_size,
                    [Some(20.0), Some(20.0)],
                    "{on} {state:?}"
                );
                assert_eq!(
                    icon_box.max_size,
                    [Some(20.0), Some(20.0)],
                    "{on} {state:?}"
                );
                assert_eq!(
                    (icon_box.margin.top, icon_box.margin.left),
                    (4.0, 4.0),
                    "{on} {state:?}"
                );
                let margin = PartStated::MARGIN_TOP
                    | PartStated::MARGIN_RIGHT
                    | PartStated::MARGIN_BOTTOM
                    | PartStated::MARGIN_LEFT;
                assert_eq!(
                    icon_box.stated & margin,
                    PartStated::MARGIN_TOP | PartStated::MARGIN_LEFT,
                    "{on} {state:?}"
                );
                let icon = window.caption_icon(CaptionButtonKind::WindowIcon, state);
                assert_eq!(icon.size, 20.0, "{on} {state:?}");
                assert!(icon.stated.contains(IconStated::COLOR), "{on} {state:?}");
                assert_eq!(icon.color, hex(ink), "{on} {state:?}");
            }
            for kind in [
                CaptionButtonKind::Close,
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
            ] {
                let button = window.caption_button(kind, WidgetState::NONE);
                let shape = PartStated::from_bits_truncate(u32::MAX)
                    .difference(PartStated::MIN_SIZE | PartStated::MAX_SIZE)
                    .difference(PartStated::MARGIN_TOP | PartStated::MARGIN_RIGHT)
                    .difference(PartStated::TRANSITION | PartStated::FADES)
                    .difference(PartStated::STROKE);
                assert!((button.stated & shape).is_empty(), "{kind:?}");
                assert_eq!(button.stroke, Stroke::None, "{kind:?}");
                assert_eq!(
                    window.caption_icon(kind, WidgetState::NONE).stated,
                    IconStated::COLOR | IconStated::FADES,
                    "{kind:?}"
                );
            }
        }
    }
}

/// The title bar lies in its own direction (kde-more.md K952, K972 as corrected 2026-12-25):
/// where the title bar's direction is left to right, the icon's box 4 from the top and the left,
/// those two sides stated; where it is right to left, 4 from the top and the right (K972: x
/// 616..635 of 640), those two stated; the caption layout the same in every case, read in that direction. The
/// title bar's direction is `decoration_direction` where told, else the application's.
#[test]
fn the_title_bar_lies_in_its_own_direction_as_k972_read() {
    use crate::window::CaptionButtonKind;
    let margins = PartStated::MARGIN_TOP
        | PartStated::MARGIN_RIGHT
        | PartStated::MARGIN_BOTTOM
        | PartStated::MARGIN_LEFT;
    let ltr = (
        Edges::new(4.0, 0.0, 0.0, 4.0),
        PartStated::MARGIN_TOP | PartStated::MARGIN_LEFT,
    );
    let rtl = (
        Edges::new(4.0, 4.0, 0.0, 0.0),
        PartStated::MARGIN_TOP | PartStated::MARGIN_RIGHT,
    );
    let plain = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    for scheme in [Scheme::Light, Scheme::Dark] {
        for (direction, decoration, (margin, stated)) in [
            (Direction::Ltr, None, ltr),
            (Direction::Rtl, None, rtl),
            (Direction::Rtl, Some(Direction::Ltr), ltr),
            (Direction::Ltr, Some(Direction::Rtl), rtl),
        ] {
            let mut ctx = ThemeContext::default()
                .with_scheme(scheme)
                .with_direction(direction);
            if let Some(decoration) = decoration {
                ctx = ctx.with_decoration_direction(decoration);
            }
            let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
            let at = format!("{scheme:?} {direction:?} {decoration:?}");
            for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
                let icon_box = theme
                    .window
                    .caption_button(CaptionButtonKind::WindowIcon, state);
                assert_eq!(icon_box.margin, margin, "{at} {state:?}");
                assert_eq!(icon_box.stated & margins, stated, "{at} {state:?}");
            }
            assert_eq!(
                theme.window.caption_layout, plain.window.caption_layout,
                "{at}"
            );
        }
    }
}

/// An editable combo box's and a line edit's focus ring stand as K948 and K949 read them: the
/// plain box's band, 2 wide, its inner edge rounded by 5, in the same place, so 1 inside the
/// widget, the field the editable box and the line edit are, where the plain box's field stands
/// 1 inside it; no inner line; shown for the keyboard alone.
#[test]
fn an_editable_combo_box_s_and_a_line_edit_s_focus_ring_stand_as_k948_read() -> TestResult {
    for theme in both_schemes() {
        let edit = theme
            .combo_box
            .edit_focus
            .as_ref()
            .ok_or("no editable ring")?;
        let plain = theme
            .combo_box
            .field(WidgetState::NONE)
            .focus
            .ok_or("no plain ring")?;
        let Stroke::Uniform { width, color, .. } = edit.stroke else {
            return Err("the editable band is not one stroke".into());
        };
        let Stroke::Uniform {
            width: plain_width,
            color: plain_color,
            ..
        } = plain.stroke
        else {
            return Err("the plain band is not one stroke".into());
        };
        assert_eq!((width, plain_width), (2.0, 2.0));
        assert_eq!(color, plain_color);
        assert_eq!(edit.inner_stroke, Stroke::None);
        let plain_margin = theme.combo_box.field(WidgetState::NONE).margin;
        assert_eq!(plain_margin, Edges::all(1.0));
        assert_eq!((plain.offset, edit.offset), (0.0, -1.0));
        assert_eq!(edit.corners, Some(Corners::uniform(5.0)));
        assert_eq!(plain.corners, Some(Corners::uniform(5.0)));
        assert_eq!(edit.kind, FocusKind::Ring);
        assert_eq!(edit.trigger, Some(FocusTrigger::KeyboardOnly));
        let line_edit = theme
            .input
            .field(WidgetState::NONE)
            .focus
            .ok_or("no line edit ring")?;
        assert_eq!(&*line_edit, edit);
    }
    Ok(())
}

/// kde-more.md K1099 to K1105 (probe Q51): a table or list view in a Kirigami dialog's content
/// takes its place in the Tab order, its Tab and its Return from the dialog's interaction and
/// its own keys from the list's, so a connector's view there reads both, stated in both schemes.
#[test]
fn a_view_in_a_kirigami_dialog_reads_the_dialog_s_and_the_list_s_interaction() {
    for theme in both_schemes() {
        assert_eq!(
            theme.dialog.interaction,
            Some(crate::DialogInteraction::KirigamiDialog)
        );
        assert_eq!(
            theme.list.interaction,
            Some(crate::ListInteraction::QtItemView)
        );
    }
}

/// The text area states Qt's text-edit interaction as the text field does: kde-more.md K264
/// read Escape in `QPlainTextEdit` and `QTextEdit` as in `QLineEdit`, and K246 a text area's
/// text at the side of its own direction as a line edit's.
#[test]
fn a_text_area_s_interaction_stands_as_k264_and_k246_read() {
    let theme = Theme::preset(Preset::KdeBreeze).resolve_current();
    assert_eq!(
        theme.input.interaction,
        Some(crate::InputInteraction::QLineEdit)
    );
    assert_eq!(
        theme.text_area.interaction,
        Some(crate::InputInteraction::QLineEdit)
    );
}

/// `WholePixelCentring::OddPixelBelow`'s rule as its doc states it, `top + floor((H − h) / 2)`,
/// gives kde-more.md K266's three odd cases: at 9 pt the text buttons, 29 high, at y 8 in the row
/// of 34 from y 6; at 11 pt, 33, at y 6; at 13.5 pt the icon button, 34, at y 7 in the row of 37.
/// The rule is the doc's arithmetic, checked against the row in this test; no crate code computes
/// it, so the test holds the doc to the row and the preset to the variant, nothing more.
#[test]
fn a_tool_bar_s_lower_item_stands_as_k266_read() {
    let theme = Theme::preset(Preset::KdeBreeze).resolve_current();
    assert_eq!(
        theme.toolbar.item_centring,
        Some(crate::WholePixelCentring::OddPixelBelow)
    );
    let place = |top: u32, room: u32, h: u32| top + (room - h) / 2;
    for (room, h, y) in [(34, 29, 8), (34, 33, 6), (37, 34, 7)] {
        assert_eq!(place(6, room, h), y, "{h} in {room}");
    }
}

/// `menu.label_centring`'s rule as its doc states it, the line's top `top + floor((H − 2 × top −
/// L) / 2)` below the item's in an item `H` high as laid, with the top padding kde-breeze states
/// for `menu.item`, gives kde-more.md K181's twelve fonts as the row reads them (the text line,
/// the item's height, the line's top in the item and the room below it, every figure the row's),
/// and the place K181's sizing gives beside a 24 px icon (18 + 1 grown to 24 + 1, the item 33: the
/// top at 7; not measured). No crate code computes the rule, so the test holds the doc to the row
/// and the preset to the variant and the padding the rule reads.
#[test]
fn a_menu_item_s_label_stands_as_k181_read() -> TestResult {
    let theme = Theme::preset(Preset::KdeBreeze).resolve_current();
    assert_eq!(
        theme.menu.label_centring,
        Some(crate::WholePixelCentring::OddPixelBelow)
    );
    let item = theme.menu.item(WidgetState::NONE);
    let (top, bottom) = (item.padding.top, item.padding.bottom);
    let least = item.min_size[1].ok_or("menu.item states no least height")?;
    assert_eq!((top, bottom, least), (4.0, 5.0, 29.0));
    // (the text line L, the item's height H, the line's top in the item, the room below it)
    for (line, height, placed, below) in [
        (17.0_f32, 29.0, 6.0, 6.0),
        (18.0, 29.0, 5.0, 6.0),
        (20.0, 29.0, 4.0, 5.0),
        (21.0, 30.0, 4.0, 5.0),
        (22.0, 31.0, 4.0, 5.0),
        (25.0, 34.0, 4.0, 5.0),
        (26.0, 35.0, 4.0, 5.0),
        (16.0, 29.0, 6.0, 7.0),
        (13.0, 29.0, 8.0, 8.0),
        (14.0, 29.0, 7.0, 8.0),
        (19.0, 29.0, 5.0, 5.0),
        (15.0, 29.0, 7.0, 7.0),
        (18.0, 33.0, 7.0, 8.0),
    ] {
        let at = top + ((height - 2.0 * top - line) / 2.0).floor();
        assert_eq!(at, placed, "L {line} in {height}");
        assert_eq!(height - at - line, below, "L {line} in {height}");
    }
    Ok(())
}

/// `DateTablePlacement::KDateTable`'s numbers are the rows': seven rows (kde-more.md K133, K926),
/// 6 between the navigation groups (K187, K242), the names and today bold (K133, K187), the line
/// under the names a pen of 1 from 22.5 to 23.5 in a row 24 high (K187, K242 (2)), and the text
/// centred in the cell less one across and down, 39.571 of 40.571 and 23 of 24 (K187, K242 (3)).
#[test]
fn the_date_table_s_numbers_are_k187_s_and_k242_s() -> TestResult {
    let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let table = theme
        .calendar
        .table_placement
        .ok_or("kde-breeze states no date table")?;
    assert_eq!(table, crate::DateTablePlacement::KDateTable);
    assert_eq!(table.rows(), 7);
    assert_eq!(table.group_gap(), 6.0);
    assert_eq!((table.names_weight(), table.today_weight()), (700, 700));
    let (row, width) = (24.0_f32, table.names_line_width());
    let centre = row - table.names_line_centre();
    assert_eq!(
        (width, centre - width / 2.0, centre + width / 2.0),
        (1.0, 22.5, 23.5)
    );
    let cell = 284.0_f32 / 7.0;
    let less = table.cell_text_less();
    assert!((cell - less - 39.571).abs() < 0.001, "{}", cell - less);
    assert_eq!(row - less, 23.0);
    Ok(())
}

/// `DateTablePlacement::KDateTable`'s rule as its doc states it gives the last device column
/// kde-more.md K269 (1) read at scale 1 for thirteen tables, and K269 (2)'s at scale 3 right to
/// left; left to right at 3 it gives the one miss K334 (1) names, 849 where KDE paints 850.
#[test]
fn the_date_table_s_names_end_on_kde_s_last_column() {
    let last = |w: f64, x0: f64, s: f64, rtl: bool| {
        let c = w / 7.0;
        let cells = if rtl {
            6.0 * c
        } else {
            (0..6).fold(0.0, |sum, _| sum + c)
        };
        (s * (x0 + cells + c - 0.5) - 0.5).floor()
    };
    let theme = Theme::preset(Preset::KdeBreeze).resolve_current();
    assert_eq!(
        theme.calendar.table_placement,
        Some(crate::DateTablePlacement::KDateTable)
    );
    // K269 (1): (width, left edge, right to left, the last painted device column).
    for (w, x0, rtl, column) in [
        (285.0, 0.0, false, 284.0),
        (286.0, 0.0, false, 285.0),
        (291.0, 0.0, false, 289.0),
        (298.0, 0.0, false, 296.0),
        (300.0, 0.0, false, 298.0),
        (286.0, 0.0, true, 284.0),
        (293.0, 0.0, true, 291.0),
        (285.0, 0.0, true, 284.0),
        (284.0, 240.0, false, 523.0),
        (286.0, 10.0, false, 295.0),
        (286.0, 11.0, false, 295.0),
        (289.0, 8.0, false, 296.0),
        (289.0, 9.0, false, 296.0),
    ] {
        assert_eq!(last(w, x0, 1.0, rtl), column, "{w} at {x0}, rtl {rtl}");
    }
    // K269 (2): W 284 at x0 0 and scale 3 ends on 850 both ways; the rule gives it right to left
    // and 849 left to right, where c added six times lies below 6 × c (K334 (1)'s miss).
    assert_eq!(last(284.0, 0.0, 3.0, true), 850.0);
    assert_eq!(last(284.0, 0.0, 3.0, false), 849.0);
}

/// `OverlayDialogPlacement::RoundedHalfUp`'s rule as its doc states it gives the readings of
/// kde-more.md K269 (3) and K412: K255's dialog 192 wide, 119 high with its close button and
/// 110 without, in windows asked 800 x 600, 801 x 601 and 799 x 599.
#[test]
fn the_overlay_dialog_rule_gives_kirigami_s_readings() {
    let r = |v: f64| (v + 0.5).floor();
    let overlay = |s: f64, asked: f64| r(r(s * asked) / s);
    let place = |s: f64, asked: f64, size: f64| r((overlay(s, asked) - size) / 2.0);
    let fill = |s: f64, x: f64| (s * (x + 1.0)).ceil();
    // K412: the overlay by K408's rule.
    assert_eq!(
        [
            overlay(0.6, 801.0),
            overlay(0.5, 801.0),
            overlay(0.6, 799.0),
            overlay(0.5, 799.0)
        ],
        [802.0, 802.0, 798.0, 800.0]
    );
    // K269 (3): the places at scales 1 and 2, and at 0.75 (K269's row of the batch).
    for s in [1.0, 2.0, 0.75] {
        let xs = [800.0, 801.0, 799.0].map(|w| place(s, w, 192.0));
        let with_close = [600.0, 601.0, 599.0].map(|h| place(s, h, 119.0));
        let without = [600.0, 601.0, 599.0].map(|h| place(s, h, 110.0));
        assert_eq!(xs, [304.0, 305.0, 304.0], "x at {s}");
        assert_eq!(
            with_close,
            [241.0, 241.0, 240.0],
            "y with the close button at {s}"
        );
        assert_eq!(without, [245.0, 246.0, 245.0], "y without it at {s}");
    }
    // K269 (3) at scale 2: the fill from device column 610 at x 304, 612 at x 305; rows 484 at
    // y 241, 482 at 240, 494 at 246.
    assert_eq!(
        [304.0, 305.0, 241.0, 240.0, 246.0].map(|v| fill(2.0, v)),
        [610.0, 612.0, 484.0, 482.0, 494.0]
    );
    // K269's row of the batch: the fill's first column and row at 0.75 and 0.5.
    let fills = |s: f64| {
        let mut xs: Vec<f64> = [800.0, 801.0, 799.0]
            .map(|w| fill(s, place(s, w, 192.0)))
            .to_vec();
        let mut ys: Vec<f64> = [119.0, 110.0]
            .iter()
            .flat_map(|&d| [600.0, 601.0, 599.0].map(|h| fill(s, place(s, h, d))))
            .collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        ys.sort_by(f64::total_cmp);
        ys.dedup();
        (xs, ys)
    };
    assert_eq!(
        fills(0.75),
        (vec![229.0, 230.0], vec![181.0, 182.0, 185.0, 186.0])
    );
    assert_eq!(fills(0.5), (vec![153.0], vec![121.0, 122.0, 123.0, 124.0]));
}

/// Probe Q37's chrome (kde-more.md K809 to K833): the menu bar, its menus,
/// the status bar, the tab bar's line and inset, the table's lines, the
/// combo box's placeholder, the dialog, the segmented control, the switch,
/// the key repeat and the Header set's background, in both schemes.
#[test]
fn probe_q37_s_chrome_is_stated() {
    for (theme, [rest, header, placeholder]) in both_schemes().into_iter().zip([
        [0x232629, 0xdee0e2, 0x707d8a],
        [0xfcfcfc, 0x292c30, 0xa1a9b1],
    ]) {
        assert_eq!(theme.menu_bar.bar(WidgetState::NONE).padding, Edges::ZERO);
        assert_eq!(theme.menu_bar.item_gap, Some(0.0));
        assert_eq!(theme.menu_bar.menu_offset, Some([0.0, 0.0]));
        assert_eq!(
            theme.menu_bar.item_label(WidgetState::NONE).color,
            hex(rest)
        );
        assert_eq!(theme.colors.header.background, Some(hex(header)));
        // K171: hovered and open #ffffff / #fcfcfc; K222: disabled the Header set's Disabled
        // WindowText, #95979a / #6d6f72
        let scheme = theme.context.scheme;
        let (lit, disabled) = if scheme == Scheme::Dark {
            (0xfcfcfc, 0x6d6f72)
        } else {
            (0xffffff, 0x95979a)
        };
        for state in [WidgetState::HOVER, WidgetState::OPEN] {
            assert_eq!(
                theme.menu_bar.item_label(state).color,
                hex(lit),
                "{state:?}"
            );
        }
        assert_eq!(
            theme.menu_bar.item_label(WidgetState::DISABLED).color,
            hex(disabled)
        );
        // K813: the framed bar's line 1 px in the frame's colour, K249's #c6c8c9 / #4c4e51
        let line = if scheme == Scheme::Dark {
            0x4c4e51
        } else {
            0xc6c8c9
        };
        assert_eq!(
            theme.tab.bar(WidgetState::NONE).stroke,
            Stroke::sides(
                StrokeSide::default(),
                StrokeSide::default(),
                StrokeSide {
                    width: 1.0,
                    paint: Paint::Solid(hex(line)),
                },
                StrokeSide::default(),
                StrokeAlign::Inside,
            )
        );
        // K897 to K902: 3 from the label's box B
        assert_eq!(theme.menu.shortcut_gap, Some(3.0));
        assert_eq!(theme.status_bar.item_gap, Some(6.0));
        assert_eq!(
            theme.tab.bar(WidgetState::NONE).padding,
            Edges::new(0.0, 0.0, 0.0, 1.0)
        );
        assert_eq!(theme.tab.bar(TabVariant::Document).padding, Edges::ZERO);
        assert_eq!(theme.tab.layout, Some(TabLayout::QTabBar));
        assert_eq!(theme.list.grid_width, Some(1.0));
        assert_eq!(
            theme.list.header_separator(WidgetState::NONE).min_size[0],
            Some(1.0)
        );
        let arrow = theme.list.sort_arrow(WidgetState::NONE);
        // K42's pen of every Breeze arrow, K817's fit not telling 1 from 1.001
        assert_eq!((arrow.size, arrow.stroke_width), (10.0, Some(1.001)));
        assert_eq!(
            theme.combo_box.placeholder(WidgetState::NONE).color,
            hex(placeholder)
        );
        // K896: a disabled box's placeholder the Disabled group's PlaceholderText, a line edit's
        let disabled_placeholder = match theme.context.scheme {
            Scheme::Dark => 0x42464a,
            _ => 0xc2c8ce,
        };
        for state in [
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::HOVER,
        ] {
            assert_eq!(
                theme.combo_box.placeholder(state).color,
                hex(disabled_placeholder),
                "{state:?}"
            );
        }
        assert_eq!(theme.dialog.title_close_gap, Some(4.0));
        assert_eq!(theme.dialog.button_row_stacks, Some(false));
        assert_eq!(
            theme.dialog.button_row_shares,
            Some(crate::DialogButtonShares::EqualUpToNatural)
        );
        assert_eq!(theme.segmented_control.wraps, Some(false));
        assert_eq!(theme.switch.thumb_inset, Some(0.0));
        // K823: the offscreen rate is Qt's own, not the session's (the review of round 62, S2)
        assert_eq!(theme.timings.key_repeat_interval_ms, None);
    }
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    assert_eq!(
        rtl.tab.bar(WidgetState::NONE).padding,
        Edges::new(0.0, 1.0, 0.0, 0.0)
    );
}

/// Probe Q38 (kde-more.md K859 to K868): the date field's popup is a menu's panel (K859), the
/// combo box's popup rows are not a list view's (K861, K862), the fonts' style is normal (K863,
/// K864), the Header set's text colours (K865), a separator's room (K866), a switch without glyphs
/// (K867) and a selected tab that does not curve out (K868).
#[test]
fn probe_q38_s_chrome_is_stated() -> TestResult {
    for (theme, [popup, line, row, text]) in both_schemes().into_iter().zip([
        [0xf4f5f5, 0xc6c8c9, 0xbcdff1, 0x232629],
        [0x1c1f22, 0x4c4e51, 0x264a5e, 0xfcfcfc],
    ]) {
        let scheme = theme.context.scheme;
        let date = &theme.calendar.popup;
        let menu = theme.menu.panel(WidgetState::NONE);
        assert_eq!(solid(&date.fill), Some(hex(popup)), "{scheme:?}");
        assert_eq!(
            date.stroke,
            Stroke::Uniform {
                width: 1.0,
                color: hex(line),
                align: StrokeAlign::Center,
            },
            "{scheme:?}"
        );
        assert_eq!(
            (
                &date.fill,
                &date.stroke,
                date.corners,
                date.padding,
                date.stroke_inset
            ),
            (
                &menu.fill,
                &menu.stroke,
                menu.corners,
                menu.padding,
                menu.stroke_inset
            ),
            "{scheme:?}"
        );
        assert_eq!(date.padding, Edges::all(3.0), "{scheme:?}");
        // K862: the row's fill over the popup's, within a step of the grab's
        let item = theme.combo_box.item(WidgetState::HOVER);
        let fill = solid(&item.fill).ok_or("no row fill")?;
        let ground = hex(popup);
        let over = |top: f32, under: f32| (fill.a * top + (1.0 - fill.a) * under) * 255.0;
        let laid = [
            over(fill.r, ground.r),
            over(fill.g, ground.g),
            over(fill.b, ground.b),
        ];
        let grabbed = hex(row);
        for (laid, grabbed) in laid.into_iter().zip([grabbed.r, grabbed.g, grabbed.b]) {
            assert!((laid - grabbed * 255.0).abs() <= 1.0, "{scheme:?} {laid}");
        }
        assert_eq!(item.margin, Edges::ZERO, "{scheme:?}");
        assert_eq!(theme.typography.body.style, FontStyle::Normal, "{scheme:?}");
        assert_eq!(
            theme.typography.monospace.style,
            FontStyle::Normal,
            "{scheme:?}"
        );
        assert_eq!(
            theme.colors.header.foreground,
            Some(hex(text)),
            "{scheme:?}"
        );
        // K882: Kirigami's `Theme` has no muted text property
        assert_eq!(theme.colors.header.foreground_muted, None, "{scheme:?}");
        assert_eq!(theme.separator.inset, Some(0.0), "{scheme:?}");
        assert_eq!(theme.separator.margin, Some(1.0), "{scheme:?}");
        assert_eq!(theme.switch.show_state_glyphs, Some(false), "{scheme:?}");
        assert_eq!(theme.tab.active_outward_corner_radius, None, "{scheme:?}");
    }
    Ok(())
}

/// The menu's width rule (kde-more.md K897 to K903), from the theme's datums, gives probe Q40's
/// widths at 10 pt: Q39's (a), (b), (c) and (f) rebuilt (K902) and set2's s02 (K903), each from
/// its labels' bounding widths B and its widest shortcut's advance K.
#[test]
fn the_menu_width_rule_gives_q40_s_widths() -> TestResult {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let menu = &theme.menu;
        let panel = menu.panel(WidgetState::NONE);
        let Stroke::Uniform { width: line, .. } = panel.stroke else {
            return Err(format!("{scheme:?}: the panel's line is not uniform").into());
        };
        let frame = 2.0 * line + panel.padding.left + panel.padding.right;
        let inset = menu.label_inset.ok_or("no label inset")?;
        let gap = menu.shortcut_gap.ok_or("no shortcut gap")?;
        let plain_end = menu
            .trailing_padding_without_shortcuts
            .ok_or("no trailing room")?;
        let key_end = menu.item(WidgetState::NONE).padding.right;
        let [icons, checks] = menu.width_columns.ok_or("no width columns")?;
        assert_eq!(menu.width_columns, Some([22.0, 22.0]), "{scheme:?}");
        // (labels' B, whether each has a shortcut), the widest shortcut's advance, the width
        type Menu = (&'static [(f32, bool)], f32, f32);
        let menus: [Menu; 5] = [
            (&[(46.0, false)], 0.0, 84.0),
            (&[(46.0, false), (29.0, true)], 39.0, 123.0),
            (&[(46.0, false), (42.0, false)], 0.0, 84.0),
            (&[(93.0, true)], 39.0, 186.0),
            (&[(100.0, true)], 39.0, 193.0),
        ];
        for (items, keys, width) in menus {
            let widest = items
                .iter()
                .map(|&(b, key)| inset + b + if key { gap + key_end } else { plain_end })
                .fold(0.0_f32, f32::max);
            assert_eq!(frame + widest + keys, width, "{scheme:?} {items:?}");
        }
        // K901: the narrowest menu, one item "i" of B 4, is 42; K900: icons and check marks add 44
        assert_eq!(frame + inset + 4.0 + plain_end, 42.0, "{scheme:?}");
        assert_eq!(icons + checks, 44.0, "{scheme:?}");
    }
    Ok(())
}

/// The date field's popup is a `QMenu` (kde-more.md K859): the menu panel's shadow and fade, and
/// below the calendar a separator 5 high and nine rows 29 high, the menu's separator and rows.
#[test]
fn the_date_popup_is_a_menu_with_its_actions() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let date = &theme.calendar.popup;
        let menu = theme.menu.panel(WidgetState::NONE);
        assert!(date.shadows.is_some(), "{scheme:?}");
        assert_eq!(date.shadows, menu.shadows, "{scheme:?}");
        assert!(date.transition.is_some(), "{scheme:?}");
        assert_eq!(date.transition, menu.transition, "{scheme:?}");
        assert_eq!(theme.calendar.popup_date_actions, Some(true), "{scheme:?}");
        let separator = theme.menu.separator(WidgetState::NONE);
        let room = separator.margin.top + separator.margin.bottom;
        assert_eq!(
            separator.min_size[1].map(|line| line + room),
            Some(5.0),
            "{scheme:?}"
        );
        assert_eq!(
            theme.menu.item(WidgetState::NONE).min_size[1],
            Some(29.0),
            "{scheme:?}"
        );
    }
}

/// Probe Q39 (kde-more.md K873 to K896): a menu without shortcuts ends 14 after its widest label's
/// box (K873, the box Q40's K902) where a shortcut's ends 27 from the row's edge (K874); a menu
/// bar title with the button held is the open one (K877); a disabled tab widget's line (K881); a
/// disabled editable combo box's placeholder (K896).
#[test]
fn probe_q39_s_chrome_is_stated() {
    for (theme, [line, text, placeholder]) in both_schemes().into_iter().zip([
        [0xd6d7d9, 0xffffff, 0xc2c8ce],
        [0x2d3033, 0xfcfcfc, 0x42464a],
    ]) {
        let scheme = theme.context.scheme;
        assert_eq!(
            theme.menu.item(WidgetState::NONE).padding.right,
            27.0,
            "{scheme:?}"
        );
        assert_eq!(
            theme.menu.trailing_padding_without_shortcuts,
            Some(14.0),
            "{scheme:?}"
        );
        for state in [
            WidgetState::PRESSED,
            WidgetState::PRESSED | WidgetState::HOVER,
            WidgetState::OPEN,
        ] {
            assert_eq!(
                theme.menu_bar.item(state).fill,
                Paint::Solid(hex(0x3daee9)),
                "{scheme:?} {state:?}"
            );
            assert_eq!(
                theme.menu_bar.item_label(state).color,
                hex(text),
                "{scheme:?} {state:?}"
            );
        }
        // K980 (probe Q44): the same line under a disabled document-mode bar
        for query in [
            TabQuery::new(WidgetState::DISABLED),
            TabQuery::new(WidgetState::DISABLED).variant(TabVariant::Document),
        ] {
            assert_eq!(
                theme.tab.bar(query).stroke,
                Stroke::sides(
                    StrokeSide::default(),
                    StrokeSide::default(),
                    StrokeSide {
                        width: 1.0,
                        paint: Paint::Solid(hex(line)),
                    },
                    StrokeSide::default(),
                    StrokeAlign::Inside,
                ),
                "{scheme:?} {query:?}"
            );
        }
        assert_eq!(
            theme.combo_box.placeholder(WidgetState::DISABLED).color,
            hex(placeholder),
            "{scheme:?}"
        );
    }
}

/// K249, K440, K813 to K815 (probe Q37): the tab bar lays its line and its overflow as Qt's
/// `QTabBar`, over its pages or alone.
#[test]
fn a_tab_bar_is_k815_s_q_tab_bar() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        assert_eq!(theme.tab.layout, Some(TabLayout::QTabBar), "{scheme:?}");
    }
}

/// K815 (probe Q37, amended): a tab bar's scroll buttons are 16 wide on the Window colour
/// #eff0f1 / #202326, the bar's height left to the bar.
#[test]
fn a_tab_bar_s_scroll_buttons_are_k815_s() {
    for (theme, ground) in both_schemes().into_iter().zip([0xeff0f1, 0x202326]) {
        let scheme = theme.context.scheme;
        for state in [WidgetState::NONE, WidgetState::DISABLED] {
            let button = theme.tab.scroll_button(state);
            assert_eq!(button.min_size, [Some(16.0), None], "{scheme:?} {state:?}");
            assert_eq!(button.max_size, [Some(16.0), None], "{scheme:?} {state:?}");
            assert_eq!(
                button.fill,
                Paint::Solid(hex(ground)),
                "{scheme:?} {state:?}"
            );
        }
    }
}

/// K815 (probe Q37): a scroll button's arrow #424447 / #dbdbdc, at an end of the strip #aaacad /
/// #5d5f61, the Window group's arrowColor() (K44).
#[test]
fn a_tab_bar_s_scroll_arrows_are_k815_s() {
    for (theme, [enabled, disabled]) in both_schemes()
        .into_iter()
        .zip([[0x424447, 0xaaacad], [0xdbdbdc, 0x5d5f61]])
    {
        let scheme = theme.context.scheme;
        assert_eq!(
            theme.tab.scroll_arrow(WidgetState::NONE).color,
            hex(enabled),
            "{scheme:?}"
        );
        assert_eq!(
            theme.tab.scroll_arrow(WidgetState::DISABLED).color,
            hex(disabled),
            "{scheme:?}"
        );
        // K815 amended: K817's chevron turned, in K42's square of 10 with its pen
        let arrow = theme.tab.scroll_arrow(WidgetState::NONE);
        assert_eq!((arrow.size, arrow.stroke_width), (10.0, Some(1.001)));
    }
}

/// K821 (probe Q37): the tool bar lays its handle, its overflow and a button's menu arrow as Qt's
/// `QToolBar`; a menu-button popup adds 20.
#[test]
fn a_tool_bar_is_k821_s_q_tool_bar() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        assert_eq!(
            theme.toolbar.layout,
            Some(ToolbarLayout::QToolBar),
            "{scheme:?}"
        );
        assert_eq!(theme.toolbar.menu_arrow_room, Some(20.0), "{scheme:?}");
    }
}

/// K821 (probe Q37): a movable tool bar's handle, its lines at x 9 and 13 after the padding 6 and
/// before the first button at 16, in separatorColor() #b9bbbd / #535659.
#[test]
fn a_tool_bar_s_handle_is_k821_s() {
    for (theme, line) in both_schemes().into_iter().zip([0xb9bbbd, 0x535659]) {
        let scheme = theme.context.scheme;
        let handle = theme.toolbar.handle(WidgetState::NONE);
        assert_eq!(handle.min_size, [Some(5.0), None], "{scheme:?}");
        assert_eq!(handle.max_size, [Some(5.0), None], "{scheme:?}");
        let side = StrokeSide {
            width: 1.0,
            paint: Paint::Solid(hex(line)),
        };
        assert_eq!(
            handle.stroke,
            Stroke::sides(
                StrokeSide::default(),
                side.clone(),
                StrokeSide::default(),
                side,
                StrokeAlign::Inside,
            ),
            "{scheme:?}"
        );
        assert_eq!((handle.margin.left, handle.margin.right), (3.0, 2.0));
        let padding = theme.toolbar.bar(WidgetState::NONE).padding.left;
        assert_eq!(padding + handle.margin.left, 9.0, "{scheme:?}");
        assert_eq!(
            padding + handle.margin.left + 5.0 + handle.margin.right,
            16.0,
            "{scheme:?}"
        );
    }
    // K821 amended: right to left the lines at 247 and 251 of 260, the first button ending at
    // 244, the padding's edge at 254: the same sides
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let handle = rtl.toolbar.handle(WidgetState::NONE);
    let padding = rtl.toolbar.bar(WidgetState::NONE).padding.right;
    assert_eq!(260.0 - padding - handle.margin.right - 5.0, 247.0);
    assert_eq!(247.0 - handle.margin.left, 244.0);
}

/// K821 (probe Q37, amended): the extension button 28 wide, at rest no box and no fill, the bar's
/// ground showing.
#[test]
fn a_tool_bar_s_extension_button_is_k821_s() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let button = theme.toolbar.extension_button(WidgetState::NONE);
        assert_eq!(button.min_size, [Some(28.0), None], "{scheme:?}");
        assert_eq!(button.max_size, [Some(28.0), None], "{scheme:?}");
        assert_eq!(
            (&button.fill, &button.stroke),
            (&Paint::None, &Stroke::None),
            "{scheme:?}"
        );
        assert!(
            button
                .stated
                .contains(PartStated::FILL | PartStated::STROKE),
            "{scheme:?}"
        );
        let hovered = theme.toolbar.extension_button(WidgetState::HOVER);
        assert!(
            hovered
                .stated
                .contains(PartStated::FILL | PartStated::STROKE),
            "{scheme:?}"
        );
    }
}

/// K822 (probe Q37): a checkable row's box 16 x 16 at x 7, 5 above and below in a row of 26.
#[test]
fn a_list_s_check_box_is_k822_s() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let check = theme.list.item_check(WidgetState::NONE);
        assert_eq!(check.min_size, [Some(16.0), Some(16.0)], "{scheme:?}");
        assert_eq!(check.max_size, [Some(16.0), Some(16.0)], "{scheme:?}");
        assert_eq!(
            (check.margin.left, check.margin.top, check.margin.bottom),
            (7.0, 5.0, 5.0),
            "{scheme:?}"
        );
        // K822 amended from K1016: the text rect at 29, the text 3 inside it (D42's 6 against the
        // plain row's rect at 3), so the text at 32 and the box's ink ending at 23
        assert_eq!(check.margin.right, 9.0, "{scheme:?}");
        assert_eq!(
            7.0 + 16.0 + check.margin.right,
            29.0 + (6.0 - 3.0),
            "{scheme:?}"
        );
    }
    let rtl = Theme::preset(Preset::KdeBreeze)
        .resolve(&ThemeContext::light().with_direction(Direction::Rtl));
    let check = rtl.list.item_check(WidgetState::NONE);
    assert!(
        !check
            .stated
            .intersects(PartStated::MARGIN_LEFT | PartStated::MARGIN_RIGHT)
    );
}

/// K822 (probe Q37, amended) and K999 (probe Q44): the drop indicator a 1 px line centred on the
/// item's edges, in the text colour a real drag draws, #232629 light and #fcfcfc dark, not the
/// #000000 of the style asked directly.
#[test]
fn a_list_s_drop_indicator_is_k999_s_text_colour_line() {
    for (theme, text) in both_schemes().into_iter().zip([0x232629, 0xfcfcfc]) {
        let scheme = theme.context.scheme;
        assert_eq!(
            theme.list.drop_indicator(WidgetState::NONE).stroke,
            Stroke::uniform_aligned(1.0, hex(text), StrokeAlign::Center),
            "{scheme:?}"
        );
    }
}

/// K823 (probe Q37): a password field masks with U+25CF at once.
#[test]
fn a_password_field_masks_as_k823_says() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        assert_eq!(theme.input.password_mask, Some('\u{25cf}'), "{scheme:?}");
        assert_eq!(theme.input.password_reveal_ms, Some(0), "{scheme:?}");
        assert_eq!(theme.text_area.password_mask, None, "{scheme:?}");
    }
}

/// K823 (probe Q37): a menu's scrollers 10 high.
#[test]
fn a_menu_s_scrollers_are_k823_s() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let scroller = theme.menu.scroller(WidgetState::NONE);
        assert_eq!(scroller.min_size, [None, Some(10.0)], "{scheme:?}");
        assert_eq!(scroller.max_size, [None, Some(10.0)], "{scheme:?}");
    }
}

/// K834 (probe Q37): the headings at 20, 15, 12, 10, 8 and 7 pt, bold, on lines 37, 28, 22, 18,
/// 15 and 13, at the body font of 10 pt.
#[test]
fn a_rich_text_s_headings_are_k834_s() {
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let headings = &theme.rich_text.headings;
        for ((heading, points), line) in headings
            .iter()
            .zip([20.0, 15.0, 12.0, 10.0, 8.0, 7.0])
            .zip([37.0, 28.0, 22.0, 18.0, 15.0, 13.0])
        {
            assert_eq!(
                heading.defined_size,
                Some(FontSize::Pt(points)),
                "{scheme:?}"
            );
            // Qt's whole pixel size of the points at 96 dpi, as the body's (`font_px`)
            assert_eq!(
                heading.size_px,
                qt_whole_px(points * 96.0 / 72.0),
                "{scheme:?}"
            );
            assert_eq!(heading.weight, 700, "{scheme:?} {points}");
            assert_eq!(heading.line_height, line, "{scheme:?} {points}");
            assert!(
                heading
                    .stated
                    .contains(TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::LINE_HEIGHT),
                "{scheme:?} {points}"
            );
        }
    }
}

/// K835 (probe Q37): a rule's 1 px line in Text, #232629 / #fcfcfc, no margins.
#[test]
fn a_rich_text_rule_is_k835_s() {
    for (theme, text) in both_schemes().into_iter().zip([0x232629, 0xfcfcfc]) {
        let scheme = theme.context.scheme;
        let rule = &theme.rich_text.rule;
        assert_eq!(rule.fill, Paint::Solid(hex(text)), "{scheme:?}");
        assert_eq!(rule.min_size, [None, Some(1.0)], "{scheme:?}");
        assert_eq!(rule.max_size, [None, Some(1.0)], "{scheme:?}");
        assert_eq!(rule.margin, Edges::ZERO, "{scheme:?}");
    }
}

/// K836 (probe Q37): a table's fixed greys, #808080 right and bottom, #c0c0c0 between the cells,
/// padding 4, the header bold.
#[test]
fn a_rich_text_table_has_k836_s_fixed_greys() {
    let lines = |color: u32| {
        let side = StrokeSide {
            width: 1.0,
            paint: Paint::Solid(hex(color)),
        };
        Stroke::sides(
            StrokeSide::default(),
            side.clone(),
            side,
            StrokeSide::default(),
            StrokeAlign::Inside,
        )
    };
    for theme in both_schemes() {
        let scheme = theme.context.scheme;
        let rich = &theme.rich_text;
        assert_eq!(rich.table.stroke, lines(0x808080), "{scheme:?}");
        assert_eq!(rich.table_cell.stroke, lines(0xc0c0c0), "{scheme:?}");
        assert_eq!(rich.table_cell.padding, Edges::all(4.0), "{scheme:?}");
        assert_eq!(rich.table_header.weight, 700, "{scheme:?}");
        assert!(rich.table_header.stated.contains(TextStated::WEIGHT));
    }
}

/// K837 (probe Q37): a link in a document in the palette's Link, not underlined.
#[test]
fn a_rich_text_link_is_k837_s() {
    for (theme, link) in both_schemes().into_iter().zip([0x2980b9, 0x1d99f3]) {
        let scheme = theme.context.scheme;
        let label = &theme.rich_text.link;
        assert_eq!(label.color, hex(link), "{scheme:?}");
        assert_eq!(label.decoration.kind, DecorationKind::None, "{scheme:?}");
        assert!(
            label
                .stated
                .contains(TextStated::COLOR | TextStated::DECORATION),
            "{scheme:?}"
        );
    }
}

/// K838 (probe Q37, amended): a task's box, lines in Text centred on x 29 and 41 before the text
/// at 44: 12 between the centres, the right one 3 before the text.
#[test]
fn a_rich_text_task_box_is_k838_s() {
    for (theme, text) in both_schemes().into_iter().zip([0x232629, 0xfcfcfc]) {
        let scheme = theme.context.scheme;
        let task = &theme.rich_text.task_box;
        assert_eq!(task.min_size, [Some(12.0), Some(12.0)], "{scheme:?}");
        assert_eq!(task.max_size, [Some(12.0), Some(12.0)], "{scheme:?}");
        assert_eq!(
            task.stroke,
            Stroke::uniform_aligned(1.0, hex(text), StrokeAlign::Center),
            "{scheme:?}"
        );
        assert_eq!(44.0 - task.margin.right - 12.0, 29.0, "{scheme:?}");
        assert!(task.stated.contains(PartStated::MARGIN_RIGHT), "{scheme:?}");
    }
}

/// The colour of a uniform line, `None` for any other stroke.
fn uniform_line(stroke: &Stroke) -> Option<Color> {
    match stroke {
        Stroke::Uniform { color, .. } => Some(*color),
        _ => None,
    }
}

/// K1007 (probe Q45): a checkable row's box in the check box's colours, state by state, as read.
#[test]
fn a_list_row_s_check_box_is_k1007_s() {
    use WidgetState as S;
    let light = [
        (S::NONE, 0xfcfcfc, 0xc6c8c9),
        (S::CHECKED, 0xc2e4f6, 0x3daee9),
        (S::INDETERMINATE, 0xc2e4f6, 0x3daee9),
        (S::HOVER, 0xfcfcfc, 0x3daee9),
        (S::SELECTED, 0xfcfcfc, 0xc6c8c9),
        (S::SELECTED | S::HOVER, 0xfcfcfc, 0x3daee9),
        (S::DISABLED, 0xf0f0f0, 0xd6d7d9),
        (S::DISABLED | S::HOVER, 0xf0f0f0, 0xd6d7d9),
        (S::DISABLED | S::CHECKED, 0xeceded, 0xe3e5e7),
    ];
    let dark = [
        (S::NONE, 0x292c30, 0x4c4e51),
        (S::CHECKED, 0x2f5368, 0x3daee9),
        (S::HOVER, 0x292c30, 0x3daee9),
        (S::DISABLED, 0x272a2e, 0x2d3033),
        (S::DISABLED | S::CHECKED, 0x24272b, 0x1f2124),
    ];
    for (theme, rows) in both_schemes().iter().zip([&light[..], &dark[..]]) {
        for &(state, fill, line) in rows {
            let check = theme.list.item_check(state);
            let scheme = theme.context.scheme;
            assert_eq!(check.fill, Paint::Solid(hex(fill)), "{scheme:?} {state:?}");
            assert_eq!(
                uniform_line(&check.stroke),
                Some(hex(line)),
                "{scheme:?} {state:?}"
            );
        }
        // not read: a disabled partly checked box as a disabled checked one, as the check box's
        // own model draws it
        assert_eq!(
            theme.list.item_check(S::DISABLED | S::INDETERMINATE),
            theme.list.item_check(S::DISABLED | S::CHECKED)
        );
    }
}

/// K1005 (probe Q45): a menu scroller draws no ground, only its arrow in K43's colour.
#[test]
fn a_menu_scroller_is_k1005_s() {
    for (theme, arrow) in both_schemes().iter().zip([0x424447, 0xdbdbdc]) {
        let scroller = theme.menu.scroller(WidgetState::NONE);
        assert_eq!(scroller.fill, Paint::None);
        assert_eq!(scroller.stroke, Stroke::None);
        assert_eq!(scroller.min_size[1], Some(10.0));
        let icon = theme.menu.scroller_arrow(WidgetState::NONE);
        assert_eq!(icon.color, hex(arrow));
        assert_eq!(icon.size, 10.0);
        // K42's arrow: its pen, as every Breeze arrow's (iced round 66)
        assert_eq!(icon.stroke_width, Some(1.001));
    }
}

/// K1000 (probe Q45): a tab bar's scroll arrow #3daee9 hovered and pressed, a disabled one as at
/// rest under the pointer.
#[test]
fn a_tab_bar_s_scroll_arrow_is_k1000_s() {
    for (theme, disabled) in both_schemes().iter().zip([0xaaacad, 0x5d5f61]) {
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(theme.tab.scroll_arrow(state).color, hex(0x3daee9));
        }
        assert_eq!(
            theme
                .tab
                .scroll_arrow(WidgetState::DISABLED | WidgetState::HOVER)
                .color,
            hex(disabled)
        );
    }
}

/// K1002, K1016 (probe Q45): the extension button hovered and pressed as a tool button, its arrow
/// at the bar's icon size in the Window set's text colours.
#[test]
fn a_toolbar_s_extension_button_is_k1002_s() {
    for (theme, arrow, disabled) in both_schemes()
        .iter()
        .zip([(0x232629, 0xa0a1a3), (0xfcfcfc, 0x686a6c)])
        .map(|(theme, (arrow, disabled))| (theme, arrow, disabled))
    {
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            let extension = theme.toolbar.extension_button(state);
            let button = theme.toolbar.button(state);
            assert_eq!(extension.fill, button.fill, "{state:?}");
            assert_eq!(extension.stroke, button.stroke, "{state:?}");
            assert_eq!(extension.corners, button.corners, "{state:?}");
            assert_eq!(uniform_line(&extension.stroke), Some(hex(0x3daee9)));
        }
        let rest = theme.toolbar.extension_button(WidgetState::NONE);
        assert_eq!(rest.fill, Paint::None);
        assert_eq!(rest.stroke, Stroke::None);
        let icon = theme.toolbar.extension_arrow(WidgetState::NONE);
        assert_eq!(icon.size, 22.0);
        assert_eq!(icon.color, hex(arrow));
        assert_eq!(
            theme.toolbar.extension_arrow(WidgetState::DISABLED).color,
            hex(disabled)
        );
    }
}

/// K1009 (probe Q45): a tab bar's focus line for every focus, the window made active included.
#[test]
fn a_tab_s_focus_line_is_drawn_for_every_focus() {
    use crate::style::FocusTrigger;
    for theme in both_schemes() {
        let tab = theme.tab.tab(WidgetState::SELECTED);
        assert_eq!(
            tab.focus.as_ref().and_then(|focus| focus.trigger),
            Some(FocusTrigger::Always)
        );
    }
}

/// K986 (probe Q44): the user's kwinrc layout, as the reader read it, is the title bar's; none
/// read leaves K915's.
#[test]
fn a_caption_layout_read_from_kwinrc_is_the_title_bar_s() {
    use crate::window::{CaptionButtonKind, CaptionLayout};
    let read = CaptionLayout::new(
        Arc::from([
            CaptionButtonKind::Close,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Minimize,
        ]),
        Arc::from([CaptionButtonKind::WindowIcon]),
    );
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                scheme: Some(ctx.scheme),
                caption_layout: Some(read.clone()),
                ..SystemOverrides::default()
            })
            .resolve(&ctx);
        assert_eq!(theme.window.caption_layout.as_ref(), Some(&read));
        let plain = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                scheme: Some(ctx.scheme),
                ..SystemOverrides::default()
            })
            .resolve(&ctx);
        assert_eq!(
            plain.window.caption_layout.map(|layout| layout.leading),
            Some(Arc::from([CaptionButtonKind::WindowIcon]))
        );
    }
}

/// K986 (probe Q44): a kwinrc layout the reader refuses (`ButtonsOnLeft=M_X`, a spacer the model
/// does not lay) leaves the title bar's layout unstated, not K915's default, which KWin does not
/// draw then.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_refused_kwinrc_layout_states_no_caption_layout() {
    use crate::kde::{create_kde_parser, read_kconfig};
    let mut kwinrc = create_kde_parser();
    read_kconfig(
        &mut kwinrc,
        "[org.kde.kdecoration2]\nButtonsOnLeft=M_X\nButtonsOnRight=IA\n",
    );
    let read = crate::reader::kde::caption_layout(&kwinrc);
    assert!(read.unread && read.layout.is_none() && !read.reports.is_empty());
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                scheme: Some(ctx.scheme),
                caption_layout: read.layout.clone(),
                caption_layout_unread: read.unread,
                ..SystemOverrides::default()
            })
            .resolve(&ctx);
        assert_eq!(theme.window.caption_layout, None);
    }
}

/// K988 (probe Q44, as corrected 2026-12-25): a maximized window's title bar square in the normal
/// one's fill, 28 high as the normal one's (K914 as corrected, K1036, K1050), its frame without
/// line, corners or shadow.
#[test]
fn a_maximized_window_is_k988_s() {
    use crate::window::WindowState;
    let maximized = WindowState {
        maximized: true,
        ..WindowState::default()
    };
    for (ctx, active, inactive) in [
        (ThemeContext::light(), 0xdee0e2, 0xeff0f1),
        (ThemeContext::dark(), 0x292c30, 0x202326),
    ] {
        for (on, fill) in [(true, active), (false, inactive)] {
            let theme =
                Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(on));
            let bar = theme.window.title_bar(maximized);
            assert_eq!(bar.fill, Paint::Solid(hex(fill)), "{on}");
            assert_eq!(bar.corners, Corners::NONE, "{on}");
            for state in [WindowState::default(), maximized] {
                assert_eq!(
                    theme.window.title_bar_height(state),
                    Some(28.0),
                    "{on} {state:?}"
                );
                assert_eq!(theme.window.title_bar(state).max_size, [None, None]);
            }
            let frame = theme.window.frame(maximized);
            assert_eq!(frame.stroke, Stroke::None, "{on}");
            assert_eq!(frame.corners, Corners::NONE, "{on}");
            assert_eq!(frame.shadows, None, "{on}");
        }
    }
}

/// K1106, K1107, K1111: KWin lays its bar by `[WM] activeFont`, 28 high under its default, Noto
/// Sans 10 at weight 400 or 700, 40 under Noto Sans 14; so the bar's height, the icon's box and
/// its margin are stated where the title font is unset or Noto Sans 10 pt upright, and none of
/// them under another font, the icon's colour kept (K970).
#[test]
fn the_title_bar_s_sizes_hold_under_kwin_s_default_title_font_alone_as_k1106_reads() {
    use crate::window::{CaptionButtonKind, WindowState};
    let maximized = WindowState {
        maximized: true,
        ..WindowState::default()
    };
    let font = |family: &str, size: f32, weight: Option<u16>| OsFont {
        family: Some(Arc::from(family)),
        size: Some(FontSize::Pt(size)),
        weight,
        ..OsFont::default()
    };
    for (title_font, stated) in [
        (None, true),
        (Some(font(FONT_FAMILY, FONT_SIZE_PT, None)), true),
        (
            Some(font(FONT_FAMILY, FONT_SIZE_PT, Some(FONT_WEIGHT))),
            true,
        ),
        (Some(font(FONT_FAMILY, 14.0, None)), false),
        (
            Some(font(
                FONT_FAMILY,
                FONT_SIZE_PT,
                Some(TITLE_FONT_BOLD_WEIGHT),
            )),
            true,
        ),
        (Some(font(FONT_FAMILY, FONT_SIZE_PT, Some(300))), false),
        (Some(font("DejaVu LGC Sans", 12.0, None)), false),
        (Some(font("DejaVu LGC Sans", FONT_SIZE_PT, None)), false),
        (
            Some(OsFont {
                style: Some(FontStyle::Italic),
                ..font(FONT_FAMILY, FONT_SIZE_PT, None)
            }),
            false,
        ),
        (
            Some(OsFont {
                style: Some(FontStyle::Normal),
                ..font(FONT_FAMILY, FONT_SIZE_PT, None)
            }),
            true,
        ),
    ] {
        let theme = light_with(SystemOverrides {
            title_bar_font: title_font.clone(),
            ..system(None)
        });
        let window = &theme.window;
        for state in [WindowState::default(), maximized] {
            assert_eq!(
                window.title_bar_height(state),
                stated.then_some(TITLE_BAR_HEIGHT),
                "{title_font:?} {state:?}"
            );
        }
        let button = window.caption_button(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        let side = stated.then_some(WINDOW_ICON_BOX);
        assert_eq!(button.min_size, [side, side], "{title_font:?}");
        assert_eq!(button.max_size, [side, side], "{title_font:?}");
        let margin = if stated { WINDOW_ICON_MARGIN } else { 0.0 };
        assert_eq!(
            [button.margin.top, button.margin.left],
            [margin, margin],
            "{title_font:?}"
        );
        let icon = window.caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        assert_eq!(
            icon.stated.contains(IconStated::SIZE),
            stated,
            "{title_font:?}"
        );
        assert!(icon.stated.contains(IconStated::COLOR), "{title_font:?}");
    }
}

/// K1109 (probe Q52), K1131 (probe Q55): under KWin's default title font the minimize, maximize
/// and close buttons and the icon's box are 20 square, 4 below the bar's top and 4 from their
/// neighbour or the frame's edge toward the end of the layout that holds them, the pitch 24, laid
/// in the title bar's direction (K972): KWin's layout's buttons at the trailing end, a kwinrc
/// layout's where it puts them (the icon at the trailing end too); under a refused layout their
/// size and top margin alone; none of it under another title font the reader gave no T for. The
/// restore button (K1129) at the maximize button's place.
#[test]
fn the_caption_buttons_are_k1109_s_in_the_title_bar_s_direction() {
    use crate::window::{CaptionButtonKind, CaptionLayout};
    let margins = PartStated::MARGIN_TOP
        | PartStated::MARGIN_RIGHT
        | PartStated::MARGIN_BOTTOM
        | PartStated::MARGIN_LEFT;
    let kinds = [
        CaptionButtonKind::Minimize,
        CaptionButtonKind::Maximize,
        CaptionButtonKind::Close,
    ];
    let kwin = CaptionLayout::new(Arc::from([CaptionButtonKind::WindowIcon]), Arc::from(kinds));
    let swapped = CaptionLayout::new(Arc::from(kinds), Arc::from([CaptionButtonKind::WindowIcon]));
    let large = OsFont {
        family: Some(Arc::from(FONT_FAMILY)),
        size: Some(FontSize::Pt(14.0)),
        ..OsFont::default()
    };
    // (title font, layout, unread, sizes stated, the buttons at the leading end, the icon there)
    let cases = [
        (None, None, false, true, Some(false), Some(true)),
        (None, Some(kwin), false, true, Some(false), Some(true)),
        (Some(large), None, false, false, None, None),
        (None, Some(swapped), false, true, Some(true), Some(false)),
        (None, None, true, true, None, None),
    ];
    for (title_font, layout, unread, stated, buttons_leading, icon_leading) in cases {
        for scheme in [Scheme::Light, Scheme::Dark] {
            for decoration in [Direction::Ltr, Direction::Rtl] {
                let want = |leading: Option<bool>| match leading {
                    None => (Edges::new(4.0, 0.0, 0.0, 0.0), PartStated::MARGIN_TOP),
                    Some(leading) if leading == (decoration == Direction::Ltr) => (
                        Edges::new(4.0, 0.0, 0.0, 4.0),
                        PartStated::MARGIN_TOP | PartStated::MARGIN_LEFT,
                    ),
                    Some(_) => (
                        Edges::new(4.0, 4.0, 0.0, 0.0),
                        PartStated::MARGIN_TOP | PartStated::MARGIN_RIGHT,
                    ),
                };
                let ctx = ThemeContext::default()
                    .with_scheme(scheme)
                    .with_decoration_direction(decoration);
                let theme = Theme::preset(Preset::KdeBreeze)
                    .with_system_overrides(SystemOverrides {
                        scheme: Some(scheme),
                        title_bar_font: title_font.clone(),
                        caption_layout: layout.clone(),
                        caption_layout_unread: unread,
                        ..SystemOverrides::default()
                    })
                    .resolve(&ctx);
                let at = format!("{title_font:?} {layout:?} {unread} {scheme:?} {decoration:?}");
                let placed = kinds
                    .into_iter()
                    .chain([CaptionButtonKind::Restore])
                    .map(|kind| (kind, buttons_leading))
                    .chain([(CaptionButtonKind::WindowIcon, icon_leading)]);
                for (kind, leading) in placed {
                    for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
                        let button = theme.window.caption_button(kind, state);
                        let side = stated.then_some(CAPTION_BUTTON_SIDE);
                        assert_eq!(button.min_size, [side, side], "{at} {kind:?}");
                        assert_eq!(button.max_size, [side, side], "{at} {kind:?}");
                        if stated {
                            let (margin, sides) = want(leading);
                            assert_eq!(button.margin, margin, "{at} {kind:?}");
                            assert_eq!(button.stated & margins, sides, "{at} {kind:?}");
                        } else {
                            assert!((button.stated & margins).is_empty(), "{at} {kind:?}");
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        CAPTION_BUTTON_SIDE + CAPTION_BUTTON_MARGIN,
        24.0,
        "K1109's pitch"
    );
}

/// K1107, K1133, K1134 (probes Q52, Q55): under the default title font the title bar's height, the
/// icon's box and the caption buttons are stated where the border size is one Q55 read (with or
/// without side borders; `BorderSizeAuto` true or unset ignores `BorderSize`, false with none is
/// `Normal`) and the button size is unset or one that takes no effect, and not where the system
/// writes a `[WM] activeFont` the reader could not read (review 76, S1 and S3), a button size or
/// a border size Q55 did not read, or a font DPI forced to another than 96 in an X11 session
/// (review 78, M1: Plasma applies kcmfonts' `forceFontDPI` on X11 alone, and one of 0 or below or
/// no number forces none, docs/platform-facts.md §1.3.7).
#[test]
fn the_title_bar_s_sizes_hold_under_q52_s_decoration_settings_alone() {
    use crate::window::{CaptionButtonKind, WindowState};
    let cases = [
        (SystemOverrides::default(), true),
        (
            SystemOverrides {
                kde_title_bar_font_unread: true,
                ..SystemOverrides::default()
            },
            false,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(true),
                kde_decoration_border_size: Some(Arc::from("Normal")),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                kde_decoration_border_size: Some(Arc::from("Large")),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                kde_decoration_border_size: Some(Arc::from("Gigantic")),
                ..SystemOverrides::default()
            },
            false,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("96")),
                kde_x11_session: Some(true),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("120")),
                kde_x11_session: Some(true),
                ..SystemOverrides::default()
            },
            false,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("120")),
                kde_x11_session: Some(false),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("120")),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("0")),
                kde_x11_session: Some(true),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("-1")),
                kde_x11_session: Some(true),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("off")),
                kde_x11_session: Some(true),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size: Some(Arc::from("Large")),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                kde_decoration_border_size: Some(Arc::from("None")),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_button_size: Some(Arc::from("ButtonOversized")),
                ..SystemOverrides::default()
            },
            true,
        ),
        (
            SystemOverrides {
                kde_decoration_button_size: Some(Arc::from("Large")),
                ..SystemOverrides::default()
            },
            false,
        ),
    ];
    for (overrides, stated) in cases {
        let theme = light_with(SystemOverrides {
            title_bar_font: overrides.title_bar_font.clone(),
            kde_title_bar_font_unread: overrides.kde_title_bar_font_unread,
            kde_decoration_border_size_auto: overrides.kde_decoration_border_size_auto,
            kde_decoration_border_size: overrides.kde_decoration_border_size.clone(),
            kde_decoration_button_size: overrides.kde_decoration_button_size.clone(),
            kde_forced_font_dpi: overrides.kde_forced_font_dpi.clone(),
            kde_x11_session: overrides.kde_x11_session,
            ..system(None)
        });
        let window = &theme.window;
        let at = format!("{overrides:?}");
        assert_eq!(
            window.title_bar_height(WindowState::default()),
            stated.then_some(TITLE_BAR_HEIGHT),
            "{at}"
        );
        let icon_box = window.caption_button(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        let side = stated.then_some(WINDOW_ICON_BOX);
        assert_eq!(icon_box.min_size, [side, side], "{at}");
        let close = window.caption_button(CaptionButtonKind::Close, WidgetState::NONE);
        let side = stated.then_some(CAPTION_BUTTON_SIDE);
        assert_eq!(close.min_size, [side, side], "{at}");
    }
}

/// K1107 to K1109, K1119 to K1123, K1133 to K1135 (probes Q52, Q54, Q55): under a title font
/// other than KWin's default or a button size other than the default, the button B = k g, the bar
/// max(B, H) + 4s, the icon's box and each button B with the margin 2s, from the "M" height T
/// (g = 2 · ceil(T / 2), s = floor(g / 4)) and the font's height H from its line metrics; the
/// readings of K1107 (Noto Sans 6, 14 and 24 pt: 24, 40, 72) and K1133 (each button size at g 10
/// and 14); only at the scale 1, the hint style unread or slight, antialiasing unread or on, and
/// no side borders; H the font's `height()`, with a line gap too (K1154); nothing where the reader
/// gave no T (a face outside group A, or none found), under a button size Q55 did not read, and no
/// maximized bar.
#[test]
fn another_title_font_lays_the_bar_by_its_m_height() {
    use crate::typography::{Antialiasing, TextRendering};
    use crate::window::{CaptionButtonKind, WindowState};
    let noto = |points: f32| {
        let mut font = OsFont::new(
            Some(Arc::from("Noto Sans")),
            Some(FontSize::Pt(points)),
            None,
            None,
            None,
        );
        font.line_metrics = Some(FONT_FACE);
        font
    };
    let at_one = ThemeContext::light().with_display_scale(1.0);
    let rendering =
        |antialiasing, hinting| Some(TextRendering::new(antialiasing, hinting, None, None, None));
    let font_at = |points: f32, m_height: Option<u32>, text_rendering| SystemOverrides {
        title_bar_font: Some(noto(points)),
        kde_title_font_m_height: m_height,
        text_rendering,
        ..system(None)
    };
    let with = |m_height: Option<u32>, text_rendering| font_at(14.0, m_height, text_rendering);
    let px_font = |pixels: f32, m_height: Option<u32>| SystemOverrides {
        title_bar_font: Some(OsFont {
            size: Some(FontSize::Px(pixels)),
            ..noto(14.0)
        }),
        kde_title_font_m_height: m_height,
        ..system(None)
    };
    let sized = |overrides: SystemOverrides, size: &str| SystemOverrides {
        kde_decoration_button_size: Some(Arc::from(size)),
        ..overrides
    };
    let mut gapped = noto(14.0);
    gapped.line_metrics = Some(FaceLineMetrics {
        line_gap: 200,
        ..FONT_FACE
    });
    let cases = [
        (
            with(Some(14), None),
            at_one.clone(),
            Some((40.0, 28.0, 6.0)),
        ),
        (
            with(
                Some(14),
                rendering(Some(Antialiasing::Grayscale), Some(FontHinting::Slight)),
            ),
            at_one.clone(),
            Some((40.0, 28.0, 6.0)),
        ),
        (
            font_at(6.0, Some(7), None),
            at_one.clone(),
            Some((24.0, 16.0, 4.0)),
        ),
        (
            font_at(24.0, Some(24), None),
            at_one.clone(),
            Some((72.0, 48.0, 12.0)),
        ),
        (
            sized(with(Some(14), None), "ButtonTiny"),
            at_one.clone(),
            Some((38.0, 14.0, 6.0)),
        ),
        (
            sized(with(Some(14), None), "ButtonSmall"),
            at_one.clone(),
            Some((38.0, 21.0, 6.0)),
        ),
        (
            sized(with(Some(14), None), "ButtonLarge"),
            at_one.clone(),
            Some((47.0, 35.0, 6.0)),
        ),
        (
            sized(with(Some(14), None), "4"),
            at_one.clone(),
            Some((61.0, 49.0, 6.0)),
        ),
        (
            sized(system(None), "ButtonTiny"),
            at_one.clone(),
            Some((26.0, 10.0, 4.0)),
        ),
        (
            sized(system(None), "ButtonSmall"),
            at_one.clone(),
            Some((26.0, 15.0, 4.0)),
        ),
        (
            sized(system(None), "3"),
            at_one.clone(),
            Some((33.0, 25.0, 4.0)),
        ),
        (
            sized(system(None), "ButtonVeryLarge"),
            at_one.clone(),
            Some((43.0, 35.0, 4.0)),
        ),
        (
            sized(system(None), "ButtonHuge"),
            ThemeContext::light(),
            Some((28.0, 20.0, 4.0)),
        ),
        (
            sized(system(None), "ButtonLarge"),
            ThemeContext::light(),
            None,
        ),
        (sized(system(None), "Large"), at_one.clone(), None),
        // K1154 (probe Q60): the bar follows height(), a line gap or not: H + 4s past B
        (
            sized(
                SystemOverrides {
                    title_bar_font: Some(gapped),
                    kde_title_font_m_height: Some(14),
                    ..system(None)
                },
                "ButtonTiny",
            ),
            at_one.clone(),
            Some((38.0, 14.0, 6.0)),
        ),
        (with(None, None), at_one.clone(), None),
        (with(Some(14), None), ThemeContext::light(), None),
        (
            with(Some(14), None),
            ThemeContext::light().with_display_scale(2.0),
            None,
        ),
        // review 78, MINOR 1: the UI font's hint style does not gate the title bar; the title
        // font's own (`kde_title_font_hinting`) alone does
        (
            with(Some(14), rendering(None, Some(FontHinting::Full))),
            at_one.clone(),
            Some((40.0, 28.0, 6.0)),
        ),
        (
            SystemOverrides {
                kde_title_font_hinting: Some(FontHinting::Full),
                ..with(Some(14), None)
            },
            at_one.clone(),
            None,
        ),
        (
            with(Some(14), rendering(Some(Antialiasing::None), None)),
            at_one.clone(),
            None,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                ..sized(with(Some(14), None), "ButtonLarge")
            },
            at_one.clone(),
            None,
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                kde_decoration_border_size: Some(Arc::from("Gigantic")),
                ..with(Some(14), None)
            },
            at_one.clone(),
            None,
        ),
        // review 77, S1: K1107's Noto Sans 9 and 11 (12 and 15 px, T 9 and 10) draw the default's
        // 28, 20 and 4, but no maximized bar was read under them; Q52 read Noto Sans 11's height()
        // and lineSpacing() 20 and 20 (no line gap), so H is not ambiguous at B 20
        (
            font_at(9.0, Some(9), None),
            at_one.clone(),
            Some((28.0, 20.0, 4.0)),
        ),
        (
            font_at(11.0, Some(10), None),
            at_one.clone(),
            Some((28.0, 20.0, 4.0)),
        ),
        // review 77, S2: only at the 6 to 48 px Q54 read
        (px_font(5.0, Some(4)), at_one.clone(), None),
        (px_font(49.0, Some(35)), at_one.clone(), None),
        (
            px_font(48.0, Some(34)),
            at_one.clone(),
            Some((100.0, 68.0, 16.0)),
        ),
        // review 77, S4: a pixel size that is not whole, none, and no usable line metrics
        (px_font(13.5, Some(9)), at_one.clone(), None),
        (
            SystemOverrides {
                title_bar_font: Some(OsFont {
                    size: None,
                    ..noto(14.0)
                }),
                ..with(Some(14), None)
            },
            at_one.clone(),
            None,
        ),
        (
            SystemOverrides {
                title_bar_font: Some(OsFont {
                    line_metrics: None,
                    ..noto(14.0)
                }),
                ..with(Some(14), None)
            },
            at_one.clone(),
            None,
        ),
        (
            SystemOverrides {
                title_bar_font: Some(OsFont {
                    line_metrics: Some(FaceLineMetrics {
                        units_per_em: 0,
                        ..FONT_FACE
                    }),
                    ..noto(14.0)
                }),
                ..with(Some(14), None)
            },
            at_one.clone(),
            None,
        ),
        // review 77, S3: Q54 ran greyscale antialiasing; subpixel was not read
        (
            with(Some(14), rendering(Some(Antialiasing::Subpixel), None)),
            at_one.clone(),
            None,
        ),
        // core round 78: the title font's own hint style wins over the UI font's
        (
            SystemOverrides {
                kde_title_font_hinting: Some(FontHinting::Full),
                ..with(Some(14), rendering(None, Some(FontHinting::Slight)))
            },
            at_one.clone(),
            None,
        ),
        (
            SystemOverrides {
                kde_title_font_hinting: Some(FontHinting::Slight),
                ..with(Some(14), rendering(None, Some(FontHinting::Full)))
            },
            at_one.clone(),
            Some((40.0, 28.0, 6.0)),
        ),
        // core round 78, review 78 M1: a font DPI forced to another than 96 states nothing in an
        // X11 session, and is not applied on Wayland or where the session is unknown
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("120")),
                kde_x11_session: Some(true),
                ..with(Some(14), None)
            },
            at_one.clone(),
            None,
        ),
        (
            SystemOverrides {
                kde_forced_font_dpi: Some(Arc::from("120")),
                kde_x11_session: Some(false),
                ..with(Some(14), None)
            },
            at_one.clone(),
            Some((40.0, 28.0, 6.0)),
        ),
        (
            SystemOverrides {
                kde_decoration_border_size_auto: Some(false),
                kde_decoration_border_size: Some(Arc::from("NoSides")),
                ..with(Some(14), None)
            },
            at_one.clone(),
            Some((40.0, 28.0, 6.0)),
        ),
    ];
    for (overrides, ctx, sizes) in cases {
        let at = format!(
            "{:?} {:?} {:?}",
            overrides.title_bar_font, overrides.text_rendering, ctx.display_scale
        );
        let default_font = overrides.title_bar_font.is_none();
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(overrides)
            .resolve(&ctx);
        let window = &theme.window;
        assert_eq!(
            window.title_bar_height(WindowState::default()),
            sizes.map(|(bar, _, _)| bar),
            "{at}"
        );
        let maximized = WindowState {
            maximized: true,
            ..WindowState::default()
        };
        assert_eq!(
            window.title_bar_height(maximized),
            (sizes == Some((28.0, 20.0, 4.0)) && default_font).then_some(TITLE_BAR_HEIGHT),
            "{at}"
        );
        let side = sizes.map(|(_, side, _)| side);
        for kind in [
            CaptionButtonKind::WindowIcon,
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Close,
        ] {
            let button = window.caption_button(kind, WidgetState::NONE);
            assert_eq!(button.min_size, [side, side], "{at} {kind:?}");
            assert_eq!(button.max_size, [side, side], "{at} {kind:?}");
            if let Some((_, _, margin)) = sizes {
                let want = if kind == CaptionButtonKind::WindowIcon {
                    Edges::new(margin, 0.0, 0.0, margin)
                } else {
                    Edges::new(margin, margin, 0.0, 0.0)
                };
                assert_eq!(button.margin, want, "{at} {kind:?}");
            }
        }
        let icon = window.caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE);
        assert_eq!(
            icon.stated.contains(IconStated::SIZE).then_some(icon.size),
            side,
            "{at}"
        );
    }
}

/// K1107 to K1111 (probe Q52), its 22 cases as kdeglobals: the fit, bar 2g + 4s, box 2g at
/// (2s, 2s), with g = 2 · ceil(T / 2) and s = floor(g / 4), gives the stated 28, 20 and 4 at the
/// default font's T of 9; the sizes are stated in the six cases whose `[WM] activeFont` is unset
/// or Noto Sans 10 (bold included), and in none of the other 16 from kdeglobals alone, whose T
/// (the hinted "M") the reader computes from the system's faces (K1120, not here, and with no
/// display scale given), also where KWin draws 28 there (Noto Sans 9 and 11, DejaVu at 10).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn the_title_bar_s_sizes_are_stated_in_q52_s_default_cases_alone() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let (g, s) = {
        let t: u32 = 9;
        let g = 2 * t.div_ceil(2);
        (g, g / 4)
    };
    assert_eq!(
        [2 * g + 4 * s, 2 * g, 2 * s],
        [28_u32, 20, 4],
        "K1107's fit at the default font"
    );
    assert_eq!(
        [TITLE_BAR_HEIGHT, WINDOW_ICON_BOX, WINDOW_ICON_MARGIN],
        [28.0, 20.0, 4.0]
    );
    let active = |font: &str| format!("[WM]\nactiveFont={font},-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n");
    let mut cases: Vec<(String, bool)> = [6, 7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 24]
        .into_iter()
        .map(|pt| (active(&format!("Noto Sans,{pt}")), pt == 10))
        .collect();
    cases.extend([
        (String::new(), true),
        (
            "[WM]\nactiveFont=Noto Sans,10,-1,5,700,0,0,0,0,0,0,0,0,0,0,1\n".to_owned(),
            true,
        ),
        (active("DejaVu Sans Mono,10"), false),
        (active("DejaVu Sans Mono,14"), false),
        (active("DejaVu Serif,10"), false),
        (active("DejaVu Serif,14"), false),
        (
            "[General]\nfont=Noto Sans,16,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n".to_owned(),
            true,
        ),
        (
            "[WM]\nfont=Noto Sans,16,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n".to_owned(),
            true,
        ),
        (
            "[WM]\ninactiveFont=Noto Sans,16,-1,5,400,0,0,0,0,0,0,0,0,0,0,1\n".to_owned(),
            true,
        ),
    ]);
    assert_eq!(cases.len(), 22);
    for (kdeglobals, stated) in &cases {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, kdeglobals);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            assert_eq!(
                window.title_bar_height(WindowState::default()),
                stated.then_some(TITLE_BAR_HEIGHT),
                "{kdeglobals:?} {active}"
            );
            let side = stated.then_some(WINDOW_ICON_BOX);
            let button = window.caption_button(CaptionButtonKind::WindowIcon, WidgetState::NONE);
            assert_eq!(button.min_size, [side, side], "{kdeglobals:?} {active}");
        }
    }
    // A font string the reader refuses (three fields) is not known to be the default
    // (review 76, S1): read as present but unread, and nothing stated.
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, "[WM]\nactiveFont=Noto Sans,10,-1\n");
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    assert_eq!(snapshot.overrides.title_bar_font, None);
    assert!(snapshot.overrides.kde_title_bar_font_unread);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(snapshot.overrides.clone())
        .resolve(&snapshot.context);
    assert_eq!(theme.window.title_bar_height(WindowState::default()), None);
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, "");
    assert!(
        !snapshot_from_kdeglobals(&ini, None, None)
            .overrides
            .kde_title_bar_font_unread
    );
}

/// K993 (probe Q44) and K1282 (probe Q79): a combo box's row theme icon is unchanged at rest,
/// current and hovered, and greyed at half its alpha in a disabled row, the pointer on it or not
/// (the rule fits the theme icons; K993's pattern pixmap greys otherwise); the list's item icon is
/// the same.
#[test]
fn a_combo_box_row_theme_icon_is_k993_s() {
    for (theme, text) in both_schemes().iter().zip([0x25, 0xfc]) {
        let scheme = theme.context.scheme;
        let icons = |state: WidgetState| {
            [
                theme.combo_box.item_icon(state),
                theme.list.item_icon(state),
            ]
        };
        for state in [WidgetState::NONE, WidgetState::SELECTED, WidgetState::HOVER] {
            for icon in icons(state) {
                let look = icon.stated.difference(IconStated::SIZE);
                assert_eq!(look, IconStated::default(), "{scheme:?} {state:?}");
            }
        }
        for state in [
            WidgetState::DISABLED,
            WidgetState::DISABLED | WidgetState::HOVER,
        ] {
            for icon in icons(state) {
                assert_eq!(icon.opacity, 0.5, "{scheme:?} {state:?}");
                assert_eq!(
                    icon.rendering_mode,
                    IconRenderingMode::Grayscale,
                    "{scheme:?} {state:?}"
                );
                let gray = Color::from_srgb8(text, text, text, 255);
                assert_eq!(icon.color, gray, "{scheme:?}");
            }
        }
    }
}

/// K1282 (probe Q79): in a combo box's list the text starts 6 after its row's icon, where a list's
/// starts 7 after, and a row with a 16 px icon is 32 high, the first 33, a row without one 30 and
/// 31.
#[test]
fn a_combo_box_row_with_an_icon_is_k1282_s() {
    for theme in both_schemes() {
        let combo_box = &theme.combo_box;
        assert_eq!(combo_box.item_icon_text_gap, Some(6.0));
        assert_eq!(theme.list.icon_text_gap, Some(7.0));
        let line = theme.typography.body.line_height;
        let content = combo_box
            .item_icon_room
            .zip(theme.list.icon_size)
            .map(|(room, icon)| line.max(icon) + room);
        let high = |padding: Option<Edges>, content: Option<f32>| {
            padding
                .zip(content)
                .map(|(padding, content)| padding.top + content + padding.bottom)
        };
        for (padding, plain, with_icon) in [
            (combo_box.row_padding, 30.0, 32.0),
            (combo_box.first_row_padding, 31.0, 33.0),
        ] {
            assert_eq!(high(padding, Some(line)), Some(plain));
            assert_eq!(high(padding, content), Some(with_icon));
        }
    }
}

/// K991, K992 (probe Q44): Qt's lines 18 apart for Noto Sans 10, each on its own device row: a
/// `QPlainTextEdit`'s blocks at 4, 22 and 40 with ink tops 23 and 22 rows apart at 1.25, 18 at 1
/// and 27 at 1.5.
#[test]
fn qt_s_line_boxes_are_k991_s() {
    use crate::typography::TextMetrics;
    let theme = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    let metrics = theme.typography.text_metrics;
    assert_eq!(metrics, Some(TextMetrics::QtFontMetrics));
    let metrics = TextMetrics::QtFontMetrics;
    let advance = metrics.line_advance(&theme.typography.body);
    assert_eq!(advance, 18.0);
    let gaps = |scale: f32| {
        let rows = [0, 1, 2].map(|line| metrics.line_device_row(4.0, advance, line, scale));
        [rows[1] - rows[0], rows[2] - rows[1]]
    };
    assert_eq!(gaps(1.0), [18.0, 18.0]);
    assert_eq!(gaps(1.25), [23.0, 22.0]);
    assert_eq!(gaps(1.5), [27.0, 27.0]);
}

/// Review 77, MINOR 3: every breezerc `ButtonSize` value K1133 read, as the button's side in half
/// grid units, and none for a value it did not read.
#[test]
fn every_button_size_q55_read_is_k1133_s() {
    for (value, halves) in [
        (None, Some(4)),
        (Some("ButtonTiny"), Some(2)),
        (Some("0"), Some(2)),
        (Some("ButtonSmall"), Some(3)),
        (Some("1"), Some(3)),
        (Some("ButtonDefault"), Some(4)),
        (Some("2"), Some(4)),
        (Some("ButtonLarge"), Some(5)),
        (Some("3"), Some(5)),
        (Some("ButtonVeryLarge"), Some(7)),
        (Some("4"), Some(7)),
        (Some("ButtonHuge"), Some(4)),
        (Some("ButtonVeryHuge"), Some(4)),
        (Some("ButtonOversized"), Some(4)),
        (Some("Tiny"), Some(4)),
        (Some("Huge"), Some(4)),
        (Some("5"), Some(4)),
        (Some("6"), Some(4)),
        (Some("7"), Some(4)),
        (Some("Large"), None),
        (Some("8"), None),
        (Some(""), None),
    ] {
        assert_eq!(button_side_halves(value), halves, "{value:?}");
    }
}

/// K1131, K1134: an item's margin lies toward the end that holds it, the outermost's b + 2s; a
/// kind at both ends, at none, or at places of different margins has no side margin.
#[test]
fn a_caption_item_s_side_margin_follows_its_place() {
    use crate::window::{CaptionButtonKind as K, CaptionLayout};
    let layout = |leading: &[K], trailing: &[K]| {
        CaptionLayout::new(Arc::from(leading.to_vec()), Arc::from(trailing.to_vec()))
    };
    let kwin = layout(&[K::WindowIcon], &[K::Minimize, K::Maximize, K::Close]);
    assert_eq!(
        caption_side_margin(&kwin, K::WindowIcon, 4.0, Some(4.0)),
        Some((true, 8.0))
    );
    assert_eq!(
        caption_side_margin(&kwin, K::Minimize, 4.0, Some(4.0)),
        Some((false, 4.0))
    );
    assert_eq!(
        caption_side_margin(&kwin, K::Close, 4.0, Some(4.0)),
        Some((false, 8.0))
    );
    assert_eq!(caption_side_margin(&kwin, K::Restore, 4.0, Some(4.0)), None);
    let both = layout(&[K::Close], &[K::Close]);
    assert_eq!(caption_side_margin(&both, K::Close, 4.0, Some(0.0)), None);
    let twice = layout(&[K::Close, K::Minimize, K::Close], &[]);
    assert_eq!(
        caption_side_margin(&twice, K::Close, 4.0, Some(0.0)),
        Some((true, 4.0))
    );
    assert_eq!(caption_side_margin(&twice, K::Close, 4.0, Some(2.0)), None);
    // review 78, M3: a side border not read at the bar's s places no outermost item
    assert_eq!(caption_side_margin(&kwin, K::Close, 4.0, None), None);
    assert_eq!(
        caption_side_margin(&kwin, K::Minimize, 4.0, None),
        Some((false, 4.0))
    );
}

/// K1134, K1136 to K1138 (probes Q55, Q57): with side borders the bar keeps its height, the
/// outermost item of each end stands b + 2s in, b = k s, and the frame's borders are the sides and
/// the bottom's rule: from `Normal` up the sides, `Tiny` max(s, 4), `NoSides` s + 3, each border
/// size at the s it was read at alone (review 78, M3: `Tiny` and `NoSides` 2 to 6, `Normal`,
/// `Large` and `Oversized` 2 and 3, the others 2), elsewhere neither the frame's borders nor the
/// outermost items' margins; none at another button size, under a border size Q55 did not read,
/// and no maximized bar or restore button with borders.
#[test]
fn side_borders_move_the_outermost_items_in_and_lay_the_frame_s_borders() {
    use crate::window::{CaptionButtonKind, WindowState};
    let noto = |points: f32, m_height: u32| {
        let mut font = OsFont::new(
            Some(Arc::from("Noto Sans")),
            Some(FontSize::Pt(points)),
            None,
            None,
            None,
        );
        font.line_metrics = Some(FONT_FACE);
        (Some(font), Some(m_height))
    };
    let at_one = ThemeContext::light().with_display_scale(1.0);
    let default_font = (None, None);
    // (font and T, BorderSize, button size, the bar and the margin 2s, b and the bottom border)
    let cases = [
        (
            default_font.clone(),
            "Normal",
            None,
            Some((28.0, 4.0)),
            Some((4.0, 4.0)),
        ),
        (
            default_font.clone(),
            "Tiny",
            None,
            Some((28.0, 4.0)),
            Some((2.0, 4.0)),
        ),
        (
            default_font.clone(),
            "NoSides",
            None,
            Some((28.0, 4.0)),
            Some((0.0, 5.0)),
        ),
        (
            default_font.clone(),
            "None",
            None,
            Some((28.0, 4.0)),
            Some((0.0, 0.0)),
        ),
        (
            default_font.clone(),
            "Oversized",
            None,
            Some((28.0, 4.0)),
            Some((20.0, 20.0)),
        ),
        (
            default_font.clone(),
            "VeryHuge",
            None,
            Some((28.0, 4.0)),
            Some((12.0, 12.0)),
        ),
        (
            noto(14.0, 14),
            "Tiny",
            None,
            Some((40.0, 6.0)),
            Some((3.0, 4.0)),
        ),
        (
            noto(14.0, 14),
            "NoSides",
            None,
            Some((40.0, 6.0)),
            Some((0.0, 6.0)),
        ),
        (
            noto(14.0, 14),
            "Normal",
            None,
            Some((40.0, 6.0)),
            Some((6.0, 6.0)),
        ),
        (
            noto(14.0, 14),
            "Oversized",
            None,
            Some((40.0, 6.0)),
            Some((30.0, 30.0)),
        ),
        // review 78, M3: VeryHuge and None read at s 2 alone
        (noto(14.0, 14), "VeryHuge", None, Some((40.0, 6.0)), None),
        (noto(14.0, 14), "None", None, Some((40.0, 6.0)), None),
        (
            noto(24.0, 24),
            "Tiny",
            None,
            Some((72.0, 12.0)),
            Some((6.0, 6.0)),
        ),
        (
            noto(24.0, 24),
            "NoSides",
            None,
            Some((72.0, 12.0)),
            Some((0.0, 9.0)),
        ),
        (noto(24.0, 24), "Normal", None, Some((72.0, 12.0)), None),
        (noto(24.0, 27), "NoSides", None, Some((84.0, 14.0)), None),
        (noto(24.0, 27), "Tiny", None, Some((84.0, 14.0)), None),
        (noto(24.0, 27), "Large", None, Some((84.0, 14.0)), None),
        // review 78, MINOR 2: s 1, below the s 2 to 6 Tiny and NoSides were read at
        (noto(6.0, 5), "Tiny", None, Some((16.0, 2.0)), None),
        (noto(6.0, 5), "NoSides", None, Some((16.0, 2.0)), None),
        // review 79, S1: Normal read at s 2 and 3 alone, VeryHuge at s 2 alone (T 16: s 4)
        (noto(14.0, 16), "Normal", None, Some((48.0, 8.0)), None),
        (noto(6.0, 5), "Normal", None, Some((16.0, 2.0)), None),
        (noto(6.0, 5), "VeryHuge", None, Some((16.0, 2.0)), None),
        (
            default_font.clone(),
            "Tiny",
            Some("ButtonLarge"),
            None,
            None,
        ),
        (default_font.clone(), "Gigantic", None, None, None),
    ];
    for ((title_font, m_height), size, button_size, sizes, borders) in cases {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                title_bar_font: title_font.clone(),
                kde_title_font_m_height: m_height,
                kde_decoration_border_size_auto: Some(false),
                kde_decoration_border_size: Some(Arc::from(size)),
                kde_decoration_button_size: button_size.map(Arc::from),
                ..system(None)
            })
            .resolve(&at_one);
        let window = &theme.window;
        let at = format!("{m_height:?} {size} {button_size:?}");
        assert_eq!(
            window.title_bar_height(WindowState::default()),
            sizes.map(|(bar, _)| bar),
            "{at}"
        );
        let maximized = WindowState {
            maximized: true,
            ..WindowState::default()
        };
        let default_bar = sizes.is_some() && size == "None" && title_font.is_none();
        assert_eq!(
            window.title_bar_height(maximized),
            default_bar.then_some(TITLE_BAR_HEIGHT),
            "{at}"
        );
        let restore = window.caption_button(CaptionButtonKind::Restore, WidgetState::NONE);
        assert_eq!(restore.min_size[0].is_some(), default_bar, "{at}");
        assert_eq!(
            window.frame_borders,
            borders.map(|(b, bottom)| Edges::new(0.0, b, bottom, b)),
            "{at}"
        );
        let Some((_, margin)) = sizes else {
            continue;
        };
        let side = |kind| window.caption_button(kind, WidgetState::NONE).margin;
        let (icon, close) = match borders {
            Some((b, _)) => (
                Edges::new(margin, 0.0, 0.0, b + margin),
                Edges::new(margin, b + margin, 0.0, 0.0),
            ),
            None => (
                Edges::new(margin, 0.0, 0.0, 0.0),
                Edges::new(margin, 0.0, 0.0, 0.0),
            ),
        };
        assert_eq!(side(CaptionButtonKind::WindowIcon), icon, "{at}");
        assert_eq!(side(CaptionButtonKind::Close), close, "{at}");
        for kind in [CaptionButtonKind::Minimize, CaptionButtonKind::Maximize] {
            assert_eq!(
                side(kind),
                Edges::new(margin, margin, 0.0, 0.0),
                "{at} {kind:?}"
            );
        }
    }
    let plain = Theme::preset(Preset::KdeBreeze).resolve(&ThemeContext::light());
    assert_eq!(plain.window.frame_borders, Some(Edges::ZERO));
}

/// K1124 to K1128 (probe Q55): a hovered minimize, maximize or restore button is a pill in the
/// foreground, pressed the foreground at 30 % over the bar (light #a6a8ab active, #b2b3b5
/// inactive; dark #686a6d, #626466, each within 1); close #ff98a2 hovered in the active window,
/// #da4453 in the inactive one, #6d2229 pressed; the glyphs in the foreground at rest and in the
/// bar's own fill hovered and pressed; no fade. None of the foreground's looks where the Window
/// set's text is another colour than the Header's, the Button set's changing nothing (K1170),
/// and no close colour under another negative text; under `[WM]` its title text as written
/// (K1191).
#[test]
fn the_caption_buttons_hover_and_press_as_q55_read() {
    use crate::window::CaptionButtonKind;
    let pill = Corners {
        radius: CornerRadius::Pill,
        curve: CornerCurve::Circular,
    };
    let cases = [
        (ThemeContext::light(), true, 0x232629, 0xdee0e2, 0xa6a8ab),
        (ThemeContext::light(), false, 0x232629, 0xeff0f1, 0xb2b3b5),
        (ThemeContext::dark(), true, 0xfcfcfc, 0x292c30, 0x686a6d),
        (ThemeContext::dark(), false, 0xfcfcfc, 0x202326, 0x626466),
    ];
    for (ctx, active, foreground, bar, pressed) in cases {
        let theme =
            Theme::preset(Preset::KdeBreeze).resolve(&ctx.clone().with_window_active(active));
        let window = &theme.window;
        let at = format!("{:?} {active}", ctx.scheme);
        assert_eq!(
            window.title_bar(crate::window::WindowState::default()).fill,
            Paint::Solid(hex(bar)),
            "{at}"
        );
        for kind in [
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Restore,
            CaptionButtonKind::Close,
        ] {
            let rest = window.caption_button(kind, WidgetState::NONE);
            assert_eq!(rest.fill, Paint::None, "{at} {kind:?}");
            assert_eq!(rest.stated_fades(), Some(&[][..]), "{at} {kind:?}");
            assert_eq!(
                rest.transition.map(|t| t.duration_ms),
                Some(0),
                "{at} {kind:?}"
            );
            let icon = window.caption_icon(kind, WidgetState::NONE);
            assert_eq!(icon.color, hex(foreground), "{at} {kind:?}");
            assert!(icon.stated.contains(IconStated::COLOR), "{at} {kind:?}");
            assert_eq!(icon.stated_fades(), Some(&[][..]), "{at} {kind:?}");
            for state in [
                WidgetState::HOVER,
                WidgetState::PRESSED,
                WidgetState::HOVER | WidgetState::PRESSED,
            ] {
                assert_eq!(
                    window.caption_icon(kind, state).color,
                    hex(bar),
                    "{at} {kind:?} {state:?}"
                );
                assert_eq!(
                    window.caption_button(kind, state).corners,
                    pill,
                    "{at} {kind:?} {state:?}"
                );
            }
            let hovered = window.caption_button(kind, WidgetState::HOVER).fill;
            let held = [
                window.caption_button(kind, WidgetState::PRESSED).fill,
                window
                    .caption_button(kind, WidgetState::HOVER | WidgetState::PRESSED)
                    .fill,
            ];
            if kind == CaptionButtonKind::Close {
                let hover = if active { 0xff98a2 } else { 0xda4453 };
                assert_eq!(hovered, Paint::Solid(hex(hover)), "{at}");
                let close_pressed = Paint::Solid(hex(0x6d2229));
                assert_eq!(held, [close_pressed.clone(), close_pressed], "{at}");
            } else {
                assert_eq!(hovered, Paint::Solid(hex(foreground)), "{at} {kind:?}");
                for fill in held {
                    let Paint::Solid(fill) = fill else {
                        panic!("{at} {kind:?}: {fill:?}");
                    };
                    let got = fill.composite_over(hex(bar)).to_srgb8();
                    let want = hex(pressed).to_srgb8();
                    for channel in 0..3 {
                        assert!(
                            got[channel].abs_diff(want[channel]) <= 1,
                            "{at} {kind:?}: {got:?} {want:?}"
                        );
                    }
                }
            }
        }
        assert!(
            !window
                .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::HOVER)
                .stated
                .contains(IconStated::FADES),
            "{at}"
        );
    }
    // review 78, M2: a lit glyph is stated where its kind's fill is alone
    let other = |edit: &dyn Fn(&mut OsColors)| {
        let theme = light_with(system_with(|os| {
            os.kde_title_bar_inactive_negative = Some(hex(0xda4453));
            edit(os);
        }));
        let fill = |kind| theme.window.caption_button(kind, WidgetState::HOVER).fill;
        let lit = |kind| {
            [WidgetState::HOVER, WidgetState::PRESSED].map(|state| {
                let icon = theme.window.caption_icon(kind, state);
                icon.stated
                    .contains(IconStated::COLOR)
                    .then_some(icon.color)
            })
        };
        (
            fill(CaptionButtonKind::Minimize),
            fill(CaptionButtonKind::Close),
            lit(CaptionButtonKind::Minimize),
            lit(CaptionButtonKind::Close),
        )
    };
    let bar = Some(hex(0xdee0e2));
    // K1170 (probe Q62): with the Header groups the Button set's text changes nothing
    let (minimize, close, minimize_glyph, close_glyph) = other(&|os| {
        os.surfaces.get_or_insert_default().button = Some(SurfaceColors {
            foreground: Some(hex(0x102030)),
            ..SurfaceColors::default()
        });
    });
    assert_eq!(minimize, Paint::Solid(hex(0x232629)));
    assert_eq!(close, Paint::Solid(hex(0xff98a2)));
    assert_eq!(minimize_glyph, [bar, bar]);
    assert_eq!(close_glyph, [bar, bar]);
    // the Window set's text another colour than the Header's: the Header's (K1207, K1210, probe
    // Q69 separated them)
    let (minimize, _, minimize_glyph, _) = other(&|os| {
        let surfaces = os.surfaces.get_or_insert_default();
        let text = |ink: u32| SurfaceColors {
            foreground: Some(hex(ink)),
            ..SurfaceColors::default()
        };
        surfaces.window = Some(text(0x102030));
        surfaces.header = Some(text(0x232629));
    });
    assert_eq!(minimize, Paint::Solid(hex(0x232629)));
    assert_eq!(minimize_glyph, [bar, bar]);
    // K1150 (probe Q60): the Window set's negative text changes nothing
    let (minimize, close, minimize_glyph, close_glyph) =
        other(&|os| os.status = Some([Some(hex(0xe00000)), None, None, None]));
    assert_eq!(minimize, Paint::Solid(hex(0x232629)));
    assert_eq!(close, Paint::Solid(hex(0xff98a2)));
    assert_eq!(minimize_glyph, [bar, bar]);
    assert_eq!(close_glyph, [bar, bar]);
    // a scheme that does not write `[Colors:Header][Inactive] ForegroundNegative`: no fill, and
    // the glyph keeps its rest colour, not the bar's
    let (_, close, _, close_glyph) = other(&|os| os.kde_title_bar_inactive_negative = None);
    assert_eq!(close, Paint::None);
    let rest = Some(hex(0x232629));
    assert_eq!(close_glyph, [rest, rest]);
    // review 78, MINOR 2: no Header group and no `[WM]`, and no title bar stated: no foreground
    // fill and no lit minimize glyph; the close colours the system states (K1167, Window's
    // negative there), the lit close glyph in the bar's fill (K1164)
    let (minimize, close, minimize_glyph, close_glyph) = other(&|os| os.kde_no_header_group = true);
    assert_eq!(
        [minimize, close],
        [Paint::None, Paint::Solid(hex(0xff98a2))]
    );
    assert_eq!([minimize_glyph, close_glyph], [[None, None], [bar, bar]]);
    // K1152: no Header group, the title bars `[WM]`'s, its active text the Window and the Button
    // set's: the minimize fill, no lit minimize glyph, the lit close glyph in `[WM]`'s bar (K1164);
    // K1191: another `[WM] activeForeground` lights it as written
    let wm = |ink: u32| {
        move |os: &mut OsColors| {
            os.kde_title_bars_from_wm = true;
            let surfaces = os.surfaces.get_or_insert_default();
            surfaces.title_bar = Some(SurfaceColors {
                background: Some(hex(0xe3e5e7)),
                foreground: Some(hex(ink)),
                ..SurfaceColors::default()
            });
            for set in [&mut surfaces.window, &mut surfaces.button] {
                *set = Some(SurfaceColors {
                    foreground: Some(hex(0x232629)),
                    ..SurfaceColors::default()
                });
            }
        }
    };
    let (minimize, close, minimize_glyph, close_glyph) = other(&wm(0x232629));
    assert_eq!(
        [minimize, close],
        [Paint::Solid(hex(0x232629)), Paint::Solid(hex(0xff98a2))]
    );
    let wm_bar = Some(hex(0xe3e5e7));
    assert_eq!(
        [minimize_glyph, close_glyph],
        [[None, None], [wm_bar, wm_bar]]
    );
    let (minimize, ..) = other(&wm(0x102030));
    assert_eq!(minimize, Paint::Solid(hex(0x102030)));
    // review 80, S1, settled by K1191: `[WM] activeForeground` the Window set's text alone, then
    // the Button set's alone: `[WM]`'s text either way
    let ink = |set: fn(&mut OsSurfaceOverrides) -> &mut Option<SurfaceColors>| {
        move |os: &mut OsColors| {
            wm(0x232629)(os);
            *set(os.surfaces.get_or_insert_default()) = Some(SurfaceColors {
                foreground: Some(hex(0x102030)),
                ..SurfaceColors::default()
            });
        }
    };
    let wm_ink = Paint::Solid(hex(0x232629));
    let (window_text_alone, ..) = other(&ink(|surfaces| &mut surfaces.button));
    assert_eq!(window_text_alone, wm_ink);
    let (button_text_alone, ..) = other(&ink(|surfaces| &mut surfaces.window));
    assert_eq!(button_text_alone, wm_ink);
    // review 80, MINOR 4, settled by K1191: the Button set's text not stated, `[WM]`'s text
    let (unstated, ..) = other(&|os| {
        wm(0x232629)(os);
        if let Some(surfaces) = os.surfaces.as_mut() {
            surfaces.button = None;
        }
    });
    assert_eq!(unstated, wm_ink);
}

/// K1150, K1151 (probe Q60), K1165, K1166 (probe Q62): the close button is lit from
/// `[Colors:Header][Inactive] ForegroundNegative` n: hovered in the active window
/// n.lighter(150), in an inactive one n, pressed n.darker(200), not floor(n / 2); every n Q60
/// and Q62 read, with its readings; the glyph in the bar's fill under each (K1164).
#[test]
fn the_close_button_is_lit_from_the_inactive_header_s_negative_text() {
    use crate::window::CaptionButtonKind;
    // (n, hovered active, pressed)
    let readings = [
        (0xda4453, 0xff98a2, 0x6d2229),
        (0x787828, 0xb4b43c, 0x3c3c14),
        (0x6428dc, 0xa679ff, 0x32146e),
        (0xf0f0e6, 0xffffff, 0x787873),
        (0x0000ff, 0x7f7fff, 0x00007f),
        (0x323232, 0x4b4b4b, 0x191919),
        (0xc87814, 0xffad46, 0x643c0a),
        (0x1e8cc8, 0x53c2ff, 0x0f4664),
        // K1165, K1166: where darker(200) and floor(n / 2) differ, and where lighter(150)'s
        // 8-bit rounding decides
        (0x000133, 0x00024c, 0x000119),
        (0xda3355, 0xff849d, 0x6d1a2b),
        (0x801111, 0xc01a1a, 0x400909),
        (0x33da33, 0x84ff84, 0x1a6d1a),
        (0x5533da, 0x9d84ff, 0x2b1a6d),
        (0xfe3333, 0xffb1b1, 0x7f1a1a),
        (0x335564, 0x4d7f96, 0x1a2a32),
        (0x1155aa, 0x1980ff, 0x082b55),
        (0xaa5511, 0xff8019, 0x552b08),
        (0x645533, 0x967f4d, 0x322a1a),
    ];
    for (n, hovered, pressed) in readings {
        assert_eq!(close_hover_active(hex(n)), Some(hex(hovered)), "{n:06x}");
        assert_eq!(close_pressed(hex(n)), Some(hex(pressed)), "{n:06x}");
        for active in [true, false] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(system_with(|os| {
                    os.kde_title_bar_inactive_negative = Some(hex(n));
                }))
                .resolve(&ThemeContext::light().with_window_active(active));
            let close = |state| {
                theme
                    .window
                    .caption_button(CaptionButtonKind::Close, state)
                    .fill
            };
            let hover = if active { hovered } else { n };
            assert_eq!(
                close(WidgetState::HOVER),
                Paint::Solid(hex(hover)),
                "{n:06x}"
            );
            assert_eq!(
                close(WidgetState::PRESSED),
                Paint::Solid(hex(pressed)),
                "{n:06x}"
            );
            // K1164 (review 80, M1): the lit glyph in the bar's fill under every n
            let bar = if active { 0xdee0e2 } else { 0xeff0f1 };
            for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                let icon = theme.window.caption_icon(CaptionButtonKind::Close, state);
                assert!(icon.stated.contains(IconStated::COLOR), "{n:06x}");
                assert_eq!(icon.color, hex(bar), "{n:06x} {state:?}");
            }
        }
    }
    // K1243 (probe Q74): a translucent negative lit at its own alpha
    assert_eq!(
        close_hover_active(Color::from_srgb8(0, 128, 0, 128)),
        Some(Color::from_srgb8(0, 192, 0, 128))
    );
    assert_eq!(
        close_pressed(Color::from_srgb8(0, 128, 0, 128)),
        Some(Color::from_srgb8(0, 64, 0, 128))
    );
}

/// K1151 (review 79, S2): the close colours' rules give Qt's own `QColor::lighter(150)` and
/// `darker(200)` for each of the 2197 colours of `tests/fixtures/qt-qcolor-lighter-darker.txt`.
#[test]
fn the_close_colours_are_qcolor_s_lighter_and_darker_over_qt_s_vector() -> TestResult {
    const VECTOR: &str = include_str!("../../../tests/fixtures/qt-qcolor-lighter-darker.txt");
    let colour = |text: &str| u32::from_str_radix(text, 16).map(hex);
    let mut lines = 0_usize;
    for line in VECTOR.lines().filter(|line| !line.starts_with('#')) {
        let columns: Vec<&str> = line.split('\t').collect();
        let [n, lighter, darker] = columns.as_slice() else {
            return Err(format!("not three columns: {line:?}").into());
        };
        let n = colour(n)?;
        assert_eq!(close_hover_active(n), Some(colour(lighter)?), "{line}");
        assert_eq!(close_pressed(n), Some(colour(darker)?), "{line}");
        lines = lines.saturating_add(1);
    }
    assert_eq!(lines, 2197);
    Ok(())
}

/// K1152 (probe Q60, BreezeLight changed as Q60 changed it, light): without
/// `[Colors:Header][Inactive]` the close colours follow `[Colors:Header] ForegroundNegative`
/// (200,120,20), the inactive bar is Header's #dee0e2 and its minimize press #a6a8ab, the active
/// window's; without both Header groups (with Q60's `[WM]`) they follow `[Colors:Window]
/// ForegroundNegative` (30,140,200), the bar #e3e5e7 / #eff0f1, minimize hovered #232629 /
/// #707d8a and pressed #a9acae / #c9ced2, active / inactive; the lit close glyph in the bar's
/// fill under both (K1164), the lit minimize glyph with the Header group alone; `[WM]`'s title
/// text lights minimize as written, whatever the Window and Button sets hold (K1191).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn without_the_inactive_header_group_the_close_colours_follow_k1152_s_keys() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/BreezeLight.colors");
    let file = std::fs::read_to_string(path)?;
    // (no Header group, [close hover, close pressed, bar, minimize hover, minimize pressed] in
    // the active and the inactive window)
    let cases = [
        (
            false,
            [
                [0xffad46, 0x643c0a, 0xdee0e2, 0x232629, 0xa6a8ab],
                [0xc87814, 0x643c0a, 0xdee0e2, 0x232629, 0xa6a8ab],
            ],
        ),
        (
            true,
            [
                [0x53c2ff, 0x0f4664, 0xe3e5e7, 0x232629, 0xa9acae],
                [0x1e8cc8, 0x0f4664, 0xeff0f1, 0x707d8a, 0xc9ced2],
            ],
        ),
    ];
    for (no_header, readings) in cases {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &file);
        ini.remove_section("Colors:Header][Inactive")
            .ok_or("no inactive Header group")?;
        if no_header {
            ini.remove_section("Colors:Header")
                .ok_or("no Header group")?;
            ini.set(
                "Colors:Window",
                "ForegroundNegative",
                Some("30,140,200".to_owned()),
            );
        } else {
            ini.set(
                "Colors:Header",
                "ForegroundNegative",
                Some("200,120,20".to_owned()),
            );
        }
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for (active, [hover, pressed, bar, minimize, minimize_pressed]) in
            [true, false].into_iter().zip(readings)
        {
            let at = format!("{no_header} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            let fill = |kind, state| window.caption_button(kind, state).fill;
            assert_eq!(
                fill(CaptionButtonKind::Close, WidgetState::HOVER),
                Paint::Solid(hex(hover)),
                "{at}"
            );
            assert_eq!(
                fill(CaptionButtonKind::Close, WidgetState::PRESSED),
                Paint::Solid(hex(pressed)),
                "{at}"
            );
            assert_eq!(
                window.title_bar(WindowState::default()).fill,
                Paint::Solid(hex(bar)),
                "{at}"
            );
            assert_eq!(
                fill(CaptionButtonKind::Minimize, WidgetState::HOVER),
                Paint::Solid(hex(minimize)),
                "{at}"
            );
            let Paint::Solid(held) = fill(CaptionButtonKind::Minimize, WidgetState::PRESSED) else {
                panic!("{at}: no pressed minimize fill");
            };
            let got = held.composite_over(hex(bar)).to_srgb8();
            let want = hex(minimize_pressed).to_srgb8();
            for channel in 0..3 {
                assert!(
                    got[channel].abs_diff(want[channel]) <= 1,
                    "{at}: {got:?} {want:?}"
                );
            }
            // the close glyph lit in the bar's fill under either (K1164, review 80, M1); the
            // minimize glyph with the Header group alone
            for (kind, lit) in [
                (CaptionButtonKind::Minimize, (!no_header).then(|| hex(bar))),
                (CaptionButtonKind::Close, Some(hex(bar))),
            ] {
                let icon = window.caption_icon(kind, WidgetState::HOVER);
                let colour = icon
                    .stated
                    .contains(IconStated::COLOR)
                    .then_some(icon.color);
                assert_eq!(colour, lit, "{at} {kind:?}");
            }
        }
    }
    // without both Header groups, `[WM] inactiveForeground` another colour than the Window set's
    // ForegroundInactive: `[WM]`'s, as written (K1191)
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &file);
    for group in ["Colors:Header][Inactive", "Colors:Header"] {
        ini.remove_section(group).ok_or("no Header group")?;
    }
    ini.set("WM", "inactiveForeground", Some("100,100,100".to_owned()));
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    for (active, want) in [
        (true, Paint::Solid(hex(0x232629))),
        (false, Paint::Solid(hex(0x646464))),
    ] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(active));
        let hovered = theme
            .window
            .caption_button(CaptionButtonKind::Minimize, WidgetState::HOVER)
            .fill;
        assert_eq!(hovered, want, "{active}");
    }
    // review 80, MINOR 4, settled by K1191: the Window set without ForegroundInactive, the Button
    // set without ForegroundNormal: `[WM]`'s text as written
    for (group, key, active, ink) in [
        ("Colors:Window", "ForegroundInactive", false, 0x707d8a),
        ("Colors:Button", "ForegroundNormal", true, 0x232629),
    ] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &file);
        for header in ["Colors:Header][Inactive", "Colors:Header"] {
            ini.remove_section(header).ok_or("no Header group")?;
        }
        ini.remove_key(group, key).ok_or("no such key")?;
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(active));
        let hovered = theme
            .window
            .caption_button(CaptionButtonKind::Minimize, WidgetState::HOVER)
            .fill;
        assert_eq!(hovered, Paint::Solid(hex(ink)), "{group} {key}");
    }
    // review 82, MINOR 5: `[WM]`'s text each where stated (K1191); a key removed lights nothing
    // in its window, the other window keeping its own
    for (key, [active_ink, inactive_ink]) in [
        ("activeForeground", [None, Some(0x707d8a)]),
        ("inactiveForeground", [Some(0x232629), None]),
    ] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &file);
        for header in ["Colors:Header][Inactive", "Colors:Header"] {
            ini.remove_section(header).ok_or("no Header group")?;
        }
        ini.remove_key("WM", key).ok_or("no such key")?;
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for (active, ink) in [(true, active_ink), (false, inactive_ink)] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let fill = |state| {
                theme
                    .window
                    .caption_button(CaptionButtonKind::Minimize, state)
                    .fill
            };
            let want = ink.map_or(Paint::None, |ink| Paint::Solid(hex(ink)));
            assert_eq!(fill(WidgetState::HOVER), want, "{key} {active}");
            if ink.is_none() {
                assert_eq!(fill(WidgetState::PRESSED), Paint::None, "{key} {active}");
            }
        }
    }
    Ok(())
}

/// Probe Q69's schemes with both Header groups (`tests/fixtures/kde-q69/`, its `inputs` files),
/// laid as Q66's are (K1207 to K1212): the active bar and title Header's as read, the inactive
/// ones `[Colors:Header][Inactive]`'s through the inactive effects where they are on; minimize
/// lit in the title's text, Header's ForegroundNormal unlike Window's; the close negative the
/// subgroup's, without its key Window's, through the effects over the subgroup's background in
/// both windows; `[WM]` changing nothing.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q69_s_header_title_bars_take_the_inactive_effects() -> TestResult {
    let r = ProbeBar::new;
    // (file, effects on, active, inactive)
    let cases = [
        (
            "hfx_light",
            true,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "hfx_nowm_light",
            true,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "hfx_noneg_light",
            true,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xeeabb7, 0x4f393d))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0x9f727a, 0x4f393d))),
        ),
        (
            "hfx_dark",
            true,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "hfx_noneg_dark",
            true,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xd5a0c2, 0x473541))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0x8e6a81, 0x473541))),
        ),
        (
            "hraw_light",
            false,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hraw_noneg_light",
            false,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0x53c2ff, 0x0f4664))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hraw_dark",
            false,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hraw_noneg_dark",
            false,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0x53c2ff, 0x0f4664))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0x1e8cc8, 0x0f4664))),
        ),
    ];
    title_bars_laid_as_read("kde-q69", &cases)
}

/// Probe Q71's schemes with `[Colors:Header]` and without `[Colors:Header][Inactive]`
/// (`tests/fixtures/kde-q71/`, its `inputs` files), laid as Q69's are (K1213 to K1217): Header's
/// raw values in the active window; in an inactive one Header's own through the inactive effects
/// over Header's background where they are on, else as read; the close negative Header's, through
/// the effects in both windows; minimize, maximize and restore lit in the title's text, their
/// glyphs at rest in it; `[WM]` changing nothing.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q71_s_header_without_its_inactive_subgroup_takes_header_s_own() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let r = ProbeBar::new;
    let fx_light = (
        r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xffb19d, 0x683628))),
        r(0xe59596, 0xa74c61, 0xd38086, Some((0xd16b51, 0x683628))),
    );
    let raw_light = (
        r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xffad46, 0x643c0a))),
        r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xc87814, 0x643c0a))),
    );
    let fx_dark = (
        r(0x292c30, 0xe6d296, 0x625e4f, Some((0xffa27d, 0x6b3019))),
        r(0x984e55, 0xd7826d, 0xab5d5c, Some((0xd56032, 0x6b3019))),
    );
    let raw_dark = (
        r(0x292c30, 0xe6d296, 0x625e4f, Some((0xffad46, 0x643c0a))),
        r(0x292c30, 0xe6d296, 0x625e4f, Some((0xc87814, 0x643c0a))),
    );
    // (file, effects on, active, inactive)
    let cases = [
        ("hfx_nosub_light", true, fx_light.0, fx_light.1),
        ("hfx_nosub_nowm_light", true, fx_light.0, fx_light.1),
        ("hraw_nosub_light", false, raw_light.0, raw_light.1),
        ("hraw_nosub_nowm_light", false, raw_light.0, raw_light.1),
        ("hfx_nosub_dark", true, fx_dark.0, fx_dark.1),
        ("hfx_nosub_nowm_dark", true, fx_dark.0, fx_dark.1),
        ("hraw_nosub_dark", false, raw_dark.0, raw_dark.1),
        ("hraw_nosub_nowm_dark", false, raw_dark.0, raw_dark.1),
    ];
    title_bars_laid_as_read("kde-q71", &cases)?;
    // K1216: the resting minimize, maximize and restore glyphs in the state's title colour
    for &(name, _, _, _) in &cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q71")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let title = theme.window.title(WindowState::default()).color;
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
            ] {
                let icon = theme.window.caption_icon(kind, WidgetState::NONE);
                assert!(icon.stated.contains(IconStated::COLOR), "{name} {active}");
                assert_eq!(icon.color, title, "{name} {active} {kind:?}");
            }
        }
    }
    Ok(())
}

/// Probe Q70's schemes without both Header groups and `[WM]` (`tests/fixtures/kde-q70/`, its
/// `inputs` files), laid as Q66's are (K1225 to K1227): where `[Colors:Window][Inactive]` or
/// `[Colors:Window]` lacks ForegroundNegative the close button is lit from the built-in
/// 218,68,83, light and dark, whatever the file holds near it or the scheme it names; a Window
/// set without BackgroundNormal and ForegroundNormal takes Breeze Light's #eff0f1 and #232629
/// in a dark file.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q70_s_missing_window_keys_take_the_built_in_defaults() -> TestResult {
    let r = ProbeBar::new;
    let red = |hover| Some((hover, 0x6d2229));
    let light = r(0xeff0f1, 0x232629, 0xb2b3b5, red(0xff98a2));
    let dark = r(0x202326, 0xfcfcfc, 0x626466, red(0xff98a2));
    let sub_light = r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, red(0xda4453));
    let sub_dark = r(0x37281e, 0xdcaa6e, 0x694f36, red(0xda4453));
    let plain_light = r(0xeff0f1, 0x232629, 0xb2b3b5, red(0xda4453));
    // (file, effects on, active, inactive)
    let cases = [
        ("part_dark", false, dark, sub_dark),
        ("part_fbneg_dark", false, dark, sub_dark),
        ("nored_light", false, light, sub_light),
        ("nored_dark", false, dark, sub_dark),
        ("named_light", false, light, sub_light),
        ("nowinneg_light", false, light, plain_light),
        ("nowinkeys_dark", false, light, plain_light),
    ];
    title_bars_laid_as_read("kde-q70", &cases)
}

/// Probe Q73's schemes (`tests/fixtures/kde-q73/`, its `inputs` files), laid as Q66's are: the
/// bar reads none of the Window set's other ten keys, written or missing (K1230); 218,68,83
/// through the inactive effects where they are on, in the active window too (K1232); a Header
/// group without the key and the subgroup takes Window's through the effects over the Header's
/// background, 218,68,83 without Window's (K1233); a Window key with a comma that is no colour
/// as a missing one, a dark file's bar #eff0f1 (K1234); an empty ForegroundNegative no close
/// fill (K1235); under `[WM]` without Window's key 237,21,2 as written (K1236); both Header
/// groups and Window without the key 218,68,83, through the effects where on (K1237).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q73_s_window_keys_take_what_kwin_draws() -> TestResult {
    let r = ProbeBar::new;
    let close = |hover, pressed| Some((hover, pressed));
    let red = |hover| Some((hover, 0x6d2229));
    let light = |c| r(0xeff0f1, 0x232629, 0xb2b3b5, c);
    let dark = |c| r(0x202326, 0xfcfcfc, 0x626466, c);
    let wm_light = |c| r(0xd2e6d7, 0x143c78, 0x99b3bb, c);
    let wm_light_inactive = |c| r(0xebd7e1, 0xc82878, 0xe1a3c2, c);
    let wm_dark = |c| r(0x1e3c2d, 0xb4dcff, 0x4b6c6c, c);
    let wm_dark_inactive = |c| r(0x3c1e2d, 0xff8cc8, 0x773f5c, c);
    let wm_hot = close(0xff7367, 0x760a01);
    let wm_cool = close(0xed1502, 0x760a01);
    let bg_dark = |c| r(0xeff0f1, 0xfcfcfc, 0xf3f4f4, c);
    let h_light = |c| r(0xdee0e2, 0x3c145a, 0xada3b9, c);
    let h_dark = |c| r(0x292c30, 0xe6d296, 0x625e4f, c);
    // (file, effects on, active, inactive)
    let cases = [
        (
            "base_light",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        (
            "dist_light",
            false,
            light(close(0x3cffff, 0x145555)),
            light(close(0x28aaaa, 0x145555)),
        ),
        (
            "miss10_light",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        ("base_dark", false, dark(red(0xff98a2)), dark(red(0xda4453))),
        (
            "dist_dark",
            false,
            dark(close(0x3cffff, 0x145555)),
            dark(close(0x28aaaa, 0x145555)),
        ),
        (
            "miss10_dark",
            false,
            dark(red(0xff98a2)),
            dark(red(0xda4453)),
        ),
        (
            "fxpart_light",
            true,
            light(close(0xffaeab, 0x69302e)),
            r(0xe59794, 0xb95f49, 0xd8867e, close(0xd25f5b, 0x69302e)),
        ),
        (
            "fxnoneg_light",
            true,
            light(close(0xffb3b6, 0x6c2e31)),
            r(0xe99999, 0x9f5051, 0xd38384, close(0xd95c61, 0x6c2e31)),
        ),
        (
            "fxpart_dark",
            true,
            dark(close(0xffa5a4, 0x692b2b)),
            r(0xb24735, 0xdd7157, 0xbf5440, close(0xd35555, 0x692b2b)),
        ),
        (
            "fxnoneg_dark",
            true,
            dark(close(0xffa2a6, 0x682b2d)),
            r(0x964c53, 0xdd8e8e, 0xab6065, close(0xd0565a, 0x682b2d)),
        ),
        (
            "hfxnn_light",
            true,
            h_light(close(0xf2a8c2, 0x513841)),
            r(0xe59596, 0xa74c61, 0xd38086, close(0xa17081, 0x513841)),
        ),
        (
            "hfxnn_nowin_light",
            true,
            h_light(close(0xffb0b3, 0x6a2f31)),
            r(0xe59596, 0xa74c61, 0xd38086, close(0xd55d62, 0x6a2f31)),
        ),
        (
            "hfxnn_dark",
            true,
            h_dark(close(0xc2a0d2, 0x413546)),
            r(0x984e55, 0xd7826d, 0xab5d5c, close(0x816b8c, 0x413546)),
        ),
        (
            "hfxnn_nowin_dark",
            true,
            h_dark(close(0xffa2a6, 0x672b2e)),
            r(0x984e55, 0xd7826d, 0xab5d5c, close(0xcf575c, 0x672b2e)),
        ),
        (
            "bad_a_light",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        (
            "bad_b_light",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        (
            "badc_bg_light",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        (
            "bad_a_dark",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        (
            "bad_b_dark",
            false,
            light(red(0xff98a2)),
            light(red(0xda4453)),
        ),
        (
            "badc_bg_dark",
            false,
            bg_dark(red(0xff98a2)),
            bg_dark(red(0xda4453)),
        ),
        ("badc_neg_light", false, light(None), light(None)),
        ("badc_neg_dark", false, dark(None), dark(None)),
        (
            "wmnn_fx_light",
            true,
            wm_light(wm_hot),
            wm_light_inactive(wm_cool),
        ),
        (
            "wmnn_fx_nosub_light",
            true,
            wm_light(wm_hot),
            wm_light_inactive(wm_cool),
        ),
        (
            "wmnn_raw_nosub_light",
            false,
            wm_light(wm_hot),
            wm_light_inactive(wm_cool),
        ),
        (
            "wmnn_fx_dark",
            true,
            wm_dark(wm_hot),
            wm_dark_inactive(wm_cool),
        ),
        (
            "wmnn_fx_nosub_dark",
            true,
            wm_dark(wm_hot),
            wm_dark_inactive(wm_cool),
        ),
        (
            "wmnn_raw_nosub_dark",
            false,
            wm_dark(wm_hot),
            wm_dark_inactive(wm_cool),
        ),
        (
            "hhnn_fx_light",
            true,
            h_light(close(0xffaeab, 0x69302e)),
            r(0xe59794, 0xb95f49, 0xd8867e, close(0xd25f5b, 0x69302e)),
        ),
        (
            "hhnn_raw_light",
            false,
            h_light(red(0xff98a2)),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, red(0xda4453)),
        ),
        (
            "hhnn_fx_dark",
            true,
            h_dark(close(0xffa5a4, 0x692b2b)),
            r(0xb24735, 0xdd7157, 0xbf5440, close(0xd35555, 0x692b2b)),
        ),
        (
            "hhnn_raw_dark",
            false,
            h_dark(red(0xff98a2)),
            r(0x37281e, 0xdcaa6e, 0x694f36, red(0xda4453)),
        ),
    ];
    title_bars_laid_as_read("kde-q73", &cases)
}

/// Probe Q74's schemes (`tests/fixtures/kde-q74/`, its `inputs` files), laid as Q66's are, each
/// reading `analysis/all.txt`'s: a lone Header group without the close key in it and in Window,
/// the effects off, 218,68,83 raw, `[WM]` there or not (K1238); no Window group under both
/// Header groups as with one (K1239); neither group Breeze Light's, 218,68,83, or under `[WM]`
/// `[WM]`'s and 237,21,2 (K1240); a Header value with a comma in a form measured Window's, the
/// subgroup's too (K1241); an empty or word Header background the state's bar black, an invalid
/// subgroup negative no close fill (K1242); `#rrggbb`, a name, spaced numbers the colour, four
/// numbers the colour at that alpha blended over the bar (K1243, K1244); a scheme applied by
/// `plasma-apply-colorscheme` without Window's negative: `[WM]` from Window and 237,21,2 (K1245).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q74_s_title_bars_take_what_kwin_draws() -> TestResult {
    let r = ProbeBar::new;
    // (file, effects on, active, inactive)
    let cases = [
        (
            "base_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff98a2, 0x6d2229))),
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xda4453, 0x6d2229))),
        ),
        (
            "h1nn_raw_light",
            false,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xff98a2, 0x6d2229))),
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xda4453, 0x6d2229))),
        ),
        (
            "h1nn_raw_nowm_light",
            false,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xff98a2, 0x6d2229))),
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xda4453, 0x6d2229))),
        ),
        (
            "nowin_hh_light",
            false,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "nowin_hh_nowm_light",
            false,
            r(0xdee0e2, 0x3c145a, 0xada3b9, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "nowin_wm_light",
            false,
            r(0xe3e5e7, 0x232629, 0xa9acae, Some((0xff7367, 0x760a01))),
            r(0xeff0f1, 0x707d8a, 0xc9ced2, Some((0xed1502, 0x760a01))),
        ),
        (
            "nowin_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff98a2, 0x6d2229))),
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xda4453, 0x6d2229))),
        ),
        (
            "hm_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_h_a_light",
            false,
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_h_b_light",
            false,
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_hi_a_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hm_hi_b_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "base_dark",
            false,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xff98a2, 0x6d2229))),
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xda4453, 0x6d2229))),
        ),
        (
            "h1nn_raw_dark",
            false,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xff98a2, 0x6d2229))),
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xda4453, 0x6d2229))),
        ),
        (
            "h1nn_raw_nowm_dark",
            false,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xff98a2, 0x6d2229))),
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xda4453, 0x6d2229))),
        ),
        (
            "nowin_hh_dark",
            false,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "nowin_hh_nowm_dark",
            false,
            r(0x292c30, 0xe6d296, 0x625e4f, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "nowin_wm_dark",
            false,
            r(0x272c31, 0xfcfcfc, 0x676a6e, Some((0xff7367, 0x760a01))),
            r(0x202428, 0xa1a9b1, 0x474c51, Some((0xed1502, 0x760a01))),
        ),
        (
            "nowin_dark",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff98a2, 0x6d2229))),
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xda4453, 0x6d2229))),
        ),
        (
            "hm_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_h_a_dark",
            false,
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_h_b_dark",
            false,
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_hi_a_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hm_hi_b_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_off_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff7367, 0x760a01))),
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xed1502, 0x760a01))),
        ),
        (
            "apply_on_light",
            true,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff7367, 0x760a01))),
            r(0xe99999, 0x9f5051, 0xd38383, Some((0xed1502, 0x760a01))),
        ),
        (
            "apply_off_dark",
            false,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xff7367, 0x760a01))),
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xed1502, 0x760a01))),
        ),
        (
            "apply_on_dark",
            true,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xff7367, 0x760a01))),
            r(0x964c53, 0xdd8e8e, 0xab6065, Some((0xed1502, 0x760a01))),
        ),
        (
            "hm_h_abc_bg_light",
            false,
            r(0x000000, 0x3c145a, 0x12061b, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_h_abc_neg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_h_emp_bg_light",
            false,
            r(0x000000, 0x3c145a, 0x12061b, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_h_emp_neg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_hi_abc_bg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0x000000, 0x8c5a28, 0x2a1b0c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_hi_abc_neg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, None),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, None),
        ),
        (
            "hm_hi_emp_bg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0x000000, 0x8c5a28, 0x2a1b0c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hm_hi_emp_neg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, None),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, None),
        ),
        (
            "hm_h_abc_bg_dark",
            false,
            r(0x000000, 0xe6d296, 0x453f2d, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_h_abc_neg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_h_emp_bg_dark",
            false,
            r(0x000000, 0xe6d296, 0x453f2d, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_h_emp_neg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_hi_abc_bg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x000000, 0xdcaa6e, 0x423321, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_hi_abc_neg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, None),
            r(0x37281e, 0xdcaa6e, 0x694f36, None),
        ),
        (
            "hm_hi_emp_bg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x000000, 0xdcaa6e, 0x423321, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hm_hi_emp_neg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, None),
            r(0x37281e, 0xdcaa6e, 0x694f36, None),
        ),
        (
            "fm_w_hex_light",
            false,
            r(0xeff0f1, 0xff0000, 0xf4a8a9, Some((0x00c000, 0x004000))),
            r(0xeff0f1, 0xff0000, 0xf4a8a9, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h_hex_light",
            false,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "fm_w_name_light",
            false,
            r(0xeff0f1, 0xff0000, 0xf4a8a9, Some((0x00c000, 0x004000))),
            r(0xeff0f1, 0xff0000, 0xf4a8a9, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h_name_light",
            false,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "fm_w_four_light",
            false,
            r(0xeff0f1, 0xf77878, 0xf2cccd, Some((0x77d878, 0x779878))),
            r(0xeff0f1, 0xf77878, 0xf2cccd, Some((0x77b878, 0x779878))),
        ),
        (
            "fm_h_four_light",
            false,
            r(0xcddceb, 0xe66e75, 0xd5bbc8, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "fm_w_sp_light",
            false,
            r(0xeff0f1, 0xff0000, 0xf4a8a9, Some((0x00c000, 0x004000))),
            r(0xeff0f1, 0xff0000, 0xf4a8a9, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h_sp_light",
            false,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "fm_w_hex_dark",
            false,
            r(0x202326, 0xff0000, 0x63191b, Some((0x00c000, 0x004000))),
            r(0x202326, 0xff0000, 0x63191b, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h_hex_dark",
            false,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "fm_w_name_dark",
            false,
            r(0x202326, 0xff0000, 0x63191b, Some((0x00c000, 0x004000))),
            r(0x202326, 0xff0000, 0x63191b, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h_name_dark",
            false,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "fm_w_four_dark",
            false,
            r(0x202326, 0x901113, 0x421e21, Some((0x107113, 0x103113))),
            r(0x202326, 0x901113, 0x421e21, Some((0x105113, 0x103113))),
        ),
        (
            "fm_h_four_dark",
            false,
            r(0x1e3246, 0x8f1923, 0x3f2a3b, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "fm_w_sp_dark",
            false,
            r(0x202326, 0xff0000, 0x63191b, Some((0x00c000, 0x004000))),
            r(0x202326, 0xff0000, 0x63191b, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h_sp_dark",
            false,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "fm_h1_hex_light",
            false,
            r(0xdee0e2, 0xff0000, 0xe89d9e, Some((0x00c000, 0x004000))),
            r(0xdee0e2, 0xff0000, 0xe89d9e, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h1_name_light",
            false,
            r(0xdee0e2, 0xff0000, 0xe89d9e, Some((0x00c000, 0x004000))),
            r(0xdee0e2, 0xff0000, 0xe89d9e, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h1_four_light",
            false,
            r(0xdee0e2, 0xef7071, 0xe3bec0, Some((0x6fd071, 0x6f9071))),
            r(0xdee0e2, 0xef7071, 0xe3bec0, Some((0x6fb071, 0x6f9071))),
        ),
        (
            "fm_h1_sp_light",
            false,
            r(0xdee0e2, 0xff0000, 0xe89d9e, Some((0x00c000, 0x004000))),
            r(0xdee0e2, 0xff0000, 0xe89d9e, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h1_hex_dark",
            false,
            r(0x292c30, 0xff0000, 0x691f22, Some((0x00c000, 0x004000))),
            r(0x292c30, 0xff0000, 0x691f22, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h1_name_dark",
            false,
            r(0x292c30, 0xff0000, 0x691f22, Some((0x00c000, 0x004000))),
            r(0x292c30, 0xff0000, 0x691f22, Some((0x008000, 0x004000))),
        ),
        (
            "fm_h1_four_dark",
            false,
            r(0x292c30, 0x941618, 0x492629, Some((0x147618, 0x143618))),
            r(0x292c30, 0x941618, 0x492629, Some((0x145618, 0x143618))),
        ),
        (
            "fm_h1_sp_dark",
            false,
            r(0x292c30, 0xff0000, 0x691f22, Some((0x00c000, 0x004000))),
            r(0x292c30, 0xff0000, 0x691f22, Some((0x008000, 0x004000))),
        ),
    ];
    title_bars_laid_as_read("kde-q74", &cases)
}

/// Probe Q75's schemes (`tests/fixtures/kde-q75/`, its `inputs` files), laid as Q66's are, each
/// reading `analysis/all.txt`'s: a key missing from a present `[Colors:Header][Inactive]` is
/// Window's, raw with the effects off, through them with them on, `[Colors:Window][Inactive]` not
/// used: BackgroundNormal the inactive bar (K1246), ForegroundNormal the inactive title (K1247),
/// ForegroundNegative the close in both states (K1248); what KWin draws after
/// `plasma-apply-colorscheme` with Header groups: the Header set, `[Colors:Header][Inactive]`
/// Window's, the close Window's or 218,68,83 (K1250).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q75_s_title_bars_take_what_kwin_draws() -> TestResult {
    let r = ProbeBar::new;
    // (file, effects on, active, inactive)
    let cases = [
        (
            "base_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff98a2, 0x6d2229))),
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xda4453, 0x6d2229))),
        ),
        (
            "hi_raw_ctl_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hi_raw_bg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xf0dce6, 0x8c5a28, 0xd2b5ad, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hi_raw_fg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x145028, 0x9db99c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hi_raw_neg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hi_fx_ctl_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "hi_fx_bg_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffaabf, 0x6a2c3b))),
            r(0xe89697, 0xc05c51, 0xdc8482, Some((0xd55877, 0x6a2c3b))),
        ),
        (
            "hi_fx_fg_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0x965c49, 0xcd857d, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "hi_fx_neg_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xeeabb7, 0x4f393d))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0x9f727a, 0x4f393d))),
        ),
        (
            "hi_rawwi_ctl_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hi_rawwi_bg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xf0dce6, 0x8c5a28, 0xd2b5ad, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hi_rawwi_fg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x145028, 0x9db99c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "hi_rawwi_neg_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hi_fxwi_ctl_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "hi_fxwi_bg_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffaabf, 0x6a2c3b))),
            r(0xe89697, 0xc05c51, 0xdc8482, Some((0xd55877, 0x6a2c3b))),
        ),
        (
            "hi_fxwi_fg_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0x965c49, 0xcd857d, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "hi_fxwi_neg_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xeeabb7, 0x4f393d))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0x9f727a, 0x4f393d))),
        ),
        (
            "base_dark",
            false,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xff98a2, 0x6d2229))),
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xda4453, 0x6d2229))),
        ),
        (
            "hi_raw_ctl_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hi_raw_bg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x3c1e3c, 0xdcaa6e, 0x6c484b, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hi_raw_fg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xc8f0c8, 0x636451, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hi_raw_neg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hi_fx_ctl_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "hi_fx_bg_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0c5, 0x6c2d3e))),
            r(0xbf386f, 0xcf7373, 0xc44a70, Some((0xd85a7d, 0x6c2d3e))),
        ),
        (
            "hi_fx_fg_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xd98a70, 0xbe5b47, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "hi_fx_neg_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xd5a0c2, 0x473541))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0x8e6a81, 0x473541))),
        ),
        (
            "hi_rawwi_ctl_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hi_rawwi_bg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x3c1e3c, 0xdcaa6e, 0x6c484b, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hi_rawwi_fg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xc8f0c8, 0x636451, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "hi_rawwi_neg_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "hi_fxwi_ctl_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "hi_fxwi_bg_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0c5, 0x6c2d3e))),
            r(0xbf386f, 0xcf7373, 0xc44a70, Some((0xd85a7d, 0x6c2d3e))),
        ),
        (
            "hi_fxwi_fg_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xd98a70, 0xbe5b47, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "hi_fxwi_neg_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xd5a0c2, 0x473541))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0x8e6a81, 0x473541))),
        ),
        (
            "apply_hneg_off_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_hneg_on_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xfca6c3, 0x543741))),
            r(0xe89697, 0x9e5950, 0xd18482, Some((0xa86f82, 0x543741))),
        ),
        (
            "apply_hnn_off_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_hnn_on_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xfca6c3, 0x543741))),
            r(0xe89697, 0x9e5950, 0xd18482, Some((0xa86f82, 0x543741))),
        ),
        (
            "apply_hnnw_off_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff98a2, 0x6d2229))),
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0xda4453, 0x6d2229))),
        ),
        (
            "apply_hnnw_on_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffb2b7, 0x6d2d31))),
            r(0xe89697, 0x9e5950, 0xd18482, Some((0xda5b62, 0x6d2d31))),
        ),
        (
            "apply_hneg_off_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_hneg_on_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xf997c9, 0x533243))),
            r(0xbf386f, 0xd98789, 0xc75077, Some((0xa66586, 0x533243))),
        ),
        (
            "apply_hnn_off_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_hnn_on_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xf997c9, 0x533243))),
            r(0xbf386f, 0xd98789, 0xc75077, Some((0xa66586, 0x533243))),
        ),
        (
            "apply_hnnw_off_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xff98a2, 0x6d2229))),
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0xda4453, 0x6d2229))),
        ),
        (
            "apply_hnnw_on_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffa5af, 0x6c2930))),
            r(0xbf386f, 0xd98789, 0xc75077, Some((0xd85160, 0x6c2930))),
        ),
    ];
    title_bars_laid_as_read("kde-q75", &cases)
}

/// Probe Q76's schemes (`tests/fixtures/kde-q76/`, its `inputs` files), laid as Q75's are, each
/// reading `analysis/q76.txt`'s (title by its region; `name` and `spaced` read as `hex`, left
/// out): a Header ForegroundNormal as `#rrggbb`, four numbers (alpha 128, blended) or the
/// comma shapes `a,b,c` and `300,X,12` (Window's), in a lone `[Colors:Header]` (K1251), in
/// `[Colors:Header][Inactive]` (K1252) and in `[Colors:Header]` beside it (K1253), the effects
/// off and on, an invalid subgroup text with them on the black through the effects (K1252); a
/// BackgroundNormal `#0000ff` in Window, the lone Header, Header and the subgroup (K1254); the
/// Window comma shapes `a,b,c`, `300,X,12` and `1,2,3,4,5`, missing: #232629 and 218,68,83
/// (K1255); what KWin draws after `plasma-apply-colorscheme` on a lone Header group, the close
/// Header's own or Window's (K1257).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q76_s_title_bars_take_what_kwin_draws() -> TestResult {
    let r = ProbeBar::new;
    // (file, effects on, active, inactive)
    let cases = [
        (
            "ctl_hm_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "ctl_h1m_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffad46, 0x643c0a))),
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xc87814, 0x643c0a))),
        ),
        (
            "ctl_wu_raw_light",
            false,
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0x53c2ff, 0x0f4664))),
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "ctl_hm_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "ctl_h1m_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffb19f, 0x66362b))),
            r(0xe09395, 0xa34d64, 0xce7e87, Some((0xcd6c56, 0x66362b))),
        ),
        (
            "ctl_wu_fx_light",
            true,
            r(0xf0dce6, 0x145028, 0xaeb2ad, Some((0xfca6c3, 0x543741))),
            r(0xe89697, 0x9e5950, 0xd18482, Some((0xa86f82, 0x543741))),
        ),
        (
            "ctl_hm_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "ctl_h1m_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffad46, 0x643c0a))),
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xc87814, 0x643c0a))),
        ),
        (
            "ctl_wu_raw_dark",
            false,
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0x53c2ff, 0x0f4664))),
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "ctl_hm_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "ctl_h1m_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffa385, 0x663221))),
            r(0x805070, 0xcb857e, 0x976075, Some((0xcb6443, 0x663221))),
        ),
        (
            "ctl_wu_fx_dark",
            true,
            r(0x3c1e3c, 0xc8f0c8, 0x665d66, Some((0xf997c9, 0x533243))),
            r(0xbf386f, 0xd98789, 0xc75077, Some((0xa66586, 0x533243))),
        ),
        (
            "f_l_hex_raw_light",
            false,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xffad46, 0x643c0a))),
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_l_four_raw_light",
            false,
            r(0xcddceb, 0xe66e75, 0xd5bbc8, Some((0xffad46, 0x643c0a))),
            r(0xcddceb, 0xe66e75, 0xd5bbc8, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_l_abc3_raw_light",
            false,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xffad46, 0x643c0a))),
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_l_x300_raw_light",
            false,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xffad46, 0x643c0a))),
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_i_hex_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0xff0000, 0xe3a190, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_i_four_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0xeb7366, 0xddc3af, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_i_abc3_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x145028, 0x9db99c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_i_x300_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x145028, 0x9db99c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_h_hex_raw_light",
            false,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_h_four_raw_light",
            false,
            r(0xcddceb, 0xe66e75, 0xd5bbc8, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_h_abc3_raw_light",
            false,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_h_x300_raw_light",
            false,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "f_l_hex_fx_light",
            true,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xffb19f, 0x66362b))),
            r(0xe09395, 0xd95e62, 0xde8386, Some((0xcd6c56, 0x66362b))),
        ),
        (
            "f_l_four_fx_light",
            true,
            r(0xcddceb, 0xe66e75, 0xd5bbc8, Some((0xffb19f, 0x66362b))),
            r(0xe09395, 0xd65e63, 0xdd8386, Some((0xcd6c56, 0x66362b))),
        ),
        (
            "f_l_abc3_fx_light",
            true,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xffb19f, 0x66362b))),
            r(0xe09395, 0x945b53, 0xca8282, Some((0xcd6c56, 0x66362b))),
        ),
        (
            "f_l_x300_fx_light",
            true,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xffb19f, 0x66362b))),
            r(0xe09395, 0x945b53, 0xca8282, Some((0xcd6c56, 0x66362b))),
        ),
        (
            "f_i_hex_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xdc5e57, 0xe38682, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_i_four_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xd85f56, 0xe28781, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_i_abc3_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0x965c49, 0xcd857d, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_i_x300_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0x965c49, 0xcd857d, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_i_abc_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0x9a4f46, 0xcf817d, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_i_emp_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0x9a4f46, 0xcf817d, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_h_hex_fx_light",
            true,
            r(0xcddceb, 0xff0000, 0xdc9aa5, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_h_four_fx_light",
            true,
            r(0xcddceb, 0xe66e75, 0xd5bbc8, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_h_abc3_fx_light",
            true,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_h_x300_fx_light",
            true,
            r(0xcddceb, 0x145028, 0x96b2b1, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "f_l_hex_raw_dark",
            false,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffad46, 0x643c0a))),
            r(0x1e3246, 0xff0000, 0x622331, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_l_four_raw_dark",
            false,
            r(0x1e3246, 0x8f1923, 0x3f2a3b, Some((0xffad46, 0x643c0a))),
            r(0x1e3246, 0x8f1923, 0x3f2a3b, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_l_abc3_raw_dark",
            false,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffad46, 0x643c0a))),
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_l_x300_raw_dark",
            false,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffad46, 0x643c0a))),
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xc87814, 0x643c0a))),
        ),
        (
            "f_i_hex_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xff0000, 0x731c15, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_i_four_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0x9b140f, 0x552219, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_i_abc3_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xc8f0c8, 0x636451, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_i_x300_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xc8f0c8, 0x636451, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_h_hex_raw_dark",
            false,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_h_four_raw_dark",
            false,
            r(0x1e3246, 0x8f1923, 0x3f2a3b, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_h_abc3_raw_dark",
            false,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_h_x300_raw_dark",
            false,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "f_l_hex_fx_dark",
            true,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffa385, 0x663221))),
            r(0x805070, 0xe15155, 0x9d5068, Some((0xcb6443, 0x663221))),
        ),
        (
            "f_l_four_fx_dark",
            true,
            r(0x1e3246, 0x8f1923, 0x3f2a3b, Some((0xffa385, 0x663221))),
            r(0x805070, 0xca4d5a, 0x964f69, Some((0xcb6443, 0x663221))),
        ),
        (
            "f_l_abc3_fx_dark",
            true,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffa385, 0x663221))),
            r(0x805070, 0xc68e90, 0x95637a, Some((0xcb6443, 0x663221))),
        ),
        (
            "f_l_x300_fx_dark",
            true,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffa385, 0x663221))),
            r(0x805070, 0xc68e90, 0x95637a, Some((0xcb6443, 0x663221))),
        ),
        (
            "f_i_hex_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xe74e4c, 0xc2493c, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_i_four_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdb4843, 0xbe483a, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_i_abc3_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xd98a70, 0xbe5b47, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_i_x300_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xd98a70, 0xbe5b47, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_i_abc_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xaf4534, 0xb14735, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_i_emp_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xaf4534, 0xb14735, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_h_hex_fx_dark",
            true,
            r(0x1e3246, 0xff0000, 0x622331, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_h_four_fx_dark",
            true,
            r(0x1e3246, 0x8f1923, 0x3f2a3b, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_h_abc3_fx_dark",
            true,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "f_h_x300_fx_dark",
            true,
            r(0x1e3246, 0xc8f0c8, 0x516b6d, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "b_w_hex_raw_light",
            false,
            r(0x0000ff, 0x145028, 0x0618bf, Some((0x53c2ff, 0x0f4664))),
            r(0x0000ff, 0x145028, 0x0618bf, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "b_l_hex_raw_light",
            false,
            r(0x0000ff, 0x3c145a, 0x1206ce, Some((0xffad46, 0x643c0a))),
            r(0x0000ff, 0x3c145a, 0x1206ce, Some((0xc87814, 0x643c0a))),
        ),
        (
            "b_h_hex_raw_light",
            false,
            r(0x0000ff, 0x3c145a, 0x1206ce, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "b_i_hex_raw_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff79d9, 0x641e50))),
            r(0x0000ff, 0x8c5a28, 0x2a1bbf, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "b_w_hex_fx_light",
            true,
            r(0x0000ff, 0x145028, 0x0618bf, Some((0xff95e1, 0x57314c))),
            r(0x9c4c99, 0x9b4b99, 0x9c4c99, Some((0xae6298, 0x57314c))),
        ),
        (
            "b_l_hex_fx_light",
            true,
            r(0x0000ff, 0x3c145a, 0x1206ce, Some((0xffa3c5, 0x5e3242))),
            r(0x9c4c99, 0x944398, 0x9a4999, Some((0xbd6484, 0x5e3242))),
        ),
        (
            "b_h_hex_fx_light",
            true,
            r(0x0000ff, 0x3c145a, 0x1206ce, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "b_i_hex_fx_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xff8bd9, 0x592c4b))),
            r(0x9c4c99, 0xab5586, 0xa14f93, Some((0xb35995, 0x592c4b))),
        ),
        (
            "b_w_hex_raw_dark",
            false,
            r(0x0000ff, 0xc8f0c8, 0x3c48ef, Some((0x53c2ff, 0x0f4664))),
            r(0x0000ff, 0xc8f0c8, 0x3c48ef, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "b_l_hex_raw_dark",
            false,
            r(0x0000ff, 0xe6d296, 0x453fe0, Some((0xffad46, 0x643c0a))),
            r(0x0000ff, 0xe6d296, 0x453fe0, Some((0xc87814, 0x643c0a))),
        ),
        (
            "b_h_hex_raw_dark",
            false,
            r(0x0000ff, 0xe6d296, 0x453fe0, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "b_i_hex_raw_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffbeec, 0x732d5f))),
            r(0x0000ff, 0xdcaa6e, 0x4233d4, Some((0xe65abe, 0x732d5f))),
        ),
        (
            "b_w_hex_fx_dark",
            true,
            r(0x0000ff, 0xc8f0c8, 0x3c48ef, Some((0xff95e1, 0x57314c))),
            r(0x9c4c99, 0xdd8d97, 0xb06098, Some((0xae6298, 0x57314c))),
        ),
        (
            "b_l_hex_fx_dark",
            true,
            r(0x0000ff, 0xe6d296, 0x453fe0, Some((0xffa3c5, 0x5e3242))),
            r(0x9c4c99, 0xd58593, 0xad5d97, Some((0xbd6484, 0x5e3242))),
        ),
        (
            "b_h_hex_fx_dark",
            true,
            r(0x0000ff, 0xe6d296, 0x453fe0, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "b_i_hex_fx_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffa4d4, 0x5e3249))),
            r(0x9c4c99, 0xc9778a, 0xaa5995, Some((0xbc6593, 0x5e3249))),
        ),
        (
            "c_abc3_raw_light",
            false,
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xff98a2, 0x6d2229))),
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xda4453, 0x6d2229))),
        ),
        (
            "c_x300_raw_light",
            false,
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xff98a2, 0x6d2229))),
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xda4453, 0x6d2229))),
        ),
        (
            "c_five_raw_light",
            false,
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xff98a2, 0x6d2229))),
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xda4453, 0x6d2229))),
        ),
        (
            "c_abc3_fx_light",
            true,
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xffb2b7, 0x6d2d31))),
            r(0xe89697, 0xa44e52, 0xd38082, Some((0xda5b62, 0x6d2d31))),
        ),
        (
            "c_x300_fx_light",
            true,
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xffb2b7, 0x6d2d31))),
            r(0xe89697, 0xa44e52, 0xd38082, Some((0xda5b62, 0x6d2d31))),
        ),
        (
            "c_five_fx_light",
            true,
            r(0xf0dce6, 0x232629, 0xb3a5ad, Some((0xffb2b7, 0x6d2d31))),
            r(0xe89697, 0xa44e52, 0xd38082, Some((0xda5b62, 0x6d2d31))),
        ),
        (
            "c_abc3_raw_dark",
            false,
            r(0x3c1e3c, 0x232629, 0x352036, Some((0xff98a2, 0x6d2229))),
            r(0x3c1e3c, 0x232629, 0x352036, Some((0xda4453, 0x6d2229))),
        ),
        (
            "c_x300_raw_dark",
            false,
            r(0x3c1e3c, 0x232629, 0x352036, Some((0xff98a2, 0x6d2229))),
            r(0x3c1e3c, 0x232629, 0x352036, Some((0xda4453, 0x6d2229))),
        ),
        (
            "c_five_raw_dark",
            false,
            r(0x3c1e3c, 0x232629, 0x352036, Some((0xff98a2, 0x6d2229))),
            r(0x3c1e3c, 0x232629, 0x352036, Some((0xda4453, 0x6d2229))),
        ),
        (
            "apply_h1neg_off_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffad46, 0x643c0a))),
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xc87814, 0x643c0a))),
        ),
        (
            "apply_h1neg_on_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xffb19f, 0x66362b))),
            r(0xe09395, 0xa34d64, 0xce7e87, Some((0xcd6c56, 0x66362b))),
        ),
        (
            "apply_h1nn_off_light",
            false,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x53c2ff, 0x0f4664))),
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_h1nn_on_light",
            true,
            r(0xcddceb, 0x3c145a, 0xa2a0c0, Some((0xeca9c9, 0x4f3843))),
            r(0xe09395, 0xa34d64, 0xce7e87, Some((0x9d7086, 0x4f3843))),
        ),
        (
            "apply_h1neg_off_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffad46, 0x643c0a))),
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xc87814, 0x643c0a))),
        ),
        (
            "apply_h1neg_on_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xffa385, 0x663221))),
            r(0x805070, 0xcb857e, 0x976075, Some((0xcb6443, 0x663221))),
        ),
        (
            "apply_h1nn_off_dark",
            false,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x53c2ff, 0x0f4664))),
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0x1e8cc8, 0x0f4664))),
        ),
        (
            "apply_h1nn_on_dark",
            true,
            r(0x1e3246, 0xe6d296, 0x5a625e, Some((0xbe9fde, 0x3f354a))),
            r(0x805070, 0xcb857e, 0x976075, Some((0x7f6a94, 0x3f354a))),
        ),
    ];
    title_bars_laid_as_read("kde-q76", &cases)
}

/// K1251 to K1253 (probe Q76, light and dark): an invalid Header ForegroundNormal ("abc",
/// empty) draws the state's title black and its minimize, maximize and restore glyphs and fills
/// not at all, the effects off and, in the active state, on; with the effects on the inactive
/// title under the lone Header group is a valid colour (#994e53 light, #7e4c6b dark: the black
/// taken through them), its glyphs and fills drawn in it, pressed #cb7e82 / #7f4f6f; the other
/// state and the close as read. K1255: with the effects on in dark, a Window comma shape's
/// inactive title #be386f on the bar #bf386f (KWin's glyphs not seen there: the title alone).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q76_s_invalid_header_text_draws_as_kwin_draws_it() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    // (file, effects on, active and inactive: the title, minimize pressed, where KWin drew
    // them, `None` black with no glyphs or fills; the close hover and press)
    type State = (Option<(u32, u32)>, (u32, u32));
    let cases: [(&str, bool, State, State); 20] = [
        (
            "f_l_abc_raw_light",
            false,
            (None, (0xffad46, 0x643c0a)),
            (None, (0xc87814, 0x643c0a)),
        ),
        (
            "f_l_emp_raw_light",
            false,
            (None, (0xffad46, 0x643c0a)),
            (None, (0xc87814, 0x643c0a)),
        ),
        (
            "f_l_abc_raw_dark",
            false,
            (None, (0xffad46, 0x643c0a)),
            (None, (0xc87814, 0x643c0a)),
        ),
        (
            "f_l_emp_raw_dark",
            false,
            (None, (0xffad46, 0x643c0a)),
            (None, (0xc87814, 0x643c0a)),
        ),
        (
            "f_i_abc_raw_light",
            false,
            (Some((0x3c145a, 0xa2a0c0)), (0xff79d9, 0x641e50)),
            (None, (0xc83ca0, 0x641e50)),
        ),
        (
            "f_i_emp_raw_dark",
            false,
            (Some((0xe6d296, 0x5a625e)), (0xffbeec, 0x732d5f)),
            (None, (0xe65abe, 0x732d5f)),
        ),
        (
            "f_h_abc_raw_light",
            false,
            (None, (0xff79d9, 0x641e50)),
            (Some((0x8c5a28, 0xc1bc9c)), (0xc83ca0, 0x641e50)),
        ),
        (
            "f_h_emp_raw_light",
            false,
            (None, (0xff79d9, 0x641e50)),
            (Some((0x8c5a28, 0xc1bc9c)), (0xc83ca0, 0x641e50)),
        ),
        (
            "f_h_abc_raw_dark",
            false,
            (None, (0xffbeec, 0x732d5f)),
            (Some((0xdcaa6e, 0x694f36)), (0xe65abe, 0x732d5f)),
        ),
        (
            "f_h_emp_raw_dark",
            false,
            (None, (0xffbeec, 0x732d5f)),
            (Some((0xdcaa6e, 0x694f36)), (0xe65abe, 0x732d5f)),
        ),
        (
            "f_l_abc_fx_light",
            true,
            (None, (0xffb19f, 0x66362b)),
            (Some((0x994e53, 0xcb7e82)), (0xcd6c56, 0x66362b)),
        ),
        (
            "f_l_emp_fx_light",
            true,
            (None, (0xffb19f, 0x66362b)),
            (Some((0x994e53, 0xcb7e82)), (0xcd6c56, 0x66362b)),
        ),
        (
            "f_l_abc_fx_dark",
            true,
            (None, (0xffa385, 0x663221)),
            (Some((0x7e4c6b, 0x7f4f6f)), (0xcb6443, 0x663221)),
        ),
        (
            "f_l_emp_fx_dark",
            true,
            (None, (0xffa385, 0x663221)),
            (Some((0x7e4c6b, 0x7f4f6f)), (0xcb6443, 0x663221)),
        ),
        (
            "f_h_abc_fx_light",
            true,
            (None, (0xffa8b6, 0x672e38)),
            (Some((0xb95f49, 0xd8867e)), (0xcd5c6f, 0x672e38)),
        ),
        (
            "f_h_emp_fx_light",
            true,
            (None, (0xffa8b6, 0x672e38)),
            (Some((0xb95f49, 0xd8867e)), (0xcd5c6f, 0x672e38)),
        ),
        (
            "f_h_abc_fx_dark",
            true,
            (None, (0xffb0bb, 0x692f37)),
            (Some((0xdd7157, 0xbf5440)), (0xd35f6f, 0x692f37)),
        ),
        (
            "f_h_emp_fx_dark",
            true,
            (None, (0xffb0bb, 0x692f37)),
            (Some((0xdd7157, 0xbf5440)), (0xd35f6f, 0x692f37)),
        ),
        (
            "f_i_emp_raw_light",
            false,
            (Some((0x3c145a, 0xa2a0c0)), (0xff79d9, 0x641e50)),
            (None, (0xc83ca0, 0x641e50)),
        ),
        (
            "f_i_abc_raw_dark",
            false,
            (Some((0xe6d296, 0x5a625e)), (0xffbeec, 0x732d5f)),
            (None, (0xe65abe, 0x732d5f)),
        ),
    ];
    let near = |got: Color, want: u32, at: &str| {
        let (got, want) = (got.to_srgb8(), hex(want).to_srgb8());
        for (got, want) in got.iter().zip(want) {
            assert!(got.abs_diff(want) <= 1, "{at}: {got} {want}");
        }
    };
    let solid = |paint: Paint, at: &str| match paint {
        Paint::Solid(color) => Ok(color),
        other => Err(format!("{at}: {other:?}")),
    };
    let read = |name: &str| -> Result<_, Box<dyn std::error::Error>> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q76")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        Ok(snapshot_from_kdeglobals(&ini, None, None))
    };
    for (name, _effects, active_state, inactive_state) in cases {
        let snapshot = read(name)?;
        for (active, (drawn, (close_hover, close_pressed))) in
            [(true, active_state), (false, inactive_state)]
        {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            let bar = solid(window.title_bar(WindowState::default()).fill, &at)?;
            let title = window.title(WindowState::default());
            let fill = |kind, state| window.caption_button(kind, state).fill;
            match drawn {
                None => {
                    assert_eq!(title.color, hex(0x000000), "{at}");
                    assert!(title.stated.contains(TextStated::COLOR), "{at}");
                    for kind in [
                        CaptionButtonKind::Minimize,
                        CaptionButtonKind::Maximize,
                        CaptionButtonKind::Restore,
                    ] {
                        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                            assert_eq!(fill(kind, state), Paint::None, "{at} {kind:?}");
                        }
                        let glyph = window.caption_icon(kind, WidgetState::NONE);
                        assert!(!glyph.stated.contains(IconStated::COLOR), "{at} {kind:?}");
                    }
                }
                Some((want, pressed)) => {
                    near(title.color, want, &format!("{at} title"));
                    let hover = solid(fill(CaptionButtonKind::Minimize, WidgetState::HOVER), &at)?;
                    near(hover, want, &format!("{at} minimize"));
                    let glyph = window.caption_icon(CaptionButtonKind::Minimize, WidgetState::NONE);
                    near(glyph.color, want, &format!("{at} glyph"));
                    let held = solid(fill(CaptionButtonKind::Minimize, WidgetState::PRESSED), &at)?;
                    near(held.composite_over(bar), pressed, &format!("{at} press"));
                }
            }
            let close = |state| solid(fill(CaptionButtonKind::Close, state), &at);
            near(
                close(WidgetState::HOVER)?,
                close_hover,
                &format!("{at} close"),
            );
            near(
                close(WidgetState::PRESSED)?,
                close_pressed,
                &format!("{at} close pressed"),
            );
        }
    }
    for name in ["c_abc3_fx_dark", "c_x300_fx_dark", "c_five_fx_dark"] {
        let snapshot = read(name)?;
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(false));
        let title = theme.window.title(WindowState::default());
        near(title.color, 0xbe386f, name);
    }
    Ok(())
}

/// K1254 (probe Q76, light and dark): a BackgroundNormal of four numbers (alpha 128) in Window,
/// a lone Header, Header beside the subgroup or the subgroup: KWin's window capture held the bar
/// at alpha 192, the screen not measured, so the bar the key reaches states no fill and its lit
/// glyphs no colour; the title and the close as read with the effects off (title and close
/// unchanged by the form); with them on, the inactive title and the close, which they take
/// against that inactive bar, none where the key reaches it. The client's Window or Header
/// background the colour with its alpha, #800000ff.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q76_s_translucent_bar_states_no_fill() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    // (file, the bar unstated active and inactive, the title active and inactive (`None`
    // unstated), the close hover active and inactive (`None` unstated))
    type Case = (&'static str, [bool; 2], [Option<u32>; 2], [Option<u32>; 2]);
    let cases: [Case; 16] = [
        (
            "b_w_four_raw_light",
            [true; 2],
            [Some(0x145028); 2],
            [Some(0x53c2ff), Some(0x1e8cc8)],
        ),
        (
            "b_l_four_raw_light",
            [true; 2],
            [Some(0x3c145a); 2],
            [Some(0xffad46), Some(0xc87814)],
        ),
        (
            "b_h_four_raw_light",
            [true, false],
            [Some(0x3c145a), Some(0x8c5a28)],
            [Some(0xff79d9), Some(0xc83ca0)],
        ),
        (
            "b_i_four_raw_light",
            [false, true],
            [Some(0x3c145a), Some(0x8c5a28)],
            [Some(0xff79d9), Some(0xc83ca0)],
        ),
        (
            "b_w_four_raw_dark",
            [true; 2],
            [Some(0xc8f0c8); 2],
            [Some(0x53c2ff), Some(0x1e8cc8)],
        ),
        (
            "b_l_four_raw_dark",
            [true; 2],
            [Some(0xe6d296); 2],
            [Some(0xffad46), Some(0xc87814)],
        ),
        (
            "b_h_four_raw_dark",
            [true, false],
            [Some(0xe6d296), Some(0xdcaa6e)],
            [Some(0xffbeec), Some(0xe65abe)],
        ),
        (
            "b_i_four_raw_dark",
            [false, true],
            [Some(0xe6d296), Some(0xdcaa6e)],
            [Some(0xffbeec), Some(0xe65abe)],
        ),
        (
            "b_w_four_fx_light",
            [true; 2],
            [Some(0x145028), None],
            [None; 2],
        ),
        (
            "b_l_four_fx_light",
            [true; 2],
            [Some(0x3c145a), None],
            [None; 2],
        ),
        (
            "b_h_four_fx_light",
            [true, false],
            [Some(0x3c145a), Some(0xb95f49)],
            [Some(0xffa8b6), Some(0xcd5c6f)],
        ),
        (
            "b_i_four_fx_light",
            [false, true],
            [Some(0x3c145a), None],
            [None; 2],
        ),
        (
            "b_w_four_fx_dark",
            [true; 2],
            [Some(0xc8f0c8), None],
            [None; 2],
        ),
        (
            "b_l_four_fx_dark",
            [true; 2],
            [Some(0xe6d296), None],
            [None; 2],
        ),
        (
            "b_h_four_fx_dark",
            [true, false],
            [Some(0xe6d296), Some(0xdd7157)],
            [Some(0xffb0bb), Some(0xd35f6f)],
        ),
        (
            "b_i_four_fx_dark",
            [false, true],
            [Some(0xe6d296), None],
            [None; 2],
        ),
    ];
    let near = |got: Color, want: u32, at: &str| {
        let (got, want) = (got.to_srgb8(), hex(want).to_srgb8());
        for (got, want) in got.iter().zip(want) {
            assert!(got.abs_diff(want) <= 1, "{at}: {got} {want}");
        }
    };
    for (name, unstated, titles, closes) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q76")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        let states = [true, false]
            .into_iter()
            .zip(unstated)
            .zip(titles)
            .zip(closes);
        for (((active, unstated), title), close) in states {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            let bar = window.title_bar(WindowState::default());
            assert_eq!(!bar.stated.contains(PartStated::FILL), unstated, "{at}");
            if unstated {
                for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                    let glyph = window.caption_icon(CaptionButtonKind::Minimize, state);
                    assert!(!glyph.stated.contains(IconStated::COLOR), "{at} {state:?}");
                }
            }
            let text = window.title(WindowState::default());
            match title {
                Some(want) => near(text.color, want, &format!("{at} title")),
                None => assert!(!text.stated.contains(TextStated::COLOR), "{at}"),
            }
            let hover = window
                .caption_button(CaptionButtonKind::Close, WidgetState::HOVER)
                .fill;
            match close {
                Some(want) => match hover {
                    Paint::Solid(got) => near(got, want, &format!("{at} close")),
                    other => panic!("{at}: {other:?}"),
                },
                None => assert_eq!(hover, Paint::None, "{at}"),
            }
        }
    }
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde-q76/b_w_four_raw_light.kdeglobals");
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context);
    assert_eq!(
        theme.colors.window.background,
        Some(Color::from_srgb8(0, 0, 255, 128))
    );
    Ok(())
}

/// Review 87, M1 (K1254, probe Q76, the effects off, light and dark): a four-number
/// BackgroundNormal is the client's Header background with its alpha, #0000ff at 128, in each
/// state the key reaches (Kirigami's Header `backgroundColor` #800000ff, the other state the
/// subgroup's or the Header group's as written: b_h inactive #d7e6cd / #37281e, b_i active
/// #cddceb / #1e3246), and the tools area's fill with it; KWin's bar there states no fill and
/// the window's outline, which mixes that bar (review 87, S1), no line.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q76_s_translucent_header_is_the_client_s_in_both_states() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::WindowState;

    const FOUR: u32 = 0;
    // (file, the Header background active and inactive, FOUR the translucent one)
    let cases = [
        ("b_w_four_raw_light", [FOUR, FOUR]),
        ("b_l_four_raw_light", [FOUR, FOUR]),
        ("b_h_four_raw_light", [FOUR, 0xd7e6cd]),
        ("b_i_four_raw_light", [0xcddceb, FOUR]),
        ("b_w_four_raw_dark", [FOUR, FOUR]),
        ("b_l_four_raw_dark", [FOUR, FOUR]),
        ("b_h_four_raw_dark", [FOUR, 0x37281e]),
        ("b_i_four_raw_dark", [0x1e3246, FOUR]),
    ];
    let translucent = Color::from_srgb8(0, 0, 255, 128);
    for (name, headers) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q76")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for (active, header) in [true, false].into_iter().zip(headers) {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let want = if header == FOUR {
                translucent
            } else {
                hex(header)
            };
            assert_eq!(theme.colors.header.background, Some(want), "{at}");
            let window = &theme.window;
            let area = window.tools_area(WindowState::default());
            assert_eq!(area.fill, Paint::Solid(want), "{at}");
            let bar = window.title_bar(WindowState::default());
            let frame = window.frame(WindowState::default());
            let unknown = header == FOUR;
            assert_eq!(!bar.stated.contains(PartStated::FILL), unknown, "{at}");
            assert_eq!(!frame.stated.contains(PartStated::STROKE), unknown, "{at}");
            // Review 88, M3: the foot line and the tool bar's separators mix the active Header
            // background: over a translucent one, not measured, not stated
            let [active_header, _] = headers;
            let line = active_header != FOUR;
            assert_eq!(area.stated.contains(PartStated::STROKE), line, "{at}");
            for state in [WidgetState::NONE, WidgetState::DISABLED] {
                let separator = theme.toolbar.separator(state);
                assert_eq!(separator.stated.contains(PartStated::FILL), line, "{at}");
            }
            let handle = theme.toolbar.handle(WidgetState::NONE);
            assert_eq!(handle.stated.contains(PartStated::STROKE), line, "{at}");
        }
    }
    Ok(())
}

/// Review 88, M1: under the Window set and `[WM]`, no Header group, a Window value the reader
/// does not read leaves the client's Header colour unknown: `colors.header`, the tools area's
/// fill and line, the tool bar's separators and, for the text, the menu bar's titles are not
/// stated, the preset's not standing in, active and inactive; a read one states them.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_window_value_the_reader_does_not_read_leaves_the_header_set_unstated() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::WindowState;

    let wm = "[WM]\nactiveBackground=210,230,215\ninactiveBackground=235,215,225\n";
    for source in ["", wm] {
        for (window, [bg_known, fg_known]) in [
            (
                "BackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n",
                [true; 2],
            ),
            (
                "BackgroundNormal=#f00\nForegroundNormal=10,20,30\n",
                [false, true],
            ),
            (
                "BackgroundNormal=32,35,38\nForegroundNormal=abc,def,ghi\n",
                [true, false],
            ),
        ] {
            let mut ini = crate::kde::create_kde_parser();
            crate::kde::read_kconfig(
                &mut ini,
                &format!(
                    "{source}[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n\
                     [Colors:Window]\n{window}"
                ),
            );
            let snapshot = snapshot_from_kdeglobals(&ini, None, None);
            for active in [true, false] {
                let at = format!("{source}{window} {active}");
                let theme = Theme::preset(Preset::KdeBreeze)
                    .with_system_overrides(snapshot.overrides.clone())
                    .resolve(&snapshot.context.clone().with_window_active(active));
                let header = &theme.colors.header;
                assert_eq!(header.background.is_some(), bg_known, "{at}");
                assert_eq!(header.foreground.is_some(), fg_known, "{at}");
                if bg_known {
                    assert_eq!(header.background, Some(hex(0x202326)), "{at}");
                }
                if fg_known {
                    assert_eq!(header.foreground, Some(hex(0x0a141e)), "{at}");
                }
                let area = theme.window.tools_area(WindowState::default());
                assert_eq!(area.stated.contains(PartStated::FILL), bg_known, "{at}");
                let line = bg_known && fg_known;
                assert_eq!(area.stated.contains(PartStated::STROKE), line, "{at}");
                for state in [WidgetState::NONE, WidgetState::DISABLED] {
                    let separator = theme.toolbar.separator(state);
                    assert_eq!(separator.stated.contains(PartStated::FILL), line, "{at}");
                }
                // Review 89, M2: the disabled title's colour is derived from the Header set's
                // background and text, stated where both are known; review 90, S1: the rest
                // colour, the Header text, where that is known, a disabled title not taking it
                for (state, stated) in
                    [(WidgetState::NONE, fg_known), (WidgetState::DISABLED, line)]
                {
                    let label = theme.menu_bar.item_label(state);
                    assert_eq!(
                        label.stated.contains(TextStated::COLOR),
                        stated,
                        "{at} {state:?}"
                    );
                    if stated && state == WidgetState::NONE {
                        assert_eq!(label.color, hex(0x0a141e), "{at}");
                    }
                }
            }
        }
    }
}

/// Review 88, M2: in an inactive window `colors.header` and the tools area are the client's
/// Inactive Header set (Kirigami's Header `backgroundColor` and `textColor`, Inactive): probe
/// Q76's `b_h_hex_<fx>_<s>`, the subgroup's, through the effects where they are on; probe Q73's
/// `wmnn_*` under `[WM]` and `fxpart_<s>` under the Window set, the Window set's through the
/// effects, `[WM]`'s and `[Colors:Window][Inactive]`'s not read (each `analysis/client.txt`),
/// within 1.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_inactive_window_s_header_set_is_the_client_s() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::WindowState;

    // (probe, file, the inactive Header background and text)
    let cases = [
        ("kde-q76", "b_h_hex_raw_light", [0xd7e6cd, 0x8c5a28]),
        ("kde-q76", "b_h_hex_raw_dark", [0x37281e, 0xdcaa6e]),
        ("kde-q76", "b_h_hex_fx_light", [0xe59794, 0xb95f49]),
        ("kde-q76", "b_h_hex_fx_dark", [0xb24735, 0xdd7157]),
        ("kde-q73", "wmnn_raw_nosub_light", [0xeff0f1, 0x232629]),
        ("kde-q73", "wmnn_raw_nosub_dark", [0x202326, 0xfcfcfc]),
        ("kde-q73", "wmnn_fx_nosub_light", [0xe99999, 0x9f5051]),
        ("kde-q73", "wmnn_fx_nosub_dark", [0x964c53, 0xdd8e8e]),
        ("kde-q73", "wmnn_fx_light", [0xe99999, 0x9f5051]),
        ("kde-q73", "wmnn_fx_dark", [0x964c53, 0xdd8e8e]),
        ("kde-q73", "fxpart_light", [0xe99999, 0x9f5051]),
        ("kde-q73", "fxpart_dark", [0x964c53, 0xdd8e8e]),
    ];
    let near = |got: Option<Color>, want: u32, at: &str| {
        let got = got.map(Color::to_srgb8).unwrap_or_default();
        let want = hex(want).to_srgb8();
        for (got, want) in got.iter().zip(want) {
            assert!(got.abs_diff(want) <= 1, "{at}: {got} {want}");
        }
    };
    for (probe, name, [background, foreground]) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(probe)
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(false));
        near(theme.colors.header.background, background, name);
        near(theme.colors.header.foreground, foreground, name);
        let area = theme.window.tools_area(WindowState::default());
        near(solid(&area.fill), background, name);
    }
    Ok(())
}

/// Review 88, S3; review 89, S1: the window's outline mixes the View set's text: where the reader
/// does not read it, or the file states a scheme without it (KColorScheme's default View text not
/// measured), not stated, the preset's not standing in.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_view_text_the_reader_does_not_read_states_no_outline() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::WindowState;

    for (view, stated) in [
        ("ForegroundNormal=252,252,252\n", true),
        ("ForegroundNormal=252,252\n", false),
        ("BackgroundNormal=35,38,41\n", false),
    ] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(
            &mut ini,
            &format!(
                "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n\
                 [Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNormal=4,5,6\n\
                 [Colors:View]\n{view}"
            ),
        );
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&ThemeContext::dark().with_window_active(active));
            let frame = theme.window.frame(WindowState::default());
            assert_eq!(
                frame.stated.contains(PartStated::STROKE),
                stated,
                "{view} {active}"
            );
        }
    }
}

/// Review 89, M1: a kdeglobals that states no colour scheme, `[KDE] contrast` alone, keeps the
/// preset's Inactive Header set in an inactive window, Breeze's #eff0f1 / #232629 and #202326 /
/// #fcfcfc (K916, K968), in `colors.header` and the tools area's fill, not the active Header set.
/// Review 90, S2: and the preset's caption glyphs, the minimize, maximize and restore glyphs
/// lit in the title bar's fill (K1128), active and inactive.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_file_that_states_no_scheme_keeps_the_preset_s_inactive_header_set() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, "[KDE]\ncontrast=4\n");
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    assert!(!snapshot.overrides.color_schemes.is_empty());
    for (scheme, [background, foreground]) in [
        (Scheme::Light, [0xeff0f1, 0x232629]),
        (Scheme::Dark, [0x202326, 0xfcfcfc]),
    ] {
        let mut overrides = snapshot.overrides.clone();
        for ((of, _), _) in &mut overrides.color_schemes {
            *of = scheme;
        }
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(overrides.clone())
            .resolve(
                &snapshot
                    .context
                    .clone()
                    .with_scheme(scheme)
                    .with_window_active(false),
            );
        let header = &theme.colors.header;
        assert_eq!(header.background, Some(hex(background)), "{scheme:?}");
        assert_eq!(header.foreground, Some(hex(foreground)), "{scheme:?}");
        let area = theme.window.tools_area(WindowState::default());
        assert_eq!(area.fill, Paint::Solid(hex(background)), "{scheme:?}");
        for active in [true, false] {
            let context = snapshot
                .context
                .clone()
                .with_scheme(scheme)
                .with_window_active(active);
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(overrides.clone())
                .resolve(&context);
            let preset = Theme::preset(Preset::KdeBreeze).resolve(&context);
            let bar = theme.window.title_bar(WindowState::default());
            assert!(bar.stated.contains(PartStated::FILL), "{scheme:?} {active}");
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
            ] {
                for state in [WidgetState::NONE, WidgetState::HOVER, WidgetState::PRESSED] {
                    let at = format!("{scheme:?} {active} {kind:?} {state:?}");
                    let glyph = theme.window.caption_icon(kind, state);
                    assert!(glyph.stated.contains(IconStated::COLOR), "{at}");
                    assert_eq!(glyph, preset.window.caption_icon(kind, state), "{at}");
                    if state != WidgetState::NONE {
                        assert_eq!(Paint::Solid(glyph.color), bar.fill, "{at}");
                    }
                }
            }
        }
    }
}

/// Review 89, S2: the menu bar's titles at rest are lettered in the active Header text (K809, an
/// active window); in an inactive window whose Inactive Header text is another (probe Q76's
/// `b_h_hex_raw_<s>`: #8c5a28 / #dcaa6e against #3c145a / #e6d296) not measured, not stated; with
/// no `[Colors:Header][Inactive]` subgroup, the same text, stated in both states.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_inactive_title_s_text_unlike_the_active_one_is_not_stated() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;

    let fixture = |name: &str| {
        std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/kde-q76")
                .join(format!("{name}.kdeglobals")),
        )
    };
    let lone = "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n\
                [Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n\
                [Colors:Header]\nBackgroundNormal=41,44,48\nForegroundNormal=4,5,6\n";
    for (text, inactive_stated) in [
        (fixture("b_h_hex_raw_light")?, false),
        (fixture("b_h_hex_raw_dark")?, false),
        (lone.to_owned(), true),
    ] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &text);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for (active, stated) in [(true, true), (false, inactive_stated)] {
            let at = format!("{text} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let label = theme.menu_bar.item_label(WidgetState::NONE);
            assert_eq!(label.stated.contains(TextStated::COLOR), stated, "{at}");
            let disabled = theme.menu_bar.item_label(WidgetState::DISABLED);
            assert!(disabled.stated.contains(TextStated::COLOR), "{at}");
        }
    }
    Ok(())
}

/// Review 89, MINOR 4: with the Header group, no `[Colors:Header][Inactive]` subgroup, the
/// Window group's `[Inactive]` subgroup and the inactive effects off, a key the Header group
/// lacks, which the client takes from the Window set, is unknown in an inactive window (which
/// Window group it reads then not measured, as without the Header group): the inactive Header
/// background and the tools area's fill not stated, the Header group's own text stated; the
/// active ones the Window group's background and the Header group's text.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_inactive_header_key_from_the_window_subgroup_is_not_stated() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::WindowState;

    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(
        &mut ini,
        "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n\
         [Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n\
         [Colors:Window][Inactive]\nBackgroundNormal=215,230,205\n\
         [Colors:Header]\nForegroundNormal=4,5,6\n",
    );
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    for active in [true, false] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(active));
        let header = &theme.colors.header;
        let background = active.then(|| hex(0x202326));
        assert_eq!(header.background, background, "{active}");
        assert_eq!(header.foreground, Some(hex(0x040506)), "{active}");
        let area = theme.window.tools_area(WindowState::default());
        assert_eq!(area.stated.contains(PartStated::FILL), active, "{active}");
        // Review 90, MINOR 1: KWin's inactive title bar takes the key from the same fallback,
        // not measured there either: not stated; the Header group's own text stated
        let bar = theme.window.title_bar(WindowState::default());
        assert_eq!(bar.stated.contains(PartStated::FILL), active, "{active}");
        if active {
            assert_eq!(bar.fill, Paint::Solid(hex(0x202326)));
        }
        let title = theme.window.title(WindowState::default());
        assert!(title.stated.contains(TextStated::COLOR), "{active}");
        assert_eq!(title.color, hex(0x040506), "{active}");
    }
}

/// Review 90, M1: a disabled menu bar title under the pointer, pressed or open (egui-widgets
/// adds HOVER to DISABLED in a disabled bar) is a disabled one (K222), never lettered in the
/// accent's text: where the Header set is unknown no colour, where it is known the disabled one.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_disabled_menu_bar_title_under_the_pointer_is_a_disabled_one() {
    use crate::reader::kde::snapshot_from_kdeglobals;

    for (window, known) in [
        (
            "BackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n",
            true,
        ),
        ("BackgroundNormal=#f00\nForegroundNormal=10,20,30\n", false),
        (
            "BackgroundNormal=32,35,38\nForegroundNormal=abc,def,ghi\n",
            false,
        ),
    ] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(
            &mut ini,
            &format!(
                "[Colors:View]\nBackgroundNormal=1,1,1\nForegroundNormal=2,2,2\n\
                 [Colors:Window]\n{window}"
            ),
        );
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let disabled = theme.menu_bar.item_label(WidgetState::DISABLED);
            assert_eq!(
                disabled.stated.contains(TextStated::COLOR),
                known,
                "{window} {active}"
            );
            for lit in [WidgetState::HOVER, WidgetState::PRESSED, WidgetState::OPEN] {
                let at = format!("{window} {active} {lit:?}");
                let label = theme.menu_bar.item_label(WidgetState::DISABLED.union(lit));
                assert_eq!(label.stated.contains(TextStated::COLOR), known, "{at}");
                assert_eq!(label, disabled, "{at}");
            }
            // The tool bar's disabled button, derived from the same pair (K224): where it is
            // unknown no colour of its text or icon, the fade and the grey kept; enabled, the
            // colours as ever
            for (state, stated) in [
                (WidgetState::DISABLED, known),
                (WidgetState::NONE, true),
                (WidgetState::HOVER, true),
            ] {
                let label = theme.toolbar.button_label(state);
                let at = format!("{window} {active} {state:?}");
                assert_eq!(label.stated.contains(TextStated::COLOR), stated, "{at}");
            }
            let icon = theme.toolbar.button_icon(WidgetState::DISABLED);
            assert_eq!(icon.stated.contains(IconStated::COLOR), known, "{window}");
            assert!(icon.stated.contains(IconStated::RENDERING_MODE), "{window}");
            for lit in [WidgetState::HOVER, WidgetState::PRESSED] {
                let state = WidgetState::DISABLED | lit;
                assert_eq!(theme.toolbar.button_icon(state), icon, "{window} {lit:?}");
                assert_eq!(
                    theme.toolbar.button_label(state),
                    theme.toolbar.button_label(WidgetState::DISABLED),
                    "{window} {lit:?}"
                );
            }
        }
    }
}

/// The known open case of review 89: a kdeglobals with `[WM]` and no `[Colors:*]` group states no
/// scheme; the inactive Header set takes the inactive title bar's colours, `[WM]`'s, which the
/// client does not read for its Header set (probe Q73): where `[WM]` states them, not measured,
/// the inactive `colors.header`, the tools area's fill and line and the tool bar's separators
/// not stated; active, and where `[WM]` states no inactive colour, the preset's.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn wm_colours_without_a_scheme_leave_the_inactive_header_set_unstated() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::WindowState;

    for (wm, [bg_known, fg_known]) in [
        (
            "inactiveBackground=235,215,225\ninactiveForeground=10,20,30\n",
            [false; 2],
        ),
        ("inactiveBackground=235,215,225\n", [false, true]),
        ("inactiveForeground=10,20,30\n", [true, false]),
        ("activeBackground=210,230,215\n", [true; 2]),
        // Review 91, M1: the inactive effects on, which `[WM]`'s title bars do not take
        (
            "activeBackground=210,230,215\n[ColorEffects:Inactive]\nEnable=true\nColorEffect=2\n\
             ColorAmount=0.4\nColor=200,0,0\n",
            [false; 2],
        ),
    ] {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &format!("[WM]\n{wm}"));
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let at = format!("{wm} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(
                    &snapshot
                        .context
                        .clone()
                        .with_scheme(Scheme::Light)
                        .with_window_active(active),
                );
            let [bg_known, fg_known] = [bg_known || active, fg_known || active];
            let header = &theme.colors.header;
            let background = bg_known.then(|| hex(if active { 0xdee0e2 } else { 0xeff0f1 }));
            assert_eq!(header.background, background, "{at}");
            assert_eq!(header.foreground, fg_known.then(|| hex(0x232629)), "{at}");
            let area = theme.window.tools_area(WindowState::default());
            assert_eq!(area.stated.contains(PartStated::FILL), bg_known, "{at}");
            let line = bg_known && fg_known;
            assert_eq!(area.stated.contains(PartStated::STROKE), line, "{at}");
            for state in [WidgetState::NONE, WidgetState::DISABLED] {
                let separator = theme.toolbar.separator(state);
                assert_eq!(separator.stated.contains(PartStated::FILL), line, "{at}");
            }
            // Review 91, MINOR 1: the menu bar's title at rest in the Header text where it is
            // known (the inactive one the active one's #232629), disabled where the whole set is
            for (state, stated) in [(WidgetState::NONE, fg_known), (WidgetState::DISABLED, line)] {
                let label = theme.menu_bar.item_label(state);
                let at = format!("{at} {state:?}");
                assert_eq!(label.stated.contains(TextStated::COLOR), stated, "{at}");
                if stated && state == WidgetState::NONE {
                    assert_eq!(label.color, hex(0x232629), "{at}");
                }
            }
        }
    }
}

/// Review 90, MINOR 3: the disabled menu bar title over a Header background of four numbers,
/// q76's `b_l_four_raw_light` (#0000ff at 128, the text #3c145a, the effects off): the client's
/// Header Disabled `textColor` #ac1e0aa2 (Kirigami's ARGB, its `client/out`), within 1.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn the_disabled_menu_bar_title_over_a_translucent_header_is_the_client_s() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde-q76/b_l_four_raw_light.kdeglobals");
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    let theme = Theme::preset(Preset::KdeBreeze)
        .with_system_overrides(snapshot.overrides)
        .resolve(&snapshot.context);
    let label = theme.menu_bar.item_label(WidgetState::DISABLED);
    assert!(label.stated.contains(TextStated::COLOR));
    let got = label.color.to_srgb8();
    let want = Color::from_srgb8(0x1e, 0x0a, 0xa2, 0xac).to_srgb8();
    for (got, want) in got.iter().zip(want) {
        assert!(
            got.abs_diff(want) <= 1,
            "{:?} {want:?}",
            label.color.to_srgb8()
        );
    }
    Ok(())
}

/// Review 88, MINOR 1: under an accent, a Header colour the file leaves unknown stays so where
/// the accent writes no colour over it, and is the accent's where it writes one (an
/// accent-coloured title bar).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_accent_written_over_an_unknown_header_colour_clears_its_flag() {
    use crate::reader::kde::scheme_file;

    for (general, written) in [
        ("", false),
        ("[General]\nTitlebarIsAccentColored=true\n", true),
    ] {
        let file = scheme_file(&format!(
            "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n\
             [Colors:Header]\nBackgroundNormal=#f00\nForegroundNormal=4,5,6\n{general}"
        ));
        assert_eq!(file.colors.kde_header_unread, [true, false], "{general}");
        let colors = kde_scheme_under_accent(&file, hex(0x3daee9));
        let [background, _] = colors.kde_header_unread;
        assert_eq!(background, !written, "{general}");
        let header = colors.surfaces.and_then(|s| s.header).unwrap_or_default();
        assert_eq!(header.background.is_some(), written, "{general}");
    }
}

/// Review 87, S6 (K1256, K1257, probe Q76, light and dark, the effects off and on): Q76's eight
/// schemes with the Header group alone, read as the other global theme's scheme file
/// ([`lay_scheme_files`]), draw what KWin drew after `plasma-apply-colorscheme`, each within 1:
/// the bar #cddceb / #1e3246 and the title #3c145a / #e6d296 in both states with the effects
/// off, the inactive bar #e09395 / #805070 and title #a34d64 / #cb857e with them on; the close
/// hover Header's own 200,120,20 where the Header group has it, else Window's 30,140,200 (active
/// and inactive hover).
///
/// [`lay_scheme_files`]: crate::reader::kde::lay_scheme_files
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q76_s_scheme_files_with_the_header_group_alone_draw_what_kwin_draws() -> TestResult {
    use crate::reader::kde::{LookAndFeelFiles, lay_scheme_files, overrides_from_kdeglobals};
    use crate::window::{CaptionButtonKind, WindowState};

    // (scheme, its scheme, [bar, title] active and inactive, close hover active and inactive)
    type Case = (&'static str, Scheme, [[u32; 2]; 2], [u32; 2]);
    let (light, dark) = ([0xcddceb, 0x3c145a], [0x1e3246, 0xe6d296]);
    let cases: [Case; 8] = [
        (
            "Q76H1NegOffLight",
            Scheme::Light,
            [light, light],
            [0xffad46, 0xc87814],
        ),
        (
            "Q76H1NegOffDark",
            Scheme::Dark,
            [dark, dark],
            [0xffad46, 0xc87814],
        ),
        (
            "Q76H1NegOnLight",
            Scheme::Light,
            [light, [0xe09395, 0xa34d64]],
            [0xffb19f, 0xcd6c56],
        ),
        (
            "Q76H1NegOnDark",
            Scheme::Dark,
            [dark, [0x805070, 0xcb857e]],
            [0xffa385, 0xcb6443],
        ),
        (
            "Q76H1NnOffLight",
            Scheme::Light,
            [light, light],
            [0x53c2ff, 0x1e8cc8],
        ),
        (
            "Q76H1NnOffDark",
            Scheme::Dark,
            [dark, dark],
            [0x53c2ff, 0x1e8cc8],
        ),
        (
            "Q76H1NnOnLight",
            Scheme::Light,
            [light, [0xe09395, 0xa34d64]],
            [0xeca9c9, 0x9d7086],
        ),
        (
            "Q76H1NnOnDark",
            Scheme::Dark,
            [dark, [0x805070, 0xcb857e]],
            [0xbe9fde, 0x7f6a94],
        ),
    ];
    let near = |got: Color, want: u32, at: &str| {
        let (got, want) = (got.to_srgb8(), hex(want).to_srgb8());
        for (got, want) in got.iter().zip(want) {
            assert!(got.abs_diff(want) <= 1, "{at}: {got} {want}");
        }
    };
    for (name, scheme, bars, closes) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q76")
            .join(format!("{name}.colors"));
        // The scheme in use the other one, so the file is the other global theme's
        let in_use = match scheme {
            Scheme::Light => "[Colors:Window]\nBackgroundNormal=49,54,59\n",
            _ => "[Colors:Window]\nBackgroundNormal=239,240,241\n",
        };
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, in_use);
        let mut overrides = overrides_from_kdeglobals(&ini, None, None);
        let files = LookAndFeelFiles {
            colors: Some(std::fs::read_to_string(path)?),
            icon_theme: None,
            icon_sizes: None,
        };
        lay_scheme_files(&mut overrides, &ini, None, Some((scheme, files)));
        let context = match scheme {
            Scheme::Light => ThemeContext::light(),
            _ => ThemeContext::dark(),
        };
        for ((active, [bar, title]), close) in [true, false].into_iter().zip(bars).zip(closes) {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(overrides.clone())
                .resolve(&context.clone().with_window_active(active));
            let window = &theme.window;
            match window.title_bar(WindowState::default()).fill {
                Paint::Solid(got) => near(got, bar, &format!("{at} bar")),
                other => panic!("{at}: {other:?}"),
            }
            near(
                window.title(WindowState::default()).color,
                title,
                &format!("{at} title"),
            );
            match window
                .caption_button(CaptionButtonKind::Close, WidgetState::HOVER)
                .fill
            {
                Paint::Solid(got) => near(got, close, &format!("{at} close")),
                other => panic!("{at}: {other:?}"),
            }
        }
    }
    Ok(())
}

/// Review 87, S3 (K1254, probe Q76, `analysis/client.txt`, the inactive effects on): over a
/// translucent ground the preset's inactive and disabled colours are the client's, each within
/// 1 in every channel, alpha included: the Window set four numbers (`b_w`, light and dark) and
/// the lone Header group four numbers (`b_l`, light). Inactive (rgba): the palette's Window and
/// WindowText, Kirigami's Window `disabledTextColor` (the muted text), Header `backgroundColor`
/// and `textColor`, the palette's Base, Text, Highlight (the unfocused selection) and Link,
/// Kirigami's Window `negativeTextColor`; Disabled, from the Disabled group: the palette's Window
/// (the Disabled Highlight) and WindowText, Kirigami's Window `hoverColor` and
/// `disabledTextColor` and Header `textColor`.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q76_s_inactive_and_disabled_colours_over_a_translucent_ground_are_the_client_s() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;

    // [window, text, muted, header, header text, view, view text, unfocused selection, link,
    // negative]
    type Inactive = [u32; 10];
    // [Disabled Window, WindowText, Window hover, Window muted text, Header text]
    type Disabled = [u32; 5];
    let cases: [(&str, Inactive, Disabled); 3] = [
        (
            "b_w_four_fx_light",
            [
                0xa937_6eb3,
                0x9b3f_7fcd,
                0xb353_6dd2,
                0xa937_6eb3,
                0x9b3f_7fcd,
                0xe999_99ff,
                0xa051_52ff,
                0x8952_88e2,
                0xa06c_7eff,
                0xaf54_82d1,
            ],
            [
                0x0000_f380,
                0x0a27_89ac,
                0x1e56_e8ac,
                0x373e_b9ac,
                0x0a27_89ac,
            ],
        ),
        (
            "b_l_four_fx_light",
            [
                0xe896_97ff,
                0x9e59_50ff,
                0xba67_6eff,
                0xa937_6eb3,
                0x9e37_7dc9,
                0xe999_99ff,
                0xa051_52ff,
                0xd68e_95ff,
                0xa06c_7eff,
                0xa86f_82ff,
            ],
            [
                0xebcf_ddff,
                0x9ba3_9cff,
                0xa2c3_e3ff,
                0xbbb1_beff,
                0x1e0a_a2ac,
            ],
        ),
        (
            "b_w_four_fx_dark",
            [
                0xa937_6eb3,
                0xd976_7dcc,
                0xc361_77d0,
                0xa937_6eb3,
                0xd976_7dcc,
                0x944b_52ff,
                0xdb8c_8cff,
                0x8952_88e2,
                0x936d_95ff,
                0xaf54_82d1,
            ],
            [
                0x0000_f380,
                0x5e75_e2ac,
                0x1e56_e8ac,
                0x4d51_d6ac,
                0x5e75_e2ac,
            ],
        ),
    ];
    let near = |got: Option<Color>, want: u32, at: &str| {
        let got = got.map(Color::to_srgb8);
        let want = want.to_be_bytes();
        assert!(
            got.is_some_and(|got| got.iter().zip(want).all(|(g, w)| g.abs_diff(w) <= 1)),
            "{at}: {got:02x?} {want:02x?}"
        );
    };
    for (name, inactive, disabled) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q76")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides.clone())
            .resolve(&snapshot.context.clone().with_window_active(false));
        let c = &theme.colors;
        let got = [
            c.window.background,
            c.window.foreground,
            c.window.foreground_muted,
            c.header.background,
            c.header.foreground,
            c.view.background,
            c.view.foreground,
            c.selection.unfocused_background,
            Some(c.link),
            c.error.standalone,
        ];
        for (i, (got, want)) in got.into_iter().zip(inactive).enumerate() {
            near(got, want, &format!("{name} inactive {i}"));
        }
        let mut s = match snapshot.context.scheme {
            Scheme::Light => LIGHT,
            Scheme::Dark => DARK,
        };
        let os = snapshot
            .overrides
            .colors_for(snapshot.context.scheme, crate::Contrast::Normal)
            .ok_or("no colours read")?;
        lay_system_over(&mut s, os);
        let got = [
            s.disabled_highlight,
            s.disabled_text,
            s.window_decoration_hover_disabled,
            s.segment_disabled_foreground,
            s.toolbar_button_disabled_foreground,
        ];
        for (i, (got, want)) in got.into_iter().zip(disabled).enumerate() {
            near(Some(got), want, &format!("{name} disabled {i}"));
        }
    }
    Ok(())
}

/// K1242 (probe Q74, light and dark, both Header groups, the effects off): an empty or word
/// `ForegroundNormal` in `[Colors:Header]` (the active state) or `[Colors:Header][Inactive]` (the
/// inactive one): that state's title #000000, the minimize, maximize and restore fills none and
/// no glyph or window-icon colour; the other state's title as written; the close fills the
/// subgroup's negative's in both.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_invalid_header_text_draws_a_black_title_and_no_glyphs() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    // (file, the invalid state active, the other state's title, close hover active and
    // inactive, pressed)
    let light = (0xff79d9, 0xc83ca0, 0x641e50);
    let dark = (0xffbeec, 0xe65abe, 0x732d5f);
    let cases = [
        ("hm_h_abc_fg_light", true, 0x8c5a28, light),
        ("hm_h_emp_fg_light", true, 0x8c5a28, light),
        ("hm_hi_abc_fg_light", false, 0x3c145a, light),
        ("hm_hi_emp_fg_light", false, 0x3c145a, light),
        ("hm_h_abc_fg_dark", true, 0xdcaa6e, dark),
        ("hm_h_emp_fg_dark", true, 0xdcaa6e, dark),
        ("hm_hi_abc_fg_dark", false, 0xe6d296, dark),
        ("hm_hi_emp_fg_dark", false, 0xe6d296, dark),
    ];
    for (name, invalid_active, other, (hover_active, hover_inactive, pressed)) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q74")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            let title = window.title(WindowState::default()).color;
            let fill = |kind, state| window.caption_button(kind, state).fill;
            let hover = if active { hover_active } else { hover_inactive };
            assert_eq!(
                fill(CaptionButtonKind::Close, WidgetState::HOVER),
                Paint::Solid(hex(hover)),
                "{at}"
            );
            assert_eq!(
                fill(CaptionButtonKind::Close, WidgetState::PRESSED),
                Paint::Solid(hex(pressed)),
                "{at}"
            );
            if active != invalid_active {
                assert_eq!(title, hex(other), "{at}");
                continue;
            }
            assert_eq!(title, hex(0x000000), "{at}");
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
            ] {
                for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                    assert_eq!(fill(kind, state), Paint::None, "{at} {kind:?} {state:?}");
                }
            }
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
                CaptionButtonKind::Close,
                CaptionButtonKind::WindowIcon,
            ] {
                let icon = window.caption_icon(kind, WidgetState::NONE);
                assert!(!icon.stated.contains(IconStated::COLOR), "{at} {kind:?}");
            }
        }
    }
    Ok(())
}

/// K1235 (probe Q73, light and dark): an invalid `[Colors:Window] ForegroundNormal` ("abc"), the
/// title bars the Window set's and the inactive effects off: KWin draws the title #000000,
/// active and inactive, the minimize, maximize and restore glyphs and the resting close glyph
/// not at all, hovering those three lighting nothing; the close fills as the negative gives them
/// (`badc_fg`), none with an empty ForegroundNegative too (`bad_c`, its bar #eff0f1 from
/// "300,40,12", K1234). Not drawn is no fill and no glyph colour; the window icon's colour,
/// not read there, none.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_invalid_window_text_draws_a_black_title_and_no_glyphs() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    // (file, bar, close hover active and inactive, pressed)
    let cases = [
        (
            "badc_fg_light",
            0xeff0f1,
            Some((0xff98a2, 0xda4453, 0x6d2229)),
        ),
        (
            "badc_fg_dark",
            0x202326,
            Some((0xff98a2, 0xda4453, 0x6d2229)),
        ),
        ("bad_c_light", 0xeff0f1, None),
        ("bad_c_dark", 0xeff0f1, None),
    ];
    for (name, bar, close) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/kde-q73")
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for active in [true, false] {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            assert_eq!(
                window.title_bar(WindowState::default()).fill,
                Paint::Solid(hex(bar)),
                "{at}"
            );
            assert_eq!(
                window.title(WindowState::default()).color,
                hex(0x000000),
                "{at}"
            );
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
            ] {
                for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                    assert_eq!(
                        window.caption_button(kind, state).fill,
                        Paint::None,
                        "{at} {kind:?} {state:?}"
                    );
                }
            }
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
                CaptionButtonKind::Close,
                CaptionButtonKind::WindowIcon,
            ] {
                let icon = window.caption_icon(kind, WidgetState::NONE);
                assert!(!icon.stated.contains(IconStated::COLOR), "{at} {kind:?}");
            }
            let fill = |state| window.caption_button(CaptionButtonKind::Close, state).fill;
            match close {
                Some((hover_active, hover_inactive, pressed)) => {
                    let hover = if active { hover_active } else { hover_inactive };
                    assert_eq!(fill(WidgetState::HOVER), Paint::Solid(hex(hover)), "{at}");
                    assert_eq!(
                        fill(WidgetState::PRESSED),
                        Paint::Solid(hex(pressed)),
                        "{at}"
                    );
                }
                None => {
                    assert_eq!(fill(WidgetState::HOVER), Paint::None, "{at}");
                    assert_eq!(fill(WidgetState::PRESSED), Paint::None, "{at}");
                }
            }
        }
    }
    Ok(())
}

/// Review 85, S1: an invalid `[Colors:Window] ForegroundNormal` with the inactive effects on, not
/// measured (K1235 read them off): the title's colour and the window icon's not stated, the
/// minimize, maximize and restore fills and glyphs none, active and inactive, read from
/// kdeglobals and from a scheme file without `[WM]` alike.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn an_invalid_window_text_under_the_effects_states_no_title_colour() {
    use crate::reader::kde::{
        LookAndFeelFiles, lay_scheme_files, overrides_from_kdeglobals, snapshot_from_kdeglobals,
    };
    use crate::window::{CaptionButtonKind, WindowState};

    let scheme = "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=abc\n\
                  [Colors:View]\nBackgroundNormal=20,22,24\n\
                  [ColorEffects:Inactive]\nEnable=true\n";
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, scheme);
    let read = snapshot_from_kdeglobals(&ini, None, None).overrides;
    let mut base = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut base, "[Colors:Window]\nBackgroundNormal=239,240,241\n");
    let mut from_file = overrides_from_kdeglobals(&base, None, None);
    let files = LookAndFeelFiles {
        colors: Some(scheme.to_owned()),
        icon_theme: None,
        icon_sizes: None,
    };
    lay_scheme_files(&mut from_file, &base, None, Some((Scheme::Dark, files)));
    for (path, overrides) in [("kdeglobals", read), ("scheme file", from_file)] {
        for active in [true, false] {
            let at = format!("{path} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(overrides.clone())
                .resolve(&ThemeContext::dark().with_window_active(active));
            let window = &theme.window;
            let title = window.title(WindowState::default());
            assert!(!title.stated.contains(TextStated::COLOR), "{at}");
            for kind in [
                CaptionButtonKind::Minimize,
                CaptionButtonKind::Maximize,
                CaptionButtonKind::Restore,
                CaptionButtonKind::WindowIcon,
            ] {
                let icon = window.caption_icon(kind, WidgetState::NONE);
                assert!(!icon.stated.contains(IconStated::COLOR), "{at} {kind:?}");
                for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                    let fill = window.caption_button(kind, state).fill;
                    assert_eq!(fill, Paint::None, "{at} {kind:?} {state:?}");
                }
            }
        }
    }
}

/// Review 85, M2, and review 86, M1: a `[Colors:Header] ForegroundNormal` the reader does not
/// read ("ABC" under the lone Header group, not measured) is not the Window set's text, and the
/// title states no colour, the preset's not standing in: no title colour, no minimize, maximize
/// or restore fill, no glyph colour and no window-icon ink, active and inactive. "abc" there,
/// an invalid colour, as K1251 (probe Q76, the effects off) measured it: the title #000000 in
/// both states, the same fills, glyphs and ink not drawn. Where the Header group lacks the key,
/// the Window set's, as KColorScheme takes it.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_header_text_the_reader_does_not_read_is_not_the_window_s() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let resolve = |text: &str, active: bool| {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(
            &mut ini,
            &format!(
                "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n\
                 [Colors:Header]\nBackgroundNormal=41,44,48\n{text}"
            ),
        );
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides)
            .resolve(&ThemeContext::dark().with_window_active(active))
    };
    let window_text = hex(0x0a141e);
    for (value, black, active) in [
        ("ABC", false, true),
        ("ABC", false, false),
        ("abc", true, true),
        ("abc", true, false),
    ] {
        let theme = resolve(&format!("ForegroundNormal={value}\n"), active);
        let active = format!("{value} {active}");
        // Review 87, S1: the Header set's text unknown to the client, the preset's not standing
        // in, nor the tools area's line, which mixes it
        assert_eq!(theme.colors.header.foreground, None, "{active}");
        let window = &theme.window;
        let area = window.tools_area(WindowState::default());
        assert!(!area.stated.contains(PartStated::STROKE), "{active}");
        assert!(area.stated.contains(PartStated::FILL), "{active}");
        let title = window.title(WindowState::default());
        assert_eq!(title.stated.contains(TextStated::COLOR), black, "{active}");
        if black {
            assert_eq!(title.color, hex(0x000000), "{active}");
        }
        for kind in [
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Restore,
        ] {
            for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                assert_eq!(
                    window.caption_button(kind, state).fill,
                    Paint::None,
                    "{active} {kind:?} {state:?}"
                );
            }
        }
        for kind in [
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Restore,
            CaptionButtonKind::Close,
            CaptionButtonKind::WindowIcon,
        ] {
            let icon = window.caption_icon(kind, WidgetState::NONE);
            assert!(
                !icon.stated.contains(IconStated::COLOR),
                "{active} {kind:?}"
            );
        }
    }
    for active in [true, false] {
        let title = resolve("", active).window.title(WindowState::default());
        assert_eq!(title.color, window_text, "{active}");
        assert!(title.stated.contains(TextStated::COLOR), "{active}");
    }
}

/// Review 86, M1: a title bar's background or text the reader does not know, by state, is not
/// stated, the preset's not standing in, the other state's as read: an inactive title text of
/// a form not measured (`[Colors:Header][Inactive] ForegroundNormal=#f00`) leaves the active
/// title #070809 and the inactive one no colour; a Header background of a form not measured
/// (`#f00`) or of four numbers (K1254: KWin's capture at another alpha than the key's, the
/// screen not measured) leaves the active bar no fill and its lit glyphs no colour, the
/// inactive bar the subgroup's #050607.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn a_title_bar_colour_the_reader_does_not_read_is_not_stated() {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let resolve = |header: &str, sub: &str, active: bool| {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(
            &mut ini,
            &format!(
                "[Colors:Window]\nBackgroundNormal=32,35,38\nForegroundNormal=10,20,30\n\
                 [Colors:View]\nForegroundNormal=252,252,252\n\
                 [Colors:Header]\n{header}[Colors:Header][Inactive]\n{sub}"
            ),
        );
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(snapshot.overrides)
            .resolve(&ThemeContext::dark().with_window_active(active))
    };
    let header = "BackgroundNormal=41,44,48\nForegroundNormal=7,8,9\n";
    let text_unread = "BackgroundNormal=5,6,7\nForegroundNormal=#f00\n";
    let title = |theme: &ResolvedTheme| theme.window.title(WindowState::default());
    let active = resolve(header, text_unread, true);
    assert_eq!(title(&active).color, hex(0x070809));
    assert!(title(&active).stated.contains(TextStated::COLOR));
    let inactive = resolve(header, text_unread, false);
    assert!(!title(&inactive).stated.contains(TextStated::COLOR));
    let minimize = |theme: &ResolvedTheme, state| {
        theme
            .window
            .caption_button(CaptionButtonKind::Minimize, state)
            .fill
    };
    assert_eq!(minimize(&inactive, WidgetState::HOVER), Paint::None);
    assert_eq!(
        minimize(&active, WidgetState::HOVER),
        Paint::Solid(hex(0x070809))
    );
    let sub = "BackgroundNormal=5,6,7\nForegroundNormal=4,4,4\n";
    for background in ["#f00", "41,44,48,128"] {
        let header = format!("BackgroundNormal={background}\nForegroundNormal=7,8,9\n");
        let active = resolve(&header, sub, true);
        let bar = active.window.title_bar(WindowState::default());
        assert!(!bar.stated.contains(PartStated::FILL), "{background}");
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            let glyph = active
                .window
                .caption_icon(CaptionButtonKind::Minimize, state);
            assert!(!glyph.stated.contains(IconStated::COLOR), "{background}");
            // A disabled button is not lit under the pointer: its glyph as at rest, though stated
            // by a rule of its own, which `from_state` tells
            let glyph = |state| {
                active
                    .window
                    .caption_icon(CaptionButtonKind::Minimize, state)
            };
            assert_eq!(
                glyph(WidgetState::DISABLED | state),
                IconStyle {
                    from_state: IconStated::COLOR | IconStated::FADES,
                    ..glyph(WidgetState::NONE)
                },
                "{background}"
            );
            assert!(glyph(WidgetState::NONE).stated.contains(IconStated::COLOR));
        }
        assert_eq!(title(&active).color, hex(0x070809), "{background}");
        // Review 87, S1: the window's outline mixes the unknown bar: no line; the client's Header
        // background and the tools area the colour with its alpha (K1254), none where unread
        let frame = active.window.frame(WindowState::default());
        assert!(!frame.stated.contains(PartStated::STROKE), "{background}");
        let client = (background != "#f00").then(|| Color::from_srgb8(41, 44, 48, 128));
        assert_eq!(active.colors.header.background, client, "{background}");
        let area = active.window.tools_area(WindowState::default());
        assert_eq!(
            area.stated.contains(PartStated::FILL),
            client.is_some(),
            "{background}"
        );
        if client.is_none() {
            assert!(!area.stated.contains(PartStated::STROKE), "{background}");
        }
        let inactive = resolve(&header, sub, false);
        assert_eq!(
            inactive.window.title_bar(WindowState::default()).fill,
            Paint::Solid(hex(0x050607)),
            "{background}"
        );
        assert!(
            inactive
                .window
                .frame(WindowState::default())
                .stated
                .contains(PartStated::STROKE),
            "{background}"
        );
        assert_eq!(
            inactive.colors.header.background,
            Some(hex(0x050607)),
            "{background}"
        );
    }
}

/// Review 83, MINOR 2: under a Header group minimize is lit in the title's own colour, the
/// reader's, also where the Header set's text is not the title's (review 84, M2): Q71's dark
/// scheme as the other global theme's scheme file ([`lay_scheme_files`]) without
/// `[Colors:Window]` and without `[Colors:Header] ForegroundNormal`, whose title is
/// KColorScheme's Header default #232629 while the Header set's text, stated by neither group,
/// stays the dark preset's #fcfcfc (K1213 to K1216: minimize, its press and its resting glyph
/// the state's title colour in every case read).
///
/// [`lay_scheme_files`]: crate::reader::kde::lay_scheme_files
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn minimize_is_lit_in_the_title_s_colour_under_a_header_group() -> TestResult {
    use crate::reader::kde::{LookAndFeelFiles, lay_scheme_files, overrides_from_kdeglobals};
    use crate::window::{CaptionButtonKind, WindowState};

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde-q71/hraw_nosub_dark.kdeglobals");
    let mut section = "";
    let mut other = String::new();
    let file = std::fs::read_to_string(path)?;
    for line in file.lines() {
        if line.starts_with('[') {
            section = line;
        }
        let dropped = section == "[Colors:Window]"
            || (section == "[Colors:Header]" && line.starts_with("ForegroundNormal="));
        if !dropped {
            other.push_str(line);
            other.push('\n');
        }
    }
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, "[Colors:Window]\nBackgroundNormal=239,240,241\n");
    let mut overrides = overrides_from_kdeglobals(&ini, None, None);
    let files = LookAndFeelFiles {
        colors: Some(other),
        icon_theme: None,
        icon_sizes: None,
    };
    lay_scheme_files(&mut overrides, &ini, None, Some((Scheme::Dark, files)));
    for active in [true, false] {
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(overrides.clone())
            .resolve(&ThemeContext::dark().with_window_active(active));
        let title = theme.window.title(WindowState::default()).color;
        assert_eq!(title, hex(0x232629), "{active}");
        let fill = |state| {
            theme
                .window
                .caption_button(CaptionButtonKind::Minimize, state)
                .fill
        };
        assert_eq!(fill(WidgetState::HOVER), Paint::Solid(title), "{active}");
        let icon = theme
            .window
            .caption_icon(CaptionButtonKind::Minimize, WidgetState::NONE);
        assert_eq!(icon.color, title, "{active}");
    }
    Ok(())
}

/// K1167 (probe Q62, light): BreezeLight without both Header groups and without `[WM]`: the
/// close colours from `[Colors:Window] ForegroundNegative` (30,140,200: #53c2ff, #0f4664,
/// #1e8cc8), the bar the Window set's BackgroundNormal and the title and the minimize hover its
/// ForegroundNormal, active and inactive alike, the press within 1 of #b2b3b5; with every
/// Window colour its own (`nowm_distinct`) the bar #e6dcc8, the text #3c145a, the press
/// #b3a0a7; the lit close glyph in the bar's fill (K1164).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn without_header_groups_and_wm_the_title_bar_is_the_window_set_s() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/BreezeLight.colors");
    let file = std::fs::read_to_string(path)?;
    let distinct = [
        ("BackgroundAlternate", "200,230,210"),
        ("BackgroundNormal", "230,220,200"),
        ("DecorationFocus", "0,160,0"),
        ("DecorationHover", "160,0,160"),
        ("ForegroundActive", "0,120,120"),
        ("ForegroundInactive", "140,90,40"),
        ("ForegroundLink", "90,90,0"),
        ("ForegroundNeutral", "180,100,100"),
        ("ForegroundNormal", "60,20,90"),
        ("ForegroundPositive", "20,100,60"),
        ("ForegroundVisited", "100,60,140"),
    ];
    // (Window keys changed, bar, text, minimize pressed)
    let breeze: &[(&str, &str)] = &[];
    let cases = [
        (breeze, 0xeff0f1, 0x232629, 0xb2b3b5),
        (&distinct[..], 0xe6dcc8, 0x3c145a, 0xb3a0a7),
    ];
    for (keys, bar, text, pressed) in cases {
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &file);
        for group in ["Colors:Header][Inactive", "Colors:Header", "WM"] {
            ini.remove_section(group).ok_or("no such group")?;
        }
        ini.set(
            "Colors:Window",
            "ForegroundNegative",
            Some("30,140,200".to_owned()),
        );
        for (key, value) in keys {
            ini.set("Colors:Window", key, Some((*value).to_owned()));
        }
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        for (active, hover) in [(true, 0x53c2ff), (false, 0x1e8cc8)] {
            let at = format!("{bar:06x} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            let fill = |kind, state| window.caption_button(kind, state).fill;
            assert_eq!(
                fill(CaptionButtonKind::Close, WidgetState::HOVER),
                Paint::Solid(hex(hover)),
                "{at}"
            );
            assert_eq!(
                fill(CaptionButtonKind::Close, WidgetState::PRESSED),
                Paint::Solid(hex(0x0f4664)),
                "{at}"
            );
            assert_eq!(
                window.title_bar(WindowState::default()).fill,
                Paint::Solid(hex(bar)),
                "{at}"
            );
            assert_eq!(
                window.title(WindowState::default()).color,
                hex(text),
                "{at}"
            );
            assert_eq!(
                fill(CaptionButtonKind::Minimize, WidgetState::HOVER),
                Paint::Solid(hex(text)),
                "{at}"
            );
            let Paint::Solid(held) = fill(CaptionButtonKind::Minimize, WidgetState::PRESSED) else {
                panic!("{at}: no pressed minimize fill");
            };
            let got = held.composite_over(hex(bar)).to_srgb8();
            let want = hex(pressed).to_srgb8();
            for channel in 0..3 {
                assert!(
                    got[channel].abs_diff(want[channel]) <= 1,
                    "{at}: {got:?} {want:?}"
                );
            }
            for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                let icon = window.caption_icon(CaptionButtonKind::Close, state);
                assert!(icon.stated.contains(IconStated::COLOR), "{at} {state:?}");
                assert_eq!(icon.color, hex(bar), "{at} {state:?}");
            }
        }
    }
    Ok(())
}

/// Probe Q66's schemes (`tests/fixtures/kde-q66/`, its `inputs` files), each without both
/// Header groups, read by the reader and laid by the preset, active and inactive (K1187 to
/// K1193): the bar, the title and the minimize hover, its press (the 30 % over the bar), the
/// close fills and the lit close glyph in the bar's fill. Within 1 a channel where the inactive
/// effects are on and for every press (K1190, K1192); exact elsewhere.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn q66_s_title_bars_without_header_groups_are_laid_as_read() -> TestResult {
    let r = ProbeBar::new;
    let blue = |hover| Some((hover, 0x0f4664));
    // (file, effects on, active, inactive)
    let cases = [
        (
            "nowm_window_dark",
            false,
            r(0x2d233c, 0xe6d296, 0x655857, blue(0x53c2ff)),
            r(0x2d233c, 0xe6d296, 0x655857, blue(0x1e8cc8)),
        ),
        (
            "inact_full_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff79d9, 0x641e50))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xc83ca0, 0x641e50))),
        ),
        (
            "inact_full_dark",
            false,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xffbeec, 0x732d5f))),
            r(0x37281e, 0xdcaa6e, 0x694f36, Some((0xe65abe, 0x732d5f))),
        ),
        // the subgroup without the key: the built-in 218,68,83 (K1189; K1225, K1226)
        (
            "inact_part_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff98a2, 0x6d2229))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xda4453, 0x6d2229))),
        ),
        // every other group's ForegroundNegative its own: the close button the same 218,68,83
        (
            "inact_part_fbneg_light",
            false,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xff98a2, 0x6d2229))),
            r(0xd7e6cd, 0x8c5a28, 0xc1bc9c, Some((0xda4453, 0x6d2229))),
        ),
        (
            "fx_light",
            true,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xffa8b6, 0x672e38))),
            r(0xe59794, 0xb95f49, 0xd8867e, Some((0xcd5c6f, 0x672e38))),
        ),
        (
            "fx_dark",
            true,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xffb0bb, 0x692f37))),
            r(0xb24735, 0xdd7157, 0xbf5440, Some((0xd35f6f, 0x692f37))),
        ),
        (
            "fx_nosub_light",
            true,
            r(0xeff0f1, 0x232629, 0xb2b3b5, Some((0xf2a9c3, 0x513841))),
            r(0xe99999, 0x9f5051, 0xd38384, Some((0xa17182, 0x513841))),
        ),
        (
            "fx_nosub_dark",
            true,
            r(0x202326, 0xfcfcfc, 0x626466, Some((0xbba0d4, 0x3e3547))),
            r(0x964c53, 0xdd8e8e, 0xab6065, Some((0x7d6b8d, 0x3e3547))),
        ),
        (
            "fxwm_light",
            false,
            r(0xd2e6d7, 0x143c78, 0x99b3bb, blue(0x53c2ff)),
            r(0xebd7e1, 0xc82878, 0xe1a3c2, blue(0x1e8cc8)),
        ),
        (
            "fxwm_dark",
            false,
            r(0x1e3c2d, 0xb4dcff, 0x4b6c6c, blue(0x53c2ff)),
            r(0x3c1e2d, 0xff8cc8, 0x773f5c, blue(0x1e8cc8)),
        ),
    ];
    title_bars_laid_as_read("kde-q66", &cases)
}

/// One reading of a probe's title bar: the bar, the title (the minimize hover's too), the
/// minimize press over the bar, and the close button's hover and press (`None` where none is
/// stated).
#[cfg(all(target_os = "linux", feature = "kde"))]
#[derive(Clone, Copy)]
struct ProbeBar {
    bar: u32,
    title: u32,
    pressed: u32,
    close: Option<(u32, u32)>,
}

#[cfg(all(target_os = "linux", feature = "kde"))]
impl ProbeBar {
    fn new(bar: u32, title: u32, pressed: u32, close: Option<(u32, u32)>) -> Self {
        Self {
            bar,
            title,
            pressed,
            close,
        }
    }
}

/// The probe's schemes `cases` (`tests/fixtures/<dir>/<file>.kdeglobals`; each the file, whether
/// the inactive effects are on, and the active and the inactive readings), read by the reader
/// and laid by the preset, active and inactive: the bar, the title and the minimize hover, its
/// press (the 30 % over the bar), maximize and restore as minimize, the close fills and the lit
/// close glyph in the bar's fill. Within 1 a channel where the inactive effects are on and for
/// every press (K1190, K1192); exact elsewhere.
#[cfg(all(target_os = "linux", feature = "kde"))]
fn title_bars_laid_as_read(dir: &str, cases: &[(&str, bool, ProbeBar, ProbeBar)]) -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::{CaptionButtonKind, WindowState};

    let near = |got: Color, want: u32, within: u8, at: &str| {
        let (got, want) = (got.to_srgb8(), hex(want).to_srgb8());
        for channel in 0..4 {
            assert!(
                got[channel].abs_diff(want[channel]) <= within,
                "{at}: {got:?} {want:?}"
            );
        }
    };
    let solid = |paint: Paint, at: &str| match paint {
        Paint::Solid(color) => color,
        other => panic!("{at}: {other:?}"),
    };
    for &(name, effects, active_bar, inactive_bar) in cases {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(dir)
            .join(format!("{name}.kdeglobals"));
        let mut ini = crate::kde::create_kde_parser();
        crate::kde::read_kconfig(&mut ini, &std::fs::read_to_string(path)?);
        let snapshot = snapshot_from_kdeglobals(&ini, None, None);
        let within = u8::from(effects);
        for (active, want) in [(true, active_bar), (false, inactive_bar)] {
            let at = format!("{name} {active}");
            let theme = Theme::preset(Preset::KdeBreeze)
                .with_system_overrides(snapshot.overrides.clone())
                .resolve(&snapshot.context.clone().with_window_active(active));
            let window = &theme.window;
            let fill = |kind, state| window.caption_button(kind, state).fill;
            let bar = solid(window.title_bar(WindowState::default()).fill, &at);
            near(bar, want.bar, within, &format!("{at} bar"));
            // A translucent colour as KWin blends it over the bar, within 1 (K1243, K1244)
            let over = |colour: Color, want: u32, what: &str| {
                let within = if colour.a < 1.0 { 1 } else { within };
                near(
                    colour.composite_over(bar),
                    want,
                    within,
                    &format!("{at} {what}"),
                );
            };
            over(
                window.title(WindowState::default()).color,
                want.title,
                "title",
            );
            let hover = solid(fill(CaptionButtonKind::Minimize, WidgetState::HOVER), &at);
            over(hover, want.title, "minimize");
            let held = solid(fill(CaptionButtonKind::Minimize, WidgetState::PRESSED), &at);
            for kind in [CaptionButtonKind::Maximize, CaptionButtonKind::Restore] {
                assert_eq!(fill(kind, WidgetState::HOVER), Paint::Solid(hover), "{at}");
                assert_eq!(fill(kind, WidgetState::PRESSED), Paint::Solid(held), "{at}");
            }
            near(
                held.composite_over(bar),
                want.pressed,
                1,
                &format!("{at} press"),
            );
            match want.close {
                Some((hover, pressed)) => {
                    let close = |state| solid(fill(CaptionButtonKind::Close, state), &at);
                    over(close(WidgetState::HOVER), hover, "close");
                    over(close(WidgetState::PRESSED), pressed, "close pressed");
                    for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                        let icon = window.caption_icon(CaptionButtonKind::Close, state);
                        assert!(icon.stated.contains(IconStated::COLOR), "{at} {state:?}");
                        assert_eq!(icon.color, bar, "{at} {state:?}");
                    }
                }
                None => {
                    for state in [WidgetState::HOVER, WidgetState::PRESSED] {
                        assert_eq!(
                            fill(CaptionButtonKind::Close, state),
                            Paint::None,
                            "{at} {state:?}"
                        );
                    }
                }
            }
        }
    }
    Ok(())
}

/// Review 81, M1: under a palette KWin's `[WM]` title text was not read, so BreezeLight without
/// both Header groups and with its `[WM]` group, whose minimize is lit #232629 (K1152), states
/// no minimize fill under a palette, in either window, and no window icon colour.
#[cfg(all(target_os = "linux", feature = "kde"))]
#[test]
fn under_a_palette_a_wm_title_bar_states_no_title_text() -> TestResult {
    use crate::reader::kde::snapshot_from_kdeglobals;
    use crate::window::CaptionButtonKind;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/kde/BreezeLight.colors");
    let file = std::fs::read_to_string(path)?;
    let mut ini = crate::kde::create_kde_parser();
    crate::kde::read_kconfig(&mut ini, &file);
    for group in ["Colors:Header][Inactive", "Colors:Header"] {
        ini.remove_section(group).ok_or("no such group")?;
    }
    let snapshot = snapshot_from_kdeglobals(&ini, None, None);
    for active in [true, false] {
        let theme = |palette: bool| {
            let theme =
                Theme::preset(Preset::KdeBreeze).with_system_overrides(snapshot.overrides.clone());
            if palette {
                theme.with_palette(distinct_palette())
            } else {
                theme
            }
            .resolve(&snapshot.context.clone().with_window_active(active))
        };
        let (system, palette) = (theme(false), theme(true));
        let minimize = |theme: &ResolvedTheme, state| {
            theme
                .window
                .caption_button(CaptionButtonKind::Minimize, state)
                .fill
        };
        assert_ne!(
            minimize(&system, WidgetState::HOVER),
            Paint::None,
            "{active}"
        );
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(minimize(&palette, state), Paint::None, "{active} {state:?}");
        }
        let icon = |theme: &ResolvedTheme| {
            theme
                .window
                .caption_icon(CaptionButtonKind::WindowIcon, WidgetState::NONE)
                .stated
                .contains(IconStated::COLOR)
        };
        assert!(icon(&system), "{active}");
        assert!(!icon(&palette), "{active}");
    }
    Ok(())
}

/// K1117 (probe Q56): a table header section's least width 49 at Noto Sans 10 pt, 13 px, the
/// font it was read at, light and dark; none at another family, size or text scale.
#[test]
fn the_header_s_least_section_is_k1117_s_at_the_font_it_was_read_at() {
    let ui = |family: &str, points: f32| SystemOverrides {
        ui_font: Some(OsFont::new(
            Some(Arc::from(family)),
            Some(FontSize::Pt(points)),
            None,
            None,
            None,
        )),
        ..SystemOverrides::default()
    };
    for ctx in [ThemeContext::light(), ThemeContext::dark()] {
        let of = |system: Option<SystemOverrides>, ctx: &ThemeContext| {
            let theme = Theme::preset(Preset::KdeBreeze);
            match system {
                Some(system) => theme.with_system_overrides(system),
                None => theme,
            }
            .resolve(ctx)
            .list
            .header_min_section_size
        };
        assert_eq!(of(None, &ctx), Some(49.0));
        assert_eq!(of(Some(ui("Noto Sans", 10.0)), &ctx), Some(49.0));
        assert_eq!(of(Some(ui("Noto Sans", 11.0)), &ctx), None);
        assert_eq!(of(Some(ui("Inter", 10.0)), &ctx), None);
        // review 78, MINOR 2: Q56 read the regular upright face alone
        let face = |weight, style| SystemOverrides {
            ui_font: Some(OsFont::new(
                Some(Arc::from("Noto Sans")),
                Some(FontSize::Pt(10.0)),
                weight,
                style,
                None,
            )),
            ..SystemOverrides::default()
        };
        assert_eq!(of(Some(face(Some(400), None)), &ctx), Some(49.0));
        assert_eq!(of(Some(face(Some(700), None)), &ctx), None, "bold");
        assert_eq!(
            of(Some(face(None, Some(FontStyle::Italic))), &ctx),
            None,
            "italic"
        );
        assert_eq!(
            of(None, &ctx.clone().with_text_scale(1.5)),
            None,
            "text scale"
        );
    }
}
