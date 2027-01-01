//! The parts Breeze and Kirigami draw nothing on, or lay with no room of their own, which the
//! preset says, so that no toolkit fills them in by itself.

use super::*;

use crate::preset::Theme;
use crate::style::PartStated;

const NONE: WidgetState = WidgetState::NONE;

fn both_schemes() -> [ResolvedTheme; 2] {
    [ThemeContext::light(), ThemeContext::dark()]
        .map(|ctx| Theme::preset(Preset::KdeBreeze).resolve(&ctx))
}

/// At rest no line is drawn round a row's highlight, a side bar's row, a menu's (kde-more.md K862,
/// K1290), a menu bar's title (K171, K809) and a combo box's row (K132, K1282). Without it a
/// toolkit's own line stood round each.
#[test]
fn a_row_at_rest_has_no_line() {
    for theme in both_schemes() {
        for (what, part) in [
            ("row's highlight", theme.list.highlight(NONE)),
            ("side bar row", theme.sidebar.item(NONE)),
            ("menu item", theme.menu.item(NONE)),
            ("menu bar title", theme.menu_bar.item(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::STROKE), "{what}");
            assert_eq!(part.stroke, Stroke::None, "{what}");
        }
    }
}

/// A title bar's buttons have no outline, at rest, under the pointer and pressed (kde-more.md
/// K1124, K1128). Without it a toolkit's own button line stood round the circle.
#[test]
fn a_caption_button_has_no_outline() {
    for theme in both_schemes() {
        for kind in [
            CaptionButtonKind::Minimize,
            CaptionButtonKind::Maximize,
            CaptionButtonKind::Restore,
            CaptionButtonKind::Close,
        ] {
            for state in [NONE, WidgetState::HOVER, WidgetState::PRESSED] {
                let button = theme.window.caption_button(kind, state);
                assert!(button.stated.contains(PartStated::STROKE), "{kind:?}");
                assert_eq!(button.stroke, Stroke::None, "{kind:?} {state:?}");
            }
        }
    }
}

/// A tool button, a combo box's row and an expander draw no fill at rest (kde-more.md K268, K821,
/// K1282; kde.md D23, U90), and a tool button pressed or checked still its own. Without it a
/// toolkit's own fill stood under them.
#[test]
fn the_parts_with_no_fill_at_rest_say_so() {
    for theme in both_schemes() {
        for (what, part) in [
            ("tool button", theme.toolbar.button(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
            ("expander", theme.expander.container(NONE)),
            ("expander's header", theme.expander.header(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::FILL), "{what}");
            assert_eq!(part.fill, Paint::None, "{what}");
        }
        for state in [WidgetState::PRESSED, WidgetState::CHECKED] {
            let fill = theme.toolbar.button(state).fill;
            assert!(matches!(fill, Paint::Solid(_)), "{state:?}: {fill:?}");
        }
    }
}

/// The handles of a scroll bar and of a switch and a combo box's row throw no shadow (kde-more.md
/// K215, K344, K867, K132). Without it a toolkit's own shadow lay under them.
#[test]
fn the_parts_with_no_shadow_say_so() {
    for theme in both_schemes() {
        for (what, part) in [
            ("scroll bar's handle", theme.scrollbar.thumb(NONE)),
            ("switch's handle", theme.switch.thumb(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
        ] {
            assert!(part.stated.contains(PartStated::SHADOWS), "{what}");
            assert_eq!(part.shadows, None, "{what}");
        }
    }
}

/// The tabs, a combo box's rows and a segmented control's segments touch (platform-facts.md
/// (§2.11); kde-more.md K862, K18). Without it a toolkit's own room set them apart.
#[test]
fn the_parts_with_no_room_say_so() {
    let margin = PartStated::MARGIN_TOP
        | PartStated::MARGIN_RIGHT
        | PartStated::MARGIN_BOTTOM
        | PartStated::MARGIN_LEFT;
    for theme in both_schemes() {
        for (what, part) in [
            ("tab", theme.tab.tab(NONE)),
            ("combo box row", theme.combo_box.item(NONE)),
            ("segment", theme.segmented_control.segment(NONE)),
        ] {
            assert!(part.stated.contains(margin), "{what}");
            assert_eq!(part.margin, Edges::ZERO, "{what}");
        }
    }
}

/// A tab bar's scroll buttons are plain rectangles (kde-more.md K1000) and a slider's handle is a
/// circle of 18 (kde-more.md K1015; kde.md U50). Without it a toolkit rounded them as its buttons.
#[test]
fn a_scroll_button_is_square_and_a_slider_s_handle_round() {
    for theme in both_schemes() {
        let button = theme.tab.scroll_button(NONE);
        assert!(button.stated.contains(PartStated::CORNERS));
        assert_eq!(button.corners, Corners::NONE);
        assert_eq!(theme.slider.thumb(NONE).corners, Corners::uniform(9.0));
    }
}

/// The focus ring comes and goes at once (kde-more.md K51), a popover opens at its full size
/// (K60), the title stands in the middle of its bar
/// (K915, K1051), a message's text starts after its icon (K331) and a combo box's row has icons of
/// 16 (K1282). Without them a toolkit's own time, place and size held.
#[test]
fn the_ring_the_title_the_message_and_the_row_s_icon_are_kde_s() {
    for theme in both_schemes() {
        for ring in [
            theme.focus_ring.transition,
            theme.focus_ring.exit_transition,
        ] {
            assert_eq!(ring.map(|t| (t.duration_ms, t.delay_ms)), Some((0, 0)));
        }
        assert_eq!(theme.popover.entrance_scale, Some(1.0));
        assert_eq!(theme.window.title_place, Some(TitleAlign::Center));
        assert_eq!(theme.message.label_align, Some(TitleAlign::Start));
        assert_eq!(theme.combo_box.item_icon(NONE).size, 16.0);
    }
}

/// `rgb` as the theme holds an opaque colour, in 8 bits.
fn opaque(rgb: u32) -> [u8; 4] {
    let [_, r, g, b] = rgb.to_be_bytes();
    [r, g, b, u8::MAX]
}

/// A solid paint's colour in 8 bits.
fn solid8(paint: &Paint) -> Option<[u8; 4]> {
    match paint {
        Paint::Solid(color) => Some(color.to_srgb8()),
        _ => None,
    }
}

/// kde-more.md K1291: where the machine names no pointer, Breeze's own pair; its files, each by
/// itself, go before it.
#[test]
fn the_pointer_is_breeze_s_where_no_file_names_one() {
    for theme in both_schemes() {
        let layout = &theme.layout;
        assert_eq!(layout.cursor_theme.as_deref(), Some("breeze_cursors"));
        assert_eq!(layout.cursor_size_px, Some(24.0));
    }
    let layout_of = |system: SystemOverrides| {
        Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(system)
            .resolve(&ThemeContext::light())
            .layout
    };
    let named = layout_of(SystemOverrides {
        cursor_theme: Some(Arc::from("Bibata")),
        ..SystemOverrides::default()
    });
    assert_eq!(named.cursor_theme.as_deref(), Some("Bibata"));
    assert_eq!(named.cursor_size_px, Some(24.0));
    let sized = layout_of(SystemOverrides {
        cursor_size_px: Some(36.0),
        ..SystemOverrides::default()
    });
    assert_eq!(sized.cursor_theme.as_deref(), Some("breeze_cursors"));
    assert_eq!(sized.cursor_size_px, Some(36.0));
}

/// kde-more.md K1293: a tab's close button, 16 x 16 and round, shows nothing at rest, a disc under
/// the pointer and a stronger one pressed, the same on every tab, and nothing in a disabled bar.
#[test]
fn a_tab_s_close_button_is_a_disc_under_the_pointer() {
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let discs = [[0xe59aa2, 0xe07882], [0x7d343d, 0xa23a46]];
    for (theme, [hovered, held]) in both_schemes().iter().zip(discs) {
        let scheme = theme.context.scheme;
        for tab in [NONE, WidgetState::SELECTED] {
            let button = |state: WidgetState| theme.tab.close_button(tab | state);
            let rest = button(NONE);
            let stated = PartStated::FILL
                | PartStated::STROKE
                | PartStated::SHADOWS
                | PartStated::FOCUS
                | PartStated::CORNERS;
            assert!(rest.stated.contains(stated), "{scheme:?} {tab:?}");
            assert_eq!(rest.fill, Paint::None, "{scheme:?} {tab:?}");
            assert_eq!(rest.shadows, None, "{scheme:?} {tab:?}");
            assert_eq!(rest.corners, Corners::uniform(8.0), "{scheme:?} {tab:?}");
            assert_eq!(rest.min_size, [Some(16.0); 2], "{scheme:?} {tab:?}");
            assert_eq!(rest.max_size, [Some(16.0); 2], "{scheme:?} {tab:?}");
            for (state, disc) in [(hover, hovered), (pressed, held), (hover | pressed, held)] {
                let fill = button(state).fill;
                assert_eq!(
                    solid8(&fill),
                    Some(opaque(disc)),
                    "{scheme:?} {tab:?} {state:?}"
                );
            }
            for state in [NONE, hover, pressed, hover | pressed] {
                assert_eq!(button(state).stroke, Stroke::None, "{scheme:?} {state:?}");
                assert_eq!(button(state).focus, None, "{scheme:?} {state:?}");
                let disabled = button(WidgetState::DISABLED | state);
                assert_eq!(disabled.fill, Paint::None, "{scheme:?} {state:?}");
            }
        }
    }
}

/// kde-more.md K341: 4 between a tab's label and its close button, which stands after it, and no
/// room of the button's own at the tab's edge.
#[test]
fn a_tab_s_close_button_stands_4_from_the_label() {
    for (direction, margin) in [
        (Direction::Ltr, Edges::new(0.0, 0.0, 0.0, 4.0)),
        (Direction::Rtl, Edges::new(0.0, 4.0, 0.0, 0.0)),
    ] {
        let ctx = ThemeContext::light().with_direction(direction);
        let theme = Theme::preset(Preset::KdeBreeze).resolve(&ctx);
        let button = theme.tab.close_button(NONE);
        assert_eq!(button.margin, margin, "{direction:?}");
    }
}

/// kde-more.md K1292: a tab's close icon is a cross of 16, WindowText half over Window on every tab;
/// on the hovered or pressed button's disc it is in the tab's own fill, and in a disabled bar paler,
/// whatever the pointer does.
#[test]
fn a_tab_s_close_icon_is_breeze_s_cross() {
    let disabled = WidgetState::DISABLED;
    let (hover, pressed) = (WidgetState::HOVER, WidgetState::PRESSED);
    let crosses = [
        [0x898b8d, 0xcbe3f0, 0xc6c8c9],
        [0x8e9091, 0x263f4d, 0x4c4e51],
    ];
    for (theme, [rest, on_disc, off]) in both_schemes().iter().zip(crosses) {
        let scheme = theme.context.scheme;
        for tab in [NONE, WidgetState::SELECTED] {
            let icon = |state: WidgetState| theme.tab.close_icon(tab | state);
            assert_eq!(icon(NONE).size, 16.0, "{scheme:?} {tab:?}");
            assert_eq!(icon(NONE).stroke_width, Some(1.02), "{scheme:?} {tab:?}");
            assert_eq!(
                icon(NONE).color.to_srgb8(),
                opaque(rest),
                "{scheme:?} {tab:?}"
            );
            for state in [hover, pressed, hover | pressed] {
                let hole = if tab == NONE {
                    Some(opaque(on_disc))
                } else {
                    solid8(&theme.tab.tab(tab).fill)
                };
                let cross = icon(state).color.to_srgb8();
                assert_eq!(Some(cross), hole, "{scheme:?} {tab:?} {state:?}");
                let cross = icon(disabled | state).color.to_srgb8();
                assert_eq!(cross, opaque(off), "{scheme:?} {tab:?} {state:?}");
            }
            let cross = icon(disabled).color.to_srgb8();
            assert_eq!(cross, opaque(off), "{scheme:?} {tab:?}");
        }
    }
}

/// kde-more.md K1294: a switch has no focus ring, off or on; the focus by the keyboard is seen in
/// its outlines, the handle's off and on and the off track's, which turn #3daee9 from another
/// colour.
#[test]
fn a_switch_s_focus_is_in_its_outlines() {
    let lined = |part: PartStyle| match part.stroke {
        Stroke::Uniform { color, .. } => Some(color.to_srgb8()),
        _ => None,
    };
    let blue = Some(opaque(0x3daee9));
    for theme in both_schemes() {
        let (scheme, switch) = (theme.context.scheme, &theme.switch);
        for on in [NONE, WidgetState::CHECKED] {
            for focus in [WidgetState::FOCUSED, WidgetState::FOCUS_VISIBLE] {
                let track = switch.track(on | focus);
                assert!(track.stated.contains(PartStated::FOCUS), "{scheme:?}");
                assert_eq!(track.focus, None, "{scheme:?} {on:?} {focus:?}");
            }
            let thumb = |state: WidgetState| lined(switch.thumb(on | state));
            assert_eq!(thumb(WidgetState::FOCUS_VISIBLE), blue, "{scheme:?} {on:?}");
            assert_ne!(thumb(NONE), blue, "{scheme:?} {on:?}");
        }
        let track = |state: WidgetState| lined(switch.track(state));
        assert_eq!(track(WidgetState::FOCUS_VISIBLE), blue, "{scheme:?}");
        assert_ne!(track(NONE), blue, "{scheme:?}");
    }
}

/// kde-more.md K1295, K1296, K1299: a card shows no focus, a dialog's text stands at the leading
/// side, and a table's header cell in rich text is in the body's colour, #232629 / #fcfcfc.
#[test]
fn a_card_s_focus_a_dialog_s_text_and_a_table_s_header_are_kde_s() {
    for (theme, text) in both_schemes().iter().zip([0x232629, 0xfcfcfc]) {
        let card = theme.card.container(WidgetState::FOCUS_VISIBLE);
        assert!(card.stated.contains(PartStated::FOCUS));
        assert_eq!(card.focus, None);
        assert_eq!(theme.dialog.text_align, Some(DialogTextAlign::Start));
        let header = &theme.rich_text.table_header;
        let stated = TextStated::COLOR | TextStated::WEIGHT;
        assert!(header.stated.contains(stated));
        assert_eq!(header.color.to_srgb8(), opaque(text));
        assert_eq!(header.weight, 700);
    }
}

/// kde-more.md K1297: a menu bar's title stands by the menu font's own face, at each font read, and
/// nothing is added between two of its lines.
#[test]
fn a_menu_bar_s_title_stands_by_the_menu_font() {
    for theme in both_schemes() {
        for state in [NONE, WidgetState::OPEN, WidgetState::DISABLED] {
            let title = theme.menu_bar.item_label(state);
            assert_eq!(title.centre_baseline, Some(5.046875), "{state:?}");
            assert_eq!(title.line_gap, Some(0.0), "{state:?}");
        }
    }
    for (family, face, px, below) in [
        (FONT_FAMILY, FONT_FACE, 12.0, 4.6484375),
        (FONT_FAMILY, FONT_FACE, 13.0, 5.046875),
        (FONT_FAMILY, FONT_FACE, 15.0, 5.8203125),
        (FONT_FAMILY, FONT_FACE, 16.0, 6.203125),
        (MONO_FAMILY, MONO_FACE, 13.0, 4.5),
    ] {
        let menu_font = OsFont::new(
            Some(Arc::from(family)),
            Some(FontSize::Px(px)),
            None,
            None,
            None,
        )
        .with_line_metrics(face);
        let theme = Theme::preset(Preset::KdeBreeze)
            .with_system_overrides(SystemOverrides {
                menu_font: Some(menu_font),
                ..SystemOverrides::default()
            })
            .resolve(&ThemeContext::light());
        let title = theme.menu_bar.item_label(NONE);
        assert_eq!(title.centre_baseline, Some(below), "{family} {px}");
        assert_eq!(
            title.centre_baseline,
            theme.menu.item_label(NONE).centre_baseline,
            "{family} {px}"
        );
    }
}

/// kde-more.md K1298: a side bar section's heading is Kirigami's, the body's font and size, bold,
/// in the view's text at 0.75, 18 high.
#[test]
fn a_side_bar_s_heading_is_kirigami_s() {
    let colours = [[0x5a5c5f, 0xffffff], [0xc2c3c3, 0x141618]];
    for (theme, [drawn, view]) in both_schemes().iter().zip(colours) {
        let scheme = theme.context.scheme;
        let (heading, body) = (theme.sidebar.section_header(NONE), &theme.typography.body);
        let ground = theme.sidebar.container(NONE).fill;
        assert_eq!(solid8(&ground), Some(opaque(view)), "{scheme:?}");
        let Paint::Solid(ground) = ground else {
            continue;
        };
        assert_eq!(
            heading.color.composite_over(ground).to_srgb8(),
            opaque(drawn),
            "{scheme:?}"
        );
        assert_eq!(heading.family, body.family, "{scheme:?}");
        assert_eq!(heading.defined_size, body.defined_size, "{scheme:?}");
        assert_eq!(heading.weight, 700, "{scheme:?}");
        assert_eq!(heading.line_height, 18.0, "{scheme:?}");
        assert_eq!(heading.centre_baseline, Some(5.046875), "{scheme:?}");
        let stated =
            TextStated::COLOR | TextStated::SIZE_PX | TextStated::WEIGHT | TextStated::LINE_HEIGHT;
        assert!(heading.stated.contains(stated), "{scheme:?}");
    }
}
