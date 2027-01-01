//! GNOME under high contrast (gnome.md 1.37, E29; gnome-rows.md GN-4, GN-46,
//! GN-64, measured), what it is under a palette, and the slider's filled
//! part under the pointer.

use super::tests::{distinct_palette, solid};
use super::*;

use crate::preset::Theme;
use crate::query::{ButtonQuery, ListQuery};
use crate::style::PartStated;
use crate::window::WindowState;

const SCHEMES: [Scheme; 2] = [Scheme::Light, Scheme::Dark];

/// A colour's 8-bit channels, or `None` where nothing is drawn.
type Drawn = Option<[u8; 4]>;

fn context(scheme: Scheme, contrast: Contrast) -> ThemeContext {
    ThemeContext::default()
        .with_scheme(scheme)
        .with_contrast(contrast)
}

fn preset(scheme: Scheme, contrast: Contrast) -> ResolvedTheme {
    Theme::preset(Preset::Adwaita).resolve(&context(scheme, contrast))
}

/// The distinct palette of `scheme`, kept under `contrast`.
fn under_the_palette(scheme: Scheme, contrast: Contrast) -> ResolvedTheme {
    Theme::preset(Preset::Adwaita)
        .with_palette(distinct_palette(scheme))
        .preserve_palette_in_high_contrast(true)
        .resolve(&context(scheme, contrast))
}

fn rgba(value: u32) -> [u8; 4] {
    value.to_be_bytes()
}

fn filled(part: &PartStyle) -> Drawn {
    solid(&part.fill).map(Color::to_srgb8)
}

/// The width and the colour of a part's line of one width on every side.
fn line(part: &PartStyle) -> Option<(f32, [u8; 4])> {
    match &part.stroke {
        Stroke::Uniform { width, color, .. } => Some((*width, color.to_srgb8())),
        _ => None,
    }
}

/// The colour of the outline among a part's shadows, the one with no blur.
fn outline(part: &PartStyle) -> Drawn {
    let layers = part.shadows.as_deref()?;
    let outline = layers.iter().find(|layer| layer.blur == 0.0)?;
    Some(outline.color.to_srgb8())
}

/// Every part that has the line inside its edge under high contrast.
fn lined_parts(theme: &ResolvedTheme) -> Vec<(&'static str, PartStyle)> {
    let none = WidgetState::NONE;
    let hover = WidgetState::HOVER;
    let pressed = WidgetState::PRESSED;
    let selected = WidgetState::SELECTED;
    let checked = WidgetState::CHECKED;
    let button = |state| theme.button.body(ButtonQuery::new(state));
    let flat = |state| theme.button.body(ButtonQuery::flat().state(state));
    let close = CaptionButtonKind::Close;
    vec![
        ("button", button(none)),
        ("button hovered", button(hover)),
        ("button pressed", button(pressed)),
        ("flat button hovered", flat(hover)),
        ("flat button pressed", flat(pressed)),
        ("flat button checked", flat(checked)),
        ("field", theme.input.field(none)),
        ("field focused", theme.input.field(WidgetState::FOCUSED)),
        ("drop-down", theme.combo_box.field(none)),
        ("drop-down hovered", theme.combo_box.field(hover)),
        ("toggle group", theme.segmented_control.track(none)),
        ("toggle hovered", theme.segmented_control.segment(hover)),
        ("toggle selected", theme.segmented_control.segment(selected)),
        ("slider's groove", theme.slider.track(none)),
        ("progress bar", theme.progress_bar.track(none)),
        ("menu item hovered", theme.menu.item(hover)),
        ("side bar row hovered", theme.sidebar.item(hover)),
        ("side bar row selected", theme.sidebar.item(selected)),
        ("tool bar button hovered", theme.toolbar.button(hover)),
        ("tool bar button checked", theme.toolbar.button(checked)),
        ("title bar button", theme.window.caption_button(close, none)),
    ]
}

/// Under high contrast a control, and a row with a fill, has a 1 px line of
/// the text at 50 % inside its edge, which none has at normal contrast. A
/// control whose rule for a state dropped the line fails here by its name.
#[test]
fn a_control_has_a_line_inside_its_edge_under_high_contrast() {
    for (scheme, colour) in SCHEMES.into_iter().zip([0x0000_0666, 0xffff_ff80]) {
        for (name, part) in lined_parts(&preset(scheme, Contrast::High)) {
            assert_eq!(line(&part), Some((1.0, rgba(colour))), "{scheme:?} {name}");
        }
        for (name, part) in lined_parts(&preset(scheme, Contrast::Normal)) {
            let drawn = line(&part).filter(|(width, _)| *width > 0.0);
            assert_eq!(drawn, None, "{scheme:?} {name}");
        }
    }
}

/// The lines that are not the text at 50 %: none seen on a suggested button
/// and on a flat one at rest, a destructive button's in its own text's
/// colour, and a tool bar's checked button's faded where disabled. With the
/// one line for all, each of the four fails.
#[test]
fn a_suggested_a_flat_and_a_destructive_button_have_lines_of_their_own() {
    for (scheme, destructive, faded) in [
        (Scheme::Light, 0xc300_0080, 0x0000_0629),
        (Scheme::Dark, 0xff93_8c80, 0xffff_ff33),
    ] {
        let theme = preset(scheme, Contrast::High);
        for query in [ButtonQuery::primary(), ButtonQuery::flat()] {
            let drawn = line(&theme.button.body(query));
            assert_eq!(drawn.map(|(_, [.., alpha])| alpha), Some(0), "{scheme:?}");
        }
        let body = theme
            .button
            .body(ButtonQuery::from(ButtonVariant::Destructive));
        assert_eq!(line(&body), Some((1.0, rgba(destructive))), "{scheme:?}");
        let off = theme
            .toolbar
            .button(WidgetState::CHECKED | WidgetState::DISABLED);
        assert_eq!(line(&off), Some((1.0, rgba(faded))), "{scheme:?}");
    }
}

/// The line takes no room, as libadwaita's inset shadow takes none: a
/// control's padding is less by the line's width than at normal contrast,
/// where it has no line. Without the padding's share each control grows by
/// 2 px.
#[test]
fn a_control_keeps_its_size_under_high_contrast() -> Result<(), Box<dyn std::error::Error>> {
    let parts = |theme: &ResolvedTheme| {
        let none = WidgetState::NONE;
        [
            theme.button.body(ButtonQuery::new(none)),
            theme.button.body(ButtonQuery::primary()),
            theme.button.body(ButtonQuery::flat()),
            theme.input.field(none),
            theme.combo_box.field(none),
            theme.segmented_control.track(none),
        ]
    };
    for scheme in SCHEMES {
        let normal = parts(&preset(scheme, Contrast::Normal));
        let high = parts(&preset(scheme, Contrast::High));
        for (index, (normal, high)) in normal.iter().zip(&high).enumerate() {
            let (width, _) = line(high).ok_or_else(|| format!("part {index} has no line"))?;
            let Edges {
                top,
                right,
                bottom,
                left,
            } = high.padding;
            let room = Edges::new(top + width, right + width, bottom + width, left + width);
            assert_eq!(room, normal.padding, "{scheme:?} part {index}");
        }
    }
    Ok(())
}

/// The fills, texts and arrows that grow stronger under high contrast, each
/// the text at the share gnome.md 1.37 and E29 name. One left at its normal
/// share fails by its name.
#[test]
fn the_grooves_handles_and_dimmed_texts_are_stronger_under_high_contrast() {
    const SHARE_30: [u32; 2] = [0x0000_063d, 0xffff_ff4d];
    const SHARE_36: [u32; 2] = [0x0000_0649, 0xffff_ff5c];
    const SHARE_40: [u32; 2] = [0x0000_0652, 0xffff_ff66];
    const SHARE_50: [u32; 2] = [0x0000_0666, 0xffff_ff80];
    const SHARE_60: [u32; 2] = [0x0000_067a, 0xffff_ff99];
    const SHARE_80: [u32; 2] = [0x0000_06a3, 0xffff_ffcc];
    const SHARE_90: [u32; 2] = [0x0000_06b8, 0xffff_ffe6];
    const WHOLE: [u32; 2] = [0x0000_06cc, 0xffff_ffff];
    let none = WidgetState::NONE;
    let hover = WidgetState::HOVER;
    let pressed = WidgetState::PRESSED;
    let text = |color: Color| Some(color.to_srgb8());
    let edge = |part: &PartStyle| line(part).map(|(_, color)| color);
    for (index, scheme) in SCHEMES.into_iter().enumerate() {
        let t = preset(scheme, Contrast::High);
        let title = t.list.header_label(ListQuery::new(none)).color;
        let arrow = t.list.sort_arrow(ListQuery::new(none)).color;
        let muted = t.colors.window.foreground_muted.map(Color::to_srgb8);
        let step_line = match &t.input.step_button(none).stroke {
            Stroke::Complex(sides) => solid(&sides.left.paint).map(Color::to_srgb8),
            _ => None,
        };
        let parts = [
            ("slider's groove", filled(&t.slider.track(none)), SHARE_30),
            ("the same hovered", filled(&t.slider.track(hover)), SHARE_40),
            ("slider's tick", filled(&t.slider.tick(none)), SHARE_90),
            (
                "progress bar",
                filled(&t.progress_bar.track(none)),
                SHARE_30,
            ),
            ("off switch", filled(&t.switch.track(none)), SHARE_30),
            ("the same hovered", filled(&t.switch.track(hover)), SHARE_40),
            (
                "the same pressed",
                filled(&t.switch.track(pressed)),
                SHARE_50,
            ),
            ("box hovered", edge(&t.checkbox.indicator(hover)), SHARE_60),
            (
                "box pressed",
                filled(&t.checkbox.indicator(pressed)),
                SHARE_60,
            ),
            ("circle hovered", edge(&t.radio.indicator(hover)), SHARE_60),
            (
                "scroll bar's handle",
                filled(&t.scrollbar.thumb(none)),
                SHARE_40,
            ),
            (
                "the same hovered",
                filled(&t.scrollbar.thumb(hover)),
                SHARE_60,
            ),
            (
                "the same pressed",
                filled(&t.scrollbar.thumb(pressed)),
                WHOLE,
            ),
            ("column title", text(title), SHARE_60),
            ("sort arrow", text(arrow), SHARE_36),
            (
                "placeholder",
                text(t.input.placeholder(none).color),
                SHARE_90,
            ),
            ("shortcut", text(t.menu.shortcut(none).color), SHARE_90),
            ("muted text", muted, SHARE_90),
            (
                "submenu's arrow",
                text(t.menu.submenu_arrow(none).color),
                SHARE_80,
            ),
            ("number field's line", step_line, SHARE_50),
        ];
        for (name, drawn, want) in parts {
            let want = want.get(index).copied().map(rgba);
            assert_eq!(drawn, want, "{scheme:?} {name}");
        }
    }
}

/// A window, active or not, and a dialog have a white line at 30 % inside
/// their edge and a black one at 80 % outside it under high contrast (GN-64,
/// measured), in both schemes. Taken from the text, as the other lines are,
/// both fail in the light scheme and the inner one in the dark.
#[test]
fn a_window_and_a_dialog_have_gn_64_s_lines_under_high_contrast() {
    for scheme in SCHEMES {
        let ctx = context(scheme, Contrast::High);
        let active = Theme::preset(Preset::Adwaita).resolve(&ctx);
        let inactive =
            Theme::preset(Preset::Adwaita).resolve(&ctx.clone().with_window_active(false));
        for (name, part) in [
            ("window", active.window.frame(WindowState::default())),
            (
                "inactive window",
                inactive.window.frame(WindowState::default()),
            ),
            ("dialog", active.dialog.panel.clone()),
        ] {
            let inner = Some((1.0, rgba(0xffff_ff4d)));
            assert_eq!(line(&part), inner, "{scheme:?} {name}");
            assert_eq!(outline(&part), Some(rgba(0x0000_00cc)), "{scheme:?} {name}");
        }
    }
}

/// A popover's, a menu's, a drop-down list's, a card's and a boxed list's
/// outline is the text at 50 % under high contrast, a slider's handle's
/// #00000659 in both schemes. Each is a shadow with no blur, which a rule
/// for strokes alone would leave faint.
#[test]
fn the_outlines_round_panels_and_cards_are_stronger_under_high_contrast() {
    let none = WidgetState::NONE;
    for (scheme, colour) in SCHEMES.into_iter().zip([0x0000_0666, 0xffff_ff80]) {
        let theme = preset(scheme, Contrast::High);
        for (name, part) in [
            ("popover", theme.popover.panel.clone()),
            ("menu", theme.menu.panel(none)),
            ("drop-down list", theme.combo_box.list(none)),
            ("card", theme.card.container(none)),
            ("expander", theme.expander.container(none)),
        ] {
            assert_eq!(outline(&part), Some(rgba(colour)), "{scheme:?} {name}");
        }
        let thumb = theme.slider.thumb(none);
        assert_eq!(outline(&thumb), Some(rgba(0x0000_0659)), "{scheme:?}");
    }
}

/// The slider's handle has no line in any state, stated so, and its edge is a
/// shadow 1 px round it; the shadow below it is gone where it is disabled
/// (the sheet's `scale__*`, light and dark, normal and high contrast).
#[test]
fn the_slider_s_handle_has_an_edge_and_no_line() {
    for scheme in SCHEMES {
        for (contrast, edge) in [
            (Contrast::Normal, 0x0000_061a),
            (Contrast::High, 0x0000_0659),
        ] {
            let slider = preset(scheme, contrast).slider;
            for (state, drop) in [
                (WidgetState::NONE, true),
                (WidgetState::HOVER, true),
                (WidgetState::PRESSED, true),
                (WidgetState::FOCUSED, true),
                (WidgetState::DISABLED, false),
            ] {
                let thumb = slider.thumb(state);
                let case = format!("{scheme:?} {contrast:?} {state:?}");
                assert_eq!(thumb.stroke, Stroke::None, "{case}");
                assert!(thumb.stated.contains(PartStated::STROKE), "{case}");
                let drawn: Vec<_> = thumb
                    .shadows
                    .iter()
                    .flat_map(|layers| layers.iter())
                    .map(|l| (l.offset_x, l.offset_y, l.blur, l.spread, l.color.to_srgb8()))
                    .collect();
                let mut want = vec![(0.0, 0.0, 0.0, 1.0, rgba(edge))];
                if drop {
                    want.push((0.0, 2.0, 4.0, 0.0, rgba(0x0000_0633)));
                }
                assert_eq!(drawn, want, "{case}");
            }
        }
    }
}

/// What high contrast leaves alone: the selected row's tint, the accent's
/// fills, the spinner, the tooltip and the veil under a dialog. A share raised
/// for every layer of the text would change the spinner's ring.
#[test]
fn high_contrast_leaves_the_accent_s_fills_and_the_spinner() {
    for scheme in SCHEMES {
        let normal = preset(scheme, Contrast::Normal);
        let high = preset(scheme, Contrast::High);
        let row = |t: &ResolvedTheme| t.list.highlight(ListQuery::new(WidgetState::SELECTED)).fill;
        assert_eq!(row(&high), row(&normal));
        let suggested = |t: &ResolvedTheme| t.button.body(ButtonQuery::primary()).fill;
        assert_eq!(suggested(&high), suggested(&normal));
        assert_eq!(high.spinner, normal.spinner);
        assert_eq!(high.tooltip, normal.tooltip);
        assert_eq!(high.colors.scrim, normal.colors.scrim);
    }
}

/// Under a palette kept in high contrast, the lines and the fills are of the
/// palette's text, and its `border` and muted text stay its own. From the
/// preset's text the lines would be #00000666 or #ffffff80.
#[test]
fn high_contrast_is_of_the_palette_s_text() {
    for scheme in SCHEMES {
        let p = distinct_palette(scheme);
        let theme = under_the_palette(scheme, Contrast::High);
        for (name, part) in lined_parts(&theme) {
            let want = Some((1.0, rgba(0x2018_1080)));
            assert_eq!(line(&part), want, "{scheme:?} {name}");
        }
        let groove = filled(&theme.slider.track(WidgetState::NONE));
        assert_eq!(groove, Some(rgba(0x2018_104d)), "{scheme:?}");
        let window = &theme.colors.window;
        assert_eq!(window.border, Some(p.border));
        assert_eq!(window.foreground_muted, Some(p.foreground_muted));
    }
}

/// The colours the tables state as layers of their text are what
/// [`lay_text_layers_over`] derives from it, and under a palette they are the
/// same layers of its text: a table's colour and its derivation that differ
/// fail the first part, a layer left out of the derivation the second.
#[test]
fn the_text_s_layers_are_derived_from_the_text() {
    let layers = |c: &SchemeColors| {
        [
            c.view_active,
            c.active_layer,
            c.hover_layer,
            c.frame,
            c.menu_separator,
            c.splitter_line,
            c.segment_selected_foreground,
        ]
        .map(Color::to_srgb8)
    };
    for table in [LIGHT, DARK] {
        let mut derived = table;
        lay_text_layers_over(&mut derived);
        assert_eq!(layers(&derived), layers(&table));
        derived.window_foreground = srgb8(0x2018_10ff);
        lay_text_layers_over(&mut derived);
        let want = [
            0x2018_1014,
            0x2018_1029,
            0x2018_1012,
            0x2018_1026,
            0x2018_1026,
            0x2018_1026,
            0x2018_10ff,
        ]
        .map(rgba);
        assert_eq!(layers(&derived), want);
    }
    for scheme in SCHEMES {
        let theme = under_the_palette(scheme, Contrast::Normal);
        let hovered = theme.tab.scroll_button(WidgetState::HOVER);
        assert_eq!(filled(&hovered), Some(rgba(0x2018_1012)), "{scheme:?}");
    }
}

/// A status's text on a palette's fill is the preset's where its contrast is
/// at least 3:1, else black or white, whichever is stronger; a translucent
/// fill is judged over the window. Kept always, white would stand on pale
/// yellow.
#[test]
fn a_status_s_text_is_readable_on_a_palette_s_fill() {
    let pale = srgb8(0xf8f0_c0ff);
    let dark = srgb8(0x4000_00ff);
    let ground = Color::WHITE;
    assert_eq!(status_text(Color::WHITE, dark, ground), Color::WHITE);
    assert_eq!(status_text(Color::WHITE, pale, ground), Color::BLACK);
    let text = srgb8(0x0000_06cc);
    assert_eq!(status_text(text, pale, ground), text);
    assert_eq!(status_text(text, dark, ground), Color::WHITE);
    let veil = srgb8(0xffff_ff1a);
    assert_eq!(status_text(text, veil, Color::BLACK), Color::WHITE);

    for scheme in SCHEMES {
        let mut p = distinct_palette(scheme);
        p.warning = pale;
        p.error = pale;
        p.success = dark;
        p.info = pale;
        let roles = Theme::preset(Preset::Adwaita)
            .with_palette(p)
            .resolve(&context(scheme, Contrast::Normal))
            .colors;
        for (name, status) in [
            ("warning", &roles.warning),
            ("error", &roles.error),
            ("success", &roles.success),
            ("info", &roles.info),
        ] {
            let text = status.foreground.composite_over(status.fill);
            let ratio = text.contrast_ratio(status.fill);
            assert!(ratio >= MIN_TEXT_CONTRAST, "{scheme:?} {name}: {ratio}");
        }
    }
}

/// The slider's filled part under the pointer and pressed is the accent under
/// white at 10 %, #4990e7 (the sheet's `scale__hover` and `scale__pressed`
/// paint #4a91e7), and its groove pressed as hovered; disabled, neither
/// answers. Without the rules the filled part stays #3584e4.
#[test]
fn a_slider_s_filled_part_answers_the_pointer() {
    for scheme in SCHEMES {
        let slider = preset(scheme, Contrast::Normal).slider;
        let active = |state| filled(&slider.active_track(state));
        let off = WidgetState::DISABLED;
        assert_eq!(active(WidgetState::NONE), Some(rgba(0x3584_e4ff)));
        for state in [WidgetState::HOVER, WidgetState::PRESSED] {
            assert_eq!(active(state), Some(rgba(0x4990_e7ff)), "{scheme:?}");
            assert_eq!(active(state | off), active(off), "{scheme:?}");
        }
        assert_eq!(
            slider.track(WidgetState::PRESSED).fill,
            slider.track(WidgetState::HOVER).fill
        );
    }
}
